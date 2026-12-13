//! The fake desk (`cfg(test)`): one Mac's worth of macOS for a unit test, standing in for
//! everything the platform layer reads and asks (docs/DEVELOPMENT.md, "The bench").
//!
//! **The seam.** A [`Desk`] installed on a thread ([`install`]) answers that thread's
//! platform leaves, each of which asks [`with`] first under `cfg(test)`: the window server's
//! list (`windows::query`, `describe`), Accessibility ([`super::ax::AxElement`]'s fake
//! variant, [`El`]), input state (`input::*`), the frontmost app (`apps::*`), the Dock
//! (`dock::*`), the screens (`desktop::cg_displays`), the session lock, the strip
//! (`strip_model::present`, `wait_cover`), SkyLight's Space calls (`spaces::ffi::Sky`) and
//! the observer's probes. No desk installed: every leaf is the real one, as before. The
//! controller, the observer and both window engines above the leaves are the real code.
//!
//! **What the desk does** is what macOS was measured to do, each from the doc comment that
//! says so: a frame set is clamped as macOS clamps it and comes back as a move notice; our
//! `AXFrontmost` or a Dock click activates an app, which reports its activation, then its
//! own focus; an app with no window on the Desktop shown and one on another slides that
//! Desktop in, the Space change's notice at the slide's end
//! (`controller/arrival.rs`: windows of the arriving Desktop listed from +90 ms, the leaving
//! one's until +327 ms, the activation +324 ms, the notice +346 ms; the slide's own length
//! is the window server's, never the load's); a window in a stage
//! Space is on no Desktop, and macOS slides nowhere for it.
//!
//! **Time.** The thread's clock is frozen ([`super::clock::test`]). Every notice is queued
//! with a delay: its base as measured ([`delays`]) times the desk's load factor
//! ([`Desk::load`]; macOS's own animations, a slide or Mission Control's, keep their length); every platform call costs time on the clock ([`Costs`], times the
//! load), so a handler that asks many apps takes as long as it would and what is due
//! meanwhile is handled late. The bench (`controller/bench.rs`) delivers the queue.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::apps::AppInfo;
use super::ax::{AxError, AxResult, names, notifications as n};
use super::clock;
use super::input::{InputEvent, InputKind};
use super::spaces::engine::SpacesEngine;
use super::windows::CgWindow;
use crate::engine::displays::ScreenKey;
use crate::engine::geometry::{Point, Rect, Size};
use crate::engine::model::{Display, DisplayId};
use crate::engine::server_notice::{Burst, Kind};
use crate::ui::strip_model::{Cover, StripEvent, StripSnapshot};

/// The base delay of each notice kind, in milliseconds, as measured (each line names where);
/// the desk multiplies them by its load factor.
pub(crate) mod delays {
    /// Our `AXMain` on a window to its app's `AXFocusedWindowChanged` (an idle app answers
    /// within a frame or two; `engine/causes.rs`).
    pub const FOCUS: f64 = 15.0;
    /// An app made frontmost (our `AXFrontmost`, a Dock click's release, ⌘'s release) to
    /// NSWorkspace's activation notice (`engine/switcher.rs`: 3-12 ms after ⌘'s release;
    /// an app answering at the Accessibility timeout takes far longer: [`super::App::activates_ms`]).
    pub const ACTIVATION: f64 = 12.0;
    /// The activation notice to the app's own `AXApplicationActivated` ("once the app has
    /// taken it", `observe.rs`).
    pub const TOOK_ACTIVATION: f64 = 20.0;
    /// The activation to the app's own focus notice for its key window.
    pub const FOCUS_AFTER_ACTIVATION: f64 = 8.0;
    /// A frame set to its `AXWindowMoved` / `AXWindowResized`.
    pub const MOVED: f64 = 10.0;
    /// A Desktop slide (`controller/arrival.rs`, measured 10-13: the arriving Desktop's
    /// windows on screen from +90 ms, the leaving one's until +327 ms, the activation
    /// ~+324 ms, the notice +346 ms). The slide is the window server's own animation: its
    /// length is not the load's. The arriving Desktop's windows are listed from here on.
    pub const SLIDE_SHOWS: f64 = 90.0;
    /// The slide: the app it was made for takes the activation here ([`ACTIVATION`] later,
    /// times the load, its notice: ~+324 ms as measured).
    pub const SLIDE_ACTIVATES: f64 = 312.0;
    /// The slide: the leaving Desktop's windows listed until here; the window server's
    /// current Space is the arriving one from here on.
    pub const SLIDE_LEAVES: f64 = 327.0;
    /// The slide's end to `activeSpaceDidChangeNotification` (times the load): +346 ms.
    pub const SPACE_NOTICE: f64 = 19.0;
    /// The Space change's notice to the flip of the window server's "Current Space"
    /// (`SLSCopyManagedDisplaySpaces`), the machine's own time: the notice came 1-9 ms before
    /// the flip, 24 of 24 (`probe-system flip`, 11-21). The notice is told as late as the load
    /// makes it; the flip is not the load's.
    pub const FLIP_AFTER_NOTICE: f64 = 5.0;
    /// Full screen, in or out: macOS's stand-in covers the display from the start, the Space
    /// changes about here into the animation, and the window says `AXFullScreen` (or the
    /// stand-in goes) at its end (`engine/fullscreen.rs`: "the Space change notification
    /// comes in the middle of it"). The desk's own plain lengths; never the load's.
    pub const FULLSCREEN_SPACE: f64 = 350.0;
    /// See [`FULLSCREEN_SPACE`].
    pub const FULLSCREEN_ENDS: f64 = 700.0;
    /// A Desktop key or swipe: the activation of the arriving Desktop's front app, this long
    /// into the slide (`engine/slide_hold.rs`, 10-23: its notice 100-185 ms before the Space
    /// change's).
    pub const SLIDE_FRONT_APP: f64 = 190.0;
    /// A wallpaper click to Finder's activation (`engine/desktop_echo.rs`: 1025 ms after
    /// the press, 11-09).
    pub const FINDER_AFTER_WALLPAPER: f64 = 1025.0;
    /// A quick click on the wallpaper beneath a switch's flying picture to Finder's
    /// activation (`engine/switch_press.rs`: 100 to 170 ms after the press in one Mac's logs,
    /// 12-06 to 12-09; the 11-09 press above was held a second, Finder activated at its
    /// release). [`super::Desk::finder_after_wallpaper`] takes it.
    pub const FINDER_AFTER_QUICK_CLICK: f64 = 105.0;
    /// Mission Control's own animation, not the load's: its key to its windows listed
    /// (`engine/overview.rs`, `engine/mission_control.rs`: seen ~40 ms after a heard key).
    pub const MISSION_SHOWS: f64 = 40.0;
    /// Mission Control closing: WindowManager's window goes first.
    pub const MISSION_WM_GOES: f64 = 50.0;
    /// Mission Control closing: the Dock's cover goes ~0.5 s after the closing key, when the
    /// windows are back in place (`engine/overview.rs`).
    pub const MISSION_DOCK_GOES: f64 = 500.0;
    /// The window server's notices, as the machine sends them, not the load's
    /// (`engine/server_notice.rs`, `probe-spaces cgs` 11-21): a window put into a Space and back
    /// to its membership notices (1325/1326, 3 ms); Mission Control's key to its open's notice
    /// (1508, 40 ms) and its closing key to its close's (32 ms).
    pub const SERVER_MEMBERSHIP: f64 = 3.0;
    /// See [`SERVER_MEMBERSHIP`].
    pub const SERVER_MISSION_OPENS: f64 = 40.0;
    /// See [`SERVER_MEMBERSHIP`].
    pub const SERVER_MISSION_CLOSES: f64 = 32.0;
    /// ⌘Tab's switcher: its list shows ~180 ms after the first Tab (`engine/switcher.rs`).
    pub const SWITCHER_SHOWS: f64 = 180.0;
    /// The strip: a transition presented to its pictures drawn (its answer to the cover
    /// wait; the main thread's next frame or two).
    pub const STRIP_COVERS: f64 = 20.0;
    /// A new window: `AXWindowCreated` to the window server listing it on screen.
    pub const WINDOW_SHOWS: f64 = 60.0;
    /// A launched app answering Accessibility after its launch notice.
    pub const APP_ANSWERS: f64 = 150.0;
}

/// What a platform call costs on the clock, in milliseconds (times the load): the desk's own
/// plain assumption of an idle Mac, there to make handlers take time at a load factor.
#[derive(Debug, Clone, Copy)]
pub struct Costs {
    /// One Accessibility call an app answers.
    pub ax: f64,
    /// One read of the window server's list.
    pub list: f64,
}

impl Default for Costs {
    fn default() -> Self {
        Self { ax: 0.5, list: 1.0 }
    }
}

/// How often the app read the window server or sent a message through Accessibility, since
/// the desk was made ([`Desk::reads`]): what a path of the app costs in reads, counted before
/// and after a change to it (`controller/bench/reads.rs`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Reads {
    /// The window server's list read ([`Desk::list`]).
    pub lists: u32,
    /// Windows described by their ids ([`Desk::describe`]), a call each.
    pub described: u32,
    /// SkyLight's reads: the screens' listing and a window's Spaces.
    pub spaces: u32,
    /// Accessibility messages sent to an app or to the Dock, reads and writes ([`Desk::ask`]).
    pub ax: u32,
    /// Those of them that read (an attribute, a position, a size, the windows, a hit-test).
    pub ax_reads: u32,
    /// The Dock's switcher read (`switcher_ax::read`: its list and its selection).
    pub switcher: u32,
}

impl Reads {
    /// The reads made since `earlier`.
    pub fn since(self, earlier: Reads) -> Reads {
        Reads {
            lists: self.lists - earlier.lists,
            described: self.described - earlier.described,
            spaces: self.spaces - earlier.spaces,
            ax: self.ax - earlier.ax,
            ax_reads: self.ax_reads - earlier.ax_reads,
            switcher: self.switcher - earlier.switcher,
        }
    }
}

/// A fake Accessibility element ([`super::ax::AxElement`]'s test variant).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum El {
    /// The system-wide element.
    System,
    /// An app's element.
    App(i32),
    /// A window's.
    Window(u32),
    /// The Dock's application item `n`.
    DockItem(usize),
}

/// A value a fake element's attribute holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    /// A string.
    Str(String),
    /// A flag.
    Bool(bool),
    /// An element.
    El(El),
}

/// An app that puts its window back where it had it whenever something else moves it
/// ([`App::moves_back`]): one restoring its saved bounds, one re-centring its window.
#[derive(Debug, Clone, Copy)]
pub struct MovesBack {
    /// How long after the move it puts the window back, in ms before the load factor.
    pub after_ms: f64,
    /// How many times it does (`None`: every time).
    pub times: Option<u32>,
}

/// An app on the desk.
#[derive(Debug, Clone)]
pub struct App {
    /// Its pid.
    pub pid: i32,
    /// Its bundle id.
    pub bundle: String,
    /// Its name.
    pub name: String,
    /// Hidden (⌘H).
    pub hidden: bool,
    /// Its key window (`AXFocusedWindow`).
    pub focused: Option<u32>,
    /// How long it takes to report an activation, in ms before the load factor (`None`:
    /// [`delays::ACTIVATION`]): the knob for "an app busy at the Accessibility timeout".
    pub activates_ms: Option<f64>,
    /// How long it takes to say its key window changed (`AXFocusedWindowChanged`), in ms
    /// before the load factor (`None`: [`delays::FOCUS`], or [`delays::FOCUS_AFTER_ACTIVATION`]
    /// after an activation): the knob for "a busy app's focus notice came a second late"
    /// (`controller.rs`, `focus_may_switch`, 11-02).
    pub reports_focus_ms: Option<f64>,
    /// Its focus notice after an activation comes before NSWorkspace's activation notice
    /// (the two come through two queues, in either order: `engine/focus_replay.rs`, 10-12).
    pub focus_before_activation: bool,
    /// What one of its Accessibility answers costs, in ms before the load factor (`None`:
    /// [`Costs::ax`]); beyond the messaging timeout the call fails as `CannotComplete`.
    pub answers_ms: Option<f64>,
    /// It says nothing of its key window at an activation that leaves it the same (the
    /// owner's Messages, live 11-23 17:43:29 and 08:21:20: no `AXFocusedWindowChanged` after
    /// its activation, its one window the key one before and after).
    pub quiet_key: bool,
    /// For this long after it takes an activation it answers no Accessibility question, in
    /// ms before the load factor: a call made meanwhile waits for it, and fails at its timeout
    /// (the owner's Messages, live 11-23: its focused window asked right at its activation
    /// was not said within 50 ms; 55 to 79 ms on the same day).
    pub wakes_ms: Option<f64>,
    /// Until when it answers nothing ([`Self::wakes_ms`]).
    pub busy_until: Option<Instant>,
    /// The messaging timeout set on it, in seconds (0: the global 0.25 s).
    pub timeout: f32,
    /// `AXEnhancedUserInterface`.
    pub enhanced: bool,
    /// The process is gone.
    pub gone: bool,
    /// How long after answering an `AXRaise` the window server reorders its window, in ms
    /// before the load factor (`None`: at once): the knob for "an app answers its raise before
    /// its reorder reaches the window server" (`engine/raise_order.rs`: the fixture's 40 ms
    /// lag; a slow app's longer).
    pub reorders_ms: Option<f64>,
    /// It moves its window back when the app (our park, our show) moves it away from where
    /// the app itself had it ([`MovesBack`]; `None`: it leaves it where it was put).
    pub moves_back: Option<MovesBack>,
}

/// A window on the desk.
#[derive(Debug, Clone)]
pub struct Win {
    /// Its id.
    pub id: u32,
    /// Its app.
    pub pid: i32,
    /// Its title (made up).
    pub title: String,
    /// `AXSubrole`.
    pub subrole: String,
    /// Its frame.
    pub frame: Rect,
    /// Its layer (0: an app's window).
    pub layer: i64,
    /// The Spaces the window server lists it in: a Desktop, or a stage Space the Spaces
    /// engine made (then it is on no Desktop), or both after a show that left it listed.
    pub spaces: Vec<u64>,
    /// Minimized.
    pub minimized: bool,
    /// In full screen.
    pub fullscreen: bool,
    /// The window server lists it on screen (false for a just-created window until it shows).
    pub ordered_in: bool,
    /// Its owner's name in the window list.
    pub owner: String,
}

