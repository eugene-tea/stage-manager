//! Each managed app's menu bar read through public Accessibility, to tell whether its ⌘M is
//! its Minimize (round cmd-m; the rules: [`crate::engine::minimize_menu`]). The key tap
//! ([`super::minimize_tap`]) leaves ⌘M to an app whose menu bar shows it on an item that is
//! not Minimize ([`keep_their_key`], published with the windows a minimize is caught on).
//!
//! **When.** The WM thread tells of each activation of an app it observes ([`activated`]) and
//! offers a read at its tick ([`step`]) once the activation settled
//! ([`crate::engine::minimize_menu::SETTLE`]) and nothing moves: no switch, no landing, no
//! drag, no press, the mouse button up. The first look at an app reads it in full; each later
//! activation checks two messages only (the bar's element and its number of menus) and reads
//! again only when they changed. A read stops at once when a switch, a drag or a press begins
//! ([`hold`]) and is offered again at the next quiet moment.
//!
//! **Cost.** The read runs on a thread of its own, never the WM thread: a slow app costs the
//! WM thread nothing, and its own main thread answers one message at a time between the WM
//! thread's. Each message is bounded at [`AX_SECONDS`]; the first unanswered one, or a read
//! past [`READ_BUDGET`], ends it (asked again 30 s later at the earliest). `ctl state`'s
//! `costs` counts the checks, the full reads and their messages (`menu_checks`,
//! `menu_reads`, `menu_messages`), and its `menu_keys` says what each app's ⌘M was read as.
//! No title is read, and nothing of an item but its shortcut, enabled state, identifier and
//! submenu.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use super::ax::{AxElement, AxError, names};
use super::costs::{self, Cost};
use crate::engine::minimize_menu::{Ask, CmdM, ItemKeys, MenuLedger, MenuSource, Miss, Outcome, Print, Walk, judge, settle_with, walk};

/// The Accessibility budget of each message of a read (seconds): the minimize tap's.
pub const AX_SECONDS: f32 = super::minimize_tap::AX_SECONDS;

/// The longest a read may take in all; past it the app counts as not answering.
pub const READ_BUDGET: Duration = Duration::from_secs(2);

static LEDGER: Mutex<MenuLedger> = Mutex::new(MenuLedger::new());

/// Set while something moves (a switch, a landing, a drag, a press): a read under way stops.
static HOLD: AtomicBool = AtomicBool::new(false);

fn ledger() -> MutexGuard<'static, MenuLedger> {
    LEDGER.lock().unwrap_or_else(|p| p.into_inner())
}

/// How long after an activation its menu bar is looked at: [`crate::engine::minimize_menu::SETTLE`],
/// plus `STAGE_MANAGER_DEBUG_MENU_READ_DELAY_MS` when `STAGE_MANAGER_ONLY` is set (a live
/// check's app "not read yet").
fn settle() -> Duration {
    static SETTLE: OnceLock<Duration> = OnceLock::new();
    *SETTLE.get_or_init(|| {
        settle_with(debug_delay_from(
            std::env::var("STAGE_MANAGER_ONLY").ok().as_deref(),
            std::env::var("STAGE_MANAGER_DEBUG_MENU_READ_DELAY_MS").ok().as_deref(),
        ))
    })
}

/// The test delay asked for, honoured only with `only` (`STAGE_MANAGER_ONLY`) set.
fn debug_delay_from(only: Option<&str>, ms: Option<&str>) -> Option<u64> {
    if only.is_none_or(|o| o.trim().is_empty()) {
        return None;
    }
    ms?.trim().parse().ok()
}

/// App `pid` (one the WM thread observes) was activated: its menu bar is looked at once the
/// activation settles.
pub fn activated(pid: i32) {
    #[cfg(test)]
    if super::fake::active() {
        return;
    }
    ledger().activated(pid, super::clock::now());
}

/// Set once the app in front when Stage Manager started was offered ([`seed`]).
static SEEDED: AtomicBool = AtomicBool::new(false);

