//! Whether an app's ⌘M is its own Minimize, read from its menu bar (round cmd-m): the key tap
//! takes ⌘M for "minimize to the strip" ([`super::minimize_press`]) except in an app whose
//! menu bar shows ⌘M on an item that is not its Minimize (an image editor's Curves, an app
//! that passes the key on): there the key is the app's, as it is under Apple's Stage Manager,
//! which takes no key at all.
//!
//! **How Minimize is told, never by a title.** Everything comes from public Accessibility
//! (`AXAttributeConstants.h`) and from what AppKit and Apple's guidelines put in a menu bar:
//!
//! - A menu item's shortcut is `AXMenuItemCmdChar` (the character), `AXMenuItemCmdVirtualKey`
//!   (a key code, for an item keyed by key) and `AXMenuItemCmdModifiers`, whose bits are
//!   `kAXMenuItemModifierShift` (1), `…Option` (2), `…Control` (4) and `…NoCommand` (8);
//!   0 is ⌘ alone ("the command key, which is used by default"). ⌘M is the character M (or
//!   the M key with no character) with modifiers 0 ([`is_plain_cmd_m`]).
//! - The app element's `AXMenuBar` holds one `AXMenuBarItem` per menu, in order, each with
//!   one `AXMenu` child whose children are the items; an item with a submenu has that
//!   `AXMenu` as its child.
//! - The Window menu is next to last, before Help, in Apple's order of the menu bar (the
//!   Human Interface Guidelines, "The menu bar") and in the Main Menu template of Apple's
//!   developer tools, and Minimize (⌘M, `performMiniaturize:`, no identifier) is its first
//!   item there; AppKit adds its own items to the Window menu after it (Zoom, the tiling
//!   items, the window list). So an item
//!   directly in one of the last [`WINDOW_MENU_FROM_END`] menus, among its first
//!   [`MINIMIZE_FIRST_ITEMS`], is taken for Minimize ([`minimize_place`]): one menu more
//!   between Window and Help, or a leading item, still passes. An item in a submenu never is.
//! - `AXIdentifier` (an item's `NSUserInterfaceItemIdentification` identifier, a developer's
//!   word, never localized) that names minimizing also counts ([`minimize_identifier`]).
//!   AppKit publishes no identifier for its Minimize item (the one public menu item
//!   identifier is Continuity Camera's), and the template sets none, so this is a second
//!   way in only.
//!
//! **What is decided** ([`judge`]): AppKit looks for a key equivalent through the menu bar
//! in order, depth first, and the first enabled item with it acts. So the item that gets ⌘M
//! is the first enabled ⌘M item of the read; when the read finds none enabled (menus are
//! validated as they open, so a read may find every item disabled), any Minimize among them
//! counts. ⌘M is left to the app only when that item is not Minimize ([`CmdM::Other`]):
//! when it cannot be told that ⌘M is something else, the key is taken as before
//! ([`CmdM::takes_key`]): no item on ⌘M at all ([`CmdM::None`]: the key does nothing in such
//! an app without us), a Minimize on it, a menu bar that does not answer, an app not read
//! yet.
//!
//! **Cost** ([`walk`]): two messages to know the menu bar again (its element and its number
//! of menus, [`Print`]); a full read adds one message for the bar's items, two per menu (its
//! `AXMenu`, then its items), one per submenu for its items, and one per item for its
//! shortcut, enabled state, identifier and submenu together: 3 + 2 × menus + submenus +
//! items, with at most [`MAX_ITEMS`] items, [`MAX_DEPTH`] levels deep (a bar of 10 menus,
//! 20 submenus and 400 items: 443 messages). The last menus are read first, so a read cut at the cap has
//! read the Window menu. An app is read in full once while its menu bar is the same
//! ([`MenuLedger`]): each later activation only checks the two messages.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use super::minimize_press::KEY_M;

/// `AXMenuItemCmdModifiers` bits (`AXMenuItemModifiers`, `AXAttributeConstants.h`).
pub mod modifiers {
    /// Shift.
    pub const SHIFT: u32 = 1 << 0;
    /// Option.
    pub const OPTION: u32 = 1 << 1;
    /// Control.
    pub const CONTROL: u32 = 1 << 2;
    /// No Command key at all.
    pub const NO_COMMAND: u32 = 1 << 3;
}

/// The Window menu is one of the bar's last this many menus (Apple's order ends with Window,
/// Help; one menu more is allowed).
pub const WINDOW_MENU_FROM_END: usize = 3;

/// Minimize is among the first this many items of the Window menu (its first in AppKit's).
pub const MINIMIZE_FIRST_ITEMS: usize = 3;

/// The most items a read asks about (an image editor's menu bar holds several hundred).
pub const MAX_ITEMS: usize = 800;

/// The deepest an item is read: 1 directly in a menu of the bar, 2 in a submenu of it, 3 in a
/// submenu of that.
pub const MAX_DEPTH: usize = 3;

/// How long after an app's activation its menu bar is looked at: the activation's switch has
/// landed or is landing by then (the read also waits for quiet).
pub const SETTLE: Duration = Duration::from_millis(500);

/// How long an activation's read waits for quiet (no switch, drag or press) before it is
/// dropped; the app's next activation asks again.
pub const DUE_FOR: Duration = Duration::from_secs(10);

/// An app whose menu bar did not answer is asked again at an activation this long after.
pub const RETRY_AFTER: Duration = Duration::from_secs(30);

