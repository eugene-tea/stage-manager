//! The ctl socket: a Unix socket (see [`paths::socket_path`]) taking one command per line
//! and answering each with one line of JSON. `stage-manager ctl <words...>` is the client.
//!
//! Commands: `ping`, `adopted ID…` (which of these windows the engine manages; the
//! guardian's question), `take-watch OFFER` (an old guardian hands over the windows it waits
//! for, round 8N: [`crate::engine::handoff`]), `dump`, `state`, `quit`, `switch N`, `send N [ID]`, `new [ID]`,
//! `pin [ID]`, `merge N`, `reveal`, `unpark-all`, `reload`, `mark [NOTE…]` (a problem mark
//! in the day's log; `stage-manager mark [NOTE…]` is its client, [`run_mark`]). Without an `ID`, `send`, `new`
//! and `pin` act on the focused window. With `STAGE_MANAGER_TEST=1` in the app's
//! environment, `debug-switch N` switches to stage N with the switch's motion, as a card click
//! or a hotkey plays it (`switch N` plays none), `debug-panic` panics on the main thread (a safety drill), `debug-engine-fail
//! [next|hide|show|park|all|off]` makes the Spaces engine's next hide or show (or every bridged
//! call) fail as a refusing window server would (the fallback drill; `park`: the next lend's
//! park is not asked, as of an app that does not move its window in time), `debug-click X Y
//! [shift] [hold=MS]` clicks at a global point (the button held `MS`, 60 ms unless given),
//! `debug-arriving-click X Y [hold=MS]` clicks inside the frame of a `STAGE_MANAGER_ONLY` app's
//! window a switch holds off the Desktop now (its picture flying there; the topmost window at
//! the point ours, a fixture's or the desktop itself), `debug-drag X1 Y1 X2 Y2 [X Y ...] [shift] [hold=MS]` drags
//! along the points (both only where our own windows or a `STAGE_MANAGER_ONLY` app's windows are
//! topmost), `debug-desktop X Y [double | drag X2 Y2 | hold MS]` clicks, double-clicks, drags or presses
//! still for `MS` on the desktop itself (only where nothing but the desktop lies: a fixture's icon under the corner
//! patch, the wallpaper, or Show Desktop's own window over the revealed desktop), `debug-dock-click BUNDLE [real] [hold=MS]` clicks a fixture's Dock item as the Dock-click
//! prediction sees it (`hold=MS`: the press held that long before its release, as a person's is) (in the Apple mode: found, hit-tested and pressed, no prediction),
//! `debug-dock-hover BUNDLE` moves the pointer onto that item and leaves it there (no press:
//! the pointer in the Dock; `debug-pointer-back` puts it back),
//! `debug-dock-lend BUNDLE [hold=MS]` feeds that click without pressing the item (what the
//! press put home, or arranged on another Desktop, waits for an activation that does not
//! come; with `hold=MS` past a click's 600 ms the fed press is one that is no click),
//! `debug-mission-pick ID [hover]` clicks a fixture's window where Mission Control lays it out
//! (with `hover` only moves the pointer there, back with `debug-pointer-back`), `debug-cmd-tab cancel|release [TABS] [HOLD_MS] [GAP_MS] [nolend]` posts ⌘Tab
//! (Escape before ⌘'s release, or a release only onto a `STAGE_MANAGER_ONLY` app) and
//! `debug-cmd-tab result` reports what answered it, `debug-switcher` lists ⌘Tab's switcher
//! as the Dock shows it (its items' titles, the one selected), `debug-desktop-still` takes a
//! still of the desktop in the main screen's park corner both ways now (the window server's
//! call and ScreenCaptureKit) and says how far apart they are, `debug-mission-control
//! status|lend [card]|back|mode off|shown|key|config` drives Mission Control's lends under the Spaces
//! engine by hand (the probe: every hidden window put home now and kept out, taken back, the
//! mode for this run; `lend card` parks them at their cards), `debug-frame ID X Y W H [only]` sets a shown managed window's frame (`only`:
//! nothing else, on any Desktop), `debug-space
//! left|right [numpad]` types the Desktop switch shortcut and reports the Space change, and
//! `debug-fullscreen ID on|off` puts a `STAGE_MANAGER_ONLY` app's window in or out of full
//! screen, `debug-window-desktop ID [DESKTOP]` says which Spaces the window server lists one
//! on (with `DESKTOP`, under the Spaces engine, it is put on that Desktop first, as a drag in
//! Mission Control's bar does), `debug-close ID` closes one (its close button), `debug-minimize-button ID` gives its
//! minimize button's frame, `debug-cmd-m` types ⌘M while one is frontmost, `debug-stale-handle ID` takes our handle on one
//! for dead until it is looked up afresh (round stale-handles), `debug-expose
//! mission-control|app-windows|show-desktop|escape` types Mission Control's own shortcut (or
//! Escape, to leave it), `debug-alert one|two|return|escape|close` shows a test alert of the
//! app's own, types Return or Escape to it (the app's own pid, while it is the key window) or
//! closes it, and `debug-alert` says whether it is open and which button answered it (round
//! alert-return), `debug-toggle-strip` shows or hides the strip, `debug-strip` tells what the strip draws this frame (cards in slot
//! order, each card's front thumbnail and icons where they are drawn, the lifted card) and
//! `debug-overlay [X Y W H]` where the motion overlay's opaque pixels are (within a region),
//! read back from a capture of our own overlay window, with a region's mean colour there and
//! in the corner patch's picture of the wallpaper and the desktop's still (`mean`,
//! `wallpaper`, `still`: a switch's cover checked against the wallpaper); `debug-glass X Y W H`
//! the strip pane's mean colour in a region, read back from its own window (the cards' glass
//! checked against its model, which `debug-strip` gives per plane); `debug-strip-hover X Y |
//! leave` hands the strip's own view a mouse-moved (or mouse-exited) event there, the pointer
//! never moving (a hovered card's glass), and `debug-pointer-back` puts the pointer back where
//! it was before a `debug-hover` moved it, with no click. `space` (any
//! time) is the Space shown as the engine sees it.
//!
//! **Who may ask** ([`Peer`]): the socket is created owner-only (`0600`, under a umask, so
//! never wider even for an instant) in a folder only the user can enter. Each connection's
//! peer is checked before any command is served: another account is refused; every command
//! needs the app's own code, judged by the peer's audit token (`LOCAL_PEERTOKEN`: code
//! signed as the app is, [`super::code_sign`]; never by its pid or path, which a process that
//! exits can hand to another), as the `ctl` and `mark` clients, the guardian and the scripted
//! checks are when they run the app's binary; any other process of the user
//! gets only `ping` and `settings` (a second copy's launch check and hand-off), and a crashed
//! copy's guardian `adopted` and `take-watch` (its binary may no longer be signed like this
//! one: an update replaced it). That keeps a
//! script or app without Accessibility from borrowing the app's; it is no wall against a
//! process of the same user, which can run this binary as a client itself (so `adopted`'s
//! window ids and `settings` stay open to such a process: review S11 found nothing they give
//! that the binary would not). Lines longer than [`MAX_LINE`] end the connection, as does one
//! that sends no line or takes no reply for 30 s; at most [`MAX_CONNECTIONS`] are served at
//! once.

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::io::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde_json::json;

use super::logging::{self, Process};
use super::paths;
use super::space_keys::{Direction, Expose};
use crate::engine::geometry::{Point, Rect};
use crate::engine::handoff::{self, Offer, Trust};

/// `debug-cmd-tab`: a posted ⌘Tab ([`crate::platform::switcher_probe`]), or the last one's
/// report: `debug-cmd-tab cancel|release [TABS] [HOLD_MS] [GAP_MS] [nolend]` (1 Tab, 300 ms
/// held, Tabs 40 ms apart by default), `debug-cmd-tab result`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmdTabProbe {
    /// Post one.
    Start {
        /// ⌘ let go on the selection (an activation); else Escape first (none).
        release: bool,
        /// How many Tabs (1-9).
        tabs: u8,
        /// From the last Tab to Escape or ⌘'s release (ms, at most 5000).
        hold_ms: u64,
        /// Between one Tab's release and the next Tab (ms, at most 2000; round cmdtab-park:
        /// a person browsing the switcher tabs every ~200 ms).
        gap_ms: u64,
        /// Put the selected app's window home as the switcher shows (`nolend`: macOS's own
        /// way, measured).
        lend: bool,
    },
    /// The last probe's report.
    Result,
}

impl CmdTabProbe {
    fn parse(mode: &str, rest: &[&str]) -> Result<Self, String> {
        let release = match mode {
            "cancel" => false,
            "release" => true,
            other => return Err(format!("expected cancel, release or result, got {other:?}")),
        };
        let (lend, numbers) = match rest {
            [numbers @ .., "nolend"] => (false, numbers),
            numbers => (true, numbers),
        };
        let number = |w: &str| w.parse::<u64>().map_err(|_| format!("expected a number, got {w:?}"));
        let (tabs, hold_ms, gap_ms) = match numbers {
            [] => (1, 300, 40),
            [tabs] => (number(tabs)?, 300, 40),
            [tabs, hold] => (number(tabs)?, number(hold)?, 40),
            [tabs, hold, gap] => (number(tabs)?, number(hold)?, number(gap)?),
            _ => return Err("debug-cmd-tab takes cancel|release [TABS] [HOLD_MS] [GAP_MS] [nolend]".into()),
        };
        if !(1..=9).contains(&tabs) || hold_ms > 5000 || gap_ms > 2000 {
            return Err("debug-cmd-tab: 1-9 Tabs, a hold of at most 5000 ms, Tabs at most 2000 ms apart".into());
        }
        Ok(Self::Start { release, tabs: tabs as u8, hold_ms, gap_ms, lend })
    }
}

