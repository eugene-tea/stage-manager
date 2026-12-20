//! The update alerts' words, in Stage Manager's own words. The crate `mac_app_updater` says
//! nothing to a person: what happened comes back as values (a [`Release`], a [`Refusal`], a
//! [`Failure`], a [`Note`]), and these pure functions turn them into the alerts' titles and
//! texts. Each text is the one the released 1.10.2 showed, byte for byte (the tests in
//! `self_update` hold them as literals): the offer of a new version, "up to date", why this
//! copy cannot replace itself, why a download or its proof failed, and the note the helper
//! left when an update did not go in. (The alert of a check that failed says nothing the
//! crate gave; its words stay in `ui::shell`.)
//!
//! What the crate gives for the log (a failure's `detail` and what it prints, a note's
//! `detail`) stays in the log, except where 1.10.2 showed the same words: the reason of a
//! failed download, and the reason in parentheses of a note. Why an update was refused is
//! said here for each reason ([`rejection_words`]), never by what the crate prints for it.

use mac_app_updater::install::{Refusal, Rejection};
use mac_app_updater::release::{self, Release, Version};
use mac_app_updater::updater::{Cause, Failure, Left, Note, Refused};

/// What the offer says installing does, after "… you have X.", when this copy can replace
/// itself (Install and Relaunch).
pub const INSTALL_SENTENCE: &str = "Your windows come back first; then the new version opens in their place.";

/// The offer of `release` to a person who has `current`: its title and text. `refusal` is
/// why this copy cannot replace itself (the offer is then Download), or `None` (Install and
/// Relaunch). The release notes' summary follows.
pub fn offer(release: &Release, current: &Version, refusal: Option<&Refusal>) -> (String, String) {
    let mut text = format!("Stage Manager {} is available — you have {current}.", release.version);
    let more = refusal.map_or_else(|| INSTALL_SENTENCE.to_string(), refusal_sentence);
    if !more.is_empty() {
        text.push(' ');
        text.push_str(&more);
    }
    let notes = release::notes_summary(&release.notes);
    if !notes.is_empty() {
        text.push_str("\n\n");
        text.push_str(&notes);
    }
    ("A new version of Stage Manager is available".to_string(), text)
}

/// The title and text when nothing is newer than `current`.
pub fn up_to_date(current: &Version) -> (String, String) {
    ("You’re up to date".to_string(), format!("Stage Manager {current} is the newest version available."))
}

/// Why this copy cannot replace itself, in one sentence: in the offer after "… you have X.",
/// and alone when a verified disk image opens for a manual install.
pub fn refusal_sentence(refusal: &Refusal) -> String {
    match refusal {
        Refusal::NotABundle | Refusal::NotDeveloperId | Refusal::NoOwnSignature(_) => {
            "This copy can't install updates itself; download the new version instead.".into()
        }
        Refusal::Translocated | Refusal::OnDiskImage => {
            "Move Stage Manager to your Applications folder so it can update itself; for now, download the new version.".into()
        }
        Refusal::NotWritable(dir) => format!(
            "Stage Manager can't replace itself in {} (no permission there), so the new version's disk image opens instead: drag Stage Manager to Applications.",
            dir.display()
        ),
    }
}

/// The alert's title when a verified disk image of `version` opens for a manual install
/// (its text is [`refusal_sentence`]).
pub fn manual_title(version: &Version) -> String {
    format!("Install Stage Manager {version} from the disk image")
}

/// Why an update was refused, in the words 1.10.2 showed for each reason. (What the crate
/// prints for a [`Rejection`] is for the log, and may change without the alert changing.)
pub fn rejection_words(why: &Rejection) -> String {
    match why {
        Rejection::Signature(e) => format!("its code signature is not valid or not ours: {e}"),
        Rejection::BundleId(id) => format!("it is another app ({id:?})"),
        Rejection::NotDeveloperId => "it is not signed with a Developer ID".into(),
        Rejection::Team(team) => format!("it is signed by another developer team ({team:?})"),
        Rejection::NotNotarized(said) => format!("Gatekeeper did not accept it as notarized ({said:?})"),
        Rejection::NoVersion => "it has no version".into(),
        Rejection::PreRelease(v) => format!("its version {v} is a pre-release"),
        Rejection::NotNewer(v) => format!("its version {v} is not newer than this one"),
    }
}