/// A menu item's shortcut and what else the read takes of it, as Accessibility gives them
/// (`None`: the item has no such attribute, or it did not come).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ItemKeys {
    /// `AXMenuItemCmdChar`.
    pub cmd_char: Option<String>,
    /// `AXMenuItemCmdModifiers` ([`modifiers`]).
    pub modifiers: Option<u32>,
    /// `AXMenuItemCmdVirtualKey`.
    pub virtual_key: Option<u16>,
    /// `AXEnabled`.
    pub enabled: Option<bool>,
    /// `AXIdentifier`.
    pub identifier: Option<String>,
}

/// Whether an item's shortcut is ⌘M with no other modifier: the character M (either case:
/// Accessibility gives a menu's character as it shows, upper case, Shift being a modifier
/// bit), or, with no character, the M key ([`KEY_M`]). Modifiers absent count as ⌘ alone,
/// the documented default.
pub fn is_plain_cmd_m(k: &ItemKeys) -> bool {
    let ch = k.cmd_char.as_deref().map(str::trim).filter(|c| !c.is_empty());
    let m = match ch {
        Some(c) => c.eq_ignore_ascii_case("m"),
        None => k.virtual_key == Some(KEY_M),
    };
    m && k.modifiers.unwrap_or(0) == 0
}

/// A ⌘M item the read found: where it sits (`path`: the menu's place in the bar, then the
/// item's place in each menu down to it), whether it is enabled, and its identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The menu's index in the bar, then the item's index in each menu on the way.
    pub path: Vec<usize>,
    /// `AXEnabled` (`None`: not given, taken as enabled).
    pub enabled: Option<bool>,
    /// `AXIdentifier`.
    pub identifier: Option<String>,
}

/// Whether an item at `path` in a bar of `menus` menus sits where Minimize does: directly in
/// one of the last [`WINDOW_MENU_FROM_END`] menus, among its first [`MINIMIZE_FIRST_ITEMS`].
pub fn minimize_place(path: &[usize], menus: usize) -> bool {
    let [menu, item] = path else { return false };
    *menu < menus && menus - *menu <= WINDOW_MENU_FROM_END && *item < MINIMIZE_FIRST_ITEMS
}

/// Whether an item's identifier names minimizing (`minimize`, `miniaturize`, any case: a
/// developer's word, never localized).
pub fn minimize_identifier(id: Option<&str>) -> bool {
    id.is_some_and(|id| {
        let id = id.to_ascii_lowercase();
        id.contains("minimize") || id.contains("miniaturize")
    })
}

/// Whether a ⌘M item is the app's Minimize, by its place or its identifier.
pub fn is_minimize(f: &Found, menus: usize) -> bool {
    minimize_place(&f.path, menus) || minimize_identifier(f.identifier.as_deref())
}

/// What an app's ⌘M is, by its menu bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmdM {
    /// No item has ⌘M.
    None,
    /// The item that gets ⌘M is the app's Minimize.
    Minimize,
    /// The item that gets ⌘M is something else: the key is the app's.
    Other,
}

impl CmdM {
    /// For the log and `ctl state`.
    pub fn name(self) -> &'static str {
        match self {
            CmdM::None => "none",
            CmdM::Minimize => "minimize",
            CmdM::Other => "other",
        }
    }

    /// Whether the key tap takes ⌘M for such an app: always, unless ⌘M is something else.
    pub fn takes_key(self) -> bool {
        self != CmdM::Other
    }
}

/// What a read of a menu bar found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuRead {
    /// The bar's menus.
    pub menus: usize,
    /// The ⌘M items, in the bar's order (depth first, as AppKit looks).
    pub found: Vec<Found>,
    /// Items asked about.
    pub items: usize,
    /// Every item was read (not cut at [`MAX_ITEMS`] or [`MAX_DEPTH`], none skipped).
    pub complete: bool,
}

/// What an app's ⌘M is, from its read (module docs).
pub fn judge(read: &MenuRead) -> CmdM {
    if read.found.is_empty() {
        return CmdM::None;
    }
    let verdict = |minimize: bool| if minimize { CmdM::Minimize } else { CmdM::Other };
    if let Some(first) = read.found.iter().find(|f| f.enabled != Some(false)) {
        return verdict(is_minimize(first, read.menus));
    }
    verdict(read.found.iter().any(|f| is_minimize(f, read.menus)))
}

/// Why a step of a read gave nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Miss {
    /// This element gave no answer worth keeping (an attribute it lacks, a wrong type): the
    /// read goes on without it, and is not complete.
    Skip,
    /// The app did not answer in time (or the read is over its time): the read ends.
    Unanswered,
}

/// The menu bar of one app, as a read asks it (the platform's Accessibility, or a test's
/// tree): one message each.
pub trait MenuSource {
    /// An element.
    type El;
    /// The bar's items (`AXMenuBar`, then its `AXChildren`: two messages).
    fn bar_items(&mut self) -> Result<Vec<Self::El>, Miss>;
    /// A bar item's menu (its `AXMenu` child); `None`: it has none.
    fn menu_of(&mut self, bar_item: &Self::El) -> Result<Option<Self::El>, Miss>;
    /// A menu's items (`AXChildren`).
    fn items(&mut self, menu: &Self::El) -> Result<Vec<Self::El>, Miss>;
    /// An item's shortcut, enabled state, identifier and submenu (`AXMenu`), in one message.
    fn item(&mut self, item: &Self::El) -> Result<(ItemKeys, Option<Self::El>), Miss>;
    /// The read must stop now (a switch, a drag or a press began): it is tried again later.
    fn stop(&self) -> bool;
}