/// One route of the Apple mode run once by hand (`ctl apple try ROUTE TARGET`, needs
/// `STAGE_MANAGER_TEST=1`): the live check's diagnostics and its tripwires, the routes tried
/// and rejected that are to do nothing still (docs/STRATEGIES.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppleTry {
    /// `focus ID`: the focus route on window ID.
    Focus(u32),
    /// `shift-click ID`: the Shift-click route on window ID's thumbnail.
    ShiftClick(u32),
    /// `drag ID`: the drag route on window ID (in the stage in front).
    Drag(u32),
    /// `ax-press ID`: rejected, `AXPress` on the strip item holding window ID.
    AxPress(u32),
    /// `ax-add ID`: rejected, `AXAddToStage` on the strip item holding window ID.
    AxAddToStage(u32),
    /// `pid-click ID`: rejected, a Shift-click on window ID's thumbnail posted to
    /// WindowManager's pid alone.
    PidClick(u32),
    /// `shift-focus ID`: rejected, the focus route on window ID with Shift held.
    ShiftFocus(u32),
}

impl AppleTry {
    fn parse(route: &str, target: &str) -> Result<Self, String> {
        let id = || target.parse::<u32>().map_err(|_| format!("expected a window id, got {target:?}"));
        match route {
            "focus" => Ok(Self::Focus(id()?)),
            "shift-click" => Ok(Self::ShiftClick(id()?)),
            "drag" => Ok(Self::Drag(id()?)),
            "ax-press" => Ok(Self::AxPress(id()?)),
            "ax-add" => Ok(Self::AxAddToStage(id()?)),
            "pid-click" => Ok(Self::PidClick(id()?)),
            "shift-focus" => Ok(Self::ShiftFocus(id()?)),
            _ => Err(format!("apple try takes focus, shift-click, drag, ax-press, ax-add, pid-click or shift-focus, got {route:?}")),
        }
    }

    /// Its name, as typed.
    pub fn name(self) -> &'static str {
        match self {
            Self::Focus(_) => "focus",
            Self::ShiftClick(_) => "shift-click",
            Self::Drag(_) => "drag",
            Self::AxPress(_) => "ax-press",
            Self::AxAddToStage(_) => "ax-add",
            Self::PidClick(_) => "pid-click",
            Self::ShiftFocus(_) => "shift-focus",
        }
    }
}

/// A parsed ctl command.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Liveness check; answers with the pid and version.
    Ping,
    /// Which of these window ids the engine manages (the guardian of a crashed copy asks
    /// before it lets a window go): `{"ok":true,"adopted":[...]}`.
    Adopted(Vec<u32>),
    /// An old guardian hands over the windows it still waits for (round 8N): the app takes
    /// them into its safety registry (`{"ok":true,"taken":[...],"pid":N}`).
    TakeWatch(Offer),
    /// The Space shown as the engine sees it: its synthetic id, full screen, a change still
    /// settling, and how many Space changes were handled so far.
    Space,
    /// Observed windows and apps.
    Dump,
    /// The engine's stages, windows, frames and parked flags.
    State,
    /// Quit the app cleanly (every window unparked first).
    Quit,
    /// Switch to stage N (1-based).
    Switch(usize),
    /// Switch to stage N with the switch's motion, as a card click or a hotkey plays it
    /// (needs `STAGE_MANAGER_TEST=1`): the live check of a window key before it lands.
    DebugSwitch(usize),
    /// Send a window (the focused one when `None`) to stage N.
    Send(usize, Option<u32>),
    /// Send a window (the focused one when `None`) to a new stage.
    New(Option<u32>),
    /// Pin or unpin a window (the focused one when `None`).
    Pin(Option<u32>),
    /// Move stage N's windows into the active stage (a shift-click on its card).
    Merge(usize),
    /// The Apple mode: one route run once by hand (needs `STAGE_MANAGER_TEST=1`).
    AppleTry(AppleTry),
    /// The Apple mode: the stages saved when the mode started (`state-apple.json` as it was
    /// then) put back on Apple's Stage Manager.
    AppleRestore,
    /// Reveal the desktop (a wallpaper click).
    Reveal,
    /// Bring every parked window back onscreen (the stages stay).
    UnparkAll,
    /// Re-read config.toml.
    Reload,
    /// Show the Settings window (a second launch hands off with this).
    Settings,
    /// Write a problem mark into the day's log: the note (may be empty), a state dump and
    /// the last seconds of detailed lines.
    Mark(String),
    /// Panic on the main thread (safety drill; needs `STAGE_MANAGER_TEST=1`).
    DebugPanic,
    /// Test only: the Spaces engine's calls fail as named (`next`, `hide`, `show`, `all`,
    /// `off`; the fallback drill).
    DebugEngineFail(String),
    /// Test only: quit the way the menu's Quit item does (from inside a menu action).
    DebugMenuQuit,
    /// Test builds with the `update-test` feature: check for an update and install it as
    /// "Install and Relaunch" does, with no alert (live checks of the updater).
    DebugUpdate,
    /// A synthetic pointer move to a global point, resting there for `ms` (the strip's
    /// left-edge reveal), only where our own or a `STAGE_MANAGER_ONLY` app's window is topmost
    /// (needs `STAGE_MANAGER_TEST=1`). The next synthetic click or drag puts the pointer back
    /// where it was before the hover.
    DebugHover {
        /// Global x (top-left origin).
        x: f64,
        /// Global y.
        y: f64,
        /// How long to rest there, in milliseconds.
        ms: u64,
    },
    /// Puts the pointer back where it was before a `DebugHover` moved it, with no click
    /// (needs `STAGE_MANAGER_TEST=1`): a check that ends on a hover leaves the owner's pointer
    /// where he had it.
    DebugPointerBack,
    /// A synthetic left-button drag through global points, posted only when every point is
    /// over our own windows or a `STAGE_MANAGER_ONLY` app's (needs `STAGE_MANAGER_TEST=1`).
    DebugDrag {
        /// Waypoints, global top-left coordinates.
        points: Vec<Point>,
        /// Hold shift.
        shift: bool,
        /// How long the button stays down at the last point (`hold=MS`; default 400 ms).
        hold_ms: u64,
    },
    /// Sets a shown managed window's frame through AX and brings it to the front (needs
    /// `STAGE_MANAGER_TEST=1`). With `only`: the frame and nothing else (no raise, no
    /// focus), for a window shown in its stage on any Desktop, the one shown or not (the
    /// Spaces check's probe of moves on a Desktop not shown).
    DebugFrame {
        /// The window id.
        id: u32,
        /// The frame, global top-left coordinates.
        frame: Rect,
        /// The frame only, on any Desktop.
        only: bool,
    },
    /// Types the Desktop switch shortcut ("Move left/right a space") at the HID tap and
    /// waits for the Space change (needs `STAGE_MANAGER_TEST=1`).
    DebugSpace {
        /// Which neighbour.
        direction: Direction,
        /// Add the numeric-pad flag a hardware arrow key carries.
        numpad: bool,
    },
    /// Puts a `STAGE_MANAGER_ONLY` app's window in or out of full screen through
    /// Accessibility (`AXFullScreen`); any other window is refused (needs
    /// `STAGE_MANAGER_TEST=1`).
    DebugFullscreen {
        /// The window id.
        id: u32,
        /// In (true) or out (false).
        on: bool,
    },
    /// The Spaces the window server lists a `STAGE_MANAGER_ONLY` app's window on; with a
    /// Desktop, under the Spaces engine, the window is put on that Desktop first, out of every
    /// other Space (what a drag onto it in Mission Control's bar does: round mc-desktop-move).
    /// Any other window is refused (needs `STAGE_MANAGER_TEST=1`).
    DebugWindowDesktop {
        /// The window id.
        id: u32,
        /// The Desktop (the window server's Space id) to put it on.
        to: Option<u64>,
    },
    /// What the strip draws this frame (needs `STAGE_MANAGER_TEST=1`).
    DebugStrip,
    /// Shows or hides the strip, as the Show/Hide Strip hotkey does (needs
    /// `STAGE_MANAGER_TEST=1`): the suite's check that captures stop while it is hidden.
    DebugToggleStrip,
    /// Where the motion overlay draws, read back from its pixels, within a global region
    /// when given (needs `STAGE_MANAGER_TEST=1`).
    DebugOverlay {
        /// The region, global top-left coordinates.
        region: Option<Rect>,
    },
    /// What the strip's pane draws within a global region, read back from its own window's
    /// pixels (needs `STAGE_MANAGER_TEST=1`): the cards' glass checked against its model.
    DebugGlass {
        /// The region, global top-left coordinates.
        region: Rect,
    },
    /// A mouse-moved event at a global point (`None`: a mouse-exited one) handed to the
    /// strip pane's own view, as AppKit hands it the pointer's; the pointer never moves and
    /// nothing is posted to the system (needs `STAGE_MANAGER_TEST=1`): a hovered card checked
    /// without touching the owner's pointer.
    DebugStripHover {
        /// The point, global top-left coordinates.
        at: Option<Point>,
    },
    /// Finds the Dock item of a `STAGE_MANAGER_ONLY` app, feeds it to the controller as a
    /// click on it (the Dock-click prediction runs as for a real click), then presses it
    /// (`AXPress`) (needs `STAGE_MANAGER_TEST=1`). With `real`, a synthetic press and release
    /// are posted at the item instead, on a thread of their own, so the press, the release and
    /// the Dock's own activation race as a person's click does.
    DebugDockClick {
        /// The app's bundle id.
        bundle: String,
        /// A posted press and release, not the controller fed and `AXPress`.
        real: bool,
        /// How long the press is held before its release (`hold=MS`): the posted one's
        /// (100 ms unless given), or the fed one's (none unless given: the release at once).
        hold_ms: Option<u64>,
    },
    /// A posted ⌘Tab and what answered it, or the last one's report (needs
    /// `STAGE_MANAGER_TEST=1`; round cmd-tab, [`crate::platform::switcher_probe`]).
    DebugCmdTab(CmdTabProbe),
    /// [`Command::DebugDockClick`]'s fed click with no press of the item (needs
    /// `STAGE_MANAGER_TEST=1`; round r2-lends): what the press puts home, or arranges on
    /// another Desktop, waits for an activation that never comes, for the live checks of
    /// what ends it.
    DebugDockLend {
        /// The app's bundle id.
        bundle: String,
        /// How long the fed press is held before its release (`hold=MS`; none: the release
        /// at once). Past a click's time ([`crate::platform::dock::CLICK_MAX`]) it is a
        /// press that is no click (round arranged-ahead).
        hold_ms: Option<u64>,
    },
    /// The pointer moved onto the Dock item of a `STAGE_MANAGER_ONLY` app and left there,
    /// nothing pressed (needs `STAGE_MANAGER_TEST=1`; round picture-wait): the pointer in
    /// the Dock's bar, for the live checks of the pictures taken when a switch is likely.
    /// `debug-pointer-back` puts the pointer back.
    DebugDockHover {
        /// The app's bundle id.
        bundle: String,
    },
    /// Mission Control's lends under the Spaces engine, for the probe (needs
    /// `STAGE_MANAGER_TEST=1`; round spaces-mission-control): `status`, `lend`, `back`,
    /// `mode off|shown|key|config`.
    DebugMissionControl(Vec<String>),
    /// ⌘Tab's switcher as the Dock's Accessibility shows it now: the items' titles, the one
    /// selected (needs `STAGE_MANAGER_TEST=1`; round cmd-tab).
    DebugSwitcher,
    /// A still of the desktop in the main screen's park corner taken both ways now, through
    /// the window server's call and through ScreenCaptureKit, and how far apart the two are:
    /// sizes, colour spaces, times and the difference, never a picture (needs
    /// `STAGE_MANAGER_TEST=1`; round desktop-still,
    /// [`crate::platform::desktop_fast::compare_now`]).
    DebugDesktopStill,
    /// Presses the close button of a `STAGE_MANAGER_ONLY` app's window (a test's own Finder
    /// window); any other window is refused (needs `STAGE_MANAGER_TEST=1`).
    DebugClose {
        /// The window id.
        id: u32,
    },
    /// The frame of a `STAGE_MANAGER_ONLY` app's window's minimize button, read through
    /// Accessibility (needs `STAGE_MANAGER_TEST=1`): where `debug-click` presses the yellow
    /// button.
    DebugMinimizeButton {
        /// The window id.
        id: u32,
    },
    /// Types ⌘M at the HID tap, only while a `STAGE_MANAGER_ONLY` app is frontmost (needs
    /// `STAGE_MANAGER_TEST=1`).
    DebugCmdM,
    /// Takes our Accessibility handle on a `STAGE_MANAGER_ONLY` app's window for dead
    /// (`kAXErrorInvalidUIElement`) until it is looked up afresh, as Music's was on 11-04
    /// (round stale-handles); any other window is refused (needs `STAGE_MANAGER_TEST=1`).
    DebugStaleHandle {
        /// The window id.
        id: u32,
    },
    /// Types one of Mission Control's shortcuts ("Mission Control", "Application windows",
    /// "Show Desktop") as the user's settings have it, or Escape (`None`) to leave Mission
    /// Control or App Exposé, at the HID tap (needs `STAGE_MANAGER_TEST=1`). Never changes the
    /// Desktop shown.
    DebugExpose {
        /// Which shortcut; `None` is Escape.
        which: Option<Expose>,
    },
    /// A test alert of the app's own kind ([`crate::ui::alert_check`]): shown, a key typed to
    /// it, closed, or looked at (needs `STAGE_MANAGER_TEST=1`).
    DebugAlert(AlertAct),
    /// A click on a `STAGE_MANAGER_ONLY` app's window where Mission Control lays it out, only
    /// while Mission Control shows and no other app's window lies at the point (needs
    /// `STAGE_MANAGER_TEST=1`; [`super::test_press::mission_pick`]). With `hover` the pointer
    /// is only moved there (no click; `debug-pointer-back` puts it back).
    DebugMissionPick {
        /// The window id.
        id: u32,
        /// Only the pointer moved there.
        hover: bool,
    },
    /// A synthetic click at a global point, posted only when our own window or a
    /// `STAGE_MANAGER_ONLY` app's window is the topmost window there (needs
    /// `STAGE_MANAGER_TEST=1`).
    DebugClick {
        /// Global x (top-left origin).
        x: f64,
        /// Global y.
        y: f64,
        /// Hold shift.
        shift: bool,
        /// How long the button stays down (`hold=MS`; 60 ms unless given).
        hold_ms: Option<u64>,
    },
    /// A synthetic click inside the frame of a `STAGE_MANAGER_ONLY` app's window a switch
    /// holds off the Desktop now, while its picture flies there (needs `STAGE_MANAGER_TEST=1`;
    /// [`super::input::arriving_click`]): the live step of round click-in-switch.
    DebugArrivingClick {
        /// Global x (top-left origin).
        x: f64,
        /// Global y.
        y: f64,
        /// How long the button stays down (`hold=MS`; 60 ms unless given).
        hold_ms: Option<u64>,
    },
    /// A synthetic click, double click (`double`), drag (to `to`) or still press held `hold` ms
    /// on the desktop itself, posted
    /// only where nothing but the desktop lies along its path (Finder's icons, the wallpaper; our
    /// click-through corner patch seen through; needs `STAGE_MANAGER_TEST=1`): the live check
    /// that a desktop icon under the corner patch still opens and drags.
    DebugDesktop {
        /// Where it is pressed (global, top-left origin).
        at: Point,
        /// A double click.
        double: bool,
        /// Dragged to here instead of clicked.
        to: Option<Point>,
        /// Pressed still this long (ms) before the release, instead of a quick click.
        hold: Option<u64>,
    },
}