/// What failed, as 1.10.2 said it before "Nothing was changed": a download, a disk image or
/// something on this Mac in the words the step gave (the `detail`), a refused update by
/// what was refused and what it failed. 1.10.2 said "the disk image is not signed by us: …"
/// for the disk image's own signature, the plain reason for the app on it, and "the copy
/// did not verify: …" for the copy put beside the installed app and judged again. Lower
/// case, as 1.10.2's reasons were; [`failure_text`] makes it a sentence.
pub fn failure_reason(failure: &Failure) -> String {
    match &failure.cause {
        Cause::Download | Cause::DiskImage | Cause::Local => failure.detail.clone(),
        Cause::Rejected { what: Refused::DiskImage, why: Rejection::Signature(e) } => format!("the disk image is not signed by us: {e}"),
        Cause::Rejected { what: Refused::StagedCopy, why } => format!("the copy did not verify: {}", rejection_words(why)),
        Cause::Rejected { what: Refused::DiskImage | Refused::App, why } => rejection_words(why),
    }
}

/// The alert's title when the download or verification of `version` failed.
pub fn failure_title(version: &Version) -> String {
    format!("Stage Manager {version} couldn't be installed")
}

/// Whether a person may fetch the release by hand after `failure`: the alert then says so and
/// offers Download (the release page). Not for a refused update: the release page has the
/// same file that was just refused. The one place this is decided, for the alert's text, its
/// buttons and its click.
pub fn may_download_instead(failure: &Failure) -> bool {
    match failure.cause {
        Cause::Download | Cause::DiskImage | Cause::Local => true,
        Cause::Rejected { .. } => false,
    }
}

/// The alert's text when a download or verification failed: why, and that nothing changed
/// (`current` is still installed); then, unless the update was refused, that the release can
/// be downloaded instead.
pub fn failure_text(failure: &Failure, current: &Version) -> String {
    let mut why = failure_reason(failure).trim().trim_end_matches('.').to_string();
    if let Some(first) = why.get(..1) {
        why = first.to_uppercase() + &why[1..];
    }
    let mut text = format!("{why}. Nothing was changed: you still have Stage Manager {current}.");
    if may_download_instead(failure) {
        text.push_str(" You can download the new version from GitHub instead.");
    }
    text
}

/// The title of the alert for the helper's note.
pub const NOTE_TITLE: &str = "The update wasn't installed";

/// The helper's note as a person reads it at the next launch: the sentence 1.10.2's helper
/// wrote for the same outcome, the reason in parentheses. A note an earlier version's
/// helper wrote is its own sentence, shown whole.
pub fn note_text(note: &Note) -> String {
    let v = &note.version;
    let why = match note.detail.trim() {
        "" => String::new(),
        d => format!(" ({d})"),
    };
    match &note.left {
        Left::DidNotQuit { current } | Left::PutBack { current } => {
            format!("Stage Manager {v} could not be installed{why}, so you still have {current}.")
        }
        Left::NotAnswering { old } => format!(
            "Stage Manager {v} did not answer after it was installed{why} and would not quit, so it was left in place. The previous version is kept at {}. If something is wrong, quit it and download it again from GitHub.",
            old.display()
        ),
        Left::Unsure { old } => format!(
            "Stage Manager {v} may not have installed cleanly{why}. The previous version is kept at {}. If something is wrong, download it again from GitHub.",
            old.display()
        ),
        Left::Stranded { old, target } => format!(
            "Stage Manager {v} could not be installed{why}, and the previous version could not be put back: it is at {}. Move it to {}, or download Stage Manager again from GitHub.",
            old.display(),
            target.display()
        ),
        Left::Earlier(text) => text.clone(),
    }
}