/// How a read ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Walk {
    /// Read (in full or in part: [`MenuRead::complete`]).
    Read(MenuRead),
    /// The app did not answer.
    Unanswered,
    /// Stopped for a switch, a drag or a press.
    Interrupted,
}

/// The order a bar of `menus` menus is read in: its last [`WINDOW_MENU_FROM_END`] menus
/// first (where Minimize is), then the others from the left.
pub fn walk_order(menus: usize) -> Vec<usize> {
    let start = menus.saturating_sub(WINDOW_MENU_FROM_END);
    (start..menus).chain(0..start).collect()
}

/// Why a walk ends early.
enum End {
    Unanswered,
    Interrupted,
}

/// Reads the menu bar `s` gives: every item's shortcut, up to [`MAX_ITEMS`] items and
/// [`MAX_DEPTH`] levels, in [`walk_order`]; the ⌘M items found come back in the bar's order.
pub fn walk<S: MenuSource>(s: &mut S) -> Walk {
    let bar = match s.bar_items() {
        Ok(bar) => bar,
        // No menu bar to read (an app that has none through Accessibility): nothing on ⌘M.
        Err(Miss::Skip) => return Walk::Read(MenuRead { complete: true, ..MenuRead::default() }),
        Err(Miss::Unanswered) => return Walk::Unanswered,
    };
    let mut read = MenuRead { menus: bar.len(), complete: true, ..MenuRead::default() };
    for i in walk_order(bar.len()) {
        if s.stop() {
            return Walk::Interrupted;
        }
        if read.items >= MAX_ITEMS {
            read.complete = false;
            break;
        }
        let menu = match s.menu_of(&bar[i]) {
            Ok(Some(menu)) => menu,
            Ok(None) => continue,
            Err(Miss::Skip) => {
                read.complete = false;
                continue;
            }
            Err(Miss::Unanswered) => return Walk::Unanswered,
        };
        match descend(s, &menu, &[i], &mut read) {
            Ok(()) => {}
            Err(End::Unanswered) => return Walk::Unanswered,
            Err(End::Interrupted) => return Walk::Interrupted,
        }
    }
    read.found.sort_by(|a, b| a.path.cmp(&b.path));
    Walk::Read(read)
}

/// Reads the items of `menu` at `path` (the menu's own place), and their submenus.
fn descend<S: MenuSource>(s: &mut S, menu: &S::El, path: &[usize], read: &mut MenuRead) -> Result<(), End> {
    let items = match s.items(menu) {
        Ok(items) => items,
        Err(Miss::Skip) => {
            read.complete = false;
            return Ok(());
        }
        Err(Miss::Unanswered) => return Err(End::Unanswered),
    };
    for (k, item) in items.iter().enumerate() {
        if s.stop() {
            return Err(End::Interrupted);
        }
        if read.items >= MAX_ITEMS {
            read.complete = false;
            return Ok(());
        }
        let (keys, sub) = match s.item(item) {
            Ok(x) => x,
            Err(Miss::Skip) => {
                read.complete = false;
                continue;
            }
            Err(Miss::Unanswered) => return Err(End::Unanswered),
        };
        read.items += 1;
        let mut at = path.to_vec();
        at.push(k);
        if is_plain_cmd_m(&keys) {
            read.found.push(Found { path: at.clone(), enabled: keys.enabled, identifier: keys.identifier });
        }
        if let Some(sub) = sub {
            // `at` holds the menu and one index per level: its depth is `at.len() - 1`.
            if at.len() - 1 < MAX_DEPTH {
                descend(s, &sub, &at, read)?;
            } else {
                read.complete = false;
            }
        }
    }
    Ok(())
}

/// What tells a menu bar is the one read before, at two messages: the `AXMenuBar` element's
/// hash (an app that sets a new main menu gives a new element) and its number of menus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Print {
    /// The bar element's hash (`CFHash`).
    pub bar: u64,
    /// Its menus.
    pub menus: usize,
}

/// What is known of one app's menu bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Known {
    /// Read: with this print, this ⌘M.
    Read { print: Print, cmd_m: CmdM },
    /// Its menu bar did not answer, at this time.
    Unanswered { at: Instant },
}

/// One app.
#[derive(Debug, Clone, Copy, Default)]
struct App {
    known: Option<Known>,
    /// Activated then, its menu bar not looked at since.
    activated: Option<Instant>,
}

impl App {
    /// Activated at most `settle` + [`DUE_FOR`] ago, and not unanswered less than
    /// [`RETRY_AFTER`] ago: its look is due now or once it settles.
    fn waits(&self, now: Instant, settle: Duration) -> bool {
        let Some(at) = self.activated else { return false };
        let retry_later = matches!(self.known, Some(Known::Unanswered { at }) if now.saturating_duration_since(at) < RETRY_AFTER);
        now.saturating_duration_since(at) <= settle + DUE_FOR && !retry_later
    }
}

/// What the reader is to do for an app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// Check the print first (`Print`: the one read); read in full only when it changed.
    Check(Print),
    /// Read in full (never read).
    Read,
}

/// How the reader's turn for an app ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The print is the one read: nothing changes.
    Same,
    /// Read in full.
    Read(Print, CmdM),
    /// The app did not answer.
    Unanswered,
    /// Stopped for a switch, a drag or a press: asked again at the next quiet moment.
    Interrupted,
}