fn number(word: &str) -> Result<usize, String> {
    word.parse::<usize>().ok().filter(|n| *n >= 1).ok_or_else(|| format!("expected a stage number, got {word:?}"))
}

fn window_id(word: Option<&&str>) -> Result<Option<u32>, String> {
    word.map(|w| w.parse::<u32>().map_err(|_| format!("expected a window id, got {w:?}"))).transpose()
}

impl Command {
    /// Parses one request line (words separated by whitespace).
    pub fn parse(line: &str) -> Result<Self, String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            ["ping"] => Ok(Self::Ping),
            ["space"] => Ok(Self::Space),
            ["dump"] => Ok(Self::Dump),
            ["state"] => Ok(Self::State),
            ["quit"] => Ok(Self::Quit),
            ["switch", n] => Ok(Self::Switch(number(n)?)),
            ["debug-switch", n] => Ok(Self::DebugSwitch(number(n)?)),
            ["send", n, rest @ ..] if rest.len() <= 1 => Ok(Self::Send(number(n)?, window_id(rest.first())?)),
            ["new", rest @ ..] if rest.len() <= 1 => Ok(Self::New(window_id(rest.first())?)),
            ["pin", rest @ ..] if rest.len() <= 1 => Ok(Self::Pin(window_id(rest.first())?)),
            ["merge", n] => Ok(Self::Merge(number(n)?)),
            ["apple", "try", route, target] => AppleTry::parse(route, target).map(Self::AppleTry),
            ["apple", "restore"] => Ok(Self::AppleRestore),
            ["reveal"] => Ok(Self::Reveal),
            ["unpark-all"] => Ok(Self::UnparkAll),
            ["reload"] => Ok(Self::Reload),
            ["settings"] => Ok(Self::Settings),
            ["mark", note @ ..] => Ok(Self::Mark(note.join(" "))),
            ["debug-panic"] => Ok(Self::DebugPanic),
            ["debug-engine-fail", rest @ ..] if rest.len() <= 1 => match rest.first().copied().unwrap_or("next") {
                w @ ("next" | "hide" | "show" | "park" | "all" | "off") => Ok(Self::DebugEngineFail(w.to_string())),
                _ => Err("debug-engine-fail takes next, hide, show, park, all or off".into()),
            },
            ["debug-menu-quit"] => Ok(Self::DebugMenuQuit),
            ["debug-update"] => Ok(Self::DebugUpdate),
            ["debug-drag", rest @ ..] => {
                let (rest, hold_ms) = match rest.split_last() {
                    Some((last, r)) if last.starts_with("hold=") => {
                        let ms = last["hold=".len()..].parse::<u64>().map_err(|_| format!("expected hold=MS, got {last:?}"))?;
                        (r, ms)
                    }
                    _ => (rest, 400),
                };
                let (coords, shift) = match rest.split_last() {
                    Some((&"shift", c)) => (c, true),
                    _ => (rest, false),
                };
                if coords.len() < 4 || coords.len() % 2 != 0 {
                    return Err("debug-drag needs X1 Y1 X2 Y2 [X Y ...] [shift]".into());
                }
                let nums = coords
                    .iter()
                    .map(|w| w.parse::<f64>().map_err(|_| format!("expected a coordinate, got {w:?}")))
                    .collect::<Result<Vec<_>, _>>()?;
                let points = nums.chunks(2).map(|c| Point::new(c[0], c[1])).collect();
                Ok(Self::DebugDrag { points, shift, hold_ms })
            }
            ["debug-frame", id, x, y, w, h, rest @ ..] if rest.is_empty() || rest == ["only"] => {
                let id = id.parse::<u32>().map_err(|_| format!("expected a window id, got {id:?}"))?;
                let n = |w: &str| w.parse::<f64>().map_err(|_| format!("expected a number, got {w:?}"));
                Ok(Self::DebugFrame { id, frame: Rect::new(n(x)?, n(y)?, n(w)?, n(h)?), only: !rest.is_empty() })
            }
            ["debug-hover", x, y, ms] => {
                let coord = |w: &str| w.parse::<f64>().map_err(|_| format!("expected a coordinate, got {w:?}"));
                let ms = ms.parse::<u64>().map_err(|_| format!("expected milliseconds, got {ms:?}"))?;
                Ok(Self::DebugHover { x: coord(x)?, y: coord(y)?, ms })
            }
            ["debug-pointer-back"] => Ok(Self::DebugPointerBack),
            ["debug-mission-pick", id, rest @ ..] if rest.is_empty() || rest == ["hover"] => {
                let id = id.parse::<u32>().map_err(|_| format!("expected a window id, got {id:?}"))?;
                Ok(Self::DebugMissionPick { id, hover: !rest.is_empty() })
            }
            ["debug-click", x, y, rest @ ..] => {
                let coord = |w: &str| w.parse::<f64>().map_err(|_| format!("expected a coordinate, got {w:?}"));
                let (rest, hold_ms) = hold_word(rest)?;
                if !(rest.is_empty() || rest == ["shift"]) {
                    return Err("debug-click needs X Y [shift] [hold=MS]".into());
                }
                Ok(Self::DebugClick { x: coord(x)?, y: coord(y)?, shift: !rest.is_empty(), hold_ms })
            }
            ["debug-arriving-click", x, y, rest @ ..] => {
                let coord = |w: &str| w.parse::<f64>().map_err(|_| format!("expected a coordinate, got {w:?}"));
                let (rest, hold_ms) = hold_word(rest)?;
                if !rest.is_empty() {
                    return Err("debug-arriving-click needs X Y [hold=MS]".into());
                }
                Ok(Self::DebugArrivingClick { x: coord(x)?, y: coord(y)?, hold_ms })
            }
            ["debug-desktop", x, y, rest @ ..] => {
                let coord = |w: &str| w.parse::<f64>().map_err(|_| format!("expected a coordinate, got {w:?}"));
                let at = Point::new(coord(x)?, coord(y)?);
                match rest {
                    [] => Ok(Self::DebugDesktop { at, double: false, to: None, hold: None }),
                    ["double"] => Ok(Self::DebugDesktop { at, double: true, to: None, hold: None }),
                    ["drag", x2, y2] => Ok(Self::DebugDesktop { at, double: false, to: Some(Point::new(coord(x2)?, coord(y2)?)), hold: None }),
                    ["hold", ms] => {
                        let ms = ms.parse::<u64>().map_err(|_| format!("expected milliseconds, got {ms:?}"))?;
                        Ok(Self::DebugDesktop { at, double: false, to: None, hold: Some(ms) })
                    }
                    _ => Err("debug-desktop needs X Y [double | drag X2 Y2 | hold MS]".into()),
                }
            }
            ["debug-space", dir, rest @ ..] if rest.is_empty() || rest == ["numpad"] => {
                let direction = Direction::parse(dir).ok_or_else(|| format!("expected left or right, got {dir:?}"))?;
                Ok(Self::DebugSpace { direction, numpad: !rest.is_empty() })
            }
            ["debug-strip"] => Ok(Self::DebugStrip),
            ["debug-toggle-strip"] => Ok(Self::DebugToggleStrip),
            ["debug-overlay"] => Ok(Self::DebugOverlay { region: None }),
            ["debug-overlay", x, y, w, h] => {
                let n = |w: &str| w.parse::<f64>().map_err(|_| format!("expected a number, got {w:?}"));
                Ok(Self::DebugOverlay { region: Some(Rect::new(n(x)?, n(y)?, n(w)?, n(h)?)) })
            }
            ["debug-glass", x, y, w, h] => {
                let n = |w: &str| w.parse::<f64>().map_err(|_| format!("expected a number, got {w:?}"));
                Ok(Self::DebugGlass { region: Rect::new(n(x)?, n(y)?, n(w)?, n(h)?) })
            }
            ["debug-strip-hover", "leave"] => Ok(Self::DebugStripHover { at: None }),
            ["debug-strip-hover", x, y] => {
                let coord = |w: &str| w.parse::<f64>().map_err(|_| format!("expected a coordinate, got {w:?}"));
                Ok(Self::DebugStripHover { at: Some(Point::new(coord(x)?, coord(y)?)) })
            }
            ["debug-alert"] => Ok(Self::DebugAlert(AlertAct::Look)),
            ["debug-alert", "one"] => Ok(Self::DebugAlert(AlertAct::Show { two: false })),
            ["debug-alert", "two"] => Ok(Self::DebugAlert(AlertAct::Show { two: true })),
            ["debug-alert", "return"] => Ok(Self::DebugAlert(AlertAct::Return)),
            ["debug-alert", "escape"] => Ok(Self::DebugAlert(AlertAct::Escape)),
            ["debug-alert", "close"] => Ok(Self::DebugAlert(AlertAct::Close)),
            ["debug-alert", ..] => Err("debug-alert takes one, two, return, escape or close (none: a look)".into()),
            ["debug-expose", "escape"] => Ok(Self::DebugExpose { which: None }),
            ["debug-expose", word] => match Expose::parse(word) {
                Some(which) => Ok(Self::DebugExpose { which: Some(which) }),
                None => Err(format!("expected mission-control, app-windows, show-desktop or escape, got {word:?}")),
            },
            ["debug-fullscreen", id, on] => {
                let id = id.parse::<u32>().map_err(|_| format!("expected a window id, got {id:?}"))?;
                let on = match *on {
                    "on" => true,
                    "off" => false,
                    other => return Err(format!("expected on or off, got {other:?}")),
                };
                Ok(Self::DebugFullscreen { id, on })
            }
            ["debug-window-desktop", id, rest @ ..] if rest.len() <= 1 => {
                let id = id.parse::<u32>().map_err(|_| format!("expected a window id, got {id:?}"))?;
                let to = match rest {
                    [d] => Some(d.parse::<u64>().map_err(|_| format!("expected a Desktop's Space id, got {d:?}"))?),
                    _ => None,
                };
                Ok(Self::DebugWindowDesktop { id, to })
            }
            ["debug-switcher"] => Ok(Self::DebugSwitcher),
            ["debug-desktop-still"] => Ok(Self::DebugDesktopStill),
            ["debug-mission-control", rest @ ..] => match rest {
                ["status" | "lend" | "back" | "launch"] | ["lend", "card"] | ["mode", "off" | "shown" | "key" | "config"] => {
                    Ok(Self::DebugMissionControl(rest.iter().map(|w| (*w).to_string()).collect()))
                }
                _ => Err("debug-mission-control takes status, launch, lend [card], back, or mode off|shown|key|config".into()),
            },
            ["debug-cmd-tab", "result"] => Ok(Self::DebugCmdTab(CmdTabProbe::Result)),
            ["debug-cmd-tab", mode, rest @ ..] => CmdTabProbe::parse(mode, rest).map(Self::DebugCmdTab),
            ["debug-dock-click", bundle, rest @ ..] => {
                let (rest, hold_ms) = hold_word(rest)?;
                if !(rest.is_empty() || rest == ["real"]) {
                    return Err("debug-dock-click needs BUNDLE [real] [hold=MS]".into());
                }
                Ok(Self::DebugDockClick { bundle: (*bundle).to_string(), real: !rest.is_empty(), hold_ms })
            }
            ["debug-dock-lend", bundle, rest @ ..] => {
                let (rest, hold_ms) = hold_word(rest)?;
                if !rest.is_empty() {
                    return Err("debug-dock-lend needs BUNDLE [hold=MS]".into());
                }
                Ok(Self::DebugDockLend { bundle: (*bundle).to_string(), hold_ms })
            }
            ["debug-dock-hover", bundle] => Ok(Self::DebugDockHover { bundle: (*bundle).to_string() }),
            ["adopted", ids @ ..] => ids
                .iter()
                .map(|id| id.parse::<u32>().map_err(|_| format!("expected a window id, got {id:?}")))
                .collect::<Result<Vec<u32>, String>>()
                .map(Self::Adopted),
            [handoff::COMMAND, rest @ ..] => Offer::parse(rest).map(Self::TakeWatch),
            ["debug-close", id] => {
                let id = id.parse::<u32>().map_err(|_| format!("expected a window id, got {id:?}"))?;
                Ok(Self::DebugClose { id })
            }
            ["debug-minimize-button", id] => {
                let id = id.parse::<u32>().map_err(|_| format!("expected a window id, got {id:?}"))?;
                Ok(Self::DebugMinimizeButton { id })
            }
            ["debug-cmd-m"] => Ok(Self::DebugCmdM),
            ["debug-stale-handle", id] => {
                let id = id.parse::<u32>().map_err(|_| format!("expected a window id, got {id:?}"))?;
                Ok(Self::DebugStaleHandle { id })
            }
            [] => Err("empty command".into()),
            _ => Err(format!("unknown command: {}", words.join(" "))),
        }
    }
}