/// One screen and its Desktops.
#[derive(Debug, Clone)]
pub struct Screen {
    /// The display as the app knows it.
    pub display: Display,
    /// Its uuid (SkyLight's "Display Identifier").
    pub uuid: String,
    /// Its Desktops, left to right (window-server Space ids).
    pub desktops: Vec<u64>,
    /// The Space whose windows the window list shows (a Desktop, or a full-screen app's).
    pub shown: u64,
    /// The Space the window server's listing names as shown ("Current Space"): it flips
    /// once, at a slide's end ([`Step::Flips`]), never with the window list.
    pub current: u64,
    /// Its full-screen Spaces (type 4), one per window in full screen.
    pub fullscreen: Vec<u64>,
    /// A Desktop sliding in: listed on screen beside the one shown.
    pub sliding_in: Option<u64>,
    /// The Desktop a slide under way goes to, from its start.
    pub sliding_to: Option<u64>,
}

/// How a screen goes ([`Desk::screen_goes_how`]).
#[derive(Debug, Clone, Default)]
pub struct Goes {
    /// The main screen goes (the other one is the main screen from then on); else the second.
    pub main: bool,
    /// macOS moves the gone screen's Desktops onto the screen left under the same ids, each
    /// with its windows (`engine/spill.rs`: a real screen, logs 11-18 and 11-21). False: they
    /// end, and their windows go onto the Desktop the screen left shows (a virtual screen,
    /// live 11-18 and 11-21).
    pub keeps_ids: bool,
    /// With [`Self::keeps_ids`]: the screen left shows the gone screen's Desktop from then
    /// on and its own Desktops end, their shown windows landing on the Desktop moved in,
    /// their stage Spaces left where they were (`engine/spill.rs`, "A Desktop that ends on a
    /// screen still there": the main screen gone, a virtual one, live 11-18 and 11-21).
    pub ends_own: bool,
    /// The window server takes the windows hidden in stage Spaces of the gone screen's
    /// Desktops out, onto the Desktop the screen left shows (not theirs), in waves: each
    /// wave this many ms after the change, the machine's own time (`engine/spill.rs`: a
    /// moment later, and as late as 20 s after, 11-18). Empty: none is let out.
    pub lets_out_ms: Vec<f64>,
    /// The Desktop of the screen left that an ended Desktop's windows land on (the gone
    /// screen's, [`Self::keeps_ids`] false; the screen left's own, [`Self::ends_own`]);
    /// `None`: the Desktop the screen left shows. Live 11-25, a virtual screen: the windows
    /// of the Desktop that ended landed on the screen left's first Desktop, not the one shown.
    pub lands_on: Option<u64>,
    /// The screen left slides to [`Self::lands_on`] as the screen goes (live 11-25: a virtual
    /// screen right of the main one went, and the main screen slid to its first Desktop,
    /// where the gone screen's windows landed).
    pub shows_landing: bool,
}