/// Whether the WM tick has something to do here, so that it asks which app is in front: the
/// app in front at the start not offered yet, or a look due now or soon. At rest, neither.
pub fn wants_front() -> bool {
    !SEEDED.load(Ordering::Relaxed) || waiting()
}

/// Once, at the first tick with the stages arranged: the app in front then (`front`, when
/// observed), never activated since Stage Manager started, counts as activated now.
pub fn seed(front: Option<i32>) {
    if SEEDED.swap(true, Ordering::Relaxed) {
        return;
    }
    #[cfg(test)]
    if super::fake::active() {
        return;
    }
    if let Some(pid) = front {
        let mut l = ledger();
        if !l.knows(pid) {
            l.activated(pid, super::clock::now());
        }
    }
}

/// From the WM thread, at every publish of the minimizable windows while a read is under way
/// ([`reading`]): `moving` while a switch, a landing, a drag or a press is under way (the read
/// stops for it).
pub fn hold(moving: bool) {
    HOLD.store(moving, Ordering::Relaxed);
}

/// Whether a read is under way.
pub fn reading() -> bool {
    ledger().busy().is_some()
}

/// From the WM tick, with the frontmost app (`front`, one the WM thread observes) and whether
/// nothing moves now: starts the look at its menu bar when it is due.
pub fn step(front: Option<i32>, quiet: bool) {
    #[cfg(test)]
    if super::fake::active() {
        return;
    }
    let Some(pid) = front.filter(|_| quiet) else { return };
    if pid == std::process::id() as i32 {
        return;
    }
    let Some(ask) = ledger().start(pid, super::clock::now(), settle()) else { return };
    // Started only when quiet: a hold left from an earlier read is over.
    HOLD.store(false, Ordering::Relaxed);
    let spawned = std::thread::Builder::new().name("menu-read".into()).spawn(move || {
        let outcome = super::safety::guarded("a menu bar read", || look(pid, ask)).unwrap_or(Outcome::Unanswered);
        let keep = {
            let mut l = ledger();
            l.finished(pid, outcome, super::clock::now(), settle());
            l.keep_their_key()
        };
        // The tap has it at once, not at the WM thread's next publish (a tick at rest is 2 s).
        super::minimize_tap::keep_key(keep);
    });
    if let Err(e) = spawned {
        tracing::warn!(pid, "menu: cannot start a read of an app's menu bar: {e}");
        ledger().finished(pid, Outcome::Interrupted, super::clock::now(), settle());
    }
}

/// Whether a look is due now or soon (the WM tick stays brisk for it).
pub fn waiting() -> bool {
    ledger().waiting(super::clock::now(), settle())
}

/// The apps whose ⌘M is their own: the key tap leaves it to them.
pub fn keep_their_key() -> BTreeSet<i32> {
    ledger().keep_their_key()
}

/// App `pid` quit: what was read of it goes.
pub fn forget(pid: i32) {
    ledger().forget(pid);
}

/// `ctl state`'s `menu_keys`: each app looked at, by pid, and what its ⌘M was read as
/// (`none`, `minimize`, `other`, `unanswered`, `unread`), and the app being read now.
pub fn status() -> serde_json::Value {
    let l = ledger();
    let apps: serde_json::Map<String, serde_json::Value> = l.verdicts().into_iter().map(|(pid, v)| (pid.to_string(), v.into())).collect();
    serde_json::json!({ "apps": apps, "reading": l.busy(), "settle_ms": settle().as_millis() as u64 })
}