/// What `debug-alert` does with the test alert.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertAct {
    /// Say whether it is open and the key window, which button answered, its buttons.
    Look,
    /// Show it: one button (OK) or two (OK, Not Now).
    Show {
        /// Two buttons.
        two: bool,
    },
    /// Type Return to the app's own pid while it is the key window.
    Return,
    /// Type Escape the same way.
    Escape,
    /// Close it, with no answer.
    Close,
}

/// How long `debug-space` waits for the Space change after typing the shortcut.
pub const SPACE_WAIT: Duration = Duration::from_secs(6);

/// Answers a command from a peer allowed to send it ([`Peer::may`]); runs on a ctl
/// connection thread.
pub type Handler = Arc<dyn Fn(Command, Peer) -> serde_json::Value + Send + Sync>;

/// Error reply in the protocol's shape.
pub fn error_reply(message: &str) -> serde_json::Value {
    json!({ "ok": false, "error": message })
}

/// The longest command line served; a longer one ends the connection.
pub const MAX_LINE: usize = 64 * 1024;

/// Who is on the other end of a connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Peer {
    /// A process of this user running code signed as this app is (this very binary, or
    /// another copy of the app): every command.
    Ours,
    /// Another process of this user: `ping` and `settings` only.
    SameUser,
    /// Another account, or a peer that could not be read: nothing.
    Stranger,
}

