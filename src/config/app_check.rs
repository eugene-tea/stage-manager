//! `stage-manager config check`'s notes on the bundle IDs a file names: each `[[rule]]`'s
//! `app` (not `"*"`) and each entry of `[strip] dock_ignore` when the file sets it. An ID that
//! no app on this Mac has gets a note, one line for each place it is named.
//!
//! A note, not a warning: a rule for an app not installed here is legitimate (a file shared
//! between Macs, an app removed), so the file still checks ok and the command exits 0.
//!
//! Only the command asks: the running app's load and reload never look an app up. The
//! lookup is passed in ([`Installed`]), so tests use a fake; the command's own is Launch
//! Services' (`platform::apps::app_exists`), which ignores the case of an ID's letters, as
//! the rules and `dock_ignore` do.

use super::{Config, locate};
use crate::engine::rules::{AppMatch, same_bundle_id};

/// Whether an app with this bundle ID is on this Mac.
pub(crate) type Installed<'a> = &'a dyn Fn(&str) -> bool;

/// The notes for `config` parsed from `text`, without the `note: ` prefix: `[strip]
/// dock_ignore`'s entries first, then the rules in order, each with its line when the file
/// has it as a plain `key = value` line. Each ID is looked up once, whatever its case.
pub(crate) fn notes(text: &str, config: &Config, installed: Installed) -> Vec<String> {
    let mut known: Vec<(String, bool)> = Vec::new();
    let mut unknown = |id: &str| -> bool {
        let found = match known.iter().find(|(k, _)| same_bundle_id(k, id)) {
            Some(&(_, found)) => found,
            None => {
                let found = installed(id);
                known.push((id.to_string(), found));
                found
            }
        };
        !found
    };
    let at = |line: Option<usize>, note: String| match line {
        Some(line) => format!("line {line}: {note}"),
        None => note,
    };
    let mut out = Vec::new();
    if sets_dock_ignore(text) {
        let line = locate(text, "strip", "dock_ignore");
        for id in &config.strip.dock_ignore {
            if unknown(id) {
                out.push(at(line, format!("[strip] dock_ignore {id:?}: {NO_APP}")));
            }
        }
    }
    for (n, rule) in config.rules.rules.iter().enumerate() {
        if let AppMatch::Exact(id) = &rule.app
            && unknown(id)
        {
            out.push(at(locate_rule_app(text, n), format!("[[rule]] #{} app {id:?}: {NO_APP}", n + 1)));
        }
    }
    out
}

/// What a note says of an ID.
const NO_APP: &str = "no app on this Mac has this ID";

/// True when the file itself sets `[strip] dock_ignore` (the default, the Finder, is never
/// noted).
fn sets_dock_ignore(text: &str) -> bool {
    toml::from_str::<toml::Table>(text)
        .ok()
        .and_then(|t| t.get("strip")?.as_table().map(|s| s.contains_key("dock_ignore")))
        .unwrap_or(false)
}

/// The 1-based line of the `app` key of rule `n` (0-based), when the rules are written as
/// `[[rule]]` tables with `app = …` on a line of its own (as the default file shows them).
fn locate_rule_app(text: &str, n: usize) -> Option<usize> {
    let mut seen = 0;
    let mut current: Option<usize> = None;
    for (i, line) in text.lines().enumerate() {
        let t = line.trim();
        if let Some(header) = t.strip_prefix("[[") {
            let is_rule = header.split("]]").next().is_some_and(|name| name.trim() == "rule");
            current = is_rule.then_some(seen);
            seen += usize::from(is_rule);
            continue;
        }
        if t.starts_with('[') {
            current = None;
            continue;
        }
        if current == Some(n)
            && let Some(rest) = t.strip_prefix("app")
            && rest.trim_start().starts_with('=')
        {
            return Some(i + 1);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fake Mac with these apps on it; the lookup ignores case, as Launch Services does.
    fn mac(ids: &'static [&'static str]) -> impl Fn(&str) -> bool {
        move |id: &str| ids.iter().any(|k| k.eq_ignore_ascii_case(id))
    }

    fn check(text: &str, apps: &'static [&'static str]) -> Vec<String> {
        let config = Config::parse(text).expect("parses").config;
        notes(text, &config, &mac(apps))
    }

    #[test]
    fn an_id_no_app_has_gets_one_note_with_its_line() {
        let text = "[[rule]]\napp = \"com.example.chat\"\naction = \"new\"\n\n[[rule]]\napp = \"dev.example.SomeAp\"\naction = \"current\"\n";
        assert_eq!(
            check(text, &["com.example.chat"]),
            ["line 6: [[rule]] #2 app \"dev.example.SomeAp\": no app on this Mac has this ID"]
        );
    }

    /// The owner's report, 12-15: the rule's ID in other case than the app's. It matches now,
    /// so it gets no note either.
    #[test]
    fn an_id_in_other_case_gets_none() {
        let text = "[[rule]]\napp = \"dev.example.SomeApp\"\naction = \"current\"\n";
        assert!(check(text, &["dev.example.someapp"]).is_empty());
    }

    #[test]
    fn every_app_gets_none() {
        let text = "[[rule]]\napp = \"*\"\ntitle = \"^Scratch\"\naction = \"float\"\n";
        assert!(check(text, &[]).is_empty());
    }

    #[test]
    fn dock_ignore_is_checked_only_when_the_file_sets_it() {
        assert!(check("[strip]\norder = \"dock\"\n", &[]).is_empty(), "the default (the Finder) is not the file's");
        let text = "[strip]\norder = \"dock\"\ndock_ignore = [\"com.apple.Finder\", \"com.example.gone\"]\n";
        assert_eq!(
            check(text, &["com.apple.finder"]),
            ["line 3: [strip] dock_ignore \"com.example.gone\": no app on this Mac has this ID"]
        );
    }

    #[test]
    fn each_place_is_noted_and_each_id_looked_up_once() {
        let text = "[strip]\ndock_ignore = [\"com.example.gone\"]\n\n[[rule]]\napp = \"COM.EXAMPLE.GONE\"\n\n[[rule]]\napp = \"com.example.here\"\n";
        let asked = std::cell::RefCell::new(Vec::new());
        let lookup = |id: &str| {
            asked.borrow_mut().push(id.to_string());
            id.eq_ignore_ascii_case("com.example.here")
        };
        let config = Config::parse(text).expect("parses").config;
        assert_eq!(
            notes(text, &config, &lookup),
            [
                "line 2: [strip] dock_ignore \"com.example.gone\": no app on this Mac has this ID",
                "line 5: [[rule]] #1 app \"COM.EXAMPLE.GONE\": no app on this Mac has this ID",
            ]
        );
        assert_eq!(*asked.borrow(), ["com.example.gone", "com.example.here"], "one lookup an ID, in any case");
    }

    #[test]
    fn a_rule_written_inline_is_noted_without_a_line() {
        let text = "rule = [{ app = \"com.example.gone\" }]\n";
        assert_eq!(check(text, &[]), ["[[rule]] #1 app \"com.example.gone\": no app on this Mac has this ID"]);
    }

    #[test]
    fn rule_lines_skip_other_tables_and_keys() {
        let text = "[[rule]]\n# app = \"commented\"\napplication = 1\napp=\"a\"\n[strip]\napp = \"x\"\n[[ rule ]] # two\ntitle = \"t\"\n  app = \"b\"\n";
        assert_eq!(locate_rule_app(text, 0), Some(4));
        assert_eq!(locate_rule_app(text, 1), Some(9));
        assert_eq!(locate_rule_app(text, 2), None);
    }
}