/// The look at app `pid`'s menu bar (on the reader's thread).
fn look(pid: i32, ask: Ask) -> Outcome {
    let started = Instant::now();
    let app = AxElement::application(pid);
    let mut src = AxMenus { messages: 0, started };
    let (print, bar) = match src.print(&app) {
        Ok(p) => p,
        Err(_) => {
            costs::add(Cost::MenuMessage, src.messages);
            tracing::debug!(pid, ms = started.elapsed().as_millis() as u64, "menu: the app's menu bar does not answer; Cmd-M is caught as before");
            return Outcome::Unanswered;
        }
    };
    if let Ask::Check(known) = ask {
        costs::bump(Cost::MenuCheck);
        if known == print {
            costs::add(Cost::MenuMessage, src.messages);
            return Outcome::Same;
        }
    }
    costs::bump(Cost::MenuRead);
    let walked = walk(&mut BarFrom { src: &mut src, bar });
    costs::add(Cost::MenuMessage, src.messages);
    let ms = started.elapsed().as_millis() as u64;
    match walked {
        Walk::Read(read) => {
            let cmd_m = judge(&read);
            tracing::debug!(pid, cmd_m = cmd_m.name(), menus = read.menus, items = read.items, found = read.found.len(), complete = read.complete, messages = src.messages, ms, "menu: the app's menu bar read");
            if cmd_m == CmdM::Other {
                tracing::info!(pid, "menu: the app's menu bar gives Cmd-M to an item that is not its Minimize; Cmd-M is left to it");
            }
            Outcome::Read(print, cmd_m)
        }
        Walk::Unanswered => {
            tracing::debug!(pid, messages = src.messages, ms, "menu: the app stopped answering during the read of its menu bar; Cmd-M is caught as before");
            Outcome::Unanswered
        }
        Walk::Interrupted => {
            tracing::debug!(pid, messages = src.messages, ms, "menu: the read of an app's menu bar stopped for a switch, a drag or a press; again at the next quiet moment");
            Outcome::Interrupted
        }
    }
}

/// The messages of one look, each bounded, counted.
struct AxMenus {
    messages: u64,
    started: Instant,
}

impl AxMenus {
    /// One message to `el`, at [`AX_SECONDS`]; a timeout, or the read past [`READ_BUDGET`],
    /// is [`Miss::Unanswered`], any other failure [`Miss::Skip`].
    fn ask<T>(&mut self, el: &AxElement, f: impl FnOnce(&AxElement) -> Result<T, AxError>) -> Result<T, Miss> {
        if self.started.elapsed() > READ_BUDGET {
            return Err(Miss::Unanswered);
        }
        self.messages += 1;
        el.bounded(AX_SECONDS, f).map_err(|e| if e == AxError::CANNOT_COMPLETE { Miss::Unanswered } else { Miss::Skip })
    }

    /// The bar's print, its element's hash and its number of menus, with the bar (two
    /// messages).
    fn print(&mut self, app: &AxElement) -> Result<(Print, AxElement), Miss> {
        let bar = self.ask(app, AxElement::menu_bar)?;
        let menus = self.ask(&bar, |b| b.count(names::CHILDREN))?;
        Ok((Print { bar: bar.cf_hash(), menus }, bar))
    }
}

/// [`MenuSource`] over one app's Accessibility, its bar already asked for ([`AxMenus::print`]).
struct BarFrom<'a> {
    src: &'a mut AxMenus,
    bar: AxElement,
}

impl MenuSource for BarFrom<'_> {
    type El = AxElement;

    fn bar_items(&mut self) -> Result<Vec<AxElement>, Miss> {
        let bar = self.bar.clone();
        self.src.ask(&bar, AxElement::children)
    }

    fn menu_of(&mut self, bar_item: &AxElement) -> Result<Option<AxElement>, Miss> {
        Ok(self.src.ask(bar_item, AxElement::children)?.into_iter().next())
    }

    fn items(&mut self, menu: &AxElement) -> Result<Vec<AxElement>, Miss> {
        self.src.ask(menu, AxElement::children)
    }

    fn item(&mut self, item: &AxElement) -> Result<(ItemKeys, Option<AxElement>), Miss> {
        self.src.ask(item, AxElement::menu_item_keys)
    }

    fn stop(&self) -> bool {
        HOLD.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_delay_needs_a_fixture_run() {
        assert_eq!(debug_delay_from(None, Some("8000")), None, "not without STAGE_MANAGER_ONLY");
        assert_eq!(debug_delay_from(Some(" "), Some("8000")), None);
        assert_eq!(debug_delay_from(Some("dev.fixture"), Some("8000")), Some(8000));
        assert_eq!(debug_delay_from(Some("dev.fixture"), Some("soon")), None);
        assert_eq!(debug_delay_from(Some("dev.fixture"), None), None);
    }
}