impl Peer {
    /// Judges a peer from its user id against ours (`None`: unreadable) and
    /// `signed_like_us`, the code-signing check of its audit token (asked only of a process
    /// of this user; false on any error).
    pub fn judge(peer_uid: Option<u32>, own_uid: u32, signed_like_us: impl FnOnce() -> bool) -> Self {
        match peer_uid {
            Some(uid) if uid == own_uid && signed_like_us() => Self::Ours,
            Some(uid) if uid == own_uid => Self::SameUser,
            _ => Self::Stranger,
        }
    }

    /// Whether this peer may run `cmd`. `ping`, `settings` and `adopted` are open to every
    /// process of the user, so a second copy of the app (another place on disk) still finds
    /// the running one and never becomes a second manager beside it, and a crashed copy's
    /// guardian can hand its windows over.
    pub fn may(self, cmd: &Command) -> bool {
        match self {
            Self::Ours => true,
            // `adopted` and `take-watch` too: a crashed copy's guardian asks them, and its
            // binary may no longer be signed like this one (an update replaced it). `adopted`
            // answers window ids only; from such a peer `take-watch` takes only windows this
            // app sees parked, of apps it manages ([`Self::trust`], `handoff::vet`), and only
            // ever moves one out of the park zone.
            Self::SameUser => matches!(cmd, Command::Ping | Command::Settings | Command::Adopted(_) | Command::TakeWatch(_)),
            Self::Stranger => false,
        }
    }
}

impl Peer {
    /// How far a handoff from this peer is believed: [`Trust::Signed`] only for our own code.
    pub fn trust(self) -> Trust {
        if self == Self::Ours { Trust::Signed } else { Trust::Unsigned }
    }
}

/// The executable of process `pid` (`proc_pidpath`), resolved; `None` when it cannot be read
/// (the process is gone).
fn exe_of(pid: libc::pid_t) -> Option<PathBuf> {
    let mut buf = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: `buf` is writable for the length we pass.
    let n = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    if n <= 0 {
        return None;
    }
    buf.truncate(n as usize);
    let path = PathBuf::from(OsString::from_vec(buf));
    Some(std::fs::canonicalize(&path).unwrap_or(path))
}

/// This process's executable, read once the way peers' are: named in the refusal reply.
fn own_exe() -> Option<&'static Path> {
    static OWN: OnceLock<Option<PathBuf>> = OnceLock::new();
    // SAFETY: getpid has no preconditions.
    OWN.get_or_init(|| exe_of(unsafe { libc::getpid() })).as_deref()
}

/// The connection's peer: its user (`getpeereid`) and its code signature, read through its
/// audit token (`LOCAL_PEERTOKEN`); its pid (`LOCAL_PEERPID`) and executable only for the
/// log.
fn peer_of(stream: &UnixStream) -> (Peer, Option<libc::pid_t>, Option<PathBuf>) {
    let fd = stream.as_raw_fd();
    let (mut uid, mut gid) = (0, 0);
    // SAFETY: a valid socket and two valid out pointers.
    let uid = (unsafe { libc::getpeereid(fd, &mut uid, &mut gid) } == 0).then_some(uid);
    let mut pid: libc::pid_t = 0;
    let mut len = std::mem::size_of::<libc::pid_t>() as libc::socklen_t;
    // SAFETY: a valid socket; `pid` and `len` are valid for the option's size.
    let read = unsafe {
        libc::getsockopt(fd, libc::SOL_LOCAL, libc::LOCAL_PEERPID, (&raw mut pid).cast(), &mut len)
    } == 0;
    let pid = read.then_some(pid);
    let exe = pid.and_then(exe_of);
    let signed_like_us = || {
        // audit_token_t: eight 32-bit words.
        let mut token = [0u8; 32];
        let mut len = token.len() as libc::socklen_t;
        // SAFETY: a valid socket; `token` and `len` are valid for the option's size.
        let read = unsafe {
            libc::getsockopt(fd, libc::SOL_LOCAL, libc::LOCAL_PEERTOKEN, token.as_mut_ptr().cast(), &mut len)
        } == 0;
        read && len as usize == token.len() && super::code_sign::signed_like_us(&token)
    };
    // SAFETY: getuid has no preconditions and cannot fail.
    let own_uid = unsafe { libc::getuid() };
    (Peer::judge(uid, own_uid, signed_like_us), pid, exe)
}

/// Binds the socket at `path` owner-only: in a private folder (`0700`, so no other account
/// can reach it even before its own mode is set), then set to `0600`. No umask change: the
/// process-wide mask would narrow files other threads create meanwhile (seen in parallel
/// tests).
fn bind_private(path: &Path) -> std::io::Result<UnixListener> {
    if let Some(dir) = path.parent() {
        crate::private_files::ensure_dir(dir)?;
    }
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}

/// Binds the socket (replacing a stale one). Fails when another instance answers on the
/// socket. At launch this runs right after the single-instance claim
/// ([`super::instance::claim`]), before anything is managed: a launch that cannot bind it
/// does not manage windows ([`serve`] answers on it later, once the handler exists).
pub fn bind() -> std::io::Result<UnixListener> {
    let path = paths::socket_path();
    if path.exists() {
        if request("ping", Duration::from_millis(500)).is_ok() {
            return Err(std::io::Error::new(std::io::ErrorKind::AddrInUse, "another instance is running"));
        }
        std::fs::remove_file(&path)?;
    }
    let listener = bind_private(&path)?;
    if !super::code_sign::own_requirement_known() {
        tracing::warn!("ctl: cannot read this app's own code signature; every client gets only ping and settings");
    }
    tracing::info!("ctl socket at {}", path.display());
    Ok(listener)
}

/// How many connections are served at once; more are answered with an error and closed, so
/// a process that opens connections in a loop cannot spawn threads without bound (review
/// S11). The app's own clients hold one each, briefly.
const MAX_CONNECTIONS: usize = 16;

/// Connections being served now, up to a limit.
struct Slots {
    used: AtomicUsize,
    max: usize,
}

/// One connection's place in [`Slots`], given back when dropped.
struct Slot(&'static Slots);

impl Slots {
    const fn new(max: usize) -> Self {
        Self { used: AtomicUsize::new(0), max }
    }

    /// A place, or `None` when every one is taken.
    fn take(&'static self) -> Option<Slot> {
        if self.used.fetch_add(1, Ordering::AcqRel) < self.max {
            Some(Slot(self))
        } else {
            self.used.fetch_sub(1, Ordering::AcqRel);
            None
        }
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.used.fetch_sub(1, Ordering::AcqRel);
    }
}

static CONNECTIONS: Slots = Slots::new(MAX_CONNECTIONS);

/// Serves the bound socket ([`bind`]) on a background thread.
pub fn serve(listener: UnixListener, handler: Handler) -> std::io::Result<()> {
    std::thread::Builder::new().name("ctl".into()).spawn(move || {
        // A panic in the accept loop or a connection must not take the app down (review M2):
        // a connection that panics is dropped, the socket keeps serving.
        let accept = || {
            for stream in listener.incoming() {
                match stream {
                    Ok(mut stream) => {
                        let Some(slot) = CONNECTIONS.take() else {
                            let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
                            let _ = writeln!(stream, "{}", error_reply("too many connections at once; try again"));
                            tracing::warn!(max = MAX_CONNECTIONS, "ctl: a connection refused: too many at once");
                            continue;
                        };
                        let handler = handler.clone();
                        let spawned = std::thread::Builder::new().name("ctl-conn".into()).spawn(move || {
                            let _slot = slot;
                            let _ = super::safety::guarded("a ctl connection", || serve_connection(stream, &handler));
                        });
                        if let Err(e) = spawned {
                            tracing::warn!("ctl: cannot spawn connection thread: {e}");
                        }
                    }
                    Err(e) => tracing::warn!("ctl accept failed: {e}"),
                }
            }
        };
        while super::safety::guarded("the ctl socket's accept loop", accept).is_none() {
            std::thread::sleep(Duration::from_millis(500));
        }
    })?;
    Ok(())
}

/// How long a connection may sit without sending its next line, or without taking a reply.
const IDLE_TIMEOUT: Duration = Duration::from_secs(30);

fn serve_connection(stream: UnixStream, handler: &Handler) {
    serve_connection_within(stream, handler, IDLE_TIMEOUT);
}

/// Serves one connection until it ends, errs, or sits `idle` without sending its next line
/// or taking a reply.
fn serve_connection_within(stream: UnixStream, handler: &Handler, idle: Duration) {
    let _ = stream.set_read_timeout(Some(idle));
    // The reply's side too (the clone below shares the socket): a client that stopped
    // reading would hold its thread and its place among MAX_CONNECTIONS for good.
    let _ = stream.set_write_timeout(Some(idle));
    let (peer, pid, exe) = peer_of(&stream);
    if peer == Peer::Stranger {
        tracing::warn!(?pid, "ctl: a connection from another account (or one that cannot be read) refused");
        return;
    }
    let Ok(mut writer) = stream.try_clone() else { return };
    let mut reader = BufReader::new(stream);
    let mut refused_noted = false;
    loop {
        let line = match read_line(&mut reader) {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(e) => {
                let _ = writeln!(writer, "{}", error_reply(&e));
                break;
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match Command::parse(&line) {
            Ok(cmd) if !peer.may(&cmd) => {
                if !std::mem::replace(&mut refused_noted, true) {
                    // The program's name only: its folders may name the user.
                    let name = exe.as_deref().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned());
                    tracing::warn!(?pid, program = ?name, "ctl: a command from a program that is not Stage Manager refused");
                }
                error_reply(&refusal(own_exe()))
            }
            Ok(cmd) => {
                tracing::debug!("ctl: {line}");
                handler(cmd, peer)
            }
            Err(e) => error_reply(&e),
        };
        if writeln!(writer, "{reply}").and_then(|_| writer.flush()).is_err() {
            break;
        }
    }
}

/// The reply to a command refused to a program that is not the app: it names the binary
/// that would be served (`own`, this process's), so a script can switch to it. Only ever sent
/// to a process of the same user.
fn refusal(own: Option<&Path>) -> String {
    let use_this = match own {
        Some(path) => format!("run \"{}\"", path.display()),
        None => "run the running app's own binary".to_string(),
    };
    format!("only Stage Manager's own binary may send this command (ping and settings are open): {use_this} ctl …")
}

/// The next line (without its newline); `None` at the end of the stream (or a read error);
/// an error for a line longer than [`MAX_LINE`] or not UTF-8.
fn read_line(reader: &mut impl BufRead) -> Result<Option<String>, String> {
    let mut buf = Vec::new();
    match reader.take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf) {
        Ok(0) | Err(_) => return Ok(None),
        Ok(_) => {}
    }
    if buf.last() == Some(&b'\n') {
        buf.pop();
    } else if buf.len() > MAX_LINE {
        return Err(format!("a command line longer than {MAX_LINE} bytes"));
    }
    String::from_utf8(buf).map(Some).map_err(|_| "a command line that is not UTF-8".to_string())
}

/// Removes the socket file (on quit).
pub fn remove_socket() {
    let _ = std::fs::remove_file(paths::socket_path());
}

/// Sends one request line and returns the reply line.
pub fn request(line: &str, timeout: Duration) -> std::io::Result<String> {
    request_at(&paths::socket_path(), line, timeout)
}

/// [`request`] on the socket at `path` (the single-instance claim also asks at an earlier
/// version's place, [`paths::legacy_socket_path`]).
pub fn request_at(path: &std::path::Path, line: &str, timeout: Duration) -> std::io::Result<String> {
    let mut stream = UnixStream::connect(path)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    writeln!(stream, "{line}")?;
    stream.flush()?;
    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply)?;
    if reply.is_empty() {
        return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "no reply"));
    }
    Ok(reply.trim_end().to_string())
}