/// What is known of each app's menu bar, and when each is to be looked at: after each
/// activation ([`Self::activated`]), once it settled ([`SETTLE`]) and the screen is quiet;
/// one app at a time.
#[derive(Debug, Clone, Default)]
pub struct MenuLedger {
    apps: BTreeMap<i32, App>,
    busy: Option<i32>,
}

impl MenuLedger {
    /// No app known.
    pub const fn new() -> Self {
        Self { apps: BTreeMap::new(), busy: None }
    }

    /// App `pid` was activated at `now`: its menu bar is looked at once it settles. Only the
    /// app in front is read, so an earlier activation's look not started yet is dropped (that
    /// app's next activation asks again).
    pub fn activated(&mut self, pid: i32, now: Instant) {
        for app in self.apps.values_mut() {
            app.activated = None;
        }
        self.apps.entry(pid).or_default().activated = Some(now);
    }

    /// Whether app `pid`'s menu bar is to be looked at now (`settle`: [`SETTLE`], or longer in
    /// a test run): activated at least `settle` ago and at most `settle` + [`DUE_FOR`], no
    /// read under way, and not one that went unanswered less than [`RETRY_AFTER`] ago.
    pub fn due(&self, pid: i32, now: Instant, settle: Duration) -> bool {
        if self.busy.is_some() {
            return false;
        }
        let Some(app) = self.apps.get(&pid) else { return false };
        let Some(at) = app.activated else { return false };
        now.saturating_duration_since(at) >= settle && app.waits(now, settle)
    }

    /// Whether some app's look is due now or soon (the WM tick stays brisk for it).
    pub fn waiting(&self, now: Instant, settle: Duration) -> bool {
        self.busy.is_none() && self.apps.values().any(|a| a.waits(now, settle))
    }

    /// Starts app `pid`'s look when [`Self::due`]: what the reader is to do.
    pub fn start(&mut self, pid: i32, now: Instant, settle: Duration) -> Option<Ask> {
        if !self.due(pid, now, settle) {
            return None;
        }
        let app = self.apps.entry(pid).or_default();
        app.activated = None;
        self.busy = Some(pid);
        Some(match app.known {
            Some(Known::Read { print, .. }) => Ask::Check(print),
            _ => Ask::Read,
        })
    }

    /// The reader's turn for app `pid` ended at `now`. An app that does not answer keeps
    /// what an earlier read found.
    pub fn finished(&mut self, pid: i32, outcome: Outcome, now: Instant, settle: Duration) {
        if self.busy == Some(pid) {
            self.busy = None;
        }
        let app = self.apps.entry(pid).or_default();
        match outcome {
            Outcome::Same => {}
            Outcome::Read(print, cmd_m) => app.known = Some(Known::Read { print, cmd_m }),
            Outcome::Unanswered => {
                if !matches!(app.known, Some(Known::Read { .. })) {
                    app.known = Some(Known::Unanswered { at: now });
                }
            }
            // Due again at the next quiet moment, within the activation's own wait.
            Outcome::Interrupted => {
                if app.activated.is_none() {
                    app.activated = now.checked_sub(settle).or(Some(now));
                }
            }
        }
    }

    /// Whether app `pid` was activated or looked at since it was last forgotten.
    pub fn knows(&self, pid: i32) -> bool {
        self.apps.contains_key(&pid)
    }

    /// App `pid` quit.
    pub fn forget(&mut self, pid: i32) {
        self.apps.remove(&pid);
        if self.busy == Some(pid) {
            self.busy = None;
        }
    }

    /// What app `pid`'s ⌘M is, when read.
    pub fn cmd_m(&self, pid: i32) -> Option<CmdM> {
        match self.apps.get(&pid)?.known? {
            Known::Read { cmd_m, .. } => Some(cmd_m),
            Known::Unanswered { .. } => None,
        }
    }

    /// The apps whose ⌘M is their own ([`CmdM::Other`]): the key tap leaves it to them.
    pub fn keep_their_key(&self) -> BTreeSet<i32> {
        self.apps.iter().filter(|(pid, _)| self.cmd_m(**pid) == Some(CmdM::Other)).map(|(pid, _)| *pid).collect()
    }

    /// Each app known, by pid: its ⌘M (`none`, `minimize`, `other`), `unanswered`, or
    /// `unread`; for `ctl state`.
    pub fn verdicts(&self) -> BTreeMap<i32, &'static str> {
        self.apps
            .iter()
            .map(|(pid, a)| {
                let v = match a.known {
                    Some(Known::Read { cmd_m, .. }) => cmd_m.name(),
                    Some(Known::Unanswered { .. }) => "unanswered",
                    None => "unread",
                };
                (*pid, v)
            })
            .collect()
    }

    /// The app being read now.
    pub fn busy(&self) -> Option<i32> {
        self.busy
    }
}