/// What macOS tells the app, queued until due.
#[derive(Debug, Clone)]
pub enum Notice {
    /// An Accessibility notification for app `pid` about `el`.
    Ax { pid: i32, el: El, name: &'static str },
    /// NSWorkspace: an app activated.
    Activated(i32),
    /// NSWorkspace: an app launched.
    Launched(i32),
    /// NSWorkspace: an app quit.
    Terminated(i32),
    /// `activeSpaceDidChangeNotification`.
    SpaceChanged,
    /// Global input in another app.
    Input(InputEvent),
    /// Input from the strip.
    Strip(StripEvent),
    /// The screens changed.
    Displays(Vec<Display>),
    /// One of the Dock's notices about ⌘Tab's switcher.
    Switcher(&'static str),
    /// Mission Control's key tap heard something.
    Mission(super::mission_key_tap::Heard),
    /// The window server's notices of one kind in one turn (its `at` is set as delivered).
    Server(crate::engine::server_notice::Burst),
    /// An app waited for answers Accessibility now (the observer's probe).
    Answers(i32),
    /// A step of the desk's own (macOS moving on), nothing told to the app.
    Step(Step),
}

/// macOS moving on by itself ([`Notice::Step`]).
#[derive(Debug, Clone)]
pub enum Step {
    /// An app's activation completes: it is frontmost from now on.
    Activation { pid: i32, raise_all: bool },
    /// A slide's arriving Desktop is listed on screen from now on.
    SlideShows { screen: usize, to: u64 },
    /// A slide's leaving Desktop is gone from the list; the arriving one is the one shown.
    SlideLeaves { screen: usize, to: u64 },
    /// The window server's "Current Space" of `screen` is `to` from now on.
    Flips { screen: usize, to: u64 },
    /// A full-screen animation's Space change: window `id` is in Space `to` alone (`frame`
    /// its frame there), which the window list shows from now on; `ended`: a full-screen
    /// Space left, gone from the listing.
    FullScreenSpace { screen: usize, id: u32, to: u64, frame: Rect, ended: Option<u64> },
    /// The window server lets windows `ids` out of their stage Spaces onto Desktop `to`.
    LetsOut { ids: Vec<u32>, to: u64 },
    /// A full-screen animation's end: the stand-in goes, window `id` says `full`.
    FullScreenEnds { id: u32, full: bool },
    /// A window the window server lists on screen from now on.
    WindowShows(u32),
    /// An overlay window of macOS's own listed from now on (`true`) or no longer.
    Overlay { owner: &'static str, layer: i64, on: bool },
    /// Mission Control puts the windows back in place (its close).
    MissionRestores,
    /// ⌘Tab's switcher shows its list from now on (`true`) or no longer.
    Switcher(bool),
    /// An app opens a window ([`Desk::open_window`]).
    Opens { id: u32, pid: i32, frame: Rect, title: Option<&'static str> },
}

/// A queued notice.
/// Something macOS does at its own time ([`Desk::at`]).
type Act = Box<dyn FnOnce(&mut Desk)>;

#[derive(Debug, Clone)]
pub struct Queued {
    /// When macOS sends it.
    pub due: Instant,
    seq: u64,
    /// What.
    pub notice: Notice,
}

/// What the app asked of the platform, in order ([`Desk::calls`]).
#[derive(Debug, Clone, PartialEq)]
pub enum Call {
    /// A window's position or size set through Accessibility.
    Frame(u32, Rect),
    /// `AXRaise`.
    Raise(u32),
    /// `AXMain` set.
    Main(u32),
    /// An app's `AXFrontmost` set.
    Frontmost(i32),
    /// `AXMinimized` set.
    Minimized(u32, bool),
    /// SkyLight: windows added into a Space (and taken out of others).
    IntoSpace(u64, Vec<u32>),
    /// A strip snapshot presented, with its transition's id.
    Present(Option<u64>),
    /// Full-size pictures of these windows taken at a switch, waited for.
    Shots(Vec<u32>),
    /// A switch's cover of the park corner sent to the strip ahead of its transition (the
    /// transition's id).
    Corner(u64),
    /// Full-size pictures of these windows taken when a switch was likely, waited for by
    /// nothing.
    Ahead(Vec<u32>),
}

/// The strip as the desk plays it.
#[derive(Debug, Default)]
pub struct Strip {
    /// Whether it draws pictures for a transition (false: it answers nothing, as with no
    /// strip or a busy main thread).
    pub draws: bool,
    /// How long its pictures take to cover the windows, in ms before the load factor.
    pub covers_ms: f64,
    /// Transitions whose pictures covered the windows in time (the switch played with them),
    /// and those the switch moved windows for without them.
    pub covered: usize,
    /// See [`Self::covered`].
    pub uncovered: usize,
    /// The last snapshot presented.
    pub last: Option<StripSnapshot>,
    /// Transitions presented and not answered for yet.
    answered: BTreeSet<u64>,
    /// When each transition was presented.
    presented: BTreeMap<u64, Instant>,
    /// How many snapshots were presented.
    pub count: usize,
    /// How many transitions were presented (animated switches).
    pub transitions: usize,
    /// When a full-size picture of each window last reached it ([`Desk::pictured`]).
    pictured: BTreeMap<u32, Instant>,
    /// The card frames it published, per display.
    pub cards: BTreeMap<u32, Vec<(u64, Rect)>>,
}

/// The Dock.
#[derive(Debug, Clone)]
pub struct Dock {
    /// Its pid.
    pub pid: i32,
    /// Its bar.
    pub bar: Rect,
    /// Its application items: bundle path and frame.
    pub items: Vec<(String, Rect)>,
}

/// ⌘Tab's switcher as the Dock shows it.
#[derive(Debug, Clone, Default)]
pub struct Switcher {
    /// The list shows.
    pub shown: bool,
    /// The apps listed, in order.
    pub pids: Vec<i32>,
    /// The one selected.
    pub selected: usize,
}

/// The fake desk (module docs).
pub struct Desk {
    /// The load factor: every delay and cost is multiplied by it (1: the Mac as measured).
    pub load: f64,
    /// What calls cost.
    pub costs: Costs,
    /// The apps by pid.
    pub apps: BTreeMap<i32, App>,
    /// The windows by id.
    pub windows: BTreeMap<u32, Win>,
    /// Every window front to back.
    pub z: Vec<u32>,
    /// The frontmost app.
    pub front: Option<i32>,
    /// The screens, the main one first.
    pub screens: Vec<Screen>,
    /// The pointer.
    pub pointer: Point,
    /// The left button is down.
    pub left_down: bool,
    /// Shift, Command held.
    pub shift: bool,
    /// Command held.
    pub cmd: bool,
    /// When a mouse button or a key was last pressed.
    pub last_press: Option<Instant>,
    /// When a mouse button was last pressed.
    pub last_click: Option<Instant>,
    /// The Dock.
    pub dock: Dock,
    /// The screen is locked.
    pub locked: bool,
    /// The strip.
    pub strip: Strip,
    /// ⌘Tab's switcher.
    pub switcher: Switcher,
    /// The HID key tap hears (`mission_key_tap::hears`): false is "macOS refused the tap" (or
    /// keeps it off for secure input), and nothing it would forward reaches the app.
    pub tap_hears: bool,
    /// The app armed the tap for ⌘Tab's switcher (`mission_key_tap::switcher_up`): while it
    /// is, the tap forwards Escape, ⌘ let go and mouse-downs.
    pub tap_switcher: bool,
    /// An activation that slides tells its notice at the slide's start, not its end: as a
    /// Dock item's `AXPress` did in the live two-Desktop check (11-21, `spaces --auto`, the
    /// Dock arrivals: the activation handled ~30 ms before the arriving Desktop's windows were
    /// listed, the Space change's notice ~300 ms after it). False: as measured 10-13 for an
    /// `open` ([`delays::SLIDE_ACTIVATES`]).
    pub activation_leads_slide: bool,
    /// macOS's "When switching to an application, switch to a Space with open windows for
    /// the application" (`com.apple.dock` `workspaces-auto-swoosh`, on by default): off, an
    /// app's activation slides to no Desktop ([`Self::desktop_for`]). What macOS does with it
    /// off when the app in front has a window raised or made key on another Desktop
    /// ([`Self::follow`]) was never measured: the desk slides there either way.
    pub switches_spaces: bool,
    /// The window server tells the app its notices (`engine/server_notice.rs`: measured with
    /// the AppKit event loop turning, 11-21). False: none come, as on a Mac where they do not
    /// (or before round r5-notices); every poll then decides alone.
    pub server_notices: bool,
    /// The window server's notices can be registered on this desk
    /// (`platform/server_notices.rs`, `listening`). False: a macOS where the calls are gone.
    pub server_calls: bool,
    /// The notices' standing on this desk (`platform/server_notices.rs`; the process's own in
    /// the app).
    pub notice_trust: crate::engine::notice_trust::Trust,
    /// What the app last said it wants of the key tap (`mission_key_tap::publish`): on at all
    /// (`None`: nothing said yet), and armed for Escape and presses while Mission Control
    /// may show.
    pub tap_keys: Option<bool>,
    /// See [`Self::tap_keys`].
    pub tap_armed: bool,
    /// How long after an app moved its window the window server lists it at its new place,
    /// in ms before the load factor (`None`: at once). Live 11-22, Mission Control's key 1 s
    /// after its close: six apps answered their parks in ~4 ms each and all six windows were
    /// still listed at their frames 20 ms later (`engine/mission_control.rs`, the retries).
    pub lists_moves_ms: Option<f64>,
    /// The same for one window, over [`Self::lists_moves_ms`] (live 12-09, `mission`: one
    /// window of three parked at Mission Control's key still listed at its frame when the
    /// others went home).
    pub lists_moves_of: BTreeMap<u32, f64>,
    /// Windows moved whose new place is not listed yet ([`Self::lists_moves_ms`]): until when,
    /// and where they are listed until then.
    late_moves: BTreeMap<u32, (Instant, Rect)>,
    /// Where an app that moves its windows back ([`App::moves_back`]) has each of them: the
    /// frame before the app's first move of it, or where the user last put it.
    own_frames: BTreeMap<u32, Rect>,
    /// The "Current Space" flips with the leaving Desktop's windows going from the list,
    /// before the notice is sent (never measured so; the order a slow main thread gives at
    /// any load). False, the desk's way: [`delays::FLIP_AFTER_NOTICE`] after the notice is
    /// sent, as measured.
    pub flip_leads_notice: bool,
    /// The leaving Desktop's windows stay listed on screen this long past the flip (ms, the
    /// machine's own time): the window list read at the arrival shows both Desktops. 0: gone
    /// [`delays::SLIDE_LEAVES`] into the slide.
    pub leaving_lingers_ms: f64,
    /// The window server's listing names no Space shown (`SLSCopyManagedDisplaySpaces` with
    /// no "Current Space"): the controller's listing is not readable.
    pub listing_unreadable: bool,
    /// The listing's "Current Space" stays what it is whatever Desktop shows (never measured:
    /// what a macOS that changed the listing might do): a listing there, and wrong.
    pub listing_stuck: bool,
    /// The window server's Desktop reads answer on this desk (`platform/desk_reads.rs`: the
    /// listing and a window's Spaces, under every engine). False: a macOS where they do not
    /// (the calls gone, or the test switch that forces the fallback): Desktops are told apart
    /// by the windows on screen, as before the reads.
    pub desk_reads: bool,
    /// The reads' health on this desk (`platform/desk_reads.rs`; the process's own in the app).
    pub reads_health: crate::engine::desk_reads::Health,
    /// macOS's own windows listed above the apps' (Mission Control's covers, Show Desktop's).
    pub overlays: Vec<CgWindow>,
    /// Stage Spaces the app made through SkyLight (never a Desktop).
    pub made_spaces: BTreeSet<u64>,
    /// The Desktop each made Space's first window came from: the screen it serves.
    made_for: BTreeMap<u64, u64>,
    /// Mission Control shows: the windows listed moved into its layout.
    pub mission: bool,
    /// The frames Mission Control's layout took the windows from.
    mission_frames: BTreeMap<u32, Rect>,
    /// While Mission Control shows, the window server lists the windows of the Desktop shown
    /// where its layout has them (`engine/overview.rs`: "Mission Control lists every window
    /// moved into its layout"; 11-18, a 1949x1288 window listed at 718x474), the parked ones
    /// too. False, the desk's way until round looks-forward: listed where they were.
    pub mission_lays_out: bool,
    /// Where the window list has each window while Mission Control shows ([`Self::mission_lays_out`]).
    mission_layout: BTreeMap<u32, Rect>,
    /// The Dock sends `AXCreated` as Mission Control opens (never measured: `engine/mission_control.rs`,
    /// "whether one comes as it opens is not measured"). False: it sends none.
    pub dock_tells_mission: bool,
    /// What the app asked, in order, each with the ms since the desk was made.
    pub calls: Vec<(u64, Call)>,
    /// What the app read so far ([`Self::reads`], [`Self::read`]).
    reads: Cell<Reads>,
    /// The probes the observer started: pid to (probe id, retry).
    pub probes: BTreeMap<i32, (u64, crate::engine::observe_retry::Retry)>,
    /// The scratch home (`state.json`, the parked file).
    pub home: PathBuf,
    /// When this login session began (`None`: unknown).
    pub login_started: Option<Instant>,
    /// The window server's session, as `state.json` names it (a restart makes another).
    pub session: &'static str,
    /// What a picture of a window taken at a switch costs, in ms before the load factor.
    pub shot_ms: f64,
    /// Window captures are off or not allowed (no Screen Recording, `[strip] capture =
    /// false`): a switch takes no picture (`switch_shots::may_take`).
    pub captures_off: bool,
    /// A switch's cover of the park corner can be drawn (the corner patch holds a picture of
    /// it, or a still of the desktop is kept: `Controller::cover_ready`), so an activation's
    /// windows grow from their card. False, as in a run with no patch drawn yet: they arrive
    /// at once.
    pub corner_covers: bool,
    /// How long after a transition's pictures cover the windows the strip unveils them (the
    /// motion's length; the bench sets it from the config in force).
    pub unveil_after: Duration,
    /// How long after a press on the wallpaper Finder is activated (ms; the load's):
    /// [`delays::FINDER_AFTER_WALLPAPER`] unless a scenario plays a quick click
    /// ([`delays::FINDER_AFTER_QUICK_CLICK`]).
    pub finder_after_wallpaper: f64,
    /// macOS acts on its own clock, whatever the app's thread is doing: each act runs at its
    /// time at the desk's first use after it ([`Self::at`]), a handler that waits included.
    acts: Vec<(Instant, u64, Act)>,
    /// The Desktops the main screen slid to, in order ([`Self::slide`]): what a sweep reads
    /// for "no slide at any point" and "one slide, to that Desktop" (`bench/sweep.rs`).
    pub slid: Vec<u64>,
    /// The apps as they took an activation, the most recent first: macOS's own order of use,
    /// which ⌘Tab's switcher lists ([`Self::switcher_order`]).
    pub used: Vec<i32>,
    /// How often macOS picked the Desktop for a Dock click or ⌘'s release while a slide was
    /// under way. What the desk does then (the Desktop slid to counts as the one shown, and a
    /// slide back to the Desktop still listed never starts) was never measured: a sweep does
    /// not judge where macOS ends up after one.
    pub mid_slide: u32,
    /// How often macOS picked the Desktop for an activation on its own clock ([`Self::at`])
    /// while the app was behind it: its thread inside a handler ([`handling`]), or a key, a
    /// press, the Dock's word of its switcher's selection or a Desktop change's notice not
    /// handed to it yet ([`Self::told_late`]). The app had not finished, or not begun, what that click or key
    /// asks of it (a quick ⌘Tab, `controller/switcher.rs`).
    pub mid_handler: u32,
    /// Windows raised whose reorder reaches the window server later ([`App::reorders_ms`]):
    /// in front from their time on.
    late_raises: Vec<(Instant, u32)>,
    /// What macOS does a while after the app's `count`-th `AXRaise` of a window
    /// ([`Self::on_raise`]): window, raises left to skip, how long after, the act.
    raise_hooks: Vec<(u32, usize, Duration, Act)>,
    queue: Vec<Queued>,
    seq: u64,
    next_space: u64,
    next_fullscreen: u64,
    /// The frame and Desktop each window in full screen came from.
    before_fullscreen: BTreeMap<u32, (Rect, u64)>,
    started: Instant,
    spaces_engine: Option<Arc<SpacesEngine>>,
}

thread_local! {
    static DESK: RefCell<Option<Desk>> = const { RefCell::new(None) };
    /// The bench is inside one of the app's handlers ([`handling`]).
    static HANDLING: Cell<bool> = const { Cell::new(false) };
}

/// The bench says the app's thread is inside a handler (a notice's, a tick's) from now on, or
/// no longer: what macOS does on its own clock meanwhile ([`Desk::at`]) finds the app's work
/// for that notice unfinished ([`Desk::mid_handler`]).
pub fn handling(on: bool) {
    HANDLING.with(|h| h.set(on));
}

/// What the whole process shares and a bench writes: the safety registry and the parked
/// file's record, the count of window writes, the enhanced-UI ledger.
static SHARED: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// One test at a time on what the process shares ([`SHARED`]): a bench holds it for its
/// life, and so does a test that reads one of those while benches may run beside it.
pub fn exclusive() -> std::sync::MutexGuard<'static, ()> {
    SHARED.lock().unwrap_or_else(|p| p.into_inner())
}

/// Removes the desk from its thread when dropped ([`install`]).
#[must_use = "the desk is removed when the guard drops"]
pub struct Installed(());

impl Drop for Installed {
    fn drop(&mut self) {
        DESK.with(|d| *d.borrow_mut() = None);
        crate::config::test_home::set(None);
    }
}

/// Makes `desk` this thread's platform until the guard drops; its scratch home becomes the
/// thread's config folder.
pub fn install(desk: Desk) -> Installed {
    crate::config::test_home::set(Some(desk.home.clone()));
    DESK.with(|d| *d.borrow_mut() = Some(desk));
    Installed(())
}

/// Runs `f` on this thread's desk; `None` when none is installed (the real platform answers).
/// A leaf asks one thing and returns: the desk never calls back into a leaf.
pub fn with<T>(f: impl FnOnce(&mut Desk) -> T) -> Option<T> {
    DESK.with(|d| {
        let mut d = d.try_borrow_mut().expect("the fake desk asked while it answers: a leaf called from inside the desk");
        d.as_mut().map(|d| {
            d.run_acts();
            f(d)
        })
    })
}

/// True when this thread has a desk.
pub fn active() -> bool {
    DESK.with(|d| d.try_borrow().is_ok_and(|d| d.is_some()))
}

/// A snapshot handed to the strip: taken by this thread's desk (`None` back), or handed back
/// for the real presenter when there is no desk.
pub fn present(snapshot: StripSnapshot) -> Option<StripSnapshot> {
    DESK.with(|d| {
        let mut d = d.try_borrow_mut().expect("the fake desk asked while it answers");
        match d.as_mut() {
            Some(desk) => {
                desk.present(snapshot);
                None
            }
            None => Some(snapshot),
        }
    })
}

/// This thread's Spaces engine while a desk is installed (the desk's own, over its fake
/// SkyLight), for `spaces::engine::shared`.
pub fn spaces_engine() -> Option<Arc<SpacesEngine>> {
    with(|d| d.spaces_engine.get_or_insert_with(|| Arc::new(SpacesEngine::for_test())).clone())
}

/// The first Desktop's Space id on the desk's main screen; the others follow.
pub const FIRST_DESKTOP: u64 = 1;
/// The first Space id SkyLight's fake gives a Space the app makes.
const FIRST_MADE_SPACE: u64 = 1000;
/// The first full-screen Space's id on the desk (a new one each time a window goes in).
pub const FIRST_FULLSCREEN_SPACE: u64 = 300;
/// The window id of macOS's stand-in through a full-screen animation.
const STAND_IN: u32 = 8;
/// The Dock's pid on the desk.
pub const DOCK_PID: i32 = 90;
/// Finder's pid on the desk.
pub const FINDER_PID: i32 = 91;
/// WindowManager's pid on the desk (the owner of Mission Control's and Show Desktop's covers).
pub const WINDOW_MANAGER_PID: i32 = 92;

impl Desk {
    /// A desk with one 1440x900 screen (a menu bar, a Dock at the bottom), `desktops`
    /// Desktops on it, the first shown, Finder running with no window, at load factor `load`.
    pub fn new(desktops: usize, load: f64) -> Self {
        let dir = tempfile::tempdir().expect("a scratch home").keep();
        let display = Display {
            id: DisplayId(1),
            key: ScreenKey::new(0x610, 0xae2f, 0x4d6),
            frame: Rect::new(0.0, 0.0, 1440.0, 900.0),
            visible: Rect::new(0.0, 25.0, 1440.0, 800.0),
            corner: Default::default(),
        };
        let ids: Vec<u64> = (0..desktops.max(1) as u64).map(|i| FIRST_DESKTOP + i).collect();
        let mut desk = Self {
            load,
            costs: Costs::default(),
            apps: BTreeMap::new(),
            windows: BTreeMap::new(),
            z: Vec::new(),
            front: None,
            screens: vec![Screen { display, uuid: "Main".into(), shown: ids[0], current: ids[0], fullscreen: Vec::new(), desktops: ids, sliding_in: None, sliding_to: None }],
            pointer: Point::new(700.0, 450.0),
            left_down: false,
            shift: false,
            cmd: false,
            last_press: None,
            last_click: None,
            dock: Dock { pid: DOCK_PID, bar: Rect::new(420.0, 830.0, 600.0, 66.0), items: Vec::new() },
            locked: false,
            strip: Strip { draws: true, covers_ms: delays::STRIP_COVERS, ..Strip::default() },
            switcher: Switcher::default(),
            tap_hears: true,
            tap_switcher: false,
            activation_leads_slide: false,
            switches_spaces: true,
            server_notices: false,
            server_calls: true,
            notice_trust: crate::engine::notice_trust::Trust::new(),
            tap_keys: None,
            tap_armed: false,
            lists_moves_ms: None,
            lists_moves_of: BTreeMap::new(),
            late_moves: BTreeMap::new(),
            own_frames: BTreeMap::new(),
            flip_leads_notice: false,
            leaving_lingers_ms: 0.0,
            listing_unreadable: false,
            listing_stuck: false,
            desk_reads: true,
            reads_health: crate::engine::desk_reads::Health::new(),
            overlays: Vec::new(),
            made_spaces: BTreeSet::new(),
            made_for: BTreeMap::new(),
            mission: false,
            mission_frames: BTreeMap::new(),
            mission_lays_out: false,
            mission_layout: BTreeMap::new(),
            dock_tells_mission: false,
            calls: Vec::new(),
            reads: Cell::new(Reads::default()),
            probes: BTreeMap::new(),
            home: dir,
            login_started: None,
            session: "bench-session",
            shot_ms: 40.0,
            captures_off: false,
            corner_covers: false,
            unveil_after: Duration::from_millis(300),
            finder_after_wallpaper: delays::FINDER_AFTER_WALLPAPER,
            acts: Vec::new(),
            slid: Vec::new(),
            used: Vec::new(),
            mid_slide: 0,
            mid_handler: 0,
            late_raises: Vec::new(),
            raise_hooks: Vec::new(),
            queue: Vec::new(),
            seq: 0,
            next_space: FIRST_MADE_SPACE,
            next_fullscreen: FIRST_FULLSCREEN_SPACE,
            before_fullscreen: BTreeMap::new(),
            started: clock::now(),
            spaces_engine: None,
        };
        desk.add_app(FINDER_PID, super::windows::FINDER_BUNDLE_ID, "Finder");
        desk
    }

    // ----- the script's side: apps and windows ------------------------------------------------

    /// An app running, with no window.
    pub fn add_app(&mut self, pid: i32, bundle: &str, name: &str) {
        self.apps.insert(
            pid,
            App { pid, bundle: bundle.into(), name: name.into(), hidden: false, focused: None, activates_ms: None, reports_focus_ms: None, focus_before_activation: false, answers_ms: None, quiet_key: false, wakes_ms: None, busy_until: None, timeout: 0.0, enhanced: false, gone: false, reorders_ms: None, moves_back: None },
        );
        let n = self.dock.items.len() as f64;
        self.dock.items.push((format!("/Applications/{name}.app/"), Rect::new(self.dock.bar.x + 8.0 + 58.0 * n, self.dock.bar.y + 8.0, 50.0, 50.0)));
    }

    /// A standard window of app `pid` at `frame` on Desktop `desktop`, in front of the others,
    /// its app's key window. Nothing is told to the app (a window there from the start).
    pub fn add_window(&mut self, id: u32, pid: i32, frame: Rect, desktop: u64) {
        let owner = self.apps.get(&pid).map(|a| a.name.clone()).unwrap_or_default();
        self.windows.insert(
            id,
            Win { id, pid, title: format!("Doc {id}"), subrole: names::SUBROLE_STANDARD.into(), frame, layer: 0, spaces: vec![desktop], minimized: false, fullscreen: false, ordered_in: true, owner },
        );
        self.z.insert(0, id);
        if let Some(a) = self.apps.get_mut(&pid) {
            a.focused = Some(id);
        }
    }

    /// The app as NSWorkspace names it.
    pub fn app_info(&self, pid: i32) -> AppInfo {
        let a = self.apps.get(&pid);
        AppInfo { pid, bundle_id: a.map(|a| a.bundle.clone()), name: a.map(|a| a.name.clone()) }
    }

    /// The running apps as NSWorkspace lists them.
    pub fn running(&self) -> Vec<AppInfo> {
        self.apps.values().filter(|a| !a.gone).map(|a| self.app_info(a.pid)).collect()
    }

    /// The desk starts on Desktop `desktop` of the main screen (a setup's word, before the
    /// app looks).
    pub fn starts_on(&mut self, desktop: u64) {
        self.screens[0].shown = desktop;
        self.screens[0].current = desktop;
    }

    /// Window `id` is on every Desktop of its screen ("Assign To: All Desktops").
    pub fn on_every_desktop(&mut self, id: u32) {
        let Some(w) = self.windows.get(&id) else { return };
        let Some(all) = self.screens.iter().find(|s| w.spaces.iter().any(|x| s.desktops.contains(x))).map(|s| s.desktops.clone()) else { return };
        if let Some(w) = self.windows.get_mut(&id) {
            w.spaces = all;
        }
    }

    /// A second screen comes, to the right of the main one, with one Desktop of its own;
    /// the app is told the screens ([`delays::ACTIVATION`] later).
    pub fn screen_comes(&mut self) {
        self.screen_comes_with(vec![50]);
    }

    /// [`Self::screen_comes`] with `desktops` as the second screen's Desktops, the first shown.
    pub fn screen_comes_with(&mut self, desktops: Vec<u64>) {
        let main = self.screens[0].display;
        let frame = Rect::new(main.frame.max_x(), 0.0, 1920.0, 1080.0);
        let display = Display { id: DisplayId(2), key: ScreenKey::new(0x1e6d, 0x5b11, 0x77), frame, visible: Rect::new(frame.x, 25.0, frame.w, frame.h - 25.0), corner: Default::default() };
        self.screens.push(Screen { display, uuid: "External".into(), shown: desktops[0], current: desktops[0], fullscreen: Vec::new(), desktops, sliding_in: None, sliding_to: None });
        let displays = self.displays();
        self.post(delays::ACTIVATION, Notice::Displays(displays));
    }

    /// The second screen goes: its windows go to the main screen's Desktop shown, as macOS
    /// moves them; the app is told the screens.
    pub fn screen_goes(&mut self) {
        if self.screens.len() < 2 {
            return;
        }
        let gone = self.screens.remove(1);
        let (shown, main) = (self.screens[0].shown, self.screens[0].display.visible);
        for w in self.windows.values_mut() {
            if w.spaces.iter().any(|s| gone.desktops.contains(s)) {
                w.spaces.retain(|s| !gone.desktops.contains(s));
                w.spaces.push(shown);
                w.frame = Rect::new(main.x + 60.0, main.y + 40.0, w.frame.w.min(main.w - 120.0), w.frame.h.min(main.h - 80.0));
            }
        }
        let displays = self.displays();
        self.post(delays::ACTIVATION, Notice::Displays(displays));
    }

    /// A screen goes as `how` says ([`Goes`]): its Desktops move to the screen left or end,
    /// its windows come onto that screen, the window server lets hidden windows of its
    /// Desktops out in waves; the app is told the screens ([`delays::ACTIVATION`] later).
    pub fn screen_goes_how(&mut self, how: Goes) {
        if self.screens.len() < 2 {
            return;
        }
        let gone = self.screens.remove(if how.main { 0 } else { 1 });
        if how.main {
            // The screen left is the main one now: its origin is the desk's.
            let s = &mut self.screens[0];
            let (dx, dy) = (s.display.frame.x, s.display.frame.y);
            s.display.frame = s.display.frame.translate(-dx, -dy);
            s.display.visible = s.display.visible.translate(-dx, -dy);
            for w in self.windows.values_mut() {
                if !gone.display.frame.contains(w.frame.center()) {
                    w.frame = w.frame.translate(-dx, -dy);
                }
            }
        }
        if how.keeps_ids && how.ends_own {
            let s = &mut self.screens[0];
            let own = std::mem::replace(&mut s.desktops, gone.desktops.clone());
            (s.shown, s.current, s.sliding_in, s.sliding_to) = (gone.shown, gone.current, None, None);
            let lands = how.lands_on.unwrap_or(gone.shown);
            for w in self.windows.values_mut() {
                if w.spaces.iter().any(|x| own.contains(x)) {
                    w.spaces.retain(|x| !own.contains(x));
                    w.spaces.push(lands);
                }
            }
        } else if how.keeps_ids {
            self.screens[0].desktops.extend(gone.desktops.iter().copied());
        }
        let (shown, main) = (self.screens[0].shown, self.screens[0].display);
        let lands = if how.keeps_ids { shown } else { how.lands_on.unwrap_or(shown) };
        for w in self.windows.values_mut() {
            let theirs = w.spaces.iter().any(|s| gone.desktops.contains(s)) || !main.frame.contains(w.frame.center());
            if theirs {
                w.frame = Rect::new(main.visible.x + 60.0, main.visible.y + 40.0, w.frame.w.min(main.visible.w - 120.0), w.frame.h.min(main.visible.h - 80.0));
            }
            if !how.keeps_ids && w.spaces.iter().any(|s| gone.desktops.contains(s)) {
                w.spaces.retain(|s| !gone.desktops.contains(s));
                w.spaces.push(lands);
            }
        }
        if how.shows_landing
            && let Some(to) = how.lands_on.filter(|to| *to != self.screens[0].shown)
        {
            self.slide(0, to);
        }
        // The hidden windows of the gone screen's Desktops, let out in waves.
        let hidden: Vec<u32> = self
            .windows
            .values()
            .filter(|w| w.spaces.iter().any(|s| self.made_for.get(s).is_some_and(|d| gone.desktops.contains(d))))
            .map(|w| w.id)
            .collect();
        let waves = how.lets_out_ms.len().max(1);
        for (i, at) in how.lets_out_ms.iter().enumerate() {
            let ids: Vec<u32> = hidden.iter().copied().skip(i).step_by(waves).collect();
            if !ids.is_empty() {
                self.post_after(*at, 0.0, Notice::Step(Step::LetsOut { ids, to: shown }));
            }
        }
        let displays = self.displays();
        self.post(delays::ACTIVATION, Notice::Displays(displays));
    }

    /// The second screen comes back: the Desktops it had (those the main screen took under
    /// their ids, [`Goes::keeps_ids`]) go back to it with their windows, the first shown;
    /// with none, a Desktop of its own.
    pub fn screen_comes_back(&mut self) {
        let mine: Vec<u64> = self.screens[0].desktops.iter().copied().filter(|d| *d >= 50).collect();
        self.screens[0].desktops.retain(|d| !mine.contains(d));
        let first = self.screens[0].desktops[0];
        if mine.contains(&self.screens[0].shown) {
            let s = &mut self.screens[0];
            (s.shown, s.current, s.sliding_in, s.sliding_to) = (first, first, None, None);
        }
        let n = self.windows.values().filter(|w| w.spaces.iter().any(|x| mine.contains(x))).count();
        for (i, w) in self.windows.values_mut().filter(|w| w.spaces.iter().any(|x| mine.contains(x))).enumerate() {
            w.frame = Rect::new(1600.0 + 40.0 * (i % n.max(1)) as f64, 120.0 + 30.0 * i as f64, w.frame.w, w.frame.h);
        }
        self.screen_comes_with(if mine.is_empty() { vec![60] } else { mine });
    }

    /// The displays as the app is told them.
    pub fn displays(&self) -> Vec<Display> {
        self.screens.iter().map(|s| s.display).collect()
    }

    /// The Dock item of app `pid`: its frame's center.
    pub fn dock_point(&self, pid: i32) -> Point {
        let path = self.apps.get(&pid).map(|a| format!("/Applications/{}.app/", a.name)).unwrap_or_default();
        let frame = self.dock.items.iter().find(|(p, _)| *p == path).map(|(_, f)| *f).expect("a Dock item for the app");
        Point::new(frame.x + frame.w / 2.0, frame.y + frame.h / 2.0)
    }

    // ----- time and the queue -------------------------------------------------------------

    /// `ms` at the desk's load, as a duration.
    pub fn at_load(&self, ms: f64) -> Duration {
        Duration::from_secs_f64((ms * self.load).max(0.0) / 1000.0)
    }

    /// The clock moves on by `ms` times the load: what the call just made took.
    fn spend(&self, ms: f64) {
        clock::test::advance(self.at_load(ms));
    }

    /// Queues `notice` `ms` (times the load) from now.
    pub fn post(&mut self, ms: f64, notice: Notice) {
        self.post_at(clock::now() + self.at_load(ms), notice);
    }

    /// Queues `notice` `fixed_ms` from now plus `ms` times the load: something macOS does at
    /// its own pace (an animation's step), then tells us as late as the load makes it.
    pub fn post_after(&mut self, fixed_ms: f64, ms: f64, notice: Notice) {
        self.post_at(clock::now() + Duration::from_secs_f64(fixed_ms.max(0.0) / 1000.0) + self.at_load(ms), notice);
    }

    /// Queues `notice` for `due` (no load factor: the script's own times).
    pub fn post_at(&mut self, due: Instant, notice: Notice) {
        self.seq += 1;
        self.queue.push(Queued { due, seq: self.seq, notice });
    }

    /// When the next queued notice or act of macOS is due.
    pub fn next_due(&self) -> Option<Instant> {
        self.queue.iter().map(|q| q.due).chain(self.acts.iter().map(|a| a.0)).chain(self.late_raises.iter().map(|r| r.0)).min()
    }

    /// macOS does `act` at `due` (the script's own time), on its own clock: at the desk's first
    /// use from then on, even inside a handler that holds the app's thread (a press, an app
    /// activated by itself, while the app waits for the strip).
    pub fn at(&mut self, due: Instant, act: impl FnOnce(&mut Desk) + 'static) {
        self.seq += 1;
        self.acts.push((due, self.seq, Box::new(act)));
    }

    /// macOS does `act` `after` the app's `nth` `AXRaise` of window `window` from now on (1:
    /// the next): a person's click while the app checks the order of a switch's raises, say.
    pub fn on_raise(&mut self, window: u32, nth: usize, after: Duration, act: impl FnOnce(&mut Desk) + 'static) {
        self.raise_hooks.push((window, nth.max(1), after, Box::new(act)));
    }

    /// The app raised `window`: its hooks counted, those due scheduled ([`Self::on_raise`]).
    fn raised_hooks(&mut self, window: u32) {
        let now = clock::now();
        for hook in std::mem::take(&mut self.raise_hooks) {
            match hook {
                (w, 1, after, act) if w == window => {
                    self.seq += 1;
                    self.acts.push((now + after, self.seq, act));
                }
                (w, n, after, act) if w == window => self.raise_hooks.push((w, n - 1, after, act)),
                other => self.raise_hooks.push(other),
            }
        }
    }

    /// Runs the acts due by now, in their order.
    fn run_acts(&mut self) {
        loop {
            let now = clock::now();
            let Some(i) = self.acts.iter().enumerate().filter(|(_, a)| a.0 <= now).min_by_key(|(_, a)| (a.0, a.1)).map(|(i, _)| i) else { break };
            let (_, _, act) = self.acts.remove(i);
            act(self);
        }
        self.settle_raises();
    }

    /// The late reorders due by now reach the window server, in their order.
    fn settle_raises(&mut self) {
        let now = clock::now();
        self.late_raises.sort_by_key(|r| r.0);
        while self.late_raises.first().is_some_and(|r| r.0 <= now) {
            let (_, id) = self.late_raises.remove(0);
            if self.windows.contains_key(&id) {
                self.z.retain(|w| *w != id);
                self.z.insert(0, id);
            }
        }
    }


    /// Takes the queued notice due first, when it is due by `by`.
    pub fn take_due(&mut self, by: Instant) -> Option<Queued> {
        let i = self.queue.iter().enumerate().filter(|(_, q)| q.due <= by).min_by_key(|(_, q)| (q.due, q.seq)).map(|(i, _)| i)?;
        Some(self.queue.remove(i))
    }

    /// Drops the queued notices `drop` names (a script taking one out: "the notice never came").
    pub fn drop_queued(&mut self, drop: impl Fn(&Notice) -> bool) -> usize {
        let before = self.queue.len();
        self.queue.retain(|q| !drop(&q.notice));
        before - self.queue.len()
    }

    fn call(&mut self, call: Call) {
        let ms = clock::now().saturating_duration_since(self.started).as_millis() as u64;
        self.calls.push((ms, call));
    }

    /// What the app read of the window server and sent through Accessibility so far.
    pub fn reads(&self) -> Reads {
        self.reads.get()
    }

    /// Counts one read ([`Reads`]).
    pub fn read(&self, count: impl FnOnce(&mut Reads)) {
        let mut reads = self.reads.get();
        count(&mut reads);
        self.reads.set(reads);
    }

    // ----- what shows -----------------------------------------------------------------------

    /// True when Space `space` is a Desktop listed on screen now (shown, or sliding in).
    fn space_listed(&self, space: u64) -> bool {
        self.screens.iter().any(|s| s.shown == space || s.sliding_in == Some(space))
    }

    /// True when `space` is a Desktop of some screen.
    pub fn is_desktop(&self, space: u64) -> bool {
        self.screens.iter().any(|s| s.desktops.contains(&space))
    }

    /// The Desktop window `id` is on, when it is on one.
    pub fn desktop_of(&self, id: u32) -> Option<u64> {
        self.windows.get(&id)?.spaces.iter().copied().find(|s| self.is_desktop(*s))
    }

    /// True when the window server lists window `w` on screen.
    pub fn on_screen(&self, w: &Win) -> bool {
        w.ordered_in && !w.minimized && !self.apps.get(&w.pid).is_some_and(|a| a.hidden) && w.spaces.iter().any(|s| self.space_listed(*s))
    }

    fn listed(&self, w: &Win) -> CgWindow {
        let bounds = self.late_moves.get(&w.id).filter(|(until, _)| clock::now() < *until).map_or(w.frame, |(_, old)| *old);
        // In Mission Control's layout while it shows ([`Self::mission_lays_out`]).
        let bounds = self.mission_layout.get(&w.id).copied().unwrap_or(bounds);
        CgWindow { id: w.id, pid: w.pid, owner: w.owner.clone(), name: None, layer: w.layer, bounds, onscreen: self.on_screen(w), alpha: 1.0 }
    }

    /// The window server's list: the on-screen windows front to back (macOS's own overlays
    /// and the Dock's bar first), then with `all` every other window.
    pub fn list(&mut self, all: bool) -> Vec<CgWindow> {
        self.read(|r| r.lists += 1);
        self.spend(self.costs.list);
        self.settle_raises();
        let mut out: Vec<CgWindow> = self.overlays.clone();
        out.push(CgWindow { id: 9, pid: self.dock.pid, owner: "Dock".into(), name: None, layer: super::dock::DOCK_LAYER, bounds: self.dock.bar, onscreen: true, alpha: 1.0 });
        let (on, off): (Vec<&Win>, Vec<&Win>) = self.z.iter().filter_map(|id| self.windows.get(id)).partition(|w| self.on_screen(w));
        out.extend(on.into_iter().map(|w| self.listed(w)));
        if all {
            out.extend(off.into_iter().map(|w| self.listed(w)));
        }
        out
    }

    /// Where the window server lists window `id` now, as a scenario reads it: no read
    /// counted, no time spent.
    pub fn listed_now(&self, id: u32) -> Option<Rect> {
        self.windows.get(&id).map(|w| self.listed(w).bounds)
    }

    /// The windows `ids` as the window server describes them.
    pub fn describe(&mut self, ids: &[u32]) -> Vec<CgWindow> {
        self.read(|r| r.described += 1);
        self.spend(self.costs.list / 4.0);
        ids.iter().filter_map(|id| self.windows.get(id)).map(|w| self.listed(w)).collect()
    }

    /// The frontmost on-screen window of an app on Desktop `desktop`.
    fn front_window_on(&self, desktop: u64) -> Option<u32> {
        self.z.iter().copied().find(|id| self.windows.get(id).is_some_and(|w| w.layer == 0 && !w.minimized && w.spaces.contains(&desktop)))
    }

    // ----- Accessibility ---------------------------------------------------------------------

    fn app_of(&self, el: El) -> Option<i32> {
        match el {
            El::System => None,
            El::App(pid) => Some(pid),
            El::Window(id) => self.windows.get(&id).map(|w| w.pid),
            El::DockItem(_) => Some(self.dock.pid),
        }
    }

    /// One Accessibility call to `el`'s app: its cost on the clock, or the timeout's and
    /// `CannotComplete` when the app answers later than the messaging timeout; an element
    /// whose window or app is gone is invalid.
    fn ask(&mut self, el: El) -> AxResult<()> {
        self.read(|r| r.ax += 1);
        let pid = match el {
            El::Window(id) if !self.windows.contains_key(&id) => return Err(AxError::INVALID_ELEMENT),
            _ => self.app_of(el),
        };
        let Some(app) = pid.and_then(|p| self.apps.get(&p)) else {
            self.spend(self.costs.ax);
            return if pid.is_some() && pid != Some(self.dock.pid) { Err(AxError::INVALID_ELEMENT) } else { Ok(()) };
        };
        if app.gone {
            return Err(AxError::INVALID_ELEMENT);
        }
        // An app waking for its activation answers once awake.
        let wakes = app.busy_until.map_or(0.0, |t| t.saturating_duration_since(clock::now()).as_secs_f64() * 1000.0);
        let ms = wakes + app.answers_ms.unwrap_or(self.costs.ax) * self.load;
        let timeout = if app.timeout > 0.0 { f64::from(app.timeout) * 1000.0 } else { 250.0 };
        if ms > timeout {
            clock::test::advance(Duration::from_secs_f64(timeout / 1000.0));
            return Err(AxError::CANNOT_COMPLETE);
        }
        clock::test::advance(Duration::from_secs_f64(ms / 1000.0));
        Ok(())
    }

    /// `AXUIElementSetMessagingTimeout`.
    pub fn ax_timeout(&mut self, el: El, seconds: f32) {
        if let Some(a) = self.app_of(el).and_then(|p| self.apps.get_mut(&p)) {
            a.timeout = seconds;
        }
    }

    /// The pid behind an element (no message sent).
    pub fn ax_pid(&self, el: El) -> AxResult<i32> {
        self.app_of(el).ok_or(AxError::INVALID_ELEMENT)
    }

    /// The window id behind an element.
    pub fn ax_window_id(&self, el: El) -> AxResult<u32> {
        match el {
            El::Window(id) if self.windows.contains_key(&id) => Ok(id),
            El::Window(_) => Err(AxError::INVALID_ELEMENT),
            _ => Err(AxError::NO_VALUE),
        }
    }

    /// An attribute read.
    pub fn ax_get(&mut self, el: El, name: &str) -> AxResult<Val> {
        self.read(|r| r.ax_reads += 1);
        self.ask(el)?;
        match el {
            El::System => match name {
                names::FOCUSED_APPLICATION => self.front.map(|p| Val::El(El::App(p))).ok_or(AxError::NO_VALUE),
                _ => Err(AxError::ATTRIBUTE_UNSUPPORTED),
            },
            El::App(pid) => {
                let app = self.apps.get(&pid).ok_or(AxError::INVALID_ELEMENT)?;
                match name {
                    names::ROLE => Ok(Val::Str("AXApplication".into())),
                    names::TITLE => Ok(Val::Str(app.name.clone())),
                    names::FRONTMOST => Ok(Val::Bool(self.front == Some(pid))),
                    names::HIDDEN => Ok(Val::Bool(app.hidden)),
                    names::ENHANCED_USER_INTERFACE => Ok(Val::Bool(app.enhanced)),
                    names::FOCUSED_WINDOW | names::MAIN_WINDOW => app.focused.filter(|w| self.windows.contains_key(w)).map(|w| Val::El(El::Window(w))).ok_or(AxError::NO_VALUE),
                    _ => Err(AxError::ATTRIBUTE_UNSUPPORTED),
                }
            }
            El::Window(id) => {
                let w = self.windows.get(&id).ok_or(AxError::INVALID_ELEMENT)?;
                match name {
                    names::ROLE => Ok(Val::Str(names::ROLE_WINDOW.into())),
                    names::SUBROLE => Ok(Val::Str(w.subrole.clone())),
                    names::TITLE => Ok(Val::Str(w.title.clone())),
                    names::MINIMIZED => Ok(Val::Bool(w.minimized)),
                    names::FULLSCREEN => Ok(Val::Bool(w.fullscreen)),
                    names::MAIN => Ok(Val::Bool(self.apps.get(&w.pid).is_some_and(|a| a.focused == Some(id)))),
                    _ => Err(AxError::ATTRIBUTE_UNSUPPORTED),
                }
            }
            El::DockItem(i) => match name {
                names::ROLE => Ok(Val::Str(names::ROLE_DOCK_ITEM.into())),
                names::SUBROLE => Ok(Val::Str(names::SUBROLE_APPLICATION_DOCK_ITEM.into())),
                names::URL => self.dock.items.get(i).map(|(p, _)| Val::Str(p.clone())).ok_or(AxError::NO_VALUE),
                _ => Err(AxError::ATTRIBUTE_UNSUPPORTED),
            },
        }
    }

    /// A flag set.
    pub fn ax_set_bool(&mut self, el: El, name: &str, value: bool) -> AxResult<()> {
        self.ask(el)?;
        match (el, name) {
            (El::Window(id), names::MAIN) => {
                self.call(Call::Main(id));
                if value {
                    self.make_key(id, delays::FOCUS);
                    self.follow(id);
                }
                Ok(())
            }
            (El::Window(id), names::MINIMIZED) => {
                self.call(Call::Minimized(id, value));
                self.set_minimized(id, value);
                Ok(())
            }
            (El::App(pid), names::FRONTMOST) => {
                self.call(Call::Frontmost(pid));
                if value && self.front != Some(pid) {
                    self.activate(pid, false);
                }
                Ok(())
            }
            (El::App(pid), names::ENHANCED_USER_INTERFACE) => {
                if let Some(a) = self.apps.get_mut(&pid) {
                    a.enhanced = value;
                }
                Ok(())
            }
            _ => Err(AxError::ATTRIBUTE_UNSUPPORTED),
        }
    }

    /// `AXPosition`.
    pub fn ax_position(&mut self, el: El) -> AxResult<Point> {
        self.read(|r| r.ax_reads += 1);
        self.ask(el)?;
        match el {
            El::Window(id) => self.windows.get(&id).map(|w| w.frame.origin()).ok_or(AxError::INVALID_ELEMENT),
            El::DockItem(i) => self.dock.items.get(i).map(|(_, f)| f.origin()).ok_or(AxError::NO_VALUE),
            _ => Err(AxError::ATTRIBUTE_UNSUPPORTED),
        }
    }

    /// `AXSize`.
    pub fn ax_size(&mut self, el: El) -> AxResult<Size> {
        self.read(|r| r.ax_reads += 1);
        self.ask(el)?;
        match el {
            El::Window(id) => self.windows.get(&id).map(|w| w.frame.size()).ok_or(AxError::INVALID_ELEMENT),
            El::DockItem(i) => self.dock.items.get(i).map(|(_, f)| f.size()).ok_or(AxError::NO_VALUE),
            _ => Err(AxError::ATTRIBUTE_UNSUPPORTED),
        }
    }

    /// `AXPosition` set: the window goes where macOS leaves it (its title bar kept above the
    /// visible frame's bottom, `engine/corner/park.rs`), and its app says it moved.
    pub fn ax_set_position(&mut self, el: El, p: Point) -> AxResult<()> {
        self.ask(el)?;
        let El::Window(id) = el else { return Err(AxError::ATTRIBUTE_UNSUPPORTED) };
        let size = self.windows.get(&id).ok_or(AxError::INVALID_ELEMENT)?.frame.size();
        self.place(id, Rect::from_parts(p, size));
        Ok(())
    }

    /// `AXSize` set.
    pub fn ax_set_size(&mut self, el: El, s: Size) -> AxResult<()> {
        self.ask(el)?;
        let El::Window(id) = el else { return Err(AxError::ATTRIBUTE_UNSUPPORTED) };
        let origin = self.windows.get(&id).ok_or(AxError::INVALID_ELEMENT)?.frame.origin();
        self.place(id, Rect::from_parts(origin, s));
        Ok(())
    }

    /// Window `id` asked to sit at `frame`: where macOS leaves it, with its move notice.
    fn place(&mut self, id: u32, frame: Rect) {
        // The screen the frame is asked on (its left edge; the main one when on none): the
        // title bar is kept on that screen, and a window on a Desktop that comes to another
        // screen is on the Desktop that screen shows (macOS with "Displays have separate
        // Spaces"; not measured here).
        let screen = self.screens.iter().position(|s| frame.x >= s.display.frame.x && frame.x < s.display.frame.max_x()).unwrap_or(0);
        let visible = self.screens[screen].display.visible;
        let (theirs, shown) = (self.screens[screen].desktops.clone(), self.screens[screen].shown);
        let desktops: Vec<u64> = self.screens.iter().flat_map(|s| s.desktops.iter().copied()).collect();
        let late = self.lists_moves_of.get(&id).copied().or(self.lists_moves_ms).map(|ms| clock::now() + self.at_load(ms));
        let listed = self.windows.get(&id).map(|w| self.listed(w).bounds);
        let Some(w) = self.windows.get_mut(&id) else { return };
        let to = Rect::new(frame.x, frame.y.min(visible.max_y() - crate::engine::corner::park::MACOS_KEEPS_TITLE), frame.w, frame.h);
        if to == w.frame {
            return;
        }
        if let (Some(until), Some(old)) = (late, listed) {
            self.late_moves.insert(id, (until, old));
        }
        let (moved, resized) = (to.origin() != w.frame.origin(), to.size() != w.frame.size());
        let before = w.frame;
        w.frame = to;
        if w.spaces.iter().any(|s| desktops.contains(s)) && !w.spaces.iter().any(|s| theirs.contains(s)) {
            w.spaces.retain(|s| !desktops.contains(s));
            w.spaces.push(shown);
        }
        let pid = w.pid;
        self.call(Call::Frame(id, to));
        if moved {
            self.post(delays::MOVED, Notice::Ax { pid, el: El::Window(id), name: n::WINDOW_MOVED });
        }
        if resized {
            self.post(delays::MOVED, Notice::Ax { pid, el: El::Window(id), name: n::WINDOW_RESIZED });
        }
        if let Some(back) = self.apps.get(&pid).and_then(|a| a.moves_back).filter(|b| b.times != Some(0)) {
            let own = *self.own_frames.entry(id).or_insert(before);
            if to != own {
                let due = clock::now() + self.at_load(back.after_ms);
                self.at(due, move |d| d.app_moves_back(id));
            }
        }
    }

    /// An app that moves its windows back ([`App::moves_back`]) puts window `id` where it
    /// had it, and says it moved; once for each of its times.
    fn app_moves_back(&mut self, id: u32) {
        let Some(own) = self.own_frames.get(&id).copied() else { return };
        let Some(w) = self.windows.get(&id).filter(|w| !w.minimized && w.frame != own) else { return };
        let pid = w.pid;
        let Some(back) = self.apps.get_mut(&pid).and_then(|a| a.moves_back.as_mut()) else { return };
        match back.times {
            Some(0) => return,
            Some(ref mut n) => *n -= 1,
            None => {}
        }
        if let Some(w) = self.windows.get_mut(&id) {
            w.frame = own;
        }
        self.post(delays::MOVED, Notice::Ax { pid, el: El::Window(id), name: n::WINDOW_MOVED });
    }

    /// An action.
    pub fn ax_action(&mut self, el: El, name: &str) -> AxResult<()> {
        self.ask(el)?;
        match (el, name) {
            (El::Window(id), names::RAISE) => {
                self.call(Call::Raise(id));
                self.raised_hooks(id);
                let late = self.windows.get(&id).and_then(|w| self.apps.get(&w.pid)).and_then(|a| a.reorders_ms);
                match late {
                    Some(ms) => {
                        let due = clock::now() + self.at_load(ms);
                        self.late_raises.push((due, id));
                    }
                    None => self.raise(id),
                }
                self.follow(id);
                Ok(())
            }
            _ => Err(AxError::Api(-25206)),
        }
    }

    /// An app's `AXWindows`: its windows on a Desktop that shows, and its minimized ones
    /// (most apps list only the current Space's windows, `observe.rs`).
    pub fn ax_windows(&mut self, el: El) -> AxResult<Vec<El>> {
        self.read(|r| r.ax_reads += 1);
        self.ask(el)?;
        let El::App(pid) = el else { return Err(AxError::ATTRIBUTE_UNSUPPORTED) };
        Ok(self
            .windows
            .values()
            .filter(|w| w.pid == pid && (w.minimized || w.spaces.iter().any(|s| self.space_listed(*s))))
            .map(|w| El::Window(w.id))
            .collect())
    }

    /// The element at a point (the system-wide element's, or an app's own).
    pub fn ax_element_at(&mut self, el: El, p: Point) -> AxResult<El> {
        self.read(|r| r.ax_reads += 1);
        self.ask(el)?;
        if el == El::App(self.dock.pid) || el == El::System {
            if let Some(i) = self.dock.items.iter().position(|(_, f)| f.contains(p)) {
                return Ok(El::DockItem(i));
            }
            if el == El::App(self.dock.pid) {
                return Err(AxError::NO_VALUE);
            }
        }
        self.window_at(p).map(El::Window).ok_or(AxError::NO_VALUE)
    }

    /// The frontmost on-screen app window at `p`.
    pub fn window_at(&self, p: Point) -> Option<u32> {
        self.z.iter().copied().find(|id| self.windows.get(id).is_some_and(|w| w.layer == 0 && self.on_screen(w) && w.frame.contains(p)))
    }

    // ----- macOS's own behaviour ---------------------------------------------------------

    /// Window `id` to the front of the window order.
    pub fn raise(&mut self, id: u32) {
        self.settle_raises();
        if self.windows.contains_key(&id) {
            self.z.retain(|w| *w != id);
            self.z.insert(0, id);
        }
    }

    /// Window `id` becomes its app's key window; when that changes it, the app says so
    /// `after_ms` later (its `AXFocusedWindowChanged`).
    pub fn make_key(&mut self, id: u32, after_ms: f64) {
        let Some(pid) = self.windows.get(&id).map(|w| w.pid) else { return };
        let Some(app) = self.apps.get_mut(&pid) else { return };
        if app.focused == Some(id) {
            return;
        }
        app.focused = Some(id);
        let after_ms = app.reports_focus_ms.unwrap_or(after_ms);
        self.post(after_ms, Notice::Ax { pid, el: El::Window(id), name: n::FOCUSED_WINDOW_CHANGED });
    }

    /// The user drags window `id` to `frame` (one step of a drag: the button is down): it
    /// is there at once, and its app says it moved ([`delays::MOVED`] later).
    pub fn user_moves(&mut self, id: u32, frame: Rect) {
        let Some(w) = self.windows.get_mut(&id) else { return };
        if w.frame == frame {
            return;
        }
        w.frame = frame;
        let pid = w.pid;
        if let Some(own) = self.own_frames.get_mut(&id) {
            *own = frame;
        }
        self.post(delays::MOVED, Notice::Ax { pid, el: El::Window(id), name: n::WINDOW_MOVED });
    }

    /// An app brings its window `id` forward by itself: raised, its key window (its focus
    /// notice at once), and macOS follows it to its Desktop when the app is frontmost
    /// ([`Self::follow`]).
    pub fn app_brings_forward(&mut self, id: u32) {
        self.raise(id);
        self.make_key(id, 0.0);
        self.follow(id);
    }

    /// The frontmost app's window `id` made key or raised while it is on a Desktop that does
    /// not show: macOS slides to that Desktop (`engine/slide_hold.rs`: a window raised and
    /// focused on the Desktop being left, "and macOS slid back to it";
    /// `engine/focus_elsewhere.rs`: "the landing's raise took macOS back to Desktop 4").
    fn follow(&mut self, id: u32) {
        let Some(w) = self.windows.get(&id) else { return };
        if self.front != Some(w.pid) || w.minimized {
            return;
        }
        let Some(desktop) = self.desktop_of(id) else { return };
        let Some(screen) = self.screens.iter().position(|s| s.desktops.contains(&desktop)) else { return };
        if self.screens[screen].sliding_to.unwrap_or(self.screens[screen].shown) != desktop {
            self.slide(screen, desktop);
        }
    }

    /// The Desktop macOS goes to for an activation of app `pid`: none when the app has a
    /// window on a Desktop that shows, or no window on any Desktop (a window in a stage
    /// Space is on none); else the Desktop of its key window, else of its frontmost one.
    /// None with "switch to a Space with open windows for the application" off
    /// ([`Self::switches_spaces`]).
    fn desktop_for(&self, pid: i32) -> Option<(usize, u64)> {
        if !self.switches_spaces {
            return None;
        }
        let mine: Vec<&Win> = self.z.iter().filter_map(|id| self.windows.get(id)).filter(|w| w.pid == pid && !w.minimized && w.layer == 0).collect();
        // The Desktop a slide under way goes to counts as the one shown.
        let shows = |s: u64| self.screens.iter().any(|sc| sc.sliding_to.unwrap_or(sc.shown) == s);
        if mine.iter().any(|w| w.spaces.iter().any(|s| shows(*s))) {
            return None;
        }
        let key = self.apps.get(&pid).and_then(|a| a.focused);
        let on_desktop = |w: &&Win| self.desktop_of(w.id);
        let target = mine.iter().find(|w| Some(w.id) == key).and_then(on_desktop).or_else(|| mine.iter().find_map(on_desktop))?;
        let screen = self.screens.iter().position(|s| s.desktops.contains(&target))?;
        Some((screen, target))
    }

    /// App `pid` is activated (our `AXFrontmost`, a Dock click's release, ⌘Tab's release):
    /// it takes the activation [`App::activates_ms`] later ([`Step::Activation`]).
    /// `raise_all`: a Dock click or ⌘Tab brings every window of the app forward.
    pub fn activate(&mut self, pid: i32, raise_all: bool) {
        let Some(app) = self.apps.get(&pid) else { return };
        let own = app.activates_ms.unwrap_or(delays::ACTIVATION);
        self.post(own, Notice::Step(Step::Activation { pid, raise_all }));
    }

    /// A click on app `pid`'s Dock item, at its release: the app is activated, every window
    /// of it forward ([`Self::activate`]). An app in front already is not activated again
    /// ([`Self::dock_click_when`]); when another Desktop holds a window of it, macOS goes
    /// there, decided now from where its windows are now
    /// (the owner's logs of 10-13 and of 11-22 15:15: an active app with windows on two
    /// Desktops, every click went to the other one), and that window is its key one at the
    /// slide's end. A window in a stage Space, or a tab not selected, is on no Desktop (the
    /// owner's log of 11-23: no slide for one).
    pub fn dock_click(&mut self, pid: i32) {
        self.dock_click_when(pid, false);
    }

    /// [`Self::dock_click`]; `at_once`: the Dock activates the app now, on macOS's own clock
    /// ([`Self::at`]), not [`delays::ACTIVATION`] later behind what the app's thread is doing.
    /// An app in front already, with no window to go to elsewhere, is not activated again:
    /// NSWorkspace tells no activation of an app already active (taken as known, not
    /// measured, 12-04; until round dock-cycle, 12-09, [`Self::dock_click`] still told one,
    /// against that, and a click on the app in front then ran the activation's rules).
    /// macOS's raise of the app's windows at such a click is not modelled.
    pub fn dock_click_when(&mut self, pid: i32, at_once: bool) {
        let activate = |d: &mut Self| if at_once { d.step(Step::Activation { pid, raise_all: true }) } else { d.activate(pid, true) };
        if self.front != Some(pid) {
            return activate(self);
        }
        if self.screens.iter().any(|s| s.sliding_to.is_some()) {
            self.mid_slide += 1;
        }
        if HANDLING.with(Cell::get) {
            self.mid_handler += 1;
        }
        let shows = |s: u64| self.screens.iter().any(|sc| sc.sliding_to.unwrap_or(sc.shown) == s);
        let there = self
            .z
            .iter()
            .filter_map(|id| self.windows.get(id))
            .filter(|w| w.pid == pid && !w.minimized && w.layer == 0)
            .find_map(|w| self.desktop_of(w.id).filter(|d| !shows(*d)).map(|d| (w.id, d)));
        let Some((id, desktop)) = there else { return };
        let Some(screen) = self.screens.iter().position(|s| s.desktops.contains(&desktop)) else { return };
        self.slide(screen, desktop);
        self.raise(id);
        if let Some(a) = self.apps.get_mut(&pid) {
            a.focused = Some(id);
        }
        self.post_after(delays::SLIDE_ACTIVATES, delays::FOCUS_AFTER_ACTIVATION, Notice::Ax { pid, el: El::Window(id), name: n::FOCUSED_WINDOW_CHANGED });
    }

    /// The Desktop of `screen` slides to `to`, as measured ([`delays`]): the arriving
    /// Desktop's windows listed, the leaving one's gone ([`Self::leaving_lingers_ms`]), the
    /// Space change's notice and the listing's flip ([`Self::space_changes`]).
    pub fn slide(&mut self, screen: usize, to: u64) {
        if screen == 0 {
            self.slid.push(to);
        }
        self.screens[screen].sliding_to = Some(to);
        self.post_after(delays::SLIDE_SHOWS, 0.0, Notice::Step(Step::SlideShows { screen, to }));
        let flip = self.space_changes(screen, to, delays::SLIDE_LEAVES);
        let leaves = if self.leaving_lingers_ms > 0.0 { flip + self.leaving_lingers_ms } else { delays::SLIDE_LEAVES };
        self.post_after(leaves, 0.0, Notice::Step(Step::SlideLeaves { screen, to }));
    }

    /// A Space change of `screen` to `to` whose animation ends `ends_ms` from now: its
    /// notice is sent [`delays::SPACE_NOTICE`] after that (told as late as the load makes
    /// it), the listing's "Current Space" flips [`delays::FLIP_AFTER_NOTICE`] after the
    /// notice is sent (or at the animation's end, [`Self::flip_leads_notice`]), and the
    /// window server's own notice of the change's end comes with the flip. When the flip
    /// comes, in ms from now.
    fn space_changes(&mut self, screen: usize, to: u64, ends_ms: f64) -> f64 {
        let flip = if self.flip_leads_notice { ends_ms } else { ends_ms + delays::SPACE_NOTICE + delays::FLIP_AFTER_NOTICE };
        self.post_after(flip, 0.0, Notice::Step(Step::Flips { screen, to }));
        self.post_after(ends_ms, delays::SPACE_NOTICE, Notice::SpaceChanged);
        self.server_notice(flip + 1.0, Kind::DesktopChanged, Vec::new());
        flip
    }

    /// Window `id` goes into full screen (its green button): macOS's stand-in covers the
    /// display, the window gets a Space of its own (a new id each time, type 4) which the
    /// screen shows from [`delays::FULLSCREEN_SPACE`] on, and it says `AXFullScreen` at the
    /// animation's end ([`delays::FULLSCREEN_ENDS`]).
    pub fn enters_fullscreen(&mut self, id: u32) {
        let Some(w) = self.windows.get(&id) else { return };
        let Some(home) = self.desktop_of(id) else { return };
        let Some(screen) = self.screens.iter().position(|s| s.desktops.contains(&home)) else { return };
        let space = self.next_fullscreen;
        self.next_fullscreen += 1;
        self.before_fullscreen.insert(id, (w.frame, home));
        let (pid, frame) = (w.pid, self.screens[screen].display.frame);
        self.stand_in(pid, screen, true);
        self.post_after(delays::FULLSCREEN_SPACE, 0.0, Notice::Step(Step::FullScreenSpace { screen, id, to: space, frame, ended: None }));
        self.space_changes(screen, space, delays::FULLSCREEN_SPACE);
        self.post_after(delays::FULLSCREEN_ENDS, 0.0, Notice::Step(Step::FullScreenEnds { id, full: true }));
    }

    /// Window `id` leaves full screen: the stand-in, the screen back on the window's Desktop
    /// with the window at its old frame, its full-screen Space ended.
    pub fn leaves_fullscreen(&mut self, id: u32) {
        let Some((frame, home)) = self.before_fullscreen.remove(&id) else { return };
        let Some(w) = self.windows.get(&id) else { return };
        let Some(screen) = self.screens.iter().position(|s| s.desktops.contains(&home)) else { return };
        let (pid, ended) = (w.pid, w.spaces.first().copied());
        self.stand_in(pid, screen, true);
        self.post_after(delays::FULLSCREEN_SPACE, 0.0, Notice::Step(Step::FullScreenSpace { screen, id, to: home, frame, ended }));
        self.space_changes(screen, home, delays::FULLSCREEN_SPACE);
        self.post_after(delays::FULLSCREEN_ENDS, 0.0, Notice::Step(Step::FullScreenEnds { id, full: false }));
    }

    /// macOS's stand-in through a full-screen animation (a window of the app covering the
    /// whole display that Accessibility does not list) listed (`on`) or gone.
    fn stand_in(&mut self, pid: i32, screen: usize, on: bool) {
        self.overlays.retain(|w| w.id != STAND_IN);
        if on {
            let owner = self.apps.get(&pid).map(|a| a.name.clone()).unwrap_or_default();
            self.overlays.push(CgWindow { id: STAND_IN, pid, owner, name: None, layer: 0, bounds: self.screens[screen].display.frame, onscreen: true, alpha: 1.0 });
        }
    }

    /// The user goes to Desktop `to` of the main screen (⌃→, a swipe): the slide, and near
    /// its end the activation of that Desktop's front app when another was in front
    /// (`engine/slide_hold.rs`: 100-185 ms before the notice).
    pub fn go_to_desktop(&mut self, to: u64) {
        self.slide(0, to);
        if let Some(pid) = self.front_window_on(to).and_then(|id| self.windows.get(&id)).map(|w| w.pid)
            && self.front != Some(pid)
        {
            self.post_after(delays::SLIDE_FRONT_APP, 0.0, Notice::Step(Step::Activation { pid, raise_all: false }));
        }
    }

    /// Runs a step of the desk's own, now.
    pub fn step(&mut self, step: Step) {
        match step {
            Step::Activation { pid, raise_all } => {
                if self.apps.get(&pid).is_none_or(|a| a.gone) {
                    return;
                }
                if raise_all && self.screens.iter().any(|s| s.sliding_to.is_some()) {
                    self.mid_slide += 1;
                }
                if HANDLING.with(Cell::get) {
                    self.mid_handler += 1;
                }
                self.used.retain(|p| *p != pid);
                self.used.insert(0, pid);
                // macOS picks the Desktop now, from where the app's windows are now; the
                // notices of an activation that slides come at the slide's end.
                let slide = self.desktop_for(pid).filter(|(screen, to)| self.screens[*screen].shown != *to && self.screens[*screen].sliding_to != Some(*to));
                self.front = Some(pid);
                if let Some(ms) = self.apps.get(&pid).and_then(|a| a.wakes_ms) {
                    let until = clock::now() + self.at_load(ms);
                    if let Some(a) = self.apps.get_mut(&pid) {
                        a.busy_until = Some(until);
                    }
                }
                // (The activation itself was `ACTIVATION` late already.)
                let after = match slide {
                    Some((screen, to)) => {
                        self.slide(screen, to);
                        if self.activation_leads_slide { 0.0 } else { delays::SLIDE_ACTIVATES }
                    }
                    None => 0.0,
                };
                let there = |d: &Self, w: &Win| w.spaces.iter().any(|s| d.space_listed(*s) || d.screens.iter().any(|sc| sc.sliding_to == Some(*s)));
                let mut key = self.apps.get(&pid).and_then(|a| a.focused).filter(|w| self.windows.contains_key(w));
                let key_before = key;
                // A key window on no Desktop that shows: the app's frontmost window there is.
                if !key.and_then(|k| self.windows.get(&k)).is_some_and(|w| there(self, w))
                    && let Some(other) = self.z.iter().copied().find(|id| self.windows.get(id).is_some_and(|w| w.pid == pid && !w.minimized && there(self, w)))
                {
                    key = Some(other);
                    if let Some(a) = self.apps.get_mut(&pid) {
                        a.focused = key;
                    }
                }
                if raise_all {
                    let mine: Vec<u32> = self.z.iter().copied().filter(|id| self.windows.get(id).is_some_and(|w| w.pid == pid)).rev().collect();
                    for id in mine {
                        self.raise(id);
                    }
                }
                if let Some(key) = key {
                    self.raise(key);
                }
                let (reports, focus_first) = self.apps.get(&pid).map_or((None, false), |a| (a.reports_focus_ms, a.focus_before_activation));
                let focus_after = reports.unwrap_or(delays::FOCUS_AFTER_ACTIVATION);
                // The two queues: the focus first for an app that says so, the activation
                // notice then as late after it as the focus would have been.
                let (activated, focused) = if focus_first { (focus_after, 0.0) } else { (0.0, focus_after) };
                self.post_after(after, activated, Notice::Activated(pid));
                self.post_after(after, activated + delays::TOOK_ACTIVATION, Notice::Ax { pid, el: El::App(pid), name: n::APPLICATION_ACTIVATED });
                // Its key window the same as before, hidden in a stage Space of a Desktop that
                // does not show, and none of its windows on one that does: the app says nothing
                // of it. The owner's logs of 11-23 to 12-04, at debug: 106 activations of an
                // app whose focused window waited so, with a stage of it on the Desktop shown
                // and nothing put home; not one was followed within a second by a focus notice
                // of that window.
                let away = |d: &Self, w: &Win| w.spaces.iter().any(|s| d.made_for.get(s).is_some_and(|desk| !d.space_listed(*desk) && !d.screens.iter().any(|sc| sc.sliding_to == Some(*desk))));
                let unseen = key == key_before && key.and_then(|k| self.windows.get(&k)).is_some_and(|w| !there(self, w) && away(self, w));
                let quiet = unseen || (key == key_before && self.apps.get(&pid).is_some_and(|a| a.quiet_key));
                if let Some(key) = key.filter(|_| !quiet) {
                    self.post_after(after, focused, Notice::Ax { pid, el: El::Window(key), name: n::FOCUSED_WINDOW_CHANGED });
                }
            }
            Step::SlideShows { screen, to } => self.screens[screen].sliding_in = Some(to),
            Step::SlideLeaves { screen, to } => {
                self.screens[screen].shown = to;
                self.screens[screen].sliding_in = None;
                self.screens[screen].sliding_to = None;
            }
            Step::Flips { screen, to } => {
                if !self.listing_stuck {
                    self.screens[screen].current = to;
                }
            }
            Step::FullScreenSpace { screen, id, to, frame, ended } => {
                if let Some(w) = self.windows.get_mut(&id) {
                    w.spaces = vec![to];
                    w.frame = frame;
                    if ended.is_some() {
                        w.fullscreen = false;
                    }
                }
                let s = &mut self.screens[screen];
                match ended {
                    Some(gone) => s.fullscreen.retain(|f| *f != gone),
                    None => s.fullscreen.push(to),
                }
                s.shown = to;
                s.sliding_in = None;
                s.sliding_to = None;
            }
            Step::LetsOut { ids, to } => {
                for id in ids {
                    // Only one still in a stage Space (the app may have shown it since).
                    if self.windows.get(&id).is_some_and(|w| w.spaces.iter().any(|s| self.made_spaces.contains(s))) {
                        self.space_moves(id, to);
                    }
                }
            }
            Step::FullScreenEnds { id, full } => {
                self.overlays.retain(|w| w.id != STAND_IN);
                if let Some(w) = self.windows.get_mut(&id) {
                    w.fullscreen = full;
                }
            }
            Step::WindowShows(id) => {
                if let Some(w) = self.windows.get_mut(&id) {
                    w.ordered_in = true;
                }
            }
            Step::Overlay { owner, layer, on } => {
                self.overlays.retain(|w| !(w.owner == owner && w.layer == layer));
                if on {
                    let pid = if owner == "Dock" { self.dock.pid } else { WINDOW_MANAGER_PID };
                    let id = 20 + layer as u32;
                    self.overlays.push(CgWindow { id, pid, owner: owner.into(), name: None, layer, bounds: self.screens[0].display.frame, onscreen: true, alpha: 1.0 });
                    self.overlays.sort_by_key(|w| std::cmp::Reverse(w.layer));
                }
                if on && owner == "WindowManager" && layer == 19 && self.mission && self.mission_lays_out {
                    self.lay_out_mission();
                }
            }
            Step::Switcher(shown) => self.switcher.shown = shown,
            Step::Opens { id, pid, frame, title } => {
                self.open_window(id, pid, frame);
                if let (Some(title), Some(w)) = (title, self.windows.get_mut(&id)) {
                    w.title = title.into();
                }
            }
            Step::MissionRestores => {
                self.mission = false;
                self.mission_layout.clear();
                for (id, frame) in std::mem::take(&mut self.mission_frames) {
                    if let Some(w) = self.windows.get_mut(&id) {
                        w.frame = frame;
                    }
                }
            }
        }
    }

    /// Window `id` minimized or not, with its app's notice.
    pub fn set_minimized(&mut self, id: u32, minimized: bool) {
        let Some(w) = self.windows.get_mut(&id) else { return };
        if w.minimized == minimized {
            return;
        }
        w.minimized = minimized;
        let pid = w.pid;
        let name = if minimized { n::WINDOW_MINIATURIZED } else { n::WINDOW_DEMINIATURIZED };
        self.post(if minimized { 400.0 } else { 650.0 }, Notice::Ax { pid, el: El::Window(id), name });
    }

    /// App `pid` opens a window at `frame` on the Desktop shown: its `AXWindowCreated` now,
    /// listed on screen [`delays::WINDOW_SHOWS`] later, its app's key window.
    pub fn open_window(&mut self, id: u32, pid: i32, frame: Rect) {
        let desktop = self.screens[0].shown;
        self.add_window(id, pid, frame, desktop);
        if let Some(w) = self.windows.get_mut(&id) {
            w.ordered_in = false;
        }
        self.post(0.0, Notice::Ax { pid, el: El::Window(id), name: n::WINDOW_CREATED });
        self.post(delays::WINDOW_SHOWS, Notice::Step(Step::WindowShows(id)));
        self.post(delays::WINDOW_SHOWS + 5.0, Notice::Ax { pid, el: El::Window(id), name: n::FOCUSED_WINDOW_CHANGED });
    }

    /// App `pid` launches (`bundle`, `name`): NSWorkspace's notice [`delays::ACTIVATION`]
    /// later; it answers Accessibility once the observer's probe asked
    /// ([`delays::APP_ANSWERS`]); macOS activates it; it opens `windows` (id, frame, title)
    /// `opens_ms` after the launch, one every 200 ms.
    pub fn launch(&mut self, pid: i32, bundle: &str, name: &str, opens_ms: f64, windows: &[(u32, Rect, Option<&'static str>)]) {
        if !self.apps.contains_key(&pid) {
            self.add_app(pid, bundle, name);
        }
        if let Some(a) = self.apps.get_mut(&pid) {
            a.gone = false;
        }
        self.post(delays::ACTIVATION, Notice::Launched(pid));
        self.post(delays::ACTIVATION + 30.0, Notice::Step(Step::Activation { pid, raise_all: false }));
        for (i, (id, frame, title)) in windows.iter().enumerate() {
            self.post(opens_ms + 200.0 * i as f64, Notice::Step(Step::Opens { id: *id, pid, frame: *frame, title: *title }));
        }
    }

    /// App `pid` quits: its windows gone, NSWorkspace's notice; macOS then activates the app
    /// of the frontmost window left on the Desktop shown.
    pub fn quit(&mut self, pid: i32) {
        let mine: Vec<u32> = self.windows.values().filter(|w| w.pid == pid).map(|w| w.id).collect();
        for id in mine {
            self.windows.remove(&id);
            self.z.retain(|x| *x != id);
        }
        if let Some(a) = self.apps.get_mut(&pid) {
            a.gone = true;
        }
        self.post(0.0, Notice::Terminated(pid));
        if self.front == Some(pid) {
            self.front = None;
            let shown = self.screens[0].shown;
            if let Some(next) = self.front_window_on(shown).and_then(|id| self.windows.get(&id)).map(|w| w.pid) {
                self.activate(next, false);
            }
        }
    }

    /// Mission Control opens (`engine/overview.rs`: a `Dock` window at layer 20 and a
    /// `WindowManager` one at layer 19 over the display), the windows listed in its layout.
    pub fn mission_opens(&mut self) {
        self.post_after(delays::MISSION_SHOWS, 0.0, Notice::Step(Step::Overlay { owner: "WindowManager", layer: 19, on: true }));
        self.post_after(delays::MISSION_SHOWS, 0.0, Notice::Step(Step::Overlay { owner: "Dock", layer: 20, on: true }));
        self.mission = true;
        self.server_notice(delays::SERVER_MISSION_OPENS, Kind::Overview, Vec::new());
        if self.dock_tells_mission {
            self.post_after(delays::MISSION_SHOWS, 0.0, Notice::Switcher("AXCreated"));
        }
    }

    /// Mission Control's layout ([`Self::mission_lays_out`]): every window of the main
    /// screen's Desktop shown that is listed on screen, front to back, in a row across the
    /// top at two fifths of its size.
    fn lay_out_mission(&mut self) {
        let display = self.screens[0].display.frame;
        let shown = self.screens[0].shown;
        let ids: Vec<u32> = self.z.iter().copied().filter(|id| self.windows.get(id).is_some_and(|w| w.layer == 0 && self.on_screen(w) && w.spaces.contains(&shown))).collect();
        let mut x = display.x + 80.0;
        for id in ids {
            let frame = self.windows[&id].frame;
            let (w, h) = (frame.w * 0.4, frame.h * 0.4);
            self.mission_layout.insert(id, Rect::new(x, display.y + 140.0, w, h));
            x += w + 40.0;
        }
    }

    /// The window server's notice of `kind` naming `members` (window, Space), `ms` from now
    /// (the machine's time), when it tells the app ([`Self::server_notices`]).
    pub fn server_notice(&mut self, ms: f64, kind: Kind, members: Vec<(u32, u64)>) {
        if self.server_notices {
            let count = u32::try_from(members.len().max(1)).unwrap_or(u32::MAX);
            let burst = Burst { kind, at: clock::now(), count, windows: Vec::new(), members, unnamed: 0, ours: 0 };
            self.post_after(ms, 0.0, Notice::Server(burst));
        }
    }

    /// Something other than the app (macOS, its app ordering it out and in) puts window `id`
    /// into Space `to`, out of the others: listed there from now on, on screen when `to` is a
    /// Desktop shown; the window server's notices follow ([`delays::SERVER_MEMBERSHIP`]).
    pub fn space_moves(&mut self, id: u32, to: u64) {
        let Some(w) = self.windows.get_mut(&id) else { return };
        let from = std::mem::replace(&mut w.spaces, vec![to]);
        let out: Vec<(u32, u64)> = from.into_iter().filter(|s| *s != to).map(|s| (id, s)).collect();
        self.server_notice(delays::SERVER_MEMBERSHIP, Kind::TakenOut, out);
        self.server_notice(delays::SERVER_MEMBERSHIP, Kind::Added, vec![(id, to)]);
    }

    /// The user drops window `id`, dragged in Mission Control, onto Desktop `to` in its bar:
    /// the window server puts it on that Desktop, out of every other Space, at the frame its
    /// app has it at (a window put home for Mission Control: its park); Mission Control's
    /// layout of the Desktop shown no longer has it ([`Self::space_moves`]).
    pub fn mission_drags_to_desktop(&mut self, id: u32, to: u64) {
        self.mission_layout.remove(&id);
        self.space_moves(id, to);
    }

    /// The Desktop Space `space` stands for: itself when it is a Desktop, the Desktop a stage
    /// Space the app made was made from, else `None`.
    pub fn desktop_for_space(&self, space: u64) -> Option<u64> {
        if self.is_desktop(space) { Some(space) } else { self.made_for.get(&space).copied() }
    }

    /// Mission Control closes: WindowManager's window first, the windows back in place and
    /// the Dock's cover gone ~0.5 s after ([`delays::MISSION_DOCK_GOES`]).
    pub fn mission_closes(&mut self) {
        self.server_notice(delays::SERVER_MISSION_CLOSES, Kind::Overview, Vec::new());
        self.post_after(delays::MISSION_WM_GOES, 0.0, Notice::Step(Step::Overlay { owner: "WindowManager", layer: 19, on: false }));
        self.post_after(delays::MISSION_DOCK_GOES - 10.0, 0.0, Notice::Step(Step::MissionRestores));
        self.post_after(delays::MISSION_DOCK_GOES, 0.0, Notice::Step(Step::Overlay { owner: "Dock", layer: 20, on: false }));
    }

    /// ⌘Tab's first Tab: the switcher selects the app used before the one in front (`order`:
    /// the apps, the one in front first); its list shows [`delays::SWITCHER_SHOWS`] later,
    /// with the Dock's notice.
    pub fn switcher_opens(&mut self, order: Vec<i32>) {
        self.switcher = Switcher { shown: false, pids: order, selected: 1 };
        self.post(delays::SWITCHER_SHOWS, Notice::Step(Step::Switcher(true)));
        self.post(delays::SWITCHER_SHOWS, Notice::Switcher("AXCreated"));
    }

    /// macOS is about to pick a Desktop for a click or ⌘'s release, on its own clock: counted
    /// in [`Self::mid_handler`] when a key or a press already made, the Dock's notice of
    /// its switcher's selection (the pointer moved it; the notice comes 1 ms later, times the
    /// load), or the notice of a Desktop slide already over (19 ms after its end, times the
    /// load) has not been handed to the app yet.
    pub fn told_late(&mut self) {
        let now = clock::now();
        let slid = self.screens.iter().all(|s| s.sliding_to.is_none());
        let waits = |q: &Queued| match q.notice {
            Notice::Input(_) | Notice::Mission(_) => q.due <= now,
            Notice::Switcher(name) => name == "AXSelectedChildrenChanged",
            Notice::SpaceChanged => slid,
            _ => false,
        };
        if self.queue.iter().any(waits) {
            self.mid_handler += 1;
        }
    }

    /// The running apps as ⌘Tab's switcher lists them: the app in front, then the others as
    /// last activated on this desk ([`Self::used`]), then those never activated on it, by pid
    /// (`engine/switcher.rs`: "the switcher lists the running apps most recently used first").
    pub fn switcher_order(&self) -> Vec<i32> {
        let runs = |p: &i32| self.apps.get(p).is_some_and(|a| !a.gone);
        let mut order: Vec<i32> = self.front.into_iter().filter(runs).collect();
        order.extend(self.used.iter().copied().filter(|p| runs(p) && Some(*p) != self.front));
        let rest: Vec<i32> = self.apps.keys().copied().filter(|p| runs(p) && !order.contains(p)).collect();
        order.extend(rest);
        order
    }

    /// Another Tab with the switcher up: its selection moves on one; once its list shows, the
    /// Dock says so (`AXSelectedChildrenChanged`, observed live 11-15:
    /// `controller/switcher.rs`, `NOTICES`).
    pub fn switcher_steps(&mut self) {
        if self.switcher.pids.is_empty() {
            return;
        }
        self.switcher.selected = (self.switcher.selected + 1) % self.switcher.pids.len();
        if self.switcher.shown {
            self.post(1.0, Notice::Switcher("AXSelectedChildrenChanged"));
        }
    }

    /// The pointer over app `pid`'s icon with the switcher's list shown (⌘ held): the
    /// selection moves there with no key, the Dock's notice alone saying so (round
    /// cmdtab-mouse-pick, live 11-18; the owner's log of 12-04: the keys' steps stay 1 while
    /// the Dock's notices name three apps in turn). Nothing while the list does not show.
    pub fn switcher_hovers(&mut self, pid: i32) {
        let Some(at) = self.switcher.pids.iter().position(|p| *p == pid) else { return };
        if !self.switcher.shown || self.switcher.selected == at {
            return;
        }
        self.switcher.selected = at;
        self.post(1.0, Notice::Switcher("AXSelectedChildrenChanged"));
    }

    /// ⇧Tab with the switcher up: its selection moves back one, the Dock saying so as at
    /// [`Self::switcher_steps`].
    pub fn switcher_steps_back(&mut self) {
        let n = self.switcher.pids.len();
        if n == 0 {
            return;
        }
        self.switcher.selected = (self.switcher.selected + n - 1) % n;
        if self.switcher.shown {
            self.post(1.0, Notice::Switcher("AXSelectedChildrenChanged"));
        }
    }

    /// What the key tap heard while it is armed for ⌘Tab's switcher and hears: forwarded as
    /// the real tap does (`WmCommand::MissionInput`, stamped at its callback). Nothing when
    /// the tap is not armed or macOS refused it.
    pub fn tap_forwards(&mut self, heard: super::mission_key_tap::Heard) {
        if self.tap_hears && self.tap_switcher {
            self.post(0.0, Notice::Mission(heard));
        }
    }

    /// The switcher closes: its list, when it showed, goes 1 ms later (`engine/switcher.rs`;
    /// "a quicker ⌘Tab never shows it", `controller/switcher.rs`); with `activates`
    /// (⌘ let go, not Escape) macOS activates the app selected.
    pub fn switcher_closes(&mut self, activates: bool) {
        // Closed before the Dock built its list (a quick ⌘Tab, or a slow Dock): no list ever
        // shows, and none goes.
        self.queue.retain(|q| !matches!(q.notice, Notice::Step(Step::Switcher(true)) | Notice::Switcher("AXCreated")));
        if self.switcher.shown {
            self.post(1.0, Notice::Step(Step::Switcher(false)));
            self.post(1.0, Notice::Switcher("AXUIElementDestroyed"));
        }
        if activates && let Some(pid) = self.switcher.pids.get(self.switcher.selected).copied() {
            self.activate(pid, true);
        }
    }

    // ----- the person -----------------------------------------------------------------------

    /// A press of the left button at `p`, in another app's window or on the desktop: the
    /// input monitor hears it; macOS activates the app of the window under it and makes that
    /// window its key window (the bench's `press`; [`Self::at`] plays it at a time of its own).
    pub fn press(&mut self, p: Point) {
        self.pointer = p;
        let event = self.input(InputKind::MouseDown, None);
        self.post(0.0, Notice::Input(event));
        self.tap_forwards(super::mission_key_tap::Heard::Click);
        // The wallpaper: macOS hands the desktop to Finder (`engine/desktop_echo.rs`).
        if self.window_at(p).is_none() && !self.dock.bar.contains(p) {
            self.post(self.finder_after_wallpaper, Notice::Step(Step::Activation { pid: FINDER_PID, raise_all: false }));
        }
        let Some(id) = self.window_at(p) else { return };
        let pid = self.windows[&id].pid;
        self.raise(id);
        self.make_key(id, delays::FOCUS);
        if self.front != Some(pid) {
            self.activate(pid, false);
        }
    }

    /// The left button let go where the pointer is.
    pub fn release(&mut self) {
        let event = self.input(InputKind::MouseUp, None);
        self.post(0.0, Notice::Input(event));
    }

    // ----- input state ----------------------------------------------------------------------

    /// An input event of kind `kind` at the pointer, heard now, with the modifiers held.
    pub fn input(&mut self, kind: InputKind, key: Option<u16>) -> InputEvent {
        let now = clock::now();
        match kind {
            InputKind::MouseDown | InputKind::OtherMouseDown => {
                self.left_down |= kind == InputKind::MouseDown;
                self.last_click = Some(now);
                self.last_press = Some(now);
            }
            InputKind::MouseUp => self.left_down = false,
            InputKind::KeyDown => self.last_press = Some(now),
            InputKind::CommandKey => {}
        }
        InputEvent {
            kind,
            at: self.pointer,
            shift: self.shift,
            cmd: self.cmd,
            other_modifiers: false,
            control: false,
            option: false,
            clicks: i64::from(key.is_none()),
            key,
            stamp: now.saturating_duration_since(self.started).as_secs_f64() + 1000.0,
            heard: now,
        }
    }

    /// Since the last press of a mouse button (`click`) or of a button or a key.
    pub fn since_press(&self, click: bool) -> Duration {
        let at = if click { self.last_click } else { self.last_press };
        at.map_or(Duration::from_secs(3600), |t| clock::now().saturating_duration_since(t))
    }

    // ----- the strip ------------------------------------------------------------------------

    /// A snapshot presented.
    pub fn present(&mut self, snapshot: StripSnapshot) {
        let transition = snapshot.transition.as_ref().map(|t| t.id);
        if let Some(id) = transition
            && !self.strip.presented.contains_key(&id)
        {
            self.strip.presented.insert(id, clock::now());
            self.strip.transitions += 1;
        }
        self.call(Call::Present(transition));
        self.strip.count += 1;
        self.strip.last = Some(snapshot);
    }

    /// The WM thread waits for the strip's pictures of transition `id`: they cover the
    /// windows [`Strip::covers_ms`] after it was presented (the thread waits that out), or
    /// not within `timeout` (nothing covered, as `strip_model::wait_cover` answers then).
    /// The unveil follows at `unveil` after the answer.
    pub fn wait_cover(&mut self, id: u64, timeout: Duration) -> Cover {
        let unveil = self.unveil_after;
        let Some(presented) = self.strip.presented.get(&id).copied() else { return Cover::default() };
        let ready = presented + self.at_load(self.strip.covers_ms);
        let now = clock::now();
        if !self.strip.draws || ready > now + timeout {
            clock::test::advance(timeout);
            self.strip.uncovered += 1;
            return Cover::default();
        }
        clock::test::advance(ready.saturating_duration_since(now));
        self.strip.covered += 1;
        if self.strip.answered.insert(id) {
            self.post_at(clock::now() + unveil, Notice::Strip(StripEvent::Unveil { id }));
        }
        Cover { outgoing: true, incoming: true }
    }

    /// Pictures of windows `ids` taken at a switch, waited for `max` at most: how long it
    /// took, in ms. Each reaches the strip ([`Self::pictured`]).
    pub fn take_shots(&mut self, ids: &[u32], max: Duration) -> u64 {
        if ids.is_empty() {
            return 0;
        }
        self.call(Call::Shots(ids.to_vec()));
        let took = self.at_load(self.shot_ms).min(max);
        clock::test::advance(took);
        self.pictured(ids);
        took.as_millis() as u64
    }

    /// Pictures of windows `ids` asked for when a switch is likely
    /// (`switch_shots::take_ahead`): nothing waits; they reach the strip [`Self::shot_ms`]
    /// later (at the desk's load), on macOS's own clock.
    pub fn take_ahead(&mut self, ids: &[u32]) {
        if ids.is_empty() {
            return;
        }
        self.call(Call::Ahead(ids.to_vec()));
        let due = clock::now() + self.at_load(self.shot_ms);
        let ids = ids.to_vec();
        self.at(due, move |d| d.pictured(&ids));
    }

    /// A switch's cover of the park corner handed to the strip ahead of transition `id`
    /// (`strip_model::cover_corner_ahead`).
    pub fn corner_ahead(&mut self, id: u64) {
        self.call(Call::Corner(id));
    }

    /// Full-size pictures of windows `ids` reached the strip now: a switch's own, or the
    /// strip's (the pointer on a card or pressing it, the app switcher opened:
    /// `ui::strip_motion`'s `prefetch`, which the bench does not run).
    pub fn pictured(&mut self, ids: &[u32]) {
        let now = clock::now();
        self.strip.pictured.extend(ids.iter().map(|id| (*id, now)));
    }

    /// How long ago a full-size picture of window `id` reached the strip
    /// (`strip_model::snapshot_age`).
    pub fn shot_age(&self, id: u32) -> Option<Duration> {
        self.strip.pictured.get(&id).map(|at| clock::now().saturating_duration_since(*at))
    }

    /// The observer started a probe of app `pid`: the app answers [`delays::APP_ANSWERS`]
    /// later (an app marked gone never does).
    pub fn probe_started(&mut self, pid: i32, id: u64, retry: crate::engine::observe_retry::Retry) {
        self.probes.insert(pid, (id, retry));
        if self.apps.get(&pid).is_some_and(|a| !a.gone) {
            self.post(delays::APP_ANSWERS, Notice::Answers(pid));
        }
    }

    // ----- SkyLight ----------------------------------------------------------------------

    /// `SLSCopyManagedDisplaySpaces`.
    pub fn sky_displays(&self) -> Vec<super::spaces::ffi::ScreenDesks> {
        self.read(|r| r.spaces += 1);
        self.screens
            .iter()
            .map(|s| super::spaces::ffi::ScreenDesks {
                screen: s.uuid.clone(),
                current: if self.listing_unreadable { 0 } else { s.current },
                current_kind: if s.desktops.contains(&s.current) { 0 } else { 4 },
                desks: s.desktops.iter().map(|d| crate::engine::model::desks::Desk { id: *d, uuid: format!("DESK-{d}") }).collect(),
                others: s.fullscreen.iter().map(|f| (*f, 4)).collect(),
            })
            .collect()
    }

    #[cfg(feature = "probes")]
    /// `SLSCopySpaces`: the Desktops, and with the orphans' bit the Spaces the app made.
    pub fn sky_all_spaces(&self, mask: i32) -> Vec<u64> {
        let mut out: Vec<u64> = self.screens.iter().flat_map(|s| s.desktops.iter().copied()).collect();
        if mask & 0x8 != 0 {
            out.extend(self.made_spaces.iter().copied());
        }
        out
    }

    /// `SLSCopySpacesForWindows`.
    pub fn sky_spaces_of(&self, ids: &[u32]) -> Vec<u64> {
        self.read(|r| r.spaces += 1);
        let mut out = Vec::new();
        for id in ids {
            for s in self.windows.get(id).map(|w| w.spaces.as_slice()).unwrap_or_default() {
                if !out.contains(s) {
                    out.push(*s);
                }
            }
        }
        out
    }

    /// `SLSSpaceCreate`.
    pub fn sky_create(&mut self) -> u64 {
        let id = self.next_space;
        self.next_space += 1;
        self.made_spaces.insert(id);
        id
    }

    /// `SLSSpaceDestroy`: its windows go to the Desktop shown.
    pub fn sky_destroy(&mut self, sid: u64) {
        self.made_spaces.remove(&sid);
        let shown = self.screens[0].shown;
        for w in self.windows.values_mut() {
            if w.spaces.contains(&sid) {
                w.spaces.retain(|s| *s != sid);
                if w.spaces.is_empty() {
                    w.spaces.push(shown);
                }
            }
        }
    }

    /// The bridged add: windows `ids` into Space `sid`, out of the kinds of Space `options`
    /// names (7: the Desktops; with the orphans' bit, the app's own Spaces too).
    pub fn sky_add_remove(&mut self, bridged: bool, sid: u64, ids: &[u32], options: i32) {
        // Only the bridged add moves another app's window (the spike, `spaces/ffi.rs`).
        if !bridged || !(self.made_spaces.contains(&sid) || self.is_desktop(sid)) {
            return;
        }
        self.call(Call::IntoSpace(sid, ids.to_vec()));
        let desktops: HashSet<u64> = self.screens.iter().flat_map(|s| s.desktops.iter().copied()).collect();
        for id in ids {
            let Some(w) = self.windows.get_mut(id) else { continue };
            if self.made_spaces.contains(&sid)
                && !self.made_for.contains_key(&sid)
                && let Some(from) = w.spaces.iter().copied().find(|s| desktops.contains(s))
            {
                self.made_for.insert(sid, from);
            }
            w.spaces.retain(|s| *s != sid && !((options & 0x7 != 0 && desktops.contains(s)) || (options & 0x8 != 0 && !desktops.contains(s))));
            w.spaces.push(sid);
        }
    }

    // ----- the Dock --------------------------------------------------------------------------

    /// The bundle id of the app at bundle path `path`.
    pub fn bundle_at(&self, path: &str) -> Option<String> {
        self.apps.values().find(|a| format!("/Applications/{}.app/", a.name) == path).map(|a| a.bundle.clone())
    }
}