/// `stage-manager ctl <words...>`: prints the reply; exit 1 on an error reply, 2 when the
/// app is not reachable.
pub fn run_client(words: &[String]) -> ExitCode {
    if words.is_empty() {
        eprintln!(
            "usage: stage-manager ctl <ping|space|dump|state|quit|switch N|send N [ID]|new [ID]|pin [ID]|merge N|reveal|unpark-all|reload|settings|mark [NOTE]>"
        );
        return ExitCode::from(2);
    }
    // A Desktop switch waits for the Space change (up to SPACE_WAIT) before it answers; a
    // scripted drag answers once it has run its whole path, which grows with its points (the
    // capture phase's drag past the column and back four times took 5.4 s on 11-09).
    let timeout = match words[0].as_str() {
        "debug-space" => SPACE_WAIT + Duration::from_secs(5),
        "debug-drag" => Duration::from_secs(30),
        _ => Duration::from_secs(5),
    };
    match request(&words.join(" "), timeout) {
        Ok(reply) => {
            println!("{reply}");
            let ok = serde_json::from_str::<serde_json::Value>(&reply)
                .map(|v| v["ok"] == true)
                .unwrap_or(false);
            if ok { ExitCode::SUCCESS } else { ExitCode::from(1) }
        }
        Err(e) => {
            eprintln!("stage-manager is not reachable at {}: {e}", paths::socket_path().display());
            ExitCode::from(2)
        }
    }
}

/// How long `mark` waits for the app (it asks the WM thread for two dumps).
const MARK_WAIT: Duration = Duration::from_secs(12);