/// How long after an activation the menu bar is looked at: [`SETTLE`], plus the delay a test
/// run asks for (`debug_ms`, honoured only with `STAGE_MANAGER_ONLY` set: an app "not read
/// yet" for a live check), at most 30 s more.
pub fn settle_with(debug_ms: Option<u64>) -> Duration {
    SETTLE + Duration::from_millis(debug_ms.unwrap_or(0).min(30_000))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(ch: &str, mods: u32) -> ItemKeys {
        ItemKeys { cmd_char: Some(ch.into()), modifiers: Some(mods), ..ItemKeys::default() }
    }

    #[test]
    fn cmd_m_is_the_character_m_with_command_alone() {
        assert!(is_plain_cmd_m(&keys("M", 0)), "as AppKit gives it: upper case");
        assert!(is_plain_cmd_m(&keys("m", 0)));
        assert!(is_plain_cmd_m(&ItemKeys { modifiers: None, ..keys("M", 0) }), "no modifiers given: ⌘ alone, the default");
        assert!(!is_plain_cmd_m(&keys("M", modifiers::SHIFT)), "⇧⌘M");
        assert!(!is_plain_cmd_m(&keys("M", modifiers::OPTION)), "⌥⌘M (Minimize All)");
        assert!(!is_plain_cmd_m(&keys("M", modifiers::CONTROL)), "⌃⌘M");
        assert!(!is_plain_cmd_m(&keys("M", modifiers::NO_COMMAND)), "M alone");
        assert!(!is_plain_cmd_m(&keys("M", 1 << 4)), "a modifier bit not documented: not ⌘ alone");
        assert!(!is_plain_cmd_m(&keys("N", 0)), "⌘N");
        assert!(!is_plain_cmd_m(&ItemKeys::default()), "no shortcut");
        let by_key = ItemKeys { virtual_key: Some(KEY_M), modifiers: Some(0), ..ItemKeys::default() };
        assert!(is_plain_cmd_m(&by_key), "keyed by the M key, no character");
        assert!(is_plain_cmd_m(&ItemKeys { cmd_char: Some(String::new()), ..by_key.clone() }), "an empty character: the key");
        assert!(!is_plain_cmd_m(&ItemKeys { cmd_char: Some("K".into()), ..by_key }), "a character wins over the key code");
    }

    #[test]
    fn minimize_sits_first_in_one_of_the_last_menus() {
        // Apple, the app, File, Edit, View, Window, Help.
        let menus = 7;
        assert!(minimize_place(&[5, 0], menus), "Window's first item");
        assert!(minimize_place(&[5, 2], menus), "after a leading item or two");
        assert!(!minimize_place(&[5, 3], menus), "further down the Window menu");
        assert!(minimize_place(&[4, 0], menus), "a menu between Window and Help");
        assert!(minimize_place(&[6, 0], menus), "Window last, no Help");
        assert!(!minimize_place(&[3, 0], menus), "Edit");
        assert!(!minimize_place(&[5, 0, 0], menus), "a submenu's item, even in the Window menu");
        assert!(!minimize_place(&[7, 0], menus), "past the bar");
        assert!(!minimize_place(&[5], menus), "a menu, not an item");
        // A small bar: the app's menu, Window, Help.
        assert!(minimize_place(&[1, 0], 3));
    }

    #[test]
    fn an_identifier_naming_minimize_counts_in_any_place() {
        assert!(minimize_identifier(Some("minimizeItem")));
        assert!(minimize_identifier(Some("performMiniaturize:")));
        assert!(minimize_identifier(Some("WINDOW_MINIMIZE")));
        assert!(!minimize_identifier(Some("curves")));
        assert!(!minimize_identifier(None));
        let f = Found { path: vec![2, 7, 1], enabled: None, identifier: Some("menu.window.minimize".into()) };
        assert!(is_minimize(&f, 9));
    }

    fn found(path: &[usize], enabled: Option<bool>) -> Found {
        Found { path: path.to_vec(), enabled, identifier: None }
    }

    fn read(menus: usize, found: Vec<Found>) -> MenuRead {
        MenuRead { menus, found, items: 100, complete: true }
    }

    /// Apple, the app, File, Edit, Image, View, Window, Help.
    const MENUS: usize = 8;
    const WINDOW: usize = 6;
    const IMAGE: usize = 4;

    #[test]
    fn the_standard_window_menus_minimize_takes_the_key() {
        let r = read(MENUS, vec![found(&[WINDOW, 0], Some(true))]);
        assert_eq!(judge(&r), CmdM::Minimize);
        assert!(judge(&r).takes_key());
    }

    /// An image editor: ⌘M is Curves, in Image ▸ Adjustments; its Minimize has no key.
    #[test]
    fn cmd_m_on_another_item_is_the_apps() {
        let r = read(MENUS, vec![found(&[IMAGE, 3, 2], Some(true))]);
        assert_eq!(judge(&r), CmdM::Other);
        assert!(!judge(&r).takes_key());
        let top = read(MENUS, vec![found(&[2, 4], Some(true))]);
        assert_eq!(judge(&top), CmdM::Other, "directly in File");
    }

    /// No item on ⌘M: the key does nothing in such an app without us; it is taken, as now.
    #[test]
    fn no_item_on_cmd_m_takes_the_key() {
        let r = read(MENUS, Vec::new());
        assert_eq!(judge(&r), CmdM::None);
        assert!(judge(&r).takes_key());
        let cut = MenuRead { complete: false, ..read(MENUS, Vec::new()) };
        assert!(judge(&cut).takes_key(), "a read cut at the cap with nothing found: as now");
    }

    /// Minimize under another key (⌘⇧M, or none) and ⌘M on nothing: taken, as now; ⌘M on
    /// another item: the app's.
    #[test]
    fn a_minimize_with_another_key() {
        assert_eq!(judge(&read(MENUS, Vec::new())), CmdM::None, "Minimize on ⇧⌘M is no ⌘M item at all");
        assert_eq!(judge(&read(MENUS, vec![found(&[3, 9], Some(true))])), CmdM::Other);
    }

    /// Two items on ⌘M: the first enabled one in the bar's order gets it.
    #[test]
    fn two_items_on_cmd_m_the_enabled_one_gets_it() {
        let minimize = found(&[WINDOW, 0], Some(true));
        let curves = found(&[IMAGE, 3, 2], Some(false));
        assert_eq!(judge(&read(MENUS, vec![curves.clone(), minimize.clone()])), CmdM::Minimize, "Curves disabled: Minimize gets it");
        let curves_on = found(&[IMAGE, 3, 2], Some(true));
        let minimize_off = found(&[WINDOW, 0], Some(false));
        assert_eq!(judge(&read(MENUS, vec![curves_on.clone(), minimize_off.clone()])), CmdM::Other, "Minimize disabled: Curves gets it");
        assert_eq!(judge(&read(MENUS, vec![curves_on, minimize])), CmdM::Other, "both enabled: the first in the bar's order (AppKit's)");
        // Neither enabled when read (menus are validated as they open): a Minimize among them
        // keeps the key taken; else the app's.
        assert_eq!(judge(&read(MENUS, vec![curves.clone(), minimize_off])), CmdM::Minimize);
        assert_eq!(judge(&read(MENUS, vec![curves, found(&[2, 1], Some(false))])), CmdM::Other);
        // Enabled not given: taken as enabled.
        assert_eq!(judge(&read(MENUS, vec![found(&[IMAGE, 3, 2], None), found(&[WINDOW, 0], Some(true))])), CmdM::Other);
    }

    /// A tree for the walk: menus of items; an item has its keys and maybe a submenu.
    #[derive(Clone, Debug)]
    enum Node {
        Bar(Vec<Option<usize>>),
        Menu(Vec<usize>),
        Item(ItemKeys, Option<usize>),
    }

    struct Tree {
        nodes: Vec<Node>,
        bar: Result<usize, Miss>,
        asked: Vec<usize>,
        messages: usize,
        stop_after: Option<usize>,
        unanswered_at: Option<usize>,
    }

    impl Tree {
        fn new() -> Self {
            Tree { nodes: Vec::new(), bar: Err(Miss::Skip), asked: Vec::new(), messages: 0, stop_after: None, unanswered_at: None }
        }
        fn add(&mut self, n: Node) -> usize {
            self.nodes.push(n);
            self.nodes.len() - 1
        }
        fn item(&mut self, k: ItemKeys) -> usize {
            self.add(Node::Item(k, None))
        }
        fn plain(&mut self) -> usize {
            self.item(ItemKeys::default())
        }
        fn menu(&mut self, items: Vec<usize>) -> usize {
            self.add(Node::Menu(items))
        }
        fn with_sub(&mut self, k: ItemKeys, items: Vec<usize>) -> usize {
            let sub = self.menu(items);
            self.add(Node::Item(k, Some(sub)))
        }
        fn set_bar(&mut self, menus: Vec<Option<usize>>) {
            let bar = self.add(Node::Bar(menus));
            self.bar = Ok(bar);
        }
        fn tick(&mut self) -> Result<(), Miss> {
            self.messages += 1;
            if self.unanswered_at == Some(self.messages) { Err(Miss::Unanswered) } else { Ok(()) }
        }
    }

    impl MenuSource for Tree {
        type El = usize;
        fn bar_items(&mut self) -> Result<Vec<usize>, Miss> {
            self.tick()?;
            let bar = self.bar?;
            let Node::Bar(menus) = &self.nodes[bar] else { return Err(Miss::Skip) };
            Ok((0..menus.len()).map(|i| bar * 1000 + i).collect())
        }
        fn menu_of(&mut self, bar_item: &usize) -> Result<Option<usize>, Miss> {
            self.tick()?;
            let (bar, i) = (bar_item / 1000, bar_item % 1000);
            let Node::Bar(menus) = &self.nodes[bar] else { return Err(Miss::Skip) };
            Ok(menus[i])
        }
        fn items(&mut self, menu: &usize) -> Result<Vec<usize>, Miss> {
            self.tick()?;
            match &self.nodes[*menu] {
                Node::Menu(items) => Ok(items.clone()),
                _ => Err(Miss::Skip),
            }
        }
        fn item(&mut self, item: &usize) -> Result<(ItemKeys, Option<usize>), Miss> {
            self.tick()?;
            self.asked.push(*item);
            match &self.nodes[*item] {
                Node::Item(k, sub) => Ok((k.clone(), *sub)),
                _ => Err(Miss::Skip),
            }
        }
        fn stop(&self) -> bool {
            self.stop_after.is_some_and(|n| self.asked.len() >= n)
        }
    }

    fn cmd_m() -> ItemKeys {
        ItemKeys { cmd_char: Some("M".into()), modifiers: Some(0), enabled: Some(true), ..ItemKeys::default() }
    }

    /// Apple, the app, Image (Adjustments ▸ Curves on ⌘M), Window (Minimize with no key),
    /// Help: the fixture's "other" menu bar.
    fn image_editor() -> (Tree, usize) {
        let mut t = Tree::new();
        let apple = (0..3).map(|_| t.plain()).collect::<Vec<_>>();
        let apple = t.menu(apple);
        let app = (0..2).map(|_| t.plain()).collect::<Vec<_>>();
        let app = t.menu(app);
        let levels = t.plain();
        let curves = t.item(cmd_m());
        let adjustments = t.with_sub(ItemKeys::default(), vec![levels, curves]);
        let crop = t.plain();
        let image = t.menu(vec![crop, adjustments]);
        let minimize = t.plain();
        let zoom = t.plain();
        let window = t.menu(vec![minimize, zoom]);
        let help = t.menu(vec![]);
        t.set_bar(vec![Some(apple), Some(app), Some(image), Some(window), Some(help)]);
        (t, curves)
    }

    #[test]
    fn the_walk_finds_cmd_m_in_a_submenu_and_tells_it_apart() {
        let (mut t, _) = image_editor();
        let Walk::Read(r) = walk(&mut t) else { panic!("read") };
        assert_eq!(r.menus, 5);
        assert!(r.complete);
        assert_eq!(r.found, vec![Found { path: vec![2, 1, 1], enabled: Some(true), identifier: None }]);
        assert_eq!(judge(&r), CmdM::Other);
        // Messages: the bar (one here, two on the platform), each menu's AXMenu and items,
        // the submenu's items, and one per item.
        assert_eq!(r.items, 3 + 2 + 2 + 2 + 2);
        assert_eq!(t.messages, 1 + 5 * 2 + 1 + r.items);
    }

    #[test]
    fn the_standard_menu_bar_is_minimize() {
        let mut t = Tree::new();
        let app = t.plain();
        let app = t.menu(vec![app]);
        let minimize = t.item(cmd_m());
        let zoom = t.plain();
        let window = t.menu(vec![minimize, zoom]);
        let help = t.menu(vec![]);
        t.set_bar(vec![Some(app), Some(window), Some(help)]);
        let Walk::Read(r) = walk(&mut t) else { panic!("read") };
        assert_eq!(judge(&r), CmdM::Minimize);
    }

    #[test]
    fn the_last_menus_are_read_first() {
        assert_eq!(walk_order(8), vec![5, 6, 7, 0, 1, 2, 3, 4]);
        assert_eq!(walk_order(2), vec![0, 1]);
        assert_eq!(walk_order(0), Vec::<usize>::new());
    }

    #[test]
    fn found_items_come_back_in_the_bars_order() {
        let mut t = Tree::new();
        let a = t.item(cmd_m());
        let file = t.menu(vec![a]);
        let b = t.item(cmd_m());
        let window = t.menu(vec![b]);
        let help = t.menu(vec![]);
        let edit = t.menu(vec![]);
        t.set_bar(vec![Some(file), Some(edit), Some(window), Some(help)]);
        let Walk::Read(r) = walk(&mut t) else { panic!("read") };
        assert_eq!(t.asked, vec![b, a], "Window read before File");
        assert_eq!(r.found.iter().map(|f| f.path.clone()).collect::<Vec<_>>(), vec![vec![0, 0], vec![2, 0]]);
        assert_eq!(judge(&r), CmdM::Other, "File's ⌘M comes first, as AppKit looks");
    }

    #[test]
    fn a_read_stops_at_the_cap_and_the_depth() {
        let mut t = Tree::new();
        let many: Vec<usize> = (0..MAX_ITEMS + 50).map(|_| t.plain()).collect();
        let big = t.menu(many);
        let minimize = t.item(cmd_m());
        let window = t.menu(vec![minimize]);
        let help = t.menu(vec![]);
        let apple = t.menu(vec![]);
        let edit = t.menu(vec![]);
        t.set_bar(vec![Some(apple), Some(big), Some(edit), Some(window), Some(help)]);
        let Walk::Read(r) = walk(&mut t) else { panic!("read") };
        assert_eq!(r.items, MAX_ITEMS);
        assert!(!r.complete);
        assert_eq!(judge(&r), CmdM::Minimize, "the Window menu was read first");

        // Four levels down: the fourth is not read.
        let mut t = Tree::new();
        let deep = t.item(cmd_m());
        let l3 = t.with_sub(ItemKeys::default(), vec![deep]);
        let l2 = t.with_sub(ItemKeys::default(), vec![l3]);
        let l1 = t.with_sub(ItemKeys::default(), vec![l2]);
        let menu = t.menu(vec![l1]);
        t.set_bar(vec![Some(menu)]);
        let Walk::Read(r) = walk(&mut t) else { panic!("read") };
        assert_eq!(r.items, 3);
        assert!(!r.complete && r.found.is_empty());
    }

    #[test]
    fn a_menu_bar_that_does_not_answer_or_is_not_there() {
        let (mut t, _) = image_editor();
        t.unanswered_at = Some(1);
        assert_eq!(walk(&mut t), Walk::Unanswered, "the bar itself");
        let (mut t, _) = image_editor();
        t.unanswered_at = Some(9);
        assert_eq!(walk(&mut t), Walk::Unanswered, "halfway: the read ends");
        let mut t = Tree::new();
        let Walk::Read(r) = walk(&mut t) else { panic!("read") };
        assert_eq!(judge(&r), CmdM::None, "no menu bar through Accessibility: nothing on ⌘M, taken");
    }

    #[test]
    fn a_read_stops_for_a_switch() {
        let (mut t, _) = image_editor();
        t.stop_after = Some(2);
        assert_eq!(walk(&mut t), Walk::Interrupted);
        assert_eq!(t.asked.len(), 2);
    }

    #[test]
    fn an_item_that_answers_nothing_is_skipped() {
        let mut t = Tree::new();
        let odd = t.menu(vec![]);
        let minimize = t.item(cmd_m());
        let window = t.menu(vec![odd, minimize]);
        t.set_bar(vec![Some(window), None]);
        let Walk::Read(r) = walk(&mut t) else { panic!("read") };
        assert!(!r.complete);
        assert_eq!(r.found.len(), 1);
        assert_eq!(judge(&r), CmdM::Minimize, "Minimize second in the Window menu");
    }

    fn print(bar: u64) -> Print {
        Print { bar, menus: 7 }
    }

    #[test]
    fn an_app_is_read_once_its_activation_settles_and_quiet() {
        let t0 = Instant::now();
        let mut l = MenuLedger::new();
        assert!(!l.due(42, t0, SETTLE), "never activated");
        l.activated(42, t0);
        assert!(l.waiting(t0, SETTLE));
        assert!(!l.due(42, t0 + Duration::from_millis(200), SETTLE), "not settled");
        assert_eq!(l.cmd_m(42), None, "not read yet: the key is taken");
        assert!(l.keep_their_key().is_empty());
        assert_eq!(l.start(42, t0 + SETTLE, SETTLE), Some(Ask::Read));
        assert_eq!(l.busy(), Some(42));
        l.activated(43, t0);
        assert!(!l.due(43, t0 + SETTLE, SETTLE), "one read at a time");
        l.activated(44, t0);
        assert!(!l.waiting(t0, SETTLE), "busy: nothing else waits");
        l.finished(42, Outcome::Read(print(1), CmdM::Other), t0 + SETTLE, SETTLE);
        assert_eq!(l.cmd_m(42), Some(CmdM::Other));
        assert_eq!(l.keep_their_key(), BTreeSet::from([42]));
        assert_eq!(l.start(42, t0 + SETTLE * 2, SETTLE), None, "nothing more until it is activated again");
        // Activated again: only the print is checked.
        let t1 = t0 + Duration::from_secs(60);
        l.activated(42, t1);
        assert_eq!(l.start(42, t1 + SETTLE, SETTLE), Some(Ask::Check(print(1))));
        l.finished(42, Outcome::Same, t1 + SETTLE, SETTLE);
        assert_eq!(l.cmd_m(42), Some(CmdM::Other));
        // A new menu bar read in full.
        l.activated(42, t1);
        assert!(l.start(42, t1 + SETTLE, SETTLE).is_some());
        l.finished(42, Outcome::Read(print(2), CmdM::Minimize), t1 + SETTLE, SETTLE);
        assert!(l.keep_their_key().is_empty());
        assert_eq!(l.verdicts().get(&42), Some(&"minimize"));
        assert_eq!(l.verdicts().get(&43), Some(&"unread"));
        l.activated(43, t1);
        l.activated(44, t1);
        assert!(!l.due(43, t1 + SETTLE, SETTLE) && l.due(44, t1 + SETTLE, SETTLE), "only the app activated last is due");
        l.forget(42);
        assert_eq!(l.cmd_m(42), None);
    }

    #[test]
    fn an_activation_waits_for_quiet_only_so_long() {
        let t0 = Instant::now();
        let mut l = MenuLedger::new();
        l.activated(42, t0);
        assert!(l.due(42, t0 + SETTLE + DUE_FOR, SETTLE));
        assert!(!l.due(42, t0 + SETTLE + DUE_FOR + Duration::from_millis(1), SETTLE), "dropped: the next activation asks again");
        assert!(!l.waiting(t0 + SETTLE + DUE_FOR + Duration::from_millis(1), SETTLE));
    }

    #[test]
    fn an_unanswered_app_is_asked_again_later_and_keeps_what_was_read() {
        let t0 = Instant::now();
        let mut l = MenuLedger::new();
        l.activated(42, t0);
        l.start(42, t0 + SETTLE, SETTLE);
        l.finished(42, Outcome::Unanswered, t0 + SETTLE, SETTLE);
        assert_eq!(l.verdicts().get(&42), Some(&"unanswered"));
        assert!(l.keep_their_key().is_empty(), "unanswered: the key is taken");
        let t1 = t0 + Duration::from_secs(5);
        l.activated(42, t1);
        assert!(!l.due(42, t1 + SETTLE, SETTLE), "not within 30 s");
        let t2 = t0 + RETRY_AFTER + Duration::from_secs(1);
        l.activated(42, t2);
        assert_eq!(l.start(42, t2 + SETTLE, SETTLE), Some(Ask::Read));
        l.finished(42, Outcome::Read(print(1), CmdM::Other), t2 + SETTLE, SETTLE);
        // Busy at a later check: what was read stays.
        l.activated(42, t2 + Duration::from_secs(9));
        l.start(42, t2 + Duration::from_secs(10), SETTLE);
        l.finished(42, Outcome::Unanswered, t2 + Duration::from_secs(10), SETTLE);
        assert_eq!(l.cmd_m(42), Some(CmdM::Other));
    }

    #[test]
    fn an_interrupted_read_is_due_again_at_the_next_quiet_moment() {
        let t0 = Instant::now();
        let mut l = MenuLedger::new();
        l.activated(42, t0);
        l.start(42, t0 + SETTLE, SETTLE);
        let t1 = t0 + SETTLE + Duration::from_millis(100);
        l.finished(42, Outcome::Interrupted, t1, SETTLE);
        assert_eq!(l.busy(), None);
        assert_eq!(l.start(42, t1, SETTLE), Some(Ask::Read));
    }

    #[test]
    fn a_test_run_may_wait_longer_before_the_read() {
        assert_eq!(settle_with(None), SETTLE);
        assert_eq!(settle_with(Some(8000)), SETTLE + Duration::from_secs(8));
        assert_eq!(settle_with(Some(u64::MAX)), SETTLE + Duration::from_secs(30));
    }
}