/// How the helper left things, in a word for the log.
pub fn left_name(left: &Left) -> &'static str {
    match left {
        Left::DidNotQuit { .. } => "did-not-quit",
        Left::PutBack { .. } => "put-back",
        Left::NotAnswering { .. } => "not-answering",
        Left::Unsure { .. } => "unsure",
        Left::Stranded { .. } => "stranded",
        Left::Earlier(_) => "earlier",
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).expect("version")
    }

    fn failure(cause: Cause, detail: &str) -> Failure {
        Failure { cause, detail: detail.into() }
    }

    /// A release without notes: the offer is the sentence alone.
    #[test]
    fn an_offer_without_notes_ends_with_its_sentence() {
        let r = release::parse_release(r#"{"tag_name":"v1.1.0"}"#).expect("parses");
        let (_, text) = offer(&r, &v("1.0.0"), None);
        assert_eq!(text, "Stage Manager 1.1.0 is available — you have 1.0.0. Your windows come back first; then the new version opens in their place.");
    }

    /// Every cause of a failed preparation and the reason 1.10.2 gave for it.
    #[test]
    fn each_failure_says_what_1_10_2_said() {
        let said = |cause: Cause, detail: &str| failure_reason(&failure(cause, detail));
        // What 1.10.2 passed on as it came: a download, a disk image, this Mac.
        assert_eq!(said(Cause::Download, "GitHub answered HTTP 503"), "GitHub answered HTTP 503");
        assert_eq!(said(Cause::DiskImage, "the disk image has no Stage Manager.app"), "the disk image has no Stage Manager.app");
        assert_eq!(said(Cause::Local, "no folder for the copy"), "no folder for the copy");
        // The app on the disk image, refused: what it failed.
        let refused = |what: Refused, why: Rejection| failure_reason(&failure(Cause::Rejected { what, why }, ""));
        assert_eq!(refused(Refused::App, Rejection::NotNewer("1.0.0".into())), "its version 1.0.0 is not newer than this one");
        assert_eq!(refused(Refused::App, Rejection::Signature("invalid".into())), "its code signature is not valid or not ours: invalid");
        // The disk image's own signature, and the copy beside the app judged again.
        assert_eq!(
            refused(Refused::DiskImage, Rejection::Signature("code object is not signed at all".into())),
            "the disk image is not signed by us: code object is not signed at all"
        );
        assert_eq!(
            refused(Refused::StagedCopy, Rejection::NotNotarized(Some("Notarized Developer ID".into()))),
            "the copy did not verify: Gatekeeper did not accept it as notarized (Some(\"Notarized Developer ID\"))"
        );
        // A disk image refused for anything but its signature (the crate gives none today):
        // the reason alone. The crate's detail is never read for a refused update.
        assert_eq!(refused(Refused::DiskImage, Rejection::NoVersion), "it has no version");
        assert_eq!(
            failure_reason(&failure(Cause::Rejected { what: Refused::App, why: Rejection::NoVersion }, "a word for the log")),
            "it has no version"
        );
    }

    /// A refused update is never fetched by hand (the release page has the same file); a
    /// failed download, disk image or step on this Mac may be.
    #[test]
    fn only_an_update_not_refused_may_be_downloaded_instead() {
        let may = |cause: Cause| may_download_instead(&failure(cause, "x"));
        assert!(may(Cause::Download));
        assert!(may(Cause::DiskImage));
        assert!(may(Cause::Local));
        for what in [Refused::DiskImage, Refused::App, Refused::StagedCopy] {
            assert!(!may(Cause::Rejected { what, why: Rejection::NotNewer("1.0.0".into()) }), "{what:?}");
        }
    }

    /// Each reason an update is refused, as 1.10.2 showed it. The words are held here and
    /// not taken from what the crate prints, which is for the log.
    #[test]
    fn every_reason_an_update_is_refused_has_the_apps_own_words() {
        let said = |why: Rejection| rejection_words(&why);
        assert_eq!(said(Rejection::Signature("invalid".into())), "its code signature is not valid or not ours: invalid");
        assert_eq!(said(Rejection::BundleId(Some("com.example.other".into()))), "it is another app (Some(\"com.example.other\"))");
        assert_eq!(said(Rejection::BundleId(None)), "it is another app (None)");
        assert_eq!(said(Rejection::NotDeveloperId), "it is not signed with a Developer ID");
        assert_eq!(said(Rejection::Team(Some("ABCDE12345".into()))), "it is signed by another developer team (Some(\"ABCDE12345\"))");
        assert_eq!(said(Rejection::NotNotarized(None)), "Gatekeeper did not accept it as notarized (None)");
        assert_eq!(said(Rejection::NoVersion), "it has no version");
        assert_eq!(said(Rejection::PreRelease("1.3.0-rc.1".into())), "its version 1.3.0-rc.1 is a pre-release");
        assert_eq!(said(Rejection::NotNewer("1.0.0".into())), "its version 1.0.0 is not newer than this one");
    }

    #[test]
    fn a_note_without_a_detail_has_no_empty_parentheses() {
        let note = Note { version: "1.2.0".into(), left: Left::PutBack { current: "1.1.0".into() }, detail: " ".into() };
        assert_eq!(note_text(&note), "Stage Manager 1.2.0 could not be installed, so you still have 1.1.0.");
    }

    #[test]
    fn each_way_the_helper_left_things_has_its_word_for_the_log() {
        let old = PathBuf::from("/a");
        let names: Vec<&str> = [
            Left::DidNotQuit { current: String::new() },
            Left::PutBack { current: String::new() },
            Left::NotAnswering { old: old.clone() },
            Left::Unsure { old: old.clone() },
            Left::Stranded { old: old.clone(), target: old },
            Left::Earlier(String::new()),
        ]
        .iter()
        .map(left_name)
        .collect();
        assert_eq!(names, ["did-not-quit", "put-back", "not-answering", "unsure", "stranded", "earlier"]);
    }
}