/// `stage-manager mark [NOTE…]`: asks the running app to write a problem mark (state dump
/// and recent detail included). With the app not running, the mark is written here, without
/// a dump. Prints where it went.
pub fn run_mark(words: &[String]) -> ExitCode {
    logging::init(Process::Tool { name: "mark", echo: false });
    let note = words.join(" ");
    let line = if note.trim().is_empty() { "mark".to_string() } else { format!("mark {note}") };
    match request(&line, MARK_WAIT) {
        Ok(reply) => {
            let v: serde_json::Value = serde_json::from_str(&reply).unwrap_or_default();
            if v["ok"] == true {
                println!("problem marked at {} in {}", v["at"].as_str().unwrap_or("?"), v["file"].as_str().unwrap_or("?"));
                ExitCode::SUCCESS
            } else {
                eprintln!("the app could not mark: {}", v["error"].as_str().unwrap_or(&reply));
                ExitCode::from(1)
            }
        }
        Err(e) => {
            let why = format!("Stage Manager is not reachable ({e}): no state to dump");
            match logging::write_mark(&note, &[("app", why.clone())]) {
                Ok(m) => {
                    println!("{why}; problem marked at {} in {}", m.at, m.file.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{why}; cannot mark: {e}");
                    ExitCode::from(1)
                }
            }
        }
    }
}

/// The longest hold a test click takes (`hold=MS`): past it a press is no click (the Dock
/// opens an item's menu after 600 ms; a card's press turns into a drag).
const CLICK_HOLD_MAX_MS: u64 = 2000;

/// A click command's words without its last one when that is `hold=MS`, and the hold.
fn hold_word<'a, 'b>(words: &'a [&'b str]) -> Result<(&'a [&'b str], Option<u64>), String> {
    match words.split_last() {
        Some((last, rest)) if last.starts_with("hold=") => {
            let ms = last["hold=".len()..].parse::<u64>().map_err(|_| format!("expected hold=MS, got {last:?}"))?;
            if ms > CLICK_HOLD_MAX_MS {
                return Err(format!("hold={ms}: {CLICK_HOLD_MAX_MS} ms at most"));
            }
            Ok((rest, Some(ms)))
        }
        _ => Ok((words, None)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A client that asks and never reads fills the socket; the reply then waits. It must
    /// not wait for good: sixteen such connections would be every place there is, and the
    /// guardian's question, a second launch's ping and the updater's would get no answer.
    #[test]
    fn a_client_that_never_reads_its_replies_gives_its_place_back() {
        let (mut client, server) = UnixStream::pair().expect("a socket pair");
        let handler: Handler = Arc::new(|_, _| json!({ "ok": true, "pad": "x".repeat(4096) }));
        let (done, ended) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            serve_connection_within(server, &handler, Duration::from_millis(200));
            let _ = done.send(());
        });
        let _ = client.set_write_timeout(Some(Duration::from_millis(100)));
        for _ in 0..2000 {
            if writeln!(client, "ping").is_err() {
                break;
            }
        }
        assert!(ended.recv_timeout(Duration::from_secs(10)).is_ok(), "the connection is still served");
        drop(client);
    }

    #[test]
    fn parses_known_commands() {
        assert_eq!(Command::parse("ping"), Ok(Command::Ping));
        assert_eq!(Command::parse("adopted 4 9"), Ok(Command::Adopted(vec![4, 9])));
        assert_eq!(Command::parse("adopted"), Ok(Command::Adopted(vec![])));
        assert!(Command::parse("adopted x").is_err());
        let offer = Offer { app: 1, guardian: 2, corners: vec![], windows: vec![] };
        assert_eq!(Command::parse(&offer.line().expect("line")), Ok(Command::TakeWatch(offer)));
        assert!(Command::parse("take-watch").is_err());
        assert!(Command::parse("take-watch 4 9").is_err());
        assert_eq!(Command::parse("  dump \n"), Ok(Command::Dump));
        assert_eq!(Command::parse("quit"), Ok(Command::Quit));
        assert_eq!(Command::parse("state"), Ok(Command::State));
        assert_eq!(Command::parse("switch 2"), Ok(Command::Switch(2)));
        assert_eq!(Command::parse("debug-switch 2"), Ok(Command::DebugSwitch(2)), "the switch with its motion");
        assert!(Command::parse("debug-switch").is_err());
        assert!(Command::parse("debug-switch two").is_err());
        assert!(Command::parse("debug-switch 2 3").is_err());
        assert_eq!(Command::parse("send 3"), Ok(Command::Send(3, None)));
        assert_eq!(Command::parse("send 3 4711"), Ok(Command::Send(3, Some(4711))));
        assert_eq!(Command::parse("new"), Ok(Command::New(None)));
        assert_eq!(Command::parse("new 12"), Ok(Command::New(Some(12))));
        assert_eq!(Command::parse("pin 12"), Ok(Command::Pin(Some(12))));
        assert_eq!(Command::parse("merge 2"), Ok(Command::Merge(2)));
        assert_eq!(Command::parse("apple try ax-press 2"), Ok(Command::AppleTry(AppleTry::AxPress(2))));
        assert_eq!(Command::parse("apple try shift-click 4711"), Ok(Command::AppleTry(AppleTry::ShiftClick(4711))));
        assert_eq!(Command::parse("apple try shift-focus 12"), Ok(Command::AppleTry(AppleTry::ShiftFocus(12))));
        assert!(Command::parse("apple try ax-press first").is_err(), "a window id");
        assert!(Command::parse("apple try teleport 3").is_err());
        assert_eq!(Command::parse("apple restore"), Ok(Command::AppleRestore));
        assert!(Command::parse("apple restore now").is_err());
        assert_eq!(Command::parse("reveal"), Ok(Command::Reveal));
        assert_eq!(Command::parse("debug-toggle-strip"), Ok(Command::DebugToggleStrip));
        assert_eq!(Command::parse("unpark-all"), Ok(Command::UnparkAll));
        assert_eq!(Command::parse("reload"), Ok(Command::Reload));
        assert_eq!(Command::parse("settings"), Ok(Command::Settings));
        assert_eq!(Command::parse("mark"), Ok(Command::Mark(String::new())));
        assert_eq!(Command::parse("mark  strip  gone "), Ok(Command::Mark("strip gone".into())));
        assert_eq!(Command::parse("debug-panic"), Ok(Command::DebugPanic));
        assert_eq!(Command::parse("debug-engine-fail"), Ok(Command::DebugEngineFail("next".into())));
        assert_eq!(Command::parse("debug-engine-fail all"), Ok(Command::DebugEngineFail("all".into())));
        assert_eq!(Command::parse("debug-engine-fail park"), Ok(Command::DebugEngineFail("park".into())));
        assert!(Command::parse("debug-engine-fail sometimes").is_err());
        assert_eq!(Command::parse("debug-menu-quit"), Ok(Command::DebugMenuQuit));
        assert_eq!(Command::parse("debug-mission-pick 42"), Ok(Command::DebugMissionPick { id: 42, hover: false }));
        assert_eq!(Command::parse("debug-mission-pick 42 hover"), Ok(Command::DebugMissionPick { id: 42, hover: true }));
        assert!(Command::parse("debug-mission-pick 42 click").is_err());
        assert!(Command::parse("debug-mission-pick x").is_err());
        assert_eq!(
            Command::parse("debug-click 60 700.5 shift"),
            Ok(Command::DebugClick { x: 60.0, y: 700.5, shift: true, hold_ms: None })
        );
        assert_eq!(
            Command::parse("debug-click 60 700.5 hold=100"),
            Ok(Command::DebugClick { x: 60.0, y: 700.5, shift: false, hold_ms: Some(100) })
        );
        assert_eq!(
            Command::parse("debug-click 60 700.5 shift hold=100"),
            Ok(Command::DebugClick { x: 60.0, y: 700.5, shift: true, hold_ms: Some(100) })
        );
        assert!(Command::parse("debug-click 60 700.5 hold=long").is_err());
        assert!(Command::parse("debug-click 60 700.5 hold=9000").is_err(), "a hold past 2 s is no click");
        assert!(Command::parse("debug-click 60 700.5 twice").is_err());
        assert_eq!(Command::parse("debug-arriving-click 600 300"), Ok(Command::DebugArrivingClick { x: 600.0, y: 300.0, hold_ms: None }));
        assert_eq!(Command::parse("debug-arriving-click 600 300 hold=90"), Ok(Command::DebugArrivingClick { x: 600.0, y: 300.0, hold_ms: Some(90) }));
        assert!(Command::parse("debug-arriving-click 600 300 shift").is_err());
        assert!(Command::parse("debug-arriving-click 600").is_err());
        assert_eq!(
            Command::parse("debug-desktop 2490 1380 double"),
            Ok(Command::DebugDesktop { at: Point::new(2490.0, 1380.0), double: true, to: None, hold: None })
        );
        assert_eq!(
            Command::parse("debug-desktop 2490 1380 drag 2200 1380"),
            Ok(Command::DebugDesktop { at: Point::new(2490.0, 1380.0), double: false, to: Some(Point::new(2200.0, 1380.0)), hold: None })
        );
        assert_eq!(
            Command::parse("debug-desktop 2490 1380 hold 600"),
            Ok(Command::DebugDesktop { at: Point::new(2490.0, 1380.0), double: false, to: None, hold: Some(600) })
        );
        assert!(Command::parse("debug-desktop 2490 1380 hold long").is_err());
        assert!(Command::parse("debug-desktop 2490 1380 triple").is_err());
        assert_eq!(
            Command::parse("debug-desktop 1 2"),
            Ok(Command::DebugDesktop { at: Point::new(1.0, 2.0), double: false, to: None, hold: None })
        );
        assert!(Command::parse("debug-click 60").is_err());
        assert_eq!(Command::parse("debug-glass 20 300 40 30.5"), Ok(Command::DebugGlass { region: Rect::new(20.0, 300.0, 40.0, 30.5) }));
        assert!(Command::parse("debug-glass 20 300 40").is_err());
        assert_eq!(Command::parse("debug-strip-hover 80 400.5"), Ok(Command::DebugStripHover { at: Some(Point::new(80.0, 400.5)) }));
        assert_eq!(Command::parse("debug-strip-hover leave"), Ok(Command::DebugStripHover { at: None }));
        assert!(Command::parse("debug-strip-hover 80").is_err());
        assert_eq!(Command::parse("debug-hover 1 720 400"), Ok(Command::DebugHover { x: 1.0, y: 720.0, ms: 400 }));
        assert!(Command::parse("debug-hover 1 720").is_err());
        assert_eq!(Command::parse("debug-pointer-back"), Ok(Command::DebugPointerBack));
        assert_eq!(
            Command::parse("debug-drag 1 2 3 4 shift"),
            Ok(Command::DebugDrag { points: vec![Point::new(1.0, 2.0), Point::new(3.0, 4.0)], shift: true, hold_ms: 400 })
        );
        assert_eq!(
            Command::parse("debug-drag 1 2 3 4 hold=1500"),
            Ok(Command::DebugDrag { points: vec![Point::new(1.0, 2.0), Point::new(3.0, 4.0)], shift: false, hold_ms: 1500 })
        );
        assert!(Command::parse("debug-drag 1 2 3").is_err());
        assert_eq!(
            Command::parse("debug-frame 7 200 300 800 600"),
            Ok(Command::DebugFrame { id: 7, frame: Rect::new(200.0, 300.0, 800.0, 600.0), only: false })
        );
        assert_eq!(
            Command::parse("debug-frame 7 200 300 800 600 only"),
            Ok(Command::DebugFrame { id: 7, frame: Rect::new(200.0, 300.0, 800.0, 600.0), only: true })
        );
        assert!(Command::parse("debug-frame 7 200 300 800 600 raise").is_err());
        assert!(Command::parse("debug-frame 7 200 300 800").is_err());
        assert_eq!(
            Command::parse("debug-dock-click dev.example.app"),
            Ok(Command::DebugDockClick { bundle: "dev.example.app".into(), real: false, hold_ms: None })
        );
        assert_eq!(
            Command::parse("debug-dock-click dev.example.app real"),
            Ok(Command::DebugDockClick { bundle: "dev.example.app".into(), real: true, hold_ms: None })
        );
        assert_eq!(
            Command::parse("debug-dock-click dev.example.app hold=100"),
            Ok(Command::DebugDockClick { bundle: "dev.example.app".into(), real: false, hold_ms: Some(100) })
        );
        assert_eq!(
            Command::parse("debug-dock-click dev.example.app real hold=250"),
            Ok(Command::DebugDockClick { bundle: "dev.example.app".into(), real: true, hold_ms: Some(250) })
        );
        assert!(Command::parse("debug-dock-click dev.example.app fake").is_err());
        assert_eq!(Command::parse("debug-dock-lend dev.example.app"), Ok(Command::DebugDockLend { bundle: "dev.example.app".into(), hold_ms: None }));
        assert_eq!(
            Command::parse("debug-dock-lend dev.example.app hold=700"),
            Ok(Command::DebugDockLend { bundle: "dev.example.app".into(), hold_ms: Some(700) })
        );
        assert!(Command::parse("debug-dock-lend dev.example.app real").is_err());
        assert!(Command::parse("debug-dock-lend").is_err());
        assert_eq!(Command::parse("debug-dock-hover dev.example.app"), Ok(Command::DebugDockHover { bundle: "dev.example.app".into() }));
        assert!(Command::parse("debug-dock-hover").is_err());
        assert_eq!(
            Command::parse("debug-cmd-tab cancel"),
            Ok(Command::DebugCmdTab(CmdTabProbe::Start { release: false, tabs: 1, hold_ms: 300, gap_ms: 40, lend: true }))
        );
        assert_eq!(
            Command::parse("debug-cmd-tab release 2 40 nolend"),
            Ok(Command::DebugCmdTab(CmdTabProbe::Start { release: true, tabs: 2, hold_ms: 40, gap_ms: 40, lend: false }))
        );
        assert_eq!(
            Command::parse("debug-cmd-tab release 1 0"),
            Ok(Command::DebugCmdTab(CmdTabProbe::Start { release: true, tabs: 1, hold_ms: 0, gap_ms: 40, lend: true }))
        );
        assert_eq!(Command::parse("debug-cmd-tab result"), Ok(Command::DebugCmdTab(CmdTabProbe::Result)));
        assert_eq!(Command::parse("debug-switcher"), Ok(Command::DebugSwitcher));
        assert_eq!(Command::parse("debug-mission-control lend"), Ok(Command::DebugMissionControl(vec!["lend".into()])));
        assert_eq!(Command::parse("debug-mission-control lend card"), Ok(Command::DebugMissionControl(vec!["lend".into(), "card".into()])));
        assert_eq!(
            Command::parse("debug-mission-control mode key"),
            Ok(Command::DebugMissionControl(vec!["mode".into(), "key".into()]))
        );
        assert!(Command::parse("debug-mission-control").is_err());
        assert!(Command::parse("debug-mission-control mode sometimes").is_err());
        assert!(Command::parse("debug-switcher now").is_err());
        assert_eq!(Command::parse("debug-desktop-still"), Ok(Command::DebugDesktopStill));
        assert!(Command::parse("debug-desktop-still now").is_err());
        assert!(Command::parse("debug-cmd-tab").is_err());
        assert!(Command::parse("debug-cmd-tab press").is_err());
        assert!(Command::parse("debug-cmd-tab cancel 0").is_err(), "no Tab");
        assert!(Command::parse("debug-cmd-tab cancel 1 9000").is_err(), "held too long");
        assert_eq!(
            Command::parse("debug-cmd-tab cancel 2 300 250"),
            Ok(Command::DebugCmdTab(CmdTabProbe::Start { release: false, tabs: 2, hold_ms: 300, gap_ms: 250, lend: true })),
            "browsing: Tabs 250 ms apart"
        );
        assert!(Command::parse("debug-cmd-tab cancel 2 300 3000").is_err(), "Tabs too far apart");
        assert!(Command::parse("debug-cmd-tab cancel 1 300 40 7").is_err());
        assert!(Command::parse("debug-dock-click").is_err());
        assert!(Command::parse("debug-click 60 70 alt").is_err());
        assert_eq!(Command::parse("space"), Ok(Command::Space));
        assert_eq!(
            Command::parse("debug-space right"),
            Ok(Command::DebugSpace { direction: Direction::Right, numpad: false })
        );
        assert_eq!(
            Command::parse("debug-space left numpad"),
            Ok(Command::DebugSpace { direction: Direction::Left, numpad: true })
        );
        assert!(Command::parse("debug-space up").is_err());
        assert!(Command::parse("debug-space").is_err());
        assert!(Command::parse("debug-space left fast").is_err());
        assert_eq!(Command::parse("debug-fullscreen 42 on"), Ok(Command::DebugFullscreen { id: 42, on: true }));
        assert_eq!(Command::parse("debug-fullscreen 42 off"), Ok(Command::DebugFullscreen { id: 42, on: false }));
        assert_eq!(Command::parse("debug-close 42"), Ok(Command::DebugClose { id: 42 }));
        assert_eq!(Command::parse("debug-minimize-button 42"), Ok(Command::DebugMinimizeButton { id: 42 }));
        assert_eq!(Command::parse("debug-cmd-m"), Ok(Command::DebugCmdM));
        assert!(Command::parse("debug-close").is_err());
        assert_eq!(Command::parse("debug-stale-handle 42"), Ok(Command::DebugStaleHandle { id: 42 }));
        assert!(Command::parse("debug-stale-handle").is_err());
        assert!(Command::parse("debug-fullscreen 42 toggle").is_err());
        assert!(Command::parse("debug-fullscreen x on").is_err());
        assert!(Command::parse("debug-fullscreen 42").is_err());
        assert_eq!(Command::parse("debug-window-desktop 42"), Ok(Command::DebugWindowDesktop { id: 42, to: None }));
        assert_eq!(Command::parse("debug-window-desktop 42 5"), Ok(Command::DebugWindowDesktop { id: 42, to: Some(5) }));
        assert!(Command::parse("debug-window-desktop x").is_err());
        assert!(Command::parse("debug-window-desktop 42 five").is_err());
        assert!(Command::parse("debug-window-desktop 42 5 6").is_err());
        assert_eq!(
            Command::parse("debug-expose mission-control"),
            Ok(Command::DebugExpose { which: Some(Expose::MissionControl) })
        );
        assert_eq!(Command::parse("debug-expose app-windows"), Ok(Command::DebugExpose { which: Some(Expose::AppWindows) }));
        assert_eq!(Command::parse("debug-expose show-desktop"), Ok(Command::DebugExpose { which: Some(Expose::ShowDesktop) }));
        assert_eq!(Command::parse("debug-expose escape"), Ok(Command::DebugExpose { which: None }));
        assert!(Command::parse("debug-expose").is_err());
        assert_eq!(Command::parse("debug-alert"), Ok(Command::DebugAlert(AlertAct::Look)));
        assert_eq!(Command::parse("debug-alert one"), Ok(Command::DebugAlert(AlertAct::Show { two: false })));
        assert_eq!(Command::parse("debug-alert two"), Ok(Command::DebugAlert(AlertAct::Show { two: true })));
        assert_eq!(Command::parse("debug-alert return"), Ok(Command::DebugAlert(AlertAct::Return)));
        assert_eq!(Command::parse("debug-alert escape"), Ok(Command::DebugAlert(AlertAct::Escape)));
        assert_eq!(Command::parse("debug-alert close"), Ok(Command::DebugAlert(AlertAct::Close)));
        assert!(Command::parse("debug-alert three").is_err());
        assert!(Command::parse("debug-alert one two").is_err());
        assert!(Command::parse("debug-expose launchpad").is_err());
        assert!(Command::parse("").is_err());
        assert!(Command::parse("switch 0").is_err());
        assert!(Command::parse("switch x").is_err());
        assert!(Command::parse("send 2 x").is_err());
        assert!(Command::parse("send 2 3 4").is_err());
        assert!(Command::parse("tile").unwrap_err().contains("unknown command"));
    }

    #[test]
    fn only_our_own_code_gets_more_than_ping_and_settings() {
        let never_asked = || -> bool { panic!("another account is never checked further") };
        assert_eq!(Peer::judge(Some(501), 501, || true), Peer::Ours, "this binary or a copy signed as it is");
        assert_eq!(Peer::judge(Some(501), 501, || false), Peer::SameUser, "signed otherwise, unsigned, or gone");
        assert_eq!(Peer::judge(Some(0), 501, never_asked), Peer::Stranger, "another account, root too");
        assert_eq!(Peer::judge(None, 501, never_asked), Peer::Stranger, "unreadable");
        let offer = Offer { app: 1, guardian: 2, corners: vec![], windows: vec![] };
        for cmd in [Command::Ping, Command::Settings, Command::Adopted(vec![4]), Command::TakeWatch(offer)] {
            assert!(Peer::SameUser.may(&cmd) && Peer::Ours.may(&cmd) && !Peer::Stranger.may(&cmd), "{cmd:?}");
        }
        for cmd in [Command::Dump, Command::State, Command::Send(1, None), Command::Quit, Command::UnparkAll, Command::DebugPanic] {
            assert!(!Peer::SameUser.may(&cmd), "{cmd:?}");
            assert!(Peer::Ours.may(&cmd), "{cmd:?}");
        }
        // A handoff from a program not signed like us is believed only for parked windows
        // (the review of 10-21, R4; `handoff::vet`).
        assert_eq!(Peer::Ours.trust(), Trust::Signed);
        assert_eq!(Peer::SameUser.trust(), Trust::Unsigned);
    }

    #[test]
    fn a_refusal_names_the_binary_that_would_be_served() {
        let ours = Path::new("/Applications/Stage Manager.app/Contents/MacOS/stage-manager");
        let reply = refusal(Some(ours));
        assert!(reply.contains("ping and settings are open"), "{reply}");
        assert!(reply.contains("run \"/Applications/Stage Manager.app/Contents/MacOS/stage-manager\" ctl"), "{reply}");
        assert!(refusal(None).contains("the running app's own binary"));
    }

    #[test]
    fn this_test_binary_is_ours_and_its_own_peer() {
        let (a, b) = UnixStream::pair().expect("pair");
        let (peer, pid, exe) = peer_of(&a);
        assert_eq!(peer, Peer::Ours, "a socket pair's peer is this very process");
        assert_eq!(pid, Some(std::process::id() as libc::pid_t));
        assert_eq!(exe.as_deref(), own_exe());
        drop(b);
    }

    #[test]
    fn a_program_signed_otherwise_is_not_ours() {
        // macOS's own `nc` connects: same user, another path, Apple's signature, which this
        // test binary's requirement (its own ad-hoc code) does not admit.
        let nc = Path::new("/usr/bin/nc");
        if !nc.exists() {
            return;
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("p.sock");
        let listener = UnixListener::bind(&path).expect("binds");
        let mut child = std::process::Command::new(nc)
            .arg("-U")
            .arg(&path)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("nc runs");
        let (stream, _) = listener.accept().expect("accepts");
        let (peer, pid, exe) = peer_of(&stream);
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(peer, Peer::SameUser, "{pid:?} {exe:?}");
        assert_eq!(pid, Some(child.id() as libc::pid_t));
    }

    #[test]
    fn long_or_broken_lines_end_the_connection() {
        let mut ok = BufReader::new(&b"ping\nstate"[..]);
        assert_eq!(read_line(&mut ok), Ok(Some("ping".into())));
        assert_eq!(read_line(&mut ok), Ok(Some("state".into())));
        assert_eq!(read_line(&mut ok), Ok(None));
        let exact = "x".repeat(MAX_LINE);
        assert_eq!(read_line(&mut BufReader::new(exact.as_bytes())), Ok(Some(exact.clone())));
        let long = "x".repeat(MAX_LINE + 1);
        assert!(read_line(&mut BufReader::new(long.as_bytes())).is_err());
        assert!(read_line(&mut BufReader::new(&b"\xff\n"[..])).is_err());
    }

    #[test]
    fn the_socket_is_bound_owner_only_in_a_private_folder() {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = dir.path().join("home");
        std::fs::create_dir(&home).expect("mkdir");
        std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        let path = home.join("t.sock");
        let _listener = bind_private(&path).expect("binds");
        assert_eq!(crate::private_files::mode(&path).expect("mode"), 0o600);
        assert_eq!(crate::private_files::mode(&home).expect("mode"), 0o700);
    }

    /// Review S11: connections past the limit get no thread; a closed one gives its place back.
    #[test]
    fn connections_are_served_up_to_a_limit() {
        static SLOTS: Slots = Slots::new(2);
        let a = SLOTS.take().expect("first");
        let b = SLOTS.take().expect("second");
        assert!(SLOTS.take().is_none(), "the third waits");
        drop(a);
        let c = SLOTS.take().expect("a place came back");
        drop((b, c));
        assert_eq!(SLOTS.used.load(Ordering::Acquire), 0);
    }

    #[test]
    fn error_reply_has_ok_false() {
        let v = error_reply("nope");
        assert_eq!(v["ok"], false);
        assert_eq!(v["error"], "nope");
    }
}
