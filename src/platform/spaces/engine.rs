//! The Spaces engine: a hidden window sits in a window-server Space of its stage, never
//! shown, at its own frame; it is brought back by moving it onto its Desktop again. Its pure
//! half is [`crate::engine::spaces`]; the calls are [`super::ffi`]'s.
//!
//! **The map.** One Space per stage per Desktop, made when the stage's first window hides
//! there (`SLSSpaceCreate`, the classic call: the Space is this connection's, so the window
//! server ends it with the process and its windows show again by themselves, crash or kill).
//! A hidden window's Desktop is read from the window server as it hides (the Space it is on
//! then), never assumed, and that is where a show puts it back: a window hidden on a Desktop
//! that is not shown goes back to that Desktop.
//!
//! **Hide** is the bridged add into the stage's Space (the only call that moves another
//! app's window), which takes the window off its Desktop. **Show** is the same add into the
//! Desktop, told to take the window out of every kind of Space: the call's last argument is
//! a mask of the kinds it removes from, and with the hide's own (7, the Desktops' kinds) or
//! with the bridged move, the window shows on its Desktop but stays listed in the stage
//! Space too (measured, 11-14). Then the frame through Accessibility. The stage Space itself
//! is never shown (a shown unmanaged Space shows on every Desktop).
//!
//! **Read back.** No return code means anything, so after every hide and show the window's
//! Spaces are read (`SLSCopySpacesForWindows`); a window not where the call put it is logged
//! and counted ([`SpacesEngine::status`]), a show that left it hidden is owed and tried
//! again ([`SpacesEngine::retry_owed`]).
//!
//! **Threads.** The state is behind one lock, never held across a window-server call: the
//! WM thread hides and shows; a bring-back from any other thread ([`SpacesEngine::sweep`])
//! asks the window server which windows are in this engine's Spaces and needs the state only
//! for their Desktops.
//!
//! **Health.** A window not where a hide or a show put it is sent once more; one the retry
//! sets right is a strike, one it does not fails the engine ([`Health`]: also
//! [`crate::engine::engine_choice::STRIKES`] strikes close together). A window gone, or on
//! no Space before the call (minimized, ordered out), says nothing of the engine. Once failed,
//! [`WindowEngine::health`] says why and the controller falls back to the Corner engine.
//!
//! Chosen at launch ([`crate::platform::window_engine::choose_at_launch`]: the launch probe,
//! the config, and for now an opt-in); the Corner engine is the default.

use crate::platform::clock;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::ffi::{ALL_SPACES_MASK, Route, ScreenDesks, Sky};
use crate::engine::busy_apps::{Backoff, BusyApps, Reply};
use crate::engine::engine_choice::Health;
use crate::engine::geometry::Rect;
use crate::engine::leftovers;
use crate::engine::lend_park::{self, LendSteps, Moves, Parked};
use crate::engine::model::{Display, Model, WindowId};
use crate::engine::recovery::{Known, ParkedFile, ScanDisplays, StageSpace};
use crate::engine::spill;
use crate::engine::stage_companions::{Companions, HeldWindow, Stay};
use crate::platform::ax::{AxElement, AxError, AxResult};
use crate::platform::safety::{self, Ours, Report, ScanScope};
use crate::platform::window_engine::{Back, EngineKind, Homes, Lend, LendPark, Parks, RoundAsk, ShowHow, Stretch, StretchDone, WindowEngine};
use crate::platform::windows;

#[path = "landing.rs"]
mod landing;

#[path = "rounds.rs"]
mod rounds;

/// How long a hide or a show waits for the window server to list the window where the call
/// put it (the spike: within a millisecond or two).
const READ_BACK: Duration = Duration::from_millis(60);

/// The pause between two reads of a window's Spaces while waiting ([`READ_BACK`]).
const READ_BACK_STEP: Duration = Duration::from_micros(300);

/// How long a park's or a restore's move may hold the WM thread for an app's answer
/// (Accessibility's messaging timeout, round cmdtab-park): a quick ⌘Tab gives ~60 ms from
/// the Tab to ⌘'s release.
const PARK_AX_SECONDS: f32 = 0.1;

/// How long a park's or a restore's move waits for the window server to list the window
/// moved (the app moves it as it answers; a frame or so).
const PARK_READ_BACK: Duration = Duration::from_millis(20);

/// How long a restore's move waits for the window server to list the window at its frame
/// exactly. The window is hidden then (nothing waits on it to be seen), and a window in a
/// stage Space can be listed at its new place later than a frame (live 11-15: a take back
/// read "not restored" at the first change listed, the window at its frame a moment later).
const RESTORE_READ_BACK: Duration = Duration::from_millis(100);

/// How long a bring-back of the panic or abort paths waits for the state's lock before it
/// goes on without the sweep ([`SpacesEngine::state_free_within`]): the state is held for a
/// map edit at a time, so longer means its holder cannot let it go (the panicking thread
/// itself).
const STATE_WAIT: Duration = Duration::from_millis(100);

/// How often what this engine left in its stage Spaces is swept again once the Corner engine
/// runs instead ([`SpacesEngine::sweep_left_behind`]).
const AFTERLIFE_EVERY: Duration = Duration::from_secs(2);

/// The stage key of a window the model names no stage for (a child read before its parent).
const NO_STAGE: u64 = 0;

/// The stage key of the Space where a just-opened app's new windows wait, never shown, until
/// they are placed ([`SpacesEngine::hold_new`]).
const NEW_STAGE: u64 = u64::MAX;

/// A window this engine hid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Held {
    /// The stage Space it is in.
    space: u64,
    /// The Desktop it was on when hidden: where a show puts it back.
    home: u64,
}

/// A window parked for a lend ([`State::parked`]).
#[derive(Clone)]
struct ParkedLend {
    /// Where it parked, and the frame it had before.
    park: Parked,
    /// The element its moves go through.
    element: AxElement,
}

/// A frame a show owes a window ([`State::frames`]).
#[derive(Clone)]
struct OwedFrame {
    /// The frame the show asked, the model's.
    frame: Rect,
    /// The window's element.
    element: AxElement,
    /// Its app (read from the element, no message sent), for the busy apps' pace.
    pid: Option<i32>,
    /// When it is tried again: backing off while its app does not answer.
    backoff: Backoff,
    /// Tries in a row its element answered `kAXErrorInvalidUIElement`: at
    /// [`DEAD_ELEMENT_TRIES`] the frame is no longer owed.
    dead: u8,
}

/// Tries of an owed frame whose element is invalid (`kAXErrorInvalidUIElement`: the window
/// went away, its app let it go) before it is no longer owed. The window server may list such
/// a window for minutes, off screen: a frame owed to a window a Moonlight stream had closed
/// was tried every second for five minutes (a log, 11-18 11:33 to 11:38).
const DEAD_ELEMENT_TRIES: u8 = 3;

/// What the engine counts, for `ctl state` and the checks while running.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Counts {
    hides: u64,
    shows: u64,
    /// Hides after which the window was not in its stage's Space.
    hide_misses: u64,
    /// Shows after which the window was still in a stage Space.
    show_misses: u64,
    /// The slowest read back, in microseconds.
    read_back_max_us: u64,
    /// A just-opened app's new windows held before they showed, let out once placed, let
    /// out unplaced (not placed in time, or never shown by their app), and seen on screen
    /// before they could be held.
    new_held: u64,
    new_placed: u64,
    new_unplaced: u64,
    new_missed: u64,
    /// Windows put home for a Dock press ([`SpacesEngine::lend_window`]), and taken back
    /// into their stage Space unshown.
    lent: u64,
    taken_back: u64,
}

/// Which calls a test run makes fail (`ctl debug-engine-fail`): nothing is sent for them,
/// so their read back finds the window where it was, as when the window server refuses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FailMode {
    /// Every call is sent.
    #[default]
    Off,
    /// The next hide (with its retry).
    NextHide,
    /// The next show (with its retry).
    NextShow,
    /// The next hide or show, whichever comes first (with its retry).
    Next,
    /// The next lend's park is not asked (an app that would not move its window in time):
    /// the window is put home at its frame, in view.
    NextPark,
    /// Every bridged call from now on, the bring-backs' too (a window server that blocked
    /// the bridge mid-run); the Space calls of the classic route still go.
    All,
}

impl FailMode {
    /// The mode `word` names (`hide`, `show`, `park`, `next`, `all`, `off`).
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "next" | "" => Self::Next,
            "hide" => Self::NextHide,
            "show" => Self::NextShow,
            "park" => Self::NextPark,
            "all" => Self::All,
            "off" => Self::Off,
            _ => return None,
        })
    }
}

/// A hide, a show or a lend's park, for [`FailMode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Call {
    Hide,
    Show,
    Park,
}

#[derive(Default)]
struct State {
    /// (Desktop, stage) to the Space made for it.
    stages: BTreeMap<(u64, u64), u64>,
    /// The windows hidden, as last read back.
    held: BTreeMap<u32, Held>,
    /// The stage the model last named for a window, the frame it had then, and the Desktop
    /// the model has it on (the one bound to its Space; `None` when bound to none): the one
    /// record of a window's Desktop, taken at each hide ([`WindowEngine::hidden_at`]).
    plans: BTreeMap<u32, (u64, Rect, Option<u64>)>,
    /// Windows whose show left them in a stage Space.
    owed: BTreeSet<u32>,
    /// Windows a show brought out of their stage Space away from the frame it asked (parked
    /// for ⌘Tab's lend, or moved for a minimize's dive), where they did not take it (their
    /// app busy for that one call): the model counts them shown at that frame, so it is owed
    /// and tried again ([`SpacesEngine::retry_owed`], review A-1, B-1).
    frames: BTreeMap<u32, OwedFrame>,
    /// Windows of a just-opened app waiting in the Space for new windows, never shown yet
    /// ([`SpacesEngine::hold_new`]); each also in `held`.
    new: BTreeSet<u32>,
    counts: Counts,
    /// The checks while running.
    health: Health,
    /// The calls a test run makes fail.
    fail: FailMode,
    /// What the incoming windows' last stretches counted ([`landing`]).
    stretch: landing::StretchCounts,
    /// Windows put on their Desktop while still counted hidden ([`SpacesEngine::lend_window`]):
    /// each also in `held`, with the stage Space it goes back to.
    lent: BTreeSet<u32>,
    /// When what the engine left behind after a fallback was last swept
    /// ([`SpacesEngine::sweep_left_behind`]).
    afterlife: Option<Instant>,
    /// Windows parked for a lend whose frame is not set again yet (round cmdtab-park,
    /// [`lend_park`]): lent and parked, taken back with the restore owed, or shown with the
    /// show's frame owed. Their move notices are not the model's
    /// ([`WindowEngine::parked_lend`]); a hide, a show, a sweep or the retry of a show's frame
    /// sets the frame again.
    parked: BTreeMap<u32, ParkedLend>,
    /// Windows in a stage Space that go with a held window (an attached panel), and the
    /// let-outs that pulled a held window out ([`Companions`]).
    companions: Companions,
    /// The screen each stage Space was made on (the window server's display identifier): a
    /// screen gone, its stage Spaces are made again ([`spill`]).
    screens: BTreeMap<u64, String>,
    /// Until when hidden windows are kept on their own Desktops after a screen went
    /// ([`spill::WATCH`]), and when the tick last looked ([`spill::KEEP_EVERY`]).
    watch: Option<Instant>,
    kept_at: Option<Instant>,
    /// Stage Spaces made again that still hold a window that would not move out, or that a
    /// held window names (a lent one comes back there), with their Desktop: still this
    /// engine's (swept, let out at a quit), ended once empty.
    retired: BTreeMap<u64, u64>,
    /// While a screen gone is watched: the Desktops held windows were hidden from that the
    /// looks found unlisted, since when, and the display list they saw (a Desktop unlisted
    /// for a while with the display list still ended, [`spill::ended_desktops`]).
    unlisted: spill::Unlisted,
}

impl State {
    /// Every window is out of the stage Spaces (a bring-back that ends them): nothing is
    /// held, lent, waiting as new or owed any more, also for windows the sweep found in no
    /// stage Space (lent, minimized), whose entries would outlive the Spaces (review A-11).
    /// The Spaces to end.
    fn end_all(&mut self) -> Vec<u64> {
        self.held.clear();
        self.lent.clear();
        self.new.clear();
        self.owed.clear();
        self.companions.clear();
        self.screens.clear();
        let retired = std::mem::take(&mut self.retired).into_keys();
        std::mem::take(&mut self.stages).into_values().chain(retired).collect()
    }
}

/// One window's moves through its element ([`Moves`]): a park's or a restore's. It holds no
/// window-server connection, so Mission Control's parks run it on a thread per app
/// ([`SpacesEngine::park_round`]).
struct Mover<'a> {
    id: u32,
    element: Option<&'a AxElement>,
    /// How long a move may wait for the app's answer (seconds).
    ax_seconds: f32,
    /// What the moves took, with their read back.
    moves: Duration,
    /// A restore's move: wait for the frame exactly, up to [`RESTORE_READ_BACK`]. A park's
    /// (false) takes the first change listed (macOS clamps a park, so its frame is never exact).
    exact: bool,
}

impl<'a> Mover<'a> {
    fn park(id: u32, element: &'a AxElement, ax_seconds: f32) -> Self {
        Self { id, element: Some(element), ax_seconds, moves: Duration::ZERO, exact: false }
    }

    fn restore(id: u32, element: &'a AxElement) -> Self {
        Self { id, element: Some(element), ax_seconds: PARK_AX_SECONDS, moves: Duration::ZERO, exact: true }
    }
}

impl Moves for Mover<'_> {
    fn listed(&mut self) -> Option<Rect> {
        windows::describe(&[self.id]).first().map(|w| w.bounds)
    }

    fn move_to(&mut self, to: Rect) -> Option<Rect> {
        let element = self.element?;
        let t = clock::now();
        let before = self.listed();
        let sent = element.bounded(self.ax_seconds, |e| e.set_position(to.origin()));
        let out = match sent {
            Err(e) => {
                tracing::debug!(id = self.id, "spaces engine: a lend's move was not taken: {e}");
                None
            }
            Ok(()) => {
                let (name, cap) = if self.exact { ("RESTORE_READ_BACK", RESTORE_READ_BACK) } else { ("PARK_READ_BACK", PARK_READ_BACK) };
                let began = clock::now();
                let by = began + cap;
                loop {
                    let now = self.listed();
                    let there = now.is_some_and(|r| lend_park::at_origin(r, to));
                    let met = there || (!self.exact && now != before);
                    if met || clock::now() >= by {
                        let how = if met { crate::engine::margin::End::Met } else { crate::engine::margin::End::Cap };
                        crate::engine::margin::wait(name, clock::now().saturating_duration_since(began), cap, how);
                        break now;
                    }
                    clock::sleep(READ_BACK_STEP);
                }
            }
        };
        self.moves += clock::since(t);
        out
    }
}

/// One window's lend and take back calls ([`LendSteps`]): the window server's add and read
/// back, and the moves through the window's element.
struct Steps<'a> {
    engine: &'a SpacesEngine,
    sky: &'a Sky,
    held: Held,
    ours: &'a BTreeSet<u64>,
    mover: Mover<'a>,
}

impl Moves for Steps<'_> {
    fn listed(&mut self) -> Option<Rect> {
        self.mover.listed()
    }

    fn move_to(&mut self, to: Rect) -> Option<Rect> {
        self.mover.move_to(to)
    }
}

impl LendSteps for Steps<'_> {
    fn put_home(&mut self) -> bool {
        let (id, home) = (self.mover.id, self.held.home);
        if let Err(e) = self.sky.add_remove_from(Route::Bridged, home, &[id], ALL_SPACES_MASK) {
            tracing::warn!(id, desktop = home, "spaces engine: a window could not be put home: {e}");
            return false;
        }
        let ours = self.ours;
        let (ok, after) = self.engine.read_back(self.sky, id, |s| out_of(s, ours));
        if !ok {
            tracing::warn!(id, desktop = home, listed = ?after, "spaces engine: a window put home is still in a stage Space");
        }
        ok
    }

    fn put_back(&mut self) -> bool {
        let (id, space) = (self.mover.id, self.held.space);
        if !self.engine.blocked()
            && let Err(e) = self.sky.add_remove(Route::Bridged, space, &[id])
        {
            tracing::warn!(id, space, "spaces engine: a window put home could not be taken back: {e}");
        }
        let (ok, after) = self.engine.read_back(self.sky, id, |s| hidden_in(s, space));
        if !ok {
            tracing::warn!(id, space, listed = ?after, "spaces engine: a window put home did not go back into its stage Space");
        }
        ok
    }
}

/// The Spaces engine (see the module docs).
pub struct SpacesEngine {
    sky: OnceLock<Option<Sky>>,
    state: Mutex<State>,
    /// The incoming windows' last stretches ([`landing`]): their own lock, taken before the
    /// state's when both are.
    stretches: Mutex<BTreeMap<u32, landing::Fly>>,
    /// Set while the stretches' lock stayed busy past its bounded wait for a caller that is
    /// not a stretch's own thread ([`SpacesEngine::stretches_within`]): later callers do not
    /// wait again until it is free once more.
    stretches_busy: AtomicBool,
    /// Set once a stretch is begun in this run ([`SpacesEngine::begin_stretch`], only with
    /// the live landing on): until then the stretches are empty and no hide, show or lend
    /// takes their lock ([`SpacesEngine::any_stretch`]).
    stretch_begun: AtomicBool,
}

#[cfg(test)]
impl SpacesEngine {
    /// A fresh engine with nothing held: a fake desk's own ([`crate::platform::fake`]).
    pub(crate) fn for_test() -> Self {
        SpacesEngine { sky: OnceLock::new(), state: Mutex::new(State::default()), stretches: Mutex::new(BTreeMap::new()), stretches_busy: AtomicBool::new(false), stretch_begun: AtomicBool::new(false) }
    }
}

/// The one Spaces engine of this process: the stage Spaces belong to the process's
/// window-server connection, so there is one map of them.
pub fn shared() -> Arc<SpacesEngine> {
    // On a thread with a fake desk: that desk's own engine, over its fake SkyLight.
    #[cfg(test)]
    if let Some(engine) = crate::platform::fake::spaces_engine() {
        return engine;
    }
    static ENGINE: OnceLock<Arc<SpacesEngine>> = OnceLock::new();
    ENGINE.get_or_init(|| Arc::new(SpacesEngine { sky: OnceLock::new(), state: Mutex::new(State::default()), stretches: Mutex::new(BTreeMap::new()), stretches_busy: AtomicBool::new(false), stretch_begun: AtomicBool::new(false) })).clone()
}

/// The engine the environment asks for: `STAGE_MANAGER_ENGINE=spaces`, honoured only with
/// `STAGE_MANAGER_ONLY` set (a test run on fixture apps), as the other test switches are.
/// `None` for the default.
pub fn from_env() -> Option<EngineKind> {
    kind_from(std::env::var("STAGE_MANAGER_ONLY").ok().as_deref(), std::env::var("STAGE_MANAGER_ENGINE").ok().as_deref())
}

fn kind_from(only: Option<&str>, engine: Option<&str>) -> Option<EngineKind> {
    if only.is_none_or(|o| o.trim().is_empty()) {
        return None;
    }
    match engine?.trim() {
        "spaces" => Some(EngineKind::Spaces),
        "corner" => Some(EngineKind::Corner),
        _ => None,
    }
}

/// Those of `ids` the window server lists in a Space that is no Desktop of any display (and
/// on no Desktop): in a stage Space, whichever process made it. The window server's own word,
/// for a test's probe (`probe-windows` under the test switch).
pub fn staged(ids: &[u32]) -> HashSet<u32> {
    let Ok(sky) = Sky::open() else { return HashSet::new() };
    let (desktops, _) = SpacesEngine::desktops(&sky);
    ids.iter()
        .copied()
        .filter(|id| {
            let now = sky.spaces_of(&[*id]);
            !now.is_empty() && desktop_among(&now, &desktops, &[]).is_none()
        })
        .collect()
}

/// True when the window server lists window `id` at `frame` (within half a point).
fn listed_at(id: u32, frame: Rect) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= 0.5;
    windows::describe(&[id]).first().is_some_and(|w| near(w.bounds.x, frame.x) && near(w.bounds.y, frame.y) && near(w.bounds.w, frame.w) && near(w.bounds.h, frame.h))
}

/// True when `now` (a window's Spaces) says it is hidden in `space` and nowhere else.
fn hidden_in(now: &[u64], space: u64) -> bool {
    now == [space]
}

/// True when a window held in `h`'s stage Space is on a Space (`now`) but no longer hidden
/// there alone: something but this engine took it out (a stretch's last step, an
/// un-minimize, a Space ended under it), and it shows. A window on no Space (minimized,
/// ordered out) is not.
fn escaped(now: &[u64], h: Held) -> bool {
    !now.is_empty() && !hidden_in(now, h.space)
}

/// True when `now` (a window's Spaces) names none of `ours`: the window is out of every
/// stage Space.
fn out_of(now: &[u64], ours: &BTreeSet<u64>) -> bool {
    !now.iter().any(|s| ours.contains(s))
}

/// The Desktop among `now` (a window's Spaces), `desktops` being every Desktop of every
/// display and `shown` the ones that show: a window on several (assigned to all Desktops)
/// counts on one that shows.
fn desktop_among(now: &[u64], desktops: &BTreeSet<u64>, shown: &[u64]) -> Option<u64> {
    now.iter().copied().find(|s| shown.contains(s)).or_else(|| now.iter().copied().find(|s| desktops.contains(s)))
}

/// True when `now` (the Spaces of an app's windows) names a Desktop that is not shown,
/// `desktops` being every Desktop (and full-screen Space) of every display and `shown` the
/// ones that show: macOS, activating the app, would go there.
fn elsewhere(now: &[u64], desktops: &BTreeSet<u64>, shown: &[u64]) -> bool {
    now.iter().any(|s| desktops.contains(s) && !shown.contains(s))
}

impl SpacesEngine {
    /// True when window `id`'s app has a window macOS counts on a Desktop not shown now
    /// ([`elsewhere`]): one in a stage Space is on none, so it does not count. Unknown (no
    /// window server, the window gone): true, the safe answer for a focus.
    fn app_elsewhere(&self, id: u32) -> bool {
        let Some(sky) = self.sky() else { return true };
        let all = windows::every_window();
        let Some(pid) = all.iter().find(|w| w.id == id).map(|w| w.pid) else { return true };
        let mine: Vec<u32> = all.iter().filter(|w| w.pid == pid && w.layer == 0).map(|w| w.id).collect();
        let (desktops, shown) = Self::desktops(sky);
        elsewhere(&sky.spaces_of(&mine), &desktops, &shown)
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// True when the state's lock is free, or freed within `wait`: false when it stays held
    /// (by the thread asking too: a panic hook runs on the panicking thread, before its
    /// guards are dropped, and a blocking lock there never returns, review A-13, B-5).
    fn state_free_within(&self, wait: Duration) -> bool {
        let by = clock::now() + wait;
        loop {
            match self.state.try_lock() {
                Ok(_) | Err(std::sync::TryLockError::Poisoned(_)) => return true,
                Err(std::sync::TryLockError::WouldBlock) if clock::now() < by => std::thread::sleep(Duration::from_millis(1)),
                Err(std::sync::TryLockError::WouldBlock) => return false,
            }
        }
    }

    /// [`Self::sweep`] for the panic and abort paths: `None` without a sweep when the state
    /// stays busy past [`STATE_WAIT`]. The Spaces are classic: the window server puts their
    /// windows back once the process ends, which follows.
    fn sweep_bounded(&self, why: &str, end: bool) -> Option<Report> {
        if !self.state_free_within(STATE_WAIT) {
            tracing::error!(why, wait_ms = STATE_WAIT.as_millis() as u64, "spaces engine: the engine's state stayed busy; no sweep (the stage Spaces end with the process)");
            return None;
        }
        Some(self.sweep(why, end))
    }

    /// SkyLight's calls, opened once; `None` (said once) when it did not load.
    fn sky(&self) -> Option<&Sky> {
        self.sky
            .get_or_init(|| match Sky::open() {
                Ok(s) => {
                    let missing: Vec<&str> = s.names.iter().filter(|(_, found)| !found).map(|(n, _)| *n).collect();
                    tracing::info!(connection = s.cid, ?missing, "spaces engine: SkyLight loaded");
                    Some(s)
                }
                Err(e) => {
                    tracing::error!("spaces engine: {e}; nothing can be hidden");
                    None
                }
            })
            .as_ref()
    }

    /// Every stage Space this engine made (those made again that still hold a window too).
    fn ours(&self) -> BTreeSet<u64> {
        let st = self.state();
        st.stages.values().copied().chain(st.retired.keys().copied()).collect()
    }

    /// Each stage Space with its Desktop.
    fn homes(&self) -> BTreeMap<u64, u64> {
        let st = self.state();
        st.stages.iter().map(|((desktop, _), space)| (*space, *desktop)).chain(st.retired.iter().map(|(s, d)| (*s, *d))).collect()
    }

    /// True when the test run makes this `call` fail; a one-call mode is used up by it.
    fn failing(&self, call: Call) -> bool {
        let mut st = self.state();
        let hit = match st.fail {
            FailMode::Off => false,
            FailMode::All | FailMode::Next => call != Call::Park,
            FailMode::NextHide => call == Call::Hide,
            FailMode::NextShow => call == Call::Show,
            FailMode::NextPark => call == Call::Park,
        };
        if hit && st.fail != FailMode::All {
            st.fail = FailMode::Off;
        }
        if hit {
            tracing::warn!(call = ?call, "spaces engine: a test run makes this call fail (nothing is sent)");
        }
        hit
    }

    /// True while every bridged call fails ([`FailMode::All`]).
    fn blocked(&self) -> bool {
        self.state().fail == FailMode::All
    }

    /// The calls a test run makes fail from now on (`ctl debug-engine-fail`).
    pub fn fail_calls(&self, mode: FailMode) {
        tracing::warn!(mode = ?mode, "spaces engine: a test run makes calls fail");
        self.state().fail = mode;
    }

    /// A window not where a call put it, sent once more by `retry` (true when the read back
    /// then found it there): a strike when the retry set it right, the engine failed when it
    /// did not, nothing when the window is gone or was on no Space (`before`). True when the
    /// window ended where the call put it.
    fn missed(&self, id: u32, what: &str, before: &[u64], retry: impl FnOnce() -> bool) -> bool {
        if before.is_empty() || windows::describe(&[id]).is_empty() {
            tracing::debug!(id, what, spaces = ?before, "spaces engine: a miss of a window gone or on no Space: no strike");
            return false;
        }
        if retry() {
            let failed = self.state().health.strike(clock::now(), what);
            tracing::warn!(id, what, failed, "spaces engine: a window not where a call put it was set right by a retry (a strike)");
            return true;
        }
        let why = format!("a window not where a Space call put it after a retry ({what}, window {id})");
        let first = self.state().health.failed().is_none();
        if first {
            tracing::error!(id, what, "spaces engine: {why}; the engine has failed");
        } else {
            tracing::warn!(id, what, "spaces engine: {why} (the engine has failed already)");
        }
        self.state().health.fail(why);
        false
    }

    /// Every Desktop of every display, and the ones shown.
    fn desktops(sky: &Sky) -> (BTreeSet<u64>, Vec<u64>) {
        Self::desktops_of(&sky.displays())
    }

    /// Every Desktop of `displays` (one read of the window server's), and the ones shown.
    fn desktops_of(displays: &[ScreenDesks]) -> (BTreeSet<u64>, Vec<u64>) {
        let all = displays.iter().flat_map(ScreenDesks::every).collect();
        let shown = displays.iter().map(|d| d.current).filter(|c| *c != 0).collect();
        (all, shown)
    }

    /// The Space of `stage` on Desktop `home`, made now when there is none. Made with the
    /// state's lock let go (a window-server call), so two launch watches may make one for the
    /// same key at once: the first noted is kept and the other ended ([`Self::claim_stage`]).
    fn stage_space(&self, sky: &Sky, home: u64, stage: u64) -> Option<u64> {
        if let Some(space) = self.state().stages.get(&(home, stage)) {
            return Some(*space);
        }
        match sky.create(Route::Classic, false) {
            Ok(space) if space != 0 => {
                let (kept, lost) = self.claim_stage((home, stage), space);
                if lost {
                    let _ = sky.destroy(Route::Classic, space);
                    tracing::debug!(space, kept, desktop = home, stage, "spaces engine: a stage's Space made twice at once: the later one ended");
                } else {
                    let screen = Self::screen_of(sky, home);
                    tracing::debug!(space, desktop = home, stage, screen, "spaces engine: a Space made for a stage");
                    self.state().screens.insert(space, screen);
                }
                Some(kept)
            }
            Ok(_) => {
                tracing::warn!(desktop = home, stage, "spaces engine: the window server made no Space");
                self.state().health.fail("the window server made no Space for a stage".into());
                None
            }
            Err(e) => {
                tracing::warn!(desktop = home, stage, "spaces engine: no Space made: {e}");
                self.state().health.fail(format!("no Space made for a stage: {e}"));
                None
            }
        }
    }

    /// The screen (the window server's display identifier) listing Desktop `desktop` now;
    /// empty when none does.
    fn screen_of(sky: &Sky, desktop: u64) -> String {
        sky.displays().into_iter().find(|d| d.every().any(|id| id == desktop)).map(|d| d.screen).unwrap_or_default()
    }

    /// The Desktop shown on window `id`'s own screen, for a window whose Desktop is gone or
    /// not known: the screen its stage Space (`space`, else the one it is held in) was made
    /// on ([`State::screens`]), else the screen holding its frame (`frame`, else the window
    /// server's), else the first screen's ([`spill::shown_on_own_screen`]). Takes the state's
    /// lock: not with it held.
    pub(super) fn shown_on_own_screen(&self, sky: &Sky, id: u32, space: Option<u64>, frame: Option<Rect>) -> Option<u64> {
        let made_on = {
            let st = self.state();
            space.or_else(|| st.held.get(&id).map(|h| h.space)).and_then(|s| st.screens.get(&s).cloned())
        };
        let listing: Vec<(String, u64)> = sky.displays().into_iter().map(|d| (d.screen, d.current)).collect();
        spill::shown_on_own_screen(&listing, made_on.as_deref(), || {
            let frame = frame.or_else(|| windows::describe(&[id]).first().map(|w| w.bounds))?;
            let screens: Vec<(String, Rect)> =
                crate::platform::desktop::cg_displays().into_iter().filter_map(|(d, r)| Some((crate::platform::desktop_counts::display_uuid(d)?, r))).collect();
            spill::screen_holding(&screens, frame)
        })
    }

    /// Space `made` noted for (Desktop, stage) `key` unless another was noted meanwhile: the
    /// Space kept, and true when `made` lost (the caller ends it: a Space no map names holds
    /// windows nothing answers for, review A-3).
    fn claim_stage(&self, key: (u64, u64), made: u64) -> (u64, bool) {
        let kept = *self.state().stages.entry(key).or_insert(made);
        (kept, kept != made)
    }

    /// Reads window `id`'s Spaces until `done` says so or [`READ_BACK`] is over; whether it
    /// did, and the last read.
    fn read_back(&self, sky: &Sky, id: u32, done: impl Fn(&[u64]) -> bool) -> (bool, Vec<u64>) {
        let began = clock::now();
        loop {
            let now = sky.spaces_of(&[id]);
            if done(&now) {
                crate::engine::margin::wait("READ_BACK", clock::now().saturating_duration_since(began), READ_BACK, crate::engine::margin::End::Met);
                let us = began.elapsed().as_micros() as u64;
                let mut st = self.state();
                st.counts.read_back_max_us = st.counts.read_back_max_us.max(us);
                return (true, now);
            }
            if clock::since(began) >= READ_BACK {
                crate::engine::margin::wait("READ_BACK", clock::now().saturating_duration_since(began), READ_BACK, crate::engine::margin::End::Cap);
                return (false, now);
            }
            clock::sleep(READ_BACK_STEP);
        }
    }

    /// Window `id` into its stage's Space; true when the window server lists it there. A
    /// window flying its last stretch ([`landing`]) stops and comes out of its landing Space
    /// with every other Space.
    pub(crate) fn hide_window(&self, id: u32) -> bool {
        let ok = self.hide_window_only(id);
        if ok {
            // A window parked for a lend takes its frame again, hidden.
            self.restore_parked(id, "hidden");
        }
        ok
    }

    fn hide_window_only(&self, id: u32) -> bool {
        let (flying_guard, flying) = self.stop_stretch(id, true);
        let Some(sky) = self.sky() else { return false };
        let (stage, planned) = self.state().plans.get(&id).map_or((NO_STAGE, None), |(stage, _, desk)| (*stage, *desk));
        let was = self.state().held.get(&id).copied();
        let now = sky.spaces_of(&[id]);
        let displays = sky.displays();
        let (desktops, shown) = Self::desktops_of(&displays);
        // The Desktop the model has the window on, while the window server lists that
        // Desktop: the one record of where a window belongs ([`spill::home_for`]). Else where
        // it is now, else where it was when hidden before (a window flying its last stretch:
        // the Desktop the stretch noted), else the Desktop shown on its own screen.
        let flew_from = flying_guard.as_ref().and_then(|l| self.home_of(id, l.get(&id)));
        let from = spill::HideFrom { plan: planned.filter(|d| desktops.contains(d)), on: desktop_among(&now, &desktops, &shown), was: was.map(|h| h.home).or(flew_from) };
        let home = spill::home_for(from).or_else(|| self.shown_on_own_screen(sky, id, was.map(|h| h.space), None));
        if self.watching(clock::now()) {
            tracing::debug!(id, stage, spaces = ?now, ?shown, ?from, ?home, "display: a hide while a screen gone is watched");
        }
        let Some(home) = home else {
            tracing::warn!(id, spaces = ?now, "spaces engine: no Desktop known for a window to hide");
            self.state().counts.hide_misses += 1;
            return false;
        };
        let Some(space) = self.stage_space(sky, home, stage) else {
            self.state().counts.hide_misses += 1;
            return false;
        };
        self.state().counts.hides += 1;
        if hidden_in(&now, space) {
            let mut st = self.state();
            st.held.insert(id, Held { space, home });
            st.lent.remove(&id);
            return true;
        }
        // Off its Desktop; a window already in another stage's Space (moved between two
        // hidden stages) out of that one too.
        let ours = self.ours();
        let failing = self.failing(Call::Hide);
        let send = || {
            if failing {
                return;
            }
            let sent = if out_of(&now, &ours) && flying.is_none() {
                sky.add_remove(Route::Bridged, space, &[id])
            } else {
                sky.add_remove_from(Route::Bridged, space, &[id], ALL_SPACES_MASK)
            };
            if let Err(e) = sent {
                tracing::warn!(id, space, "spaces engine: the hide could not be sent: {e}");
            }
        };
        send();
        let (mut ok, after) = self.read_back(sky, id, |s| hidden_in(s, space));
        if !ok {
            self.state().counts.hide_misses += 1;
            tracing::warn!(id, space, desktop = home, listed = ?after, "spaces engine: a hidden window is not in its stage's Space");
            ok = self.missed(id, "a hide", &now, || {
                send();
                self.read_back(sky, id, |s| hidden_in(s, space)).0
            });
        }
        if ok {
            let mut st = self.state();
            st.held.insert(id, Held { space, home });
            st.owed.remove(&id);
            st.lent.remove(&id);
            if st.new.remove(&id) {
                st.counts.new_placed += 1;
            }
            // Hidden again: a show's frame is owed no longer.
            st.frames.remove(&id);
        }
        ok
    }

    /// Window `id` out of every stage Space, onto its Desktop; true when the window server
    /// lists it in none of them (also when it was in none). A window planned to fly its last
    /// stretch ([`landing`]) never takes over now; one flying is out of every stage Space
    /// already and lands by itself.
    pub(crate) fn show_window(&self, id: u32) -> bool {
        let ok = self.show_window_only(id);
        if ok {
            // A window parked for a lend shown at the frame it had (a show with a frame of its
            // own sets that one instead: [`WindowEngine::show`]).
            self.restore_parked(id, "shown");
        }
        ok
    }

    /// The frame of window `id`, parked for a lend, set again through its element (it is
    /// hidden, or shown now); forgotten once the window server lists it there. `why` for the
    /// log.
    fn restore_parked(&self, id: u32, why: &str) {
        let Some((parked, element)) = self.state().parked.get(&id).map(|p| (p.park, p.element.clone())) else { return };
        let mut mover = Mover::restore(id, &element);
        let restored = lend_park::restore(&mut mover, parked);
        if restored {
            self.state().parked.remove(&id);
        }
        tracing::info!(id, why, restored, park_ms = mover.moves.as_millis() as u64, "spaces engine: a window parked for a lend takes its frame again");
    }

    fn show_window_only(&self, id: u32) -> bool {
        let _ = self.stop_stretch(id, false);
        let ours = self.ours();
        let held = self.state().held.get(&id).copied();
        if held.is_none() && ours.is_empty() {
            return true;
        }
        let Some(sky) = self.sky() else { return true };
        let now = sky.spaces_of(&[id]);
        if out_of(&now, &ours) {
            let mut st = self.state();
            st.held.remove(&id);
            st.owed.remove(&id);
            st.lent.remove(&id);
            return true;
        }
        let (desktops, _) = Self::desktops(sky);
        // Its own Desktop while that still exists, else the one shown on its screen.
        let home = held.map(|h| h.home).filter(|h| desktops.contains(h)).or_else(|| self.shown_on_own_screen(sky, id, held.map(|h| h.space), None));
        let Some(home) = home else {
            tracing::warn!(id, "spaces engine: no Desktop to bring a window back to");
            self.missed_show(id);
            return false;
        };
        self.state().counts.shows += 1;
        let failing = self.failing(Call::Show);
        let send = || {
            if failing {
                return;
            }
            if let Err(e) = sky.add_remove_from(Route::Bridged, home, &[id], ALL_SPACES_MASK) {
                tracing::warn!(id, desktop = home, "spaces engine: the show could not be sent: {e}");
            }
        };
        send();
        let (mut ok, after) = self.read_back(sky, id, |s| out_of(s, &ours));
        if !ok {
            tracing::warn!(id, desktop = home, listed = ?after, "spaces engine: a shown window is still in a stage's Space; sent again");
            ok = self.missed(id, "a show", &now, || {
                send();
                self.read_back(sky, id, |s| out_of(s, &ours)).0
            });
        }
        if ok {
            let mut st = self.state();
            st.held.remove(&id);
            st.owed.remove(&id);
            st.lent.remove(&id);
            if st.new.remove(&id) {
                // A new window's show from the model's batch: placed.
                st.counts.new_placed += 1;
            }
        } else {
            tracing::warn!(id, desktop = home, "spaces engine: a shown window is still in a stage's Space after a retry");
            self.missed_show(id);
        }
        ok
    }

    fn missed_show(&self, id: u32) {
        let mut st = self.state();
        st.counts.show_misses += 1;
        st.owed.insert(id);
    }

    /// The Spaces the window server lists window `id` on now (none when SkyLight did not
    /// load).
    pub(crate) fn spaces_of(&self, id: u32) -> Vec<u64> {
        self.sky().map(|sky| sky.spaces_of(&[id])).unwrap_or_default()
    }

    /// True when this engine holds window `id` hidden (as last read back).
    pub fn holds(&self, id: u32) -> bool {
        self.state().held.contains_key(&id)
    }

    /// True when window `id` is held but put on its Desktop for a while
    /// ([`Self::lend_window`]).
    pub fn lent(&self, id: u32) -> bool {
        self.state().lent.contains(&id)
    }

    /// True when window `id` is on no Desktop for macOS: held in its stage Space (not lent),
    /// or flying its last stretch in its landing Space, until it lands (the unveil's show
    /// counts it shown before that: the owner's log of 11-15 06:42:57, a focus then let
    /// VS Code take macOS to its window on Desktop 1).
    fn off_desktop(&self, id: u32) -> bool {
        if self.in_flight(id) {
            return true;
        }
        let st = self.state();
        st.held.contains_key(&id) && !st.lent.contains(&id)
    }

    /// Window `id`, held in its stage Space, onto its own Desktop, while the engine still
    /// counts it hidden (the model does): macOS counts it on that Desktop from now on when it
    /// picks a Desktop for its app's activation (a Dock press, the owner's log of 11-15). With
    /// `park` (⌘Tab's switcher, round cmdtab-park; a Dock press, round dock-put-home) it is
    /// moved to its park frame first, while still in its stage Space ([`lend_park::lend`]):
    /// it shows at most as a sliver at the display's corner until its switch (or its take
    /// back). Without, or when the park does not take, it shows at its frame, at its old
    /// place in the window order (under the windows raised since it hid). The model's show of
    /// it later finds it out of every stage Space and sets its frame ([`WindowEngine::show`]);
    /// a hide puts it back as any hide (its frame set again); [`Self::take_back_window`] puts
    /// it back unshown. A window planned to fly its last stretch is not lent.
    pub(crate) fn lend_window(&self, id: u32, park: Option<LendPark>) -> Lend {
        if self.any_stretch() && self.stretches_within("a lend").is_none_or(|l| l.contains_key(&id)) {
            return Lend::default();
        }
        let Some(held) = self.state().held.get(&id).copied() else { return Lend::default() };
        if self.lent(id) {
            let parked = park.is_some().then(|| self.state().parked.contains_key(&id));
            return Lend { home: true, parked, park_ms: 0 };
        }
        if self.blocked() {
            return Lend::default();
        }
        let Some(sky) = self.sky() else { return Lend::default() };
        let (desktops, _) = Self::desktops(sky);
        if !desktops.contains(&held.home) {
            return Lend::default();
        }
        let ours = self.ours();
        let mut park = park.filter(|_| !self.failing(Call::Park));
        // Parked already (at its card at Mission Control's key, its restore owed): it is
        // listed there, and its frame is the one kept then.
        if let Some(p) = park.as_mut()
            && let Some(kept) = self.state().parked.get(&id).map(|x| x.park.frame)
        {
            p.ask.frame = kept;
            p.ask.kept = true;
        }
        let (ask, element, ax_seconds) = match park {
            Some(p) => (Some(p.ask), Some(p.window), p.ax_seconds.unwrap_or(PARK_AX_SECONDS)),
            None => (None, None, PARK_AX_SECONDS),
        };
        let mover = Mover { id, element: element.as_ref(), ax_seconds, moves: Duration::ZERO, exact: false };
        let mut steps = Steps { engine: self, sky, held, ours: &ours, mover };
        let done = lend_park::lend(&mut steps, ask);
        let park_ms = steps.mover.moves.as_millis() as u64;
        let mut st = self.state();
        if done.home {
            st.lent.insert(id);
            st.counts.lent += 1;
        }
        if let (Some(p), Some(e)) = (done.owed, element) {
            st.parked.insert(id, ParkedLend { park: p, element: e });
        }
        Lend { home: done.home, parked: done.parked, park_ms }
    }

    /// Window `id`, put home ([`Self::lend_window`]) and still counted hidden, back into its
    /// stage Space, then (parked for the lend) its frame set again there, unseen
    /// ([`lend_park::take_back`]). `back` false when it is not lent any more (shown or hidden
    /// since: nothing to do), or when it did not go back: then it is no longer held, so the
    /// tick's look hides it again ([`Self::hide_again`]), which also sets its frame again.
    pub(crate) fn take_back_window(&self, id: u32) -> Back {
        let (held, parked) = {
            let mut st = self.state();
            if !st.lent.remove(&id) {
                return Back::default();
            }
            (st.held.get(&id).copied(), st.parked.get(&id).map(|p| (p.park, p.element.clone())))
        };
        let Some(held) = held else { return Back::default() };
        let Some(sky) = self.sky() else { return Back::default() };
        let ours = self.ours();
        let element = parked.as_ref().map(|(_, e)| e.clone());
        let mover = Mover { id, element: element.as_ref(), ax_seconds: PARK_AX_SECONDS, moves: Duration::ZERO, exact: true };
        let mut steps = Steps { engine: self, sky, held, ours: &ours, mover };
        let done = lend_park::take_back(&mut steps, parked.map(|(p, _)| p));
        if done.moved_off {
            tracing::info!(id, "spaces engine: a window parked for a lend was moved off the park by its app");
        }
        let mut st = self.state();
        if done.back {
            st.counts.taken_back += 1;
        } else {
            st.held.remove(&id);
        }
        if done.restored == Some(true) {
            st.parked.remove(&id);
        }
        Back { back: done.back, restored: done.restored }
    }

    /// [`WindowEngine::let_go_moved`]: window `id` forgotten where it is (held, lent, owed,
    /// its plan), its park's frame set again first through its element. No Space call.
    pub(crate) fn let_go_moved_window(&self, id: u32) {
        let lent = {
            let mut st = self.state();
            let lent = st.lent.remove(&id);
            st.held.remove(&id);
            st.owed.remove(&id);
            st.new.remove(&id);
            st.plans.remove(&id);
            lent
        };
        // At its card's park or the corner: its own frame again, on the Desktop it is on now.
        self.restore_parked(id, "moved to another Desktop by the user");
        // A park that did not take back stays owed to no one: nothing moves it again.
        self.state().parked.remove(&id);
        self.lends_to_file();
        tracing::info!(id, lent, "spaces engine: a window moved to another Desktop by the user is let go where it is");
    }

    /// [`WindowEngine::to_desktop`]: window `id` onto Desktop `desk`, out of every other
    /// Space, with the call a show makes (the bridged add into the Desktop, told to take the
    /// window out of every kind of Space), and read back. A window held where new windows
    /// wait ([`Self::hold_new`]) goes from there straight to that Desktop and counts as
    /// placed; it is never on the Desktop it was opened on. On that Desktop it is no longer
    /// held, lent or owed a show. A miss says nothing of the engine's health: the caller
    /// lets the model follow the window server.
    pub(crate) fn put_on_desktop(&self, id: u32, desk: u64) -> bool {
        let _ = self.stop_stretch(id, false);
        let Some(sky) = self.sky() else { return false };
        let (desktops, _) = Self::desktops(sky);
        let before = sky.spaces_of(&[id]);
        if !desktops.contains(&desk) {
            tracing::warn!(id, desktop = desk, listed = ?before, "spaces engine: a window not taken to another Desktop: the window server lists no such Desktop");
            return false;
        }
        let was_new = self.waits_new(id);
        if !self.blocked()
            && !self.failing(Call::Show)
            && let Err(e) = sky.add_remove_from(Route::Bridged, desk, &[id], ALL_SPACES_MASK)
        {
            tracing::warn!(id, desktop = desk, "spaces engine: a window's move to another Desktop could not be sent: {e}");
        }
        let (ok, after) = self.read_back(sky, id, |s| s == [desk]);
        if ok {
            let mut st = self.state();
            st.held.remove(&id);
            st.owed.remove(&id);
            st.lent.remove(&id);
            if st.new.remove(&id) {
                st.counts.new_placed += 1;
            }
        }
        tracing::info!(id, desktop = desk, ok, held_new = was_new, before = ?before, listed = ?after, "spaces engine: a window taken to another Desktop (a move of ours across Desktops)");
        ok
    }

    /// Test only (`ctl debug-window-desktop ID DESKTOP`, a fixture's window, the caller's
    /// check): window `id` put on Desktop `desk`, out of every other Space, with the call a
    /// show makes, and read back; what a drag onto that Desktop in Mission Control's bar
    /// does. Nothing of the engine's own record changes: the app finds the move as it finds
    /// the user's.
    pub fn test_put_on_desktop(&self, id: u32, desk: u64) -> Result<Vec<u64>, String> {
        let sky = self.sky().ok_or("SkyLight did not load")?;
        let (desktops, _) = Self::desktops(sky);
        if !desktops.contains(&desk) {
            return Err(format!("{desk} is no Desktop the window server lists"));
        }
        sky.add_remove_from(Route::Bridged, desk, &[id], ALL_SPACES_MASK).map_err(|e| e.to_string())?;
        let (ok, now) = self.read_back(sky, id, |s| s == [desk]);
        if ok { Ok(now) } else { Err(format!("window {id} not on Desktop {desk} after the call: {now:?}")) }
    }

    /// The windows this engine holds hidden (as last read back).
    pub fn held(&self) -> BTreeSet<u32> {
        self.state().held.keys().copied().collect()
    }

    /// Windows `ids` out of their stage Spaces, each onto its Desktop, at the frame it has:
    /// windows the model no longer counts hidden. How many came out.
    pub fn release(&self, ids: &[u32], why: &str) -> usize {
        let held: Vec<u32> = ids.iter().copied().filter(|id| self.holds(*id)).collect();
        let back = held.iter().filter(|id| self.show_window(**id)).count();
        if !held.is_empty() {
            tracing::info!(why, windows = ?held, back, "spaces engine: windows let out of their stage Spaces");
        }
        self.state().plans.retain(|id, _| !ids.contains(id));
        back
    }

    /// True when a show owes window `id` its frame ([`State::frames`]).
    pub fn owes_frame(&self, id: u32) -> bool {
        self.state().frames.contains_key(&id)
    }

    /// Forgets the frames owed to windows `ids` (the model no longer has them).
    pub fn forget_frames(&self, ids: &[u32]) {
        self.state().frames.retain(|id, _| !ids.contains(id));
    }

    /// The shows that left a window hidden, tried again, and the frames shows owe
    /// ([`State::frames`], each at its [`Backoff`]'s pace, never while its app is in `busy`;
    /// all of them once with `force`: a quit); the windows still owed one. `busy`: the
    /// controller's apps that did not answer, which these tries add to.
    pub fn retry_owed(&self, force: bool, busy: &mut BusyApps) -> BTreeSet<u32> {
        let owed: Vec<u32> = self.state().owed.iter().copied().collect();
        for id in owed {
            if windows::describe(&[id]).is_empty() {
                // The window is gone: nothing is owed.
                let mut st = self.state();
                st.owed.remove(&id);
                st.held.remove(&id);
            } else if self.show_window(id) {
                tracing::info!(id, "spaces engine: a window owed its show is back");
            }
        }
        self.retry_frames(force, busy, clock::now(), |id| !windows::describe(&[id]).is_empty(), |f| f.element.set_frame(f.frame));
        self.owed()
    }

    /// The frames shows owe, set again through each window's element (`set`) when due
    /// ([`Backoff::due`]); forgotten once taken (a lend's park with it), or when the window is
    /// no longer `listed`.
    fn retry_frames(&self, force: bool, busy: &mut BusyApps, now: Instant, listed: impl Fn(u32) -> bool, set: impl Fn(&OwedFrame) -> AxResult<()>) {
        let due: Vec<(u32, OwedFrame)> = {
            let mut st = self.state();
            let held: BTreeSet<u32> = st.held.keys().copied().collect();
            st.frames
                .iter_mut()
                .filter_map(|(id, f)| (!held.contains(id) && f.backoff.due(f.pid, busy, force, now)).then(|| (*id, f.clone())))
                .collect()
        };
        for (id, owed) in due {
            if !listed(id) {
                let mut st = self.state();
                st.frames.remove(&id);
                st.parked.remove(&id);
                tracing::debug!(id, "spaces engine: a window owed the frame its show asked is gone: nothing is owed");
                continue;
            }
            let framed = set(&owed);
            let mut st = self.state();
            match framed {
                Ok(()) => {
                    st.frames.remove(&id);
                    st.parked.remove(&id);
                    if let Some(pid) = owed.pid {
                        busy.note(pid, Reply::No, now);
                    }
                    tracing::info!(id, "spaces engine: a window took the frame its show asked, tried again");
                }
                Err(e) => {
                    let dead = if e == AxError::INVALID_ELEMENT { owed.dead.saturating_add(1) } else { 0 };
                    if dead >= DEAD_ELEMENT_TRIES {
                        st.frames.remove(&id);
                        st.parked.remove(&id);
                        tracing::info!(id, tries = dead, "spaces engine: a window owed the frame its show asked has no live element: no longer tried ({e})");
                        continue;
                    }
                    let reply = if e == AxError::CANNOT_COMPLETE { Reply::TimedOut } else { Reply::CannotTell };
                    if let Some(f) = st.frames.get_mut(&id) {
                        f.dead = dead;
                        f.backoff.failed(owed.pid, reply, busy, now);
                    }
                    let wait_s = st.frames.get(&id).map(|f| f.backoff.wait.as_secs());
                    tracing::debug!(id, ?reply, ?wait_s, "spaces engine: a window still does not take the frame its show asked: {e}");
                }
            }
        }
    }

    /// The windows still owed a show: their show left them hidden, or brought them out
    /// away from its frame, which they did not take ([`State::frames`]).
    pub fn owed(&self) -> BTreeSet<u32> {
        let st = self.state();
        st.owed.iter().chain(st.frames.keys()).copied().collect()
    }

    /// Hides window `id` again by the tick's look: the model counts it hidden and the engine
    /// does not hold it. True when it is in its stage's Space now.
    pub fn hide_again(&self, m: &Model, id: u32) -> bool {
        let _ = self.hidden_at(m, WindowId(id));
        self.hide_window(id)
    }

    /// Forgets what is kept for windows that are gone (`alive`: the windows the window
    /// server still lists) and ends the Spaces of stages that are gone (`stage_lives`) once
    /// no window is in them. A launch's watch holds new windows from its own thread, so one
    /// held after `alive` was read is not in it: a new window is forgotten only when the
    /// window server, asked now, does not list it either (review A-12: forgotten, it showed
    /// up to the next tidy late).
    pub fn tidy(&self, alive: &HashSet<u32>, stage_lives: impl Fn(u64) -> bool) {
        let unlisted: BTreeSet<u32> = self.state().new.iter().copied().filter(|id| !alive.contains(id)).collect();
        let listed: HashSet<u32> =
            if unlisted.is_empty() { HashSet::new() } else { windows::describe(&unlisted.iter().copied().collect::<Vec<_>>()).iter().map(|w| w.id).collect() };
        let retired_empty: Vec<u64>;
        let empty: Vec<((u64, u64), u64)> = {
            let mut st = self.state();
            // New windows held since the look above are kept as they are.
            let young: BTreeSet<u32> = st.new.iter().copied().filter(|id| !unlisted.contains(id)).collect();
            let keep = |id: &u32| alive.contains(id) || listed.contains(id) || young.contains(id);
            st.held.retain(|id, _| keep(id));
            st.plans.retain(|id, _| keep(id));
            st.owed.retain(|id| keep(id));
            st.frames.retain(|id, _| keep(id));
            st.new.retain(|id| keep(id));
            let held: BTreeSet<u32> = st.held.keys().copied().collect();
            st.lent.retain(|id| held.contains(id));
            st.parked.retain(|id, _| keep(id));
            st.companions.retain(|id| alive.contains(&id) || listed.contains(&id));
            let used: BTreeSet<u64> = st.held.values().map(|h| h.space).collect();
            // Stage Spaces made again whose last window has come out since.
            let emptied: Vec<u64> = st.retired.keys().copied().filter(|s| !used.contains(s)).collect();
            for s in &emptied {
                st.retired.remove(s);
                st.screens.remove(s);
            }
            retired_empty = emptied;
            // The Space where new windows wait stays (a launch's watch may be putting a window
            // into it now); it ends with the others at a bring-back.
            st.stages
                .iter()
                .filter(|((_, stage), space)| *stage != NEW_STAGE && !used.contains(space) && !stage_lives(*stage))
                .map(|(k, s)| (*k, *s))
                .collect()
        };
        let Some(sky) = self.sky() else { return };
        for space in retired_empty {
            let _ = sky.destroy(Route::Classic, space);
            tracing::debug!(space, "spaces engine: a stage Space made again ended once empty");
        }
        for (key, space) in empty {
            let _ = sky.destroy(Route::Classic, space);
            let mut st = self.state();
            st.stages.remove(&key);
            st.screens.remove(&space);
            drop(st);
            tracing::debug!(space, desktop = key.0, stage = key.1, "spaces engine: a gone stage's Space ended");
        }
    }

    /// Every window the window server lists in one of this engine's Spaces goes back onto
    /// its Desktop (the one shown when its own is not known or gone), whatever the state
    /// says: the bring-back of quit, a stand-down, a panic. With `end`, the Spaces left
    /// empty are ended. Any thread.
    pub fn sweep(&self, why: &str, end: bool) -> Report {
        self.sweep_where(why, end, false)
    }

    /// [`Self::sweep`]; with `strays_only`, the windows this run holds hidden stay where they
    /// are: only what nothing answers for comes back (a recovery scan while the run is
    /// arranging: its rescans every 3 s brought every hidden window back for a moment, live
    /// 11-14).
    fn sweep_where(&self, why: &str, end: bool, strays_only: bool) -> Report {
        if !strays_only {
            self.end_stretches(why);
        }
        let report = self.sweep_spaces(why, end, strays_only);
        if !strays_only {
            // A window parked for a lend (on its Desktop, or back in a stage Space with its
            // frame owed) takes its frame again; the registry's restore follows at a quit.
            let parked: Vec<u32> = self.state().parked.keys().copied().collect();
            for id in parked {
                self.restore_parked(id, why);
            }
        }
        report
    }

    fn sweep_spaces(&self, why: &str, end: bool, strays_only: bool) -> Report {
        let mut report = Report::default();
        let ours = self.ours();
        if ours.is_empty() {
            return report;
        }
        let Some(sky) = self.sky() else { return report };
        let own = std::process::id() as i32;
        let (desktops, _) = Self::desktops(sky);
        let homes = self.homes();
        let blocked = self.blocked();
        let mut by_home: BTreeMap<u64, Vec<u32>> = BTreeMap::new();
        let mut in_space: BTreeMap<u32, u64> = BTreeMap::new();
        let all = windows::every_window();
        // A recovery scan while running leaves the held windows' companions with them too: let
        // out, an attached panel pulls its held window onto the Desktop ([`Companions`]).
        let held = if strays_only { self.held_windows(&all) } else { Vec::new() };
        for w in all.iter().filter(|w| w.pid != own) {
            let now = sky.spaces_of(&[w.id]);
            let Some(space) = now.iter().copied().find(|s| ours.contains(s)) else { continue };
            if strays_only {
                // Read first: the state's guard is not held into the companions' look.
                let is_held = self.state().held.contains_key(&w.id);
                if is_held || self.companion_stays(w, space, false, &held) {
                    continue;
                }
            }
            in_space.insert(w.id, space);
            report.checked += 1;
            let held_home = self.state().held.get(&w.id).map(|h| h.home);
            let home = held_home
                .or_else(|| homes.get(&space).copied())
                .filter(|h| desktops.contains(h))
                .or_else(|| self.shown_on_own_screen(sky, w.id, Some(space), Some(w.bounds)));
            match home {
                Some(home) => by_home.entry(home).or_default().push(w.id),
                None => report.failed += 1,
            }
        }
        for (home, ids) in &by_home {
            if blocked {
                tracing::warn!(why, desktop = home, "spaces engine: a test run makes the bring-back's call fail (nothing is sent)");
                continue;
            }
            if let Err(e) = sky.add_remove_from(Route::Bridged, *home, ids, ALL_SPACES_MASK) {
                tracing::warn!(why, desktop = home, "spaces engine: the bring-back could not be sent: {e}");
            }
        }
        let mut left = Vec::new();
        for id in by_home.values().flatten().copied() {
            let (ok, _) = self.read_back(sky, id, |s| out_of(s, &ours));
            let mut st = self.state();
            if ok {
                report.restored += 1;
                st.held.remove(&id);
                st.owed.remove(&id);
                st.new.remove(&id);
            } else {
                report.failed += 1;
                st.owed.insert(id);
                left.push(id);
            }
        }
        if report.checked > 0 || end {
            tracing::info!(why, hidden = report.checked, back = report.restored, left = ?left, "spaces engine: hidden windows brought back");
        }
        if end && !left.is_empty() {
            let rescued = self.end_spaces_holding(sky, why, &left, &in_space, &ours);
            report.restored += rescued.len();
            report.failed -= rescued.len();
            left.retain(|id| !rescued.contains(id));
        }
        if end && left.is_empty() {
            let spaces = self.state().end_all();
            for space in &spaces {
                let _ = sky.destroy(Route::Classic, *space);
            }
            if !spaces.is_empty() {
                tracing::info!(why, spaces = spaces.len(), "spaces engine: the stage Spaces ended");
            }
        }
        report
    }

    /// The bring-back's last resort, for windows `left` in a stage Space after the moves
    /// (a window server that refuses the bridged move): the Spaces holding them (`in_space`)
    /// are ended with the classic call, which needs no bridge (this process made them), and
    /// each window is read back out of every stage Space. The windows that came out.
    fn end_spaces_holding(&self, sky: &Sky, why: &str, left: &[u32], in_space: &BTreeMap<u32, u64>, ours: &BTreeSet<u64>) -> Vec<u32> {
        let spaces: BTreeSet<u64> = left.iter().filter_map(|id| in_space.get(id).copied()).collect();
        for space in &spaces {
            let r = sky.destroy(Route::Classic, *space);
            tracing::warn!(why, space, result = ?r, "spaces engine: windows still in a stage Space after the bring-back: the Space ended");
            let mut st = self.state();
            st.stages.retain(|_, s| s != space);
            st.retired.remove(space);
            drop(st);
        }
        let mut out = Vec::new();
        for id in left.iter().copied() {
            let (ok, after) = self.read_back(sky, id, |s| out_of(s, ours));
            tracing::warn!(why, id, ok, listed = ?after, "spaces engine: a window after its Space ended");
            if ok {
                let mut st = self.state();
                st.held.remove(&id);
                st.owed.remove(&id);
                out.push(id);
            }
        }
        out
    }

    /// The windows held that the window server no longer lists hidden in their stage Space
    /// ([`escaped`]), on any Desktop, shown or not, forgotten as held, so that the tick, which
    /// compares what the model counts hidden with what this engine holds, hides them again
    /// (review A-7: `held` is only what the engine last read back). Windows lent, waiting as
    /// new, with a show owed or flying their last stretch are where they are on purpose. A window let out of the same
    /// Space just before pulled them out ([`Companions::escaped`]). The windows forgotten.
    pub fn forget_escaped(&self) -> Vec<u32> {
        let held: Vec<(u32, Held)> = {
            let st = self.state();
            st.held.iter().filter(|(id, _)| !st.lent.contains(id) && !st.new.contains(id)).map(|(id, h)| (*id, *h)).collect()
        };
        if held.is_empty() {
            return Vec::new();
        }
        let Some(sky) = self.sky() else { return Vec::new() };
        let flying = self.stretching();
        let owed = self.state().owed.clone();
        let out: Vec<(u32, u64)> = held
            .into_iter()
            .filter(|(id, h)| !flying.contains(id) && !owed.contains(id) && escaped(&sky.spaces_of(&[*id]), *h))
            .map(|(id, h)| (id, h.space))
            .collect();
        let out_ids: Vec<u32> = out.iter().map(|(id, _)| *id).collect();
        if !out.is_empty() {
            let mut st = self.state();
            for id in &out_ids {
                st.held.remove(id);
            }
            let pulls = st.companions.escaped(&out, clock::now());
            drop(st);
            for (let_out, pulled) in pulls {
                tracing::warn!(id = let_out, pulled, "spaces engine: a window let out of a stage's Space pulled a held window out with it; not let out again while that one is held there");
            }
            tracing::info!(windows = ?out_ids, "spaces engine: windows held were out of their stage Space (not by this engine): no longer held");
        }
        out_ids
    }

    /// A screen went (the display change; again at the unlock when it went while the screen
    /// was locked, `why` says which): for [`spill::WATCH`] from now hidden windows are kept on
    /// their own Desktops, and the stage Spaces of the screen gone, with any a window came out
    /// of, are made again now ([`Self::keep_through_display_change`]).
    pub fn watch_display_change(&self, why: &str) {
        let now = clock::now();
        {
            let mut st = self.state();
            st.watch = Some(now + spill::WATCH);
            st.kept_at = Some(now);
            st.unlisted = spill::Unlisted::default();
        }
        tracing::info!(why, watch_s = spill::WATCH.as_secs(), held = self.state().held.len(), "display: a screen went; hidden windows are kept on their own Desktops for a while");
        self.keep_through_display_change(why, &|_| Vec::new());
    }

    /// True while a screen gone is watched ([`Self::watch_display_change`]).
    fn watching(&self, now: Instant) -> bool {
        self.state().watch.is_some_and(|until| now < until)
    }

    /// True while a screen gone is watched: the tick stays brisk for its looks
    /// ([`Self::keep_tick`]).
    pub fn watching_now(&self) -> bool {
        self.watching(clock::now())
    }

    /// The tick's look while a screen gone is watched, at most every [`spill::KEEP_EVERY`]
    /// ([`Self::keep_through_display_change`]); nothing otherwise. `peers`: the windows the
    /// model shows on the Desktop of a hidden window (its Space's, not hidden), asked only for
    /// a Desktop that ended.
    pub fn keep_tick(&self, peers: &dyn Fn(u32) -> Vec<u32>) {
        let now = clock::now();
        {
            let mut st = self.state();
            if !st.watch.is_some_and(|until| now < until) {
                if st.watch.take().is_some() {
                    st.unlisted = spill::Unlisted::default();
                }
                return;
            }
            if st.kept_at.is_some_and(|t| now.duration_since(t) < spill::KEEP_EVERY) {
                return;
            }
            st.kept_at = Some(now);
        }
        self.keep_through_display_change("the tick", peers);
    }

    /// While a screen gone is watched: every window held (not lent, not waiting as new, not
    /// flying its last stretch, no show owed) is read, and each stage Space of a screen gone,
    /// of a Desktop that ended (on any screen), or that a window came out of, is made again
    /// and its windows moved in, hidden, on their own Desktop while it exists, else where the
    /// ended Desktop's shown windows went (`peers`, [`spill::landed_on`]) ([`spill::plan`]);
    /// the old Space ends once empty. A window that would not go back is no longer held: the
    /// tick hides it again by the model's word, from the Desktop the model has it on
    /// ([`spill::home_for`]).
    pub fn keep_through_display_change(&self, why: &str, peers: &dyn Fn(u32) -> Vec<u32>) {
        if !self.watching(clock::now()) || self.blocked() {
            return;
        }
        let Some(sky) = self.sky() else { return };
        let flying = self.stretching();
        let (candidates, mut map) = {
            let st = self.state();
            let held: Vec<(u32, Held)> = st
                .held
                .iter()
                .filter(|(id, _)| !st.lent.contains(id) && !st.new.contains(id) && !st.owed.contains(id) && !flying.contains(id))
                .map(|(id, h)| (*id, *h))
                .collect();
            (held, spill::Map { stages: st.stages.clone(), screens: st.screens.clone(), ..spill::Map::default() })
        };
        if candidates.is_empty() {
            return;
        }
        let displays = sky.displays();
        if displays.is_empty() {
            // The window server lists no screen (mid-change): looked at again by the tick.
            return;
        }
        map.screens_now = displays.iter().map(|d| d.screen.clone()).filter(|u| !u.is_empty()).collect();
        map.desktops = displays.iter().flat_map(ScreenDesks::every).collect();
        map.shown = displays.iter().map(|d| d.current).filter(|c| *c != 0).collect();
        map.screen_shown = displays.iter().filter(|d| !d.screen.is_empty() && d.current != 0).map(|d| (d.screen.clone(), d.current)).collect();
        // A Desktop held windows were hidden from that is unlisted for a while, the display
        // list still, ended (its screen still there or not); its stages join where its shown
        // windows went.
        {
            let listing: Vec<(String, Vec<u64>)> = displays.iter().map(|d| (d.screen.clone(), d.every().collect())).collect();
            let mut st = self.state();
            let homes: BTreeSet<u64> = candidates.iter().map(|(_, h)| h.home).collect();
            let (ended, unlisted) = spill::ended_desktops(homes, &listing, &st.unlisted, clock::now());
            st.unlisted = unlisted;
            map.ended = ended;
        }
        for d in map.ended.clone() {
            let shown_there: Vec<Vec<u64>> = candidates
                .iter()
                .filter(|(_, h)| h.home == d)
                .flat_map(|(id, _)| peers(*id))
                .collect::<BTreeSet<u32>>()
                .into_iter()
                .map(|p| sky.spaces_of(&[p]))
                .collect();
            if let Some(to) = spill::landed_on(&shown_there, &map.desktops, &map.shown) {
                map.landed.insert(d, to);
            }
        }
        if !map.ended.is_empty() {
            tracing::debug!(why, ended = ?map.ended, landed = ?map.landed, "display: Desktops of hidden stages ended");
        }
        let held: Vec<spill::HeldNow> = candidates.iter().map(|(id, h)| spill::HeldNow { id: *id, space: h.space, home: h.home, now: sky.spaces_of(&[*id]) }).collect();
        let plan = spill::plan(&held, &map);
        if plan.is_empty() {
            return;
        }
        let (mut kept, mut spilled, mut remade) = (0usize, 0usize, 0usize);
        let mut rehomed: Vec<u32> = Vec::new();
        let mut lost: Vec<u32> = Vec::new();
        let olds: BTreeSet<u64> = plan.remakes.iter().map(|r| r.old).collect();
        let listed = Self::listed_in(sky, &olds);
        for r in &plan.remakes {
            spilled += r.spilled.len();
            let in_old = listed.get(&r.old).map(Vec::as_slice).unwrap_or_default();
            let Some((moved, left)) = self.remake(sky, r, in_old) else {
                lost.extend(r.spilled.iter().copied());
                self.forget_held(&r.spilled);
                continue;
            };
            remade += 1;
            kept += moved.len();
            if r.rehomed() {
                rehomed.extend(moved.iter().copied());
            }
            lost.extend(left);
        }
        if !plan.unkeyed.is_empty() {
            spilled += plan.unkeyed.len();
            lost.extend(plan.unkeyed.iter().copied());
            self.forget_held(&plan.unkeyed);
        }
        tracing::info!(why, kept, spilled, spaces = remade, rehomed = ?rehomed, lost = lost.len(), "display: a gone screen's hidden windows kept in their stages");
        if !lost.is_empty() {
            tracing::warn!(why, windows = ?lost, "display: hidden windows that could not be kept in their stages (hidden again by the model's word once their Desktop shows)");
        }
    }

    /// The engine's copy of each held window's Desktop set to the model's (`desk`: the
    /// Desktop bound to the window's Space) where they differ and the window server lists
    /// the model's: a map edit, no window moves; the window is shown there when its stage
    /// comes. The copy serves the threads with no model (the sweep, a quit, a panic). Windows
    /// lent or flying keep theirs until they are back. The windows whose copy changed.
    pub fn rehome(&self, desk: impl Fn(u32) -> Option<u64>) -> Vec<(u32, u64, u64)> {
        let held: Vec<(u32, Held)> = {
            let st = self.state();
            st.held.iter().filter(|(id, _)| !st.lent.contains(id) && !st.new.contains(id)).map(|(id, h)| (*id, *h)).collect()
        };
        let wrong: Vec<(u32, u64, u64)> = held.into_iter().filter_map(|(id, h)| desk(id).filter(|d| *d != h.home).map(|d| (id, h.home, d))).collect();
        if wrong.is_empty() {
            return wrong;
        }
        let Some(sky) = self.sky() else { return Vec::new() };
        let (desktops, _) = Self::desktops(sky);
        let flying = self.stretching();
        let wrong: Vec<(u32, u64, u64)> = wrong.into_iter().filter(|(id, _, to)| desktops.contains(to) && !flying.contains(id)).collect();
        let mut st = self.state();
        for (id, _, to) in &wrong {
            if let Some(h) = st.held.get_mut(id) {
                h.home = *to;
            }
        }
        wrong
    }

    /// Windows `ids` no longer held (the window server let them out and they would not go
    /// back): the tick hides them again by the model's word ([`Self::hide_again`]).
    fn forget_held(&self, ids: &[u32]) {
        let mut st = self.state();
        for id in ids {
            st.held.remove(id);
        }
    }

    /// The windows the window server lists in each of `spaces` (any window but this
    /// process's, on screen or not): one read of every window, each one's Spaces asked.
    fn listed_in(sky: &Sky, spaces: &BTreeSet<u64>) -> BTreeMap<u64, Vec<u32>> {
        let mut out: BTreeMap<u64, Vec<u32>> = BTreeMap::new();
        if spaces.is_empty() {
            return out;
        }
        let own = std::process::id() as i32;
        for w in windows::every_window().iter().filter(|w| w.pid != own) {
            for s in sky.spaces_of(&[w.id]).into_iter().filter(|s| spaces.contains(s)) {
                out.entry(s).or_default().push(w.id);
            }
        }
        out
    }

    /// One stage Space made again ([`spill::Remake`]): a Space for (`r.to`, `r.stage`) (the one
    /// noted, when `r.to` is another Desktop that has one already; else made now), every
    /// window of `r.old` moved in and read back, with the windows nothing holds that the
    /// window server lists in it (`in_old`, read before: a held window's companions,
    /// [`spill::followers`]). The old Space ends once the window server lists nothing in it
    /// and no held window names it, a lent one included ([`spill::old_ends`]); it is kept as
    /// retired until then. The windows moved, and those let out that would not go back (no
    /// longer held). `None` when no Space could be made.
    fn remake(&self, sky: &Sky, r: &spill::Remake, in_old: &[u32]) -> Option<(Vec<u32>, Vec<u32>)> {
        let noted = self.state().stages.get(&(r.to, r.stage)).copied().filter(|s| r.rehomed() && *s != r.old);
        let space = match noted {
            Some(s) => s,
            None => match sky.create(Route::Classic, false) {
                Ok(s) if s != 0 => s,
                other => {
                    tracing::warn!(old = r.old, desktop = r.to, stage = r.stage, result = ?other, "display: no Space made again for a gone screen's stage");
                    return None;
                }
            },
        };
        let followers = {
            let held: BTreeSet<u32> = self.state().held.keys().copied().collect();
            spill::followers(in_old, &held)
        };
        let sent: Vec<u32> = r.windows.iter().chain(&followers).copied().collect();
        if let Err(e) = sky.add_remove_from(Route::Bridged, space, &sent, ALL_SPACES_MASK) {
            tracing::warn!(space, desktop = r.to, stage = r.stage, "display: a stage's windows could not be sent into its Space made again: {e}");
        }
        let mut moved = Vec::new();
        let mut left = Vec::new();
        let mut followed = Vec::new();
        for &id in &sent {
            let (mut ok, _) = self.read_back(sky, id, |s| hidden_in(s, space));
            if !ok {
                let _ = sky.add_remove_from(Route::Bridged, space, &[id], ALL_SPACES_MASK);
                ok = self.read_back(sky, id, |s| hidden_in(s, space)).0;
            }
            match (followers.contains(&id), ok) {
                (true, true) => followed.push(id),
                (true, false) => {}
                (false, true) => moved.push(id),
                (false, false) => left.push(id),
            }
        }
        let screen = Self::screen_of(sky, r.to);
        let still_in_old: Vec<u32> = left.iter().copied().filter(|id| hidden_in(&sky.spaces_of(&[*id]), r.old)).collect();
        let lost: Vec<u32> = left.iter().copied().filter(|id| !still_in_old.contains(id)).collect();
        // What the window server still lists in the old Space: any window read there before,
        // or of the stage's.
        let listed_after: Vec<u32> = in_old
            .iter()
            .chain(&r.windows)
            .copied()
            .collect::<BTreeSet<u32>>()
            .into_iter()
            .filter(|id| sky.spaces_of(&[*id]).contains(&r.old))
            .collect();
        let ends;
        {
            let mut st = self.state();
            if st.stages.get(&(r.from, r.stage)) == Some(&r.old) {
                st.stages.remove(&(r.from, r.stage));
            }
            st.stages.insert((r.to, r.stage), space);
            st.screens.insert(space, screen.clone());
            for id in &moved {
                st.held.insert(*id, Held { space, home: r.to });
            }
            for id in &lost {
                st.held.remove(id);
            }
            ends = spill::old_ends(r.old, &listed_after, st.held.values().map(|h| h.space));
            if ends {
                st.screens.remove(&r.old);
                st.retired.remove(&r.old);
            } else {
                st.retired.insert(r.old, r.from);
            }
        }
        if ends {
            let _ = sky.destroy(Route::Classic, r.old);
        }
        tracing::debug!(
            old = r.old,
            space,
            from = r.from,
            to = r.to,
            stage = r.stage,
            screen,
            moved = ?moved,
            spilled = ?r.spilled,
            still_in_old = ?still_in_old,
            lost = ?lost,
            followed = ?followed,
            listed_after = ?listed_after,
            ended = ends,
            "display: a stage Space made again"
        );
        Some((moved, lost))
    }

    /// The windows hidden on a Desktop that shows now: present there, though the window
    /// server lists them off screen ([`WindowEngine::present_off_screen`]). Each one's Space
    /// is read from the window server: a window its app ordered out (closed, with or without
    /// a notice) is in no Space any more, and is not present.
    pub(crate) fn present_now(&self) -> HashSet<u32> {
        let held: Vec<(u32, Held)> = self.state().held.iter().map(|(id, h)| (*id, *h)).collect();
        if held.is_empty() {
            return HashSet::new();
        }
        let Some(sky) = self.sky() else { return HashSet::new() };
        let (desktops, shown) = Self::desktops(sky);
        // While a screen gone is watched, one whose Desktop ended is not gone: its stage
        // Space is made again where that Desktop's windows went ([`spill`]).
        let ended = |home: u64| !desktops.is_empty() && !desktops.contains(&home) && self.watching(clock::now());
        held.into_iter().filter(|(id, h)| (shown.contains(&h.home) || ended(h.home)) && sky.spaces_of(&[*id]).contains(&h.space)).map(|(id, _)| id).collect()
    }

    /// Lets out every window the window server lists in one of this engine's Spaces that
    /// the engine does not hold (a window its app ordered out while hidden, forgotten, and
    /// ordered in again comes back in the Space it was in): onto that Space's Desktop. No
    /// window stays in a stage Space with nothing answering for it, but a companion of a held
    /// window: one the model does not know (`known`) of an app with a window held in that
    /// Space goes with it ([`Companions`]). `list`: every window, on screen or not (the
    /// tick's read, [`windows::wake_list`]). How many came out.
    pub fn let_strangers_out(&self, list: &[windows::CgWindow], known: impl Fn(u32) -> bool) -> usize {
        let (spaces, held): (BTreeMap<u64, u64>, BTreeSet<u32>) = {
            let st = self.state();
            (st.stages.iter().map(|((desktop, _), space)| (*space, *desktop)).collect(), st.held.keys().copied().collect())
        };
        if spaces.is_empty() {
            return 0;
        }
        let Some(sky) = self.sky() else { return 0 };
        let own = std::process::id() as i32;
        let ours: BTreeSet<u64> = spaces.keys().copied().collect();
        let (desktops, _) = Self::desktops(sky);
        let held_windows = self.held_windows(list);
        let mut stayed = BTreeSet::new();
        let mut out = 0;
        for w in list.iter().filter(|w| w.pid != own && !w.onscreen && w.layer == 0 && !held.contains(&w.id)) {
            let now = sky.spaces_of(&[w.id]);
            let Some(space) = now.iter().find(|s| ours.contains(s)) else { continue };
            if self.companion_stays(w, *space, known(w.id), &held_windows) {
                stayed.insert(w.id);
                continue;
            }
            let home = spaces.get(space).copied().filter(|d| desktops.contains(d)).or_else(|| self.shown_on_own_screen(sky, w.id, Some(*space), Some(w.bounds)));
            let Some(home) = home else { continue };
            let _ = sky.add_remove_from(Route::Bridged, home, &[w.id], ALL_SPACES_MASK);
            let (ok, after) = self.read_back(sky, w.id, |s| out_of(s, &ours));
            self.state().companions.let_out(w.id, *space, clock::now());
            tracing::info!(id = w.id, pid = w.pid, space, desktop = home, ok, listed = ?after, "spaces engine: a window nothing answered for was in a stage's Space: let out");
            out += usize::from(ok);
        }
        self.state().companions.settle(&stayed);
        out
    }

    /// True when window `id` is in one of the stage Spaces and not held: a window its app
    /// ordered out while hidden and in again (it comes back in the Space it was in), for
    /// [`Self::let_strangers_out`] at once rather than at the next tidy.
    pub fn stranger_in_stage(&self, id: u32) -> bool {
        let (stage_spaces, held): (BTreeSet<u64>, bool) = {
            let st = self.state();
            (st.stages.values().copied().collect(), st.held.contains_key(&id))
        };
        if held || stage_spaces.is_empty() {
            return false;
        }
        let Some(sky) = self.sky() else { return false };
        in_stage_space(&sky.spaces_of(&[id]), &stage_spaces)
    }

    /// The windows held, each with its process from `list` (one `list` does not name is left
    /// out: gone).
    fn held_windows(&self, list: &[windows::CgWindow]) -> Vec<HeldWindow> {
        let held: BTreeMap<u32, u64> = self.state().held.iter().map(|(id, h)| (*id, h.space)).collect();
        list.iter().filter_map(|w| held.get(&w.id).map(|space| HeldWindow { id: w.id, pid: w.pid, space: *space })).collect()
    }

    /// True when window `w`, in stage Space `space` and not held, stays there with a held
    /// window ([`Companions::stays`]); said once while it does.
    fn companion_stays(&self, w: &windows::CgWindow, space: u64, known: bool, held: &[HeldWindow]) -> bool {
        let mut st = self.state();
        let Some(why) = st.companions.stays(w.id, w.pid, space, known, held) else { return false };
        if st.companions.say_once(w.id) {
            drop(st);
            match why {
                Stay::Sibling(with) => tracing::info!(id = w.id, pid = w.pid, space, with, "spaces engine: a window nothing answered for is in a stage's Space with a held window of its app: it stays with it"),
                Stay::Pulled(with) => tracing::info!(id = w.id, pid = w.pid, space, with, "spaces engine: a window whose let-out pulled a held window out stays in its stage's Space while that one is held"),
            }
        }
        true
    }

    /// The Desktop a just-opened app's window shows on: the one of the screen with the
    /// keyboard, else the first screen's.
    fn desktop_for_new(sky: &Sky) -> Option<u64> {
        let (_, shown) = Self::desktops(sky);
        sky.active_space().filter(|s| shown.contains(s)).or(shown.first().copied())
    }

    /// True while the engine may hold another app's new window: not once its checks failed
    /// (the controller falls back to the Corner engine, and a launch's watch started before
    /// would hold a window into a Space nothing drives any more: review A-5).
    fn holds_new_windows(&self) -> bool {
        self.state().health.failed().is_none()
    }

    /// True while a window or a Space of this engine is left: a window held, a show owed, a
    /// stage Space not ended.
    pub fn left_behind(&self) -> bool {
        let st = self.state();
        !st.held.is_empty() || !st.owed.is_empty() || !st.stages.is_empty()
    }

    /// The Corner engine runs now (a fallback): what this engine left behind, when its
    /// bring-back could not bring everything out (a window server that refuses both routes,
    /// a launch's watch that held a window just after), is swept again about every
    /// [`AFTERLIFE_EVERY`] until nothing is left; nothing else drives this engine any more
    /// (review A-5). True while something is left.
    pub fn sweep_left_behind(&self) -> bool {
        if !self.left_behind() {
            return false;
        }
        let now = clock::now();
        {
            let mut st = self.state();
            if st.afterlife.is_some_and(|t| now.duration_since(t) < AFTERLIFE_EVERY) {
                return true;
            }
            st.afterlife = Some(now);
        }
        let report = self.sweep("after the fallback", true);
        let left = self.left_behind();
        if left {
            tracing::warn!(back = report.restored, failed = report.failed, "spaces engine: windows still left in stage Spaces after the fallback; swept again shortly");
        } else {
            tracing::info!(back = report.restored, "spaces engine: nothing is left in a stage Space after the fallback");
        }
        left
    }

    /// The Space where a just-opened app's new windows wait, made now when there is none (a
    /// launch's watch makes it at the launch notice, ahead of the first window).
    pub(crate) fn prepare_new(&self) -> Option<u64> {
        if !self.holds_new_windows() {
            return None;
        }
        let sky = self.sky()?;
        let home = Self::desktop_for_new(sky)?;
        self.stage_space(sky, home, NEW_STAGE)
    }

    /// Window `id` of a just-opened app, listed by the window server on no Space and off
    /// screen (created, not ordered in yet), into the Space where new windows wait, before
    /// its app orders it in: it never shows over the stage shown until it is placed
    /// ([`Self::let_new`], or a hide into its stage's Space). True when the window server
    /// lists it there.
    pub(crate) fn hold_new(&self, id: u32) -> bool {
        if !self.holds_new_windows() {
            return false;
        }
        let Some(sky) = self.sky() else { return false };
        let Some(home) = Self::desktop_for_new(sky) else { return false };
        let Some(space) = self.stage_space(sky, home, NEW_STAGE) else { return false };
        if let Err(e) = sky.add_remove_from(Route::Bridged, space, &[id], ALL_SPACES_MASK) {
            tracing::debug!(id, space, "spaces engine: a new window's hold could not be sent: {e}");
        }
        let (ok, after) = self.read_back(sky, id, |s| hidden_in(s, space));
        let mut st = self.state();
        if ok {
            st.held.insert(id, Held { space, home });
            st.new.insert(id);
            st.counts.new_held += 1;
        } else {
            drop(st);
            tracing::debug!(id, space, listed = ?after, "spaces engine: a new window did not go where new windows wait");
        }
        ok
    }

    /// True when window `id` waits where new windows wait ([`Self::hold_new`]).
    pub(crate) fn waits_new(&self, id: u32) -> bool {
        self.state().new.contains(&id)
    }

    /// A launch's window seen on screen before it could be held: counted.
    pub(crate) fn missed_new(&self) {
        self.state().counts.new_missed += 1;
    }

    /// Window `id`, waiting where new windows wait, onto the Desktop shown now (where its
    /// app ordered it in), where it shows; `placed`: the controller placed it (its stage in
    /// front), else it goes unplaced (not placed in time, never shown by its app, or not
    /// one to place). True when it came out (also when it was not waiting).
    pub(crate) fn let_new(&self, id: u32, placed: bool, why: &str) -> bool {
        let home = self.sky().and_then(Self::desktop_for_new);
        {
            let mut st = self.state();
            if !st.new.remove(&id) {
                return true;
            }
            if let (Some(home), Some(h)) = (home, st.held.get_mut(&id)) {
                h.home = home;
            }
            if placed {
                st.counts.new_placed += 1;
            } else {
                st.counts.new_unplaced += 1;
            }
        }
        let ok = self.show_window(id);
        tracing::debug!(id, placed, ok, why, "spaces engine: a new window let out where it shows");
        ok
    }

    /// The engine's state for `ctl state`.
    pub fn status(&self) -> Value {
        let st = self.state();
        json!({
            "spaces": st.stages.iter().map(|((desktop, stage), space)| json!({ "desktop": desktop, "stage": stage, "space": space })).collect::<Vec<_>>(),
            "held": st.held.iter().map(|(id, h)| json!({ "id": id, "space": h.space, "desktop": h.home })).collect::<Vec<_>>(),
            "owed": st.owed,
            "hides": st.counts.hides,
            "shows": st.counts.shows,
            "hide_misses": st.counts.hide_misses,
            "show_misses": st.counts.show_misses,
            "read_back_max_us": st.counts.read_back_max_us,
            "strikes": st.health.strikes(clock::now()),
            "failed": st.health.failed(),
            "fail_mode": format!("{:?}", st.fail),
            "new_waiting": st.new,
            "new_held": st.counts.new_held,
            "new_placed": st.counts.new_placed,
            "new_unplaced": st.counts.new_unplaced,
            "new_missed": st.counts.new_missed,
            "lent_now": st.lent,
            "parked_lends": st.parked.keys().collect::<Vec<_>>(),
            "companions": st.companions.staying(),
            "pulls": st.companions.pulls(),
            "frames_owed": st.frames.keys().collect::<Vec<_>>(),
            "lent": st.counts.lent,
            "taken_back": st.counts.taken_back,
            "stretches": {
                "planned": st.stretch.planned,
                "shown": st.stretch.shown,
                "skipped": st.stretch.skipped,
                "landed": st.stretch.landed,
                "stopped": st.stretch.stopped,
            },
        })
    }
}

impl WindowEngine for SpacesEngine {
    fn kind(&self) -> EngineKind {
        EngineKind::Spaces
    }

    /// The window's own frame: a hide does not move it ([`Model::frame_left`]). Also notes
    /// the window's stage, which the hide that follows needs.
    fn hidden_at(&self, m: &Model, id: WindowId) -> Option<Rect> {
        let w = m.window(id)?;
        let stage = m.stage_of(id).or_else(|| m.group_of(id).first().and_then(|top| m.stage_of(WindowId(*top)))).map_or(NO_STAGE, |s| s.0);
        self.state().plans.insert(id.0, (stage, w.meta.frame, m.desk_of(id)));
        Some(w.meta.frame)
    }

    /// Into the stage's Space, read back. Nothing is asked of the app, so a busy app's
    /// window hides too. With a place of its own for this one hide (`at` is not the frame
    /// [`Self::hidden_at`] answered: a minimized window's dive), the window is also moved
    /// there first, through `window`: it is about to be brought out of the Space by macOS
    /// (an un-minimize shows the window on the Desktop) and must come out off the screen.
    fn hide(&self, id: WindowId, at: Rect, window: &AxElement) -> AxResult<()> {
        let own = self.state().plans.get(&id.0).map(|(_, frame, _)| *frame);
        if own.is_some_and(|own| own != at)
            && let Err(e) = window.set_position(at.origin())
        {
            tracing::debug!(id = id.0, "spaces engine: a hide's own place was not taken: {e}");
        }
        if self.hide_window(id.0) { Ok(()) } else { Err(AxError::FAILURE) }
    }

    /// Out of its stage's Space first (a window in a Space that is not shown is not asked
    /// to move), then the frame as the Corner engine sets it. A window that comes out of its
    /// Space already at the frame (the usual case: a hide does not move it) is asked
    /// nothing, so a busy app's window shows too; one never hidden only takes the frame.
    ///
    /// A window parked for a lend (round cmdtab-park: kept for the activation's switch) is
    /// never taken to be at its frame by where it is listed: the frame asked is set, and the
    /// park forgotten once it took (until then its move notices stay dropped). A window that
    /// comes out of its Space away from the frame (at a lend's park, at a minimize's dive)
    /// and does not take it (its app busy for that one call) is owed it: the tick tries it
    /// again ([`SpacesEngine::retry_owed`]), so it never stays there while the model counts
    /// it shown.
    fn show(&self, id: WindowId, frame: Rect, window: &AxElement, how: ShowHow) -> AxResult<()> {
        let was_held = self.holds(id.0);
        let parked = self.state().parked.get(&id.0).map(|p| p.park);
        if let Some(p) = parked
            && windows::describe(&[id.0]).first().is_some_and(|w| !p.holds(w.bounds) && !lend_park::at_origin(w.bounds, p.frame))
        {
            tracing::info!(id = id.0, "spaces engine: a window parked for a lend was moved off the park by its app; shown at its frame");
        }
        let out = if parked.is_some() { self.show_window_only(id.0) } else { self.show_window(id.0) };
        // Where a parked window is listed says nothing: a late move may still take it to the
        // park, and a window in a transformed Space is reported at its frame (review A-4).
        if out && was_held && parked.is_none() && listed_at(id.0, frame) {
            self.state().parked.remove(&id.0);
            return Ok(());
        }
        let framed = match how {
            ShowHow::Once => window.set_frame(frame),
            ShowHow::Retrying => safety::set_frame_retrying(window, id.0, frame, leftovers::RESTORE_RETRY.budget),
        };
        if !out {
            return Err(AxError::FAILURE);
        }
        // Away from the frame: parked, or hidden and not listed at it (one that was returned
        // above).
        let away = parked.is_some() || was_held;
        let mut st = self.state();
        if framed.is_ok() {
            st.frames.remove(&id.0);
            if st.parked.remove(&id.0).is_some() {
                tracing::debug!(id = id.0, "spaces engine: a window parked for a lend shown at its frame");
            }
        } else if away {
            st.frames.insert(id.0, OwedFrame { frame, element: window.clone(), pid: window.pid().ok(), backoff: Backoff::new(clock::now()), dead: 0 });
            tracing::warn!(id = id.0, parked = parked.is_some(), "spaces engine: a window came out of its Space away from the frame its show asked and did not take it: owed, tried again");
        }
        framed
    }

    /// Never by its frame: a hidden window is listed at its own.
    fn is_hidden(&self, _d: &Display, _listed: Rect) -> bool {
        false
    }

    /// By what the engine holds: the frame says nothing.
    fn hides_now(&self, id: WindowId, _d: &Display, _listed: Rect) -> bool {
        self.holds(id.0)
    }

    /// Held in its stage Space (not put home), flying its last stretch, or parked for a lend
    /// and listed away from the frame it had: a window put home at its frame (its park not
    /// taken, or none asked) shows on its Desktop while still held (11-18 10:41:33, the
    /// owner's log: its stage's switch grew a picture over it).
    fn keeps_out_of_view(&self, id: WindowId, _d: &Display, listed: Rect) -> bool {
        self.off_desktop(id.0) || self.state().parked.get(&id.0).is_some_and(|p| lend_park::away(listed, p.park))
    }

    /// While the engine holds it and its app has a window on a Desktop not shown: a window
    /// in a stage Space is on no Desktop for macOS, which would follow the app to that
    /// other Desktop (S3c). An app with no window elsewhere takes macOS nowhere, so the
    /// keyboard goes to the new stage at once, as under the Corner engine (the full Spaces
    /// pass on 0eaa56b, 11-14: a card click on one Desktop waited for the unveil).
    fn focus_waits_for_show(&self, id: WindowId) -> bool {
        self.off_desktop(id.0) && self.app_elsewhere(id.0)
    }

    /// While the engine holds it in its stage Space (not put home for a while): a stage Space
    /// is no Desktop.
    fn off_every_desktop(&self, id: WindowId) -> bool {
        self.off_desktop(id.0)
    }

    fn lend_home(&self, id: WindowId, park: Option<LendPark>) -> Lend {
        self.lend_window(id.0, park)
    }

    fn take_back(&self, id: WindowId) -> Back {
        self.take_back_window(id.0)
    }

    fn lent(&self, id: WindowId) -> bool {
        SpacesEngine::lent(self, id.0)
    }

    fn let_go_moved(&self, id: WindowId) {
        self.let_go_moved_window(id.0);
    }

    /// While SkyLight is loaded and the engine's checks hold: a hide goes into the stage
    /// Space of the Desktop the model has the window on ([`spill::home_for`]), a show and
    /// [`Self::to_desktop`] onto a Desktop the window server lists, shown or not.
    fn crosses_desktops(&self) -> bool {
        self.sky().is_some() && self.holds_new_windows() && !self.blocked()
    }

    fn to_desktop(&self, id: WindowId, desk: u64) -> bool {
        self.put_on_desktop(id.0, desk)
    }

    /// Through the reads' own layer, as under every engine (`platform/desk_reads.rs`: its
    /// check, its fallback). The engine's own book-keeping reads stay on [`Sky`].
    fn desktops(&self) -> Option<Vec<ScreenDesks>> {
        crate::platform::desk_reads::desktops()
    }

    fn spaces_of(&self, id: WindowId) -> Option<Vec<u64>> {
        crate::platform::desk_reads::spaces_of(id.0)
    }

    fn home_of(&self, id: WindowId) -> Option<u64> {
        self.state().held.get(&id.0).map(|h| h.home)
    }

    fn park_round(&self, asks: Vec<RoundAsk>, deadline: Instant) -> Parks {
        self.park_round_now(asks, deadline)
    }

    fn home_round(&self, ids: &[WindowId]) -> Homes {
        self.home_round_now(ids)
    }

    fn back_round(&self, ids: &[(WindowId, i32)]) -> Vec<(WindowId, Back)> {
        self.back_round_now(ids)
    }

    fn unpark_round(&self, ids: &[(WindowId, i32)]) -> usize {
        self.unpark_round_now(ids)
    }

    fn frames_back(&self, ids: &[(WindowId, i32)]) -> Vec<WindowId> {
        self.frames_back_now(ids)
    }

    fn to_corner(&self, ids: &[(WindowId, i32, Rect)]) -> Vec<WindowId> {
        self.to_corner_now(ids)
    }

    /// Also while a show owes the window its frame ([`State::frames`]): it came out of its
    /// Space away from it (a minimize's dive), so where it is listed is not its frame either.
    fn parked_lend(&self, id: WindowId) -> bool {
        let st = self.state();
        st.parked.contains_key(&id.0) || st.frames.contains_key(&id.0)
    }

    /// Never: no frame says a window is in a stage Space, and the Spaces end with the app.
    fn stranded(&self, frame: Rect, displays: &ScanDisplays, known: Known) -> bool {
        EngineKind::Spaces.stranded(frame, displays, known)
    }

    /// The app's screens as its file names them, as the Corner engine takes them: the
    /// guardian's recovery scan and watch look for a window parked for ⌘Tab's lend at the
    /// park corner (the one hidden window of this engine with a frame of its own), and that
    /// corner sits above a bottom Dock, at the corners and on the screens the app used
    /// (review A-8, B-3). The app's stage Spaces are not taken: the guardian starts once the
    /// app has ended, and they ended with it (their windows back on their Desktops).
    fn assume(&self, file: &ParkedFile) {
        match file.visible {
            Some(v) => safety::assume_visible_frame(v),
            None => tracing::warn!("guardian: the app left no visible frame; guessing one (a Dock at the bottom may hide a window parked for a lend from the scan)"),
        }
        safety::assume_corners(&file.corners);
        safety::assume_zones(&file.zones);
        // Windows out at their cards for Mission Control (round mc-card-park): on their
        // Desktop in view, found by the frame the file names.
        safety::assume_lends(&file.lends);
        if !file.spaces.is_empty() {
            tracing::info!(spaces = file.spaces.len(), "guardian: the app's stage Spaces ended with it; their windows are back on their Desktops");
        }
    }

    /// True when SkyLight has the calls a last stretch needs ([`landing`]): an incoming
    /// window can fly it itself in a Space of its own.
    fn lands_live(&self) -> bool {
        self.landing_calls()
    }

    fn fly_stretch(&self, s: Stretch, done: StretchDone) -> bool {
        self.begin_stretch(s, done)
    }

    fn cancel_stretch(&self, id: u32) {
        self.cancel(id);
    }

    fn stretching(&self) -> HashSet<u32> {
        if !self.any_stretch() {
            return HashSet::new();
        }
        self.stretches_within("the stretches asked").map(|l| l.iter().filter(|(_, f)| !f.stop).map(|(id, _)| *id).collect()).unwrap_or_default()
    }

    /// True: each hide and show is read back from the window server, and one that did not
    /// take is owed and tried again ([`Self::retry_owed`]).
    fn verifies_own_moves(&self) -> bool {
        true
    }

    /// Every window out of the stage Spaces by the window server's own list, then the
    /// registry's frames (a fitted window's frame from before, a show that did not take its
    /// frame).
    /// Bounded: with the state held (a panic inside one of its short scopes) the sweep is
    /// skipped, the registry's restore still runs.
    fn bring_all_back(&self, why: &str) -> bool {
        let report = self.sweep_bounded(why, true);
        safety::emergency_unpark(why) && report.is_some_and(|r| r.failed == 0)
    }

    /// The sweep (a few window-server calls, no app asked), then the registry's short one;
    /// `None` when the engine's state stays busy.
    fn bring_back_briefly(&self) -> Option<Report> {
        let swept = self.sweep_bounded("abort", false)?;
        let registry = safety::unpark_registry(Duration::from_millis(100), Duration::ZERO)?;
        Some(Report { checked: swept.checked + registry.checked, restored: swept.restored + registry.restored, failed: swept.failed + registry.failed })
    }

    /// The window server's word: whatever is still in a stage Space is moved out; `None`
    /// when nothing is left in one (the Spaces are ended then).
    fn bring_back_rest(&self, why: &str, ours: Ours, _moved: bool) -> Option<Ours> {
        let report = self.sweep(why, true);
        if report.failed == 0 {
            return None;
        }
        let left: Vec<u32> = self.owed().into_iter().collect();
        tracing::error!(why, windows = ?left, "spaces engine: windows still in a stage's Space after the bring-back");
        Some(ours.kept_for_retry(&left))
    }

    /// The sweep: a window left in a stage Space with nothing answering for it (at a launch
    /// there is none: an earlier run's Spaces ended with it). Then, when an earlier copy
    /// left windows registered (`scope.registered`: it crashed with a parked file, a Corner
    /// engine's, or a Spaces engine's with a window parked for ⌘Tab's lend), the launch's
    /// scan asks again for apps that did not answer, or the guardian scans, the Corner
    /// engine's scan: such windows wait in a park corner and come back the Corner way (the
    /// windows this run registers are skipped).
    fn recover(&self, why: &str, scope: &ScanScope) -> (Report, Vec<i32>) {
        let swept = self.sweep_where(why, false, true);
        if scope.registered.is_empty() && !why.starts_with("launch") && !why.starts_with("guardian") {
            return (swept, Vec::new());
        }
        let (corner, unanswered) = safety::recovery_scan_with(why, scope);
        (Report { checked: swept.checked + corner.checked, restored: swept.restored + corner.restored, failed: swept.failed + corner.failed }, unanswered)
    }

    fn present_off_screen(&self) -> HashSet<u32> {
        self.present_now()
    }

    fn health(&self) -> Option<String> {
        self.state().health.failed().map(str::to_string)
    }

    /// This engine's stage Spaces with their Desktops.
    fn parked_spaces(&self) -> Vec<StageSpace> {
        self.state().stages.iter().map(|((desktop, _), space)| StageSpace { space: *space, desktop: *desktop }).collect()
    }

    /// The launch's watch: the app's new windows held before they show
    /// ([`super::launch_watch`]).
    fn app_launched(&self, pid: i32) {
        super::launch_watch::start(shared(), pid);
    }

    fn about_to_show(&self, id: WindowId) -> bool {
        self.waits_new(id.0)
    }

    fn let_new_out(&self, id: WindowId, placed: bool) {
        let _ = self.let_new(id.0, placed, if placed { "placed" } else { "not placed now" });
    }
}

/// True when a window listed in `now` (its Spaces) is in one of `stage_spaces`.
fn in_stage_space(now: &[u64], stage_spaces: &BTreeSet<u64>) -> bool {
    now.iter().any(|s| stage_spaces.contains(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A window its app ordered out while hidden and in again is listed in its stage Space
    /// again; one on a Desktop, or in a landing Space, is not a stranger there.
    #[test]
    fn a_window_back_in_a_stage_space_is_told_from_one_on_a_desktop() {
        let stages: BTreeSet<u64> = [995, 996].into();
        assert!(in_stage_space(&[996], &stages));
        assert!(!in_stage_space(&[4], &stages), "on Desktop 4");
        assert!(!in_stage_space(&[1201], &stages), "a landing Space");
        assert!(!in_stage_space(&[], &stages), "listed nowhere yet");
    }

    #[test]
    fn the_switch_is_honoured_only_in_a_fixture_run() {
        assert_eq!(kind_from(Some("dev.fixture"), Some("spaces")), Some(EngineKind::Spaces));
        assert_eq!(kind_from(Some("dev.fixture"), Some(" corner ")), Some(EngineKind::Corner));
        assert_eq!(kind_from(None, Some("spaces")), None, "never for a user's run");
        assert_eq!(kind_from(Some("  "), Some("spaces")), None);
        assert_eq!(kind_from(Some("dev.fixture"), None), None);
        assert_eq!(kind_from(Some("dev.fixture"), Some("other")), None);
    }

    #[test]
    fn a_window_is_hidden_only_alone_in_its_stages_space() {
        assert!(hidden_in(&[836], 836));
        assert!(!hidden_in(&[836, 3], 836), "in the Space and on a Desktop: not hidden");
        assert!(!hidden_in(&[3], 836));
        assert!(!hidden_in(&[], 836));
    }

    #[test]
    fn a_window_is_out_when_no_stage_space_lists_it() {
        let ours: BTreeSet<u64> = [836, 840].into();
        assert!(out_of(&[3], &ours));
        assert!(out_of(&[], &ours), "on no Space at all (minimized, closed): not in ours");
        assert!(!out_of(&[840], &ours));
        assert!(!out_of(&[3, 836], &ours), "on its Desktop and still in a stage Space: not out");
    }

    #[test]
    fn a_windows_desktop_is_the_one_it_is_on() {
        let desktops: BTreeSet<u64> = [1, 3].into();
        assert_eq!(desktop_among(&[3], &desktops, &[1]), Some(3), "its own, shown or not");
        assert_eq!(desktop_among(&[1, 3], &desktops, &[3]), Some(3), "on every Desktop: the one that shows");
        assert_eq!(desktop_among(&[836], &desktops, &[3]), None, "already in a stage Space: its Desktop is the one kept");
        assert_eq!(desktop_among(&[], &desktops, &[3]), None);
    }

    #[test]
    fn an_app_is_elsewhere_only_with_a_window_on_a_desktop_not_shown() {
        let desktops: BTreeSet<u64> = [1, 3, 5].into();
        assert!(elsewhere(&[1, 3], &desktops, &[3]), "a window on Desktop 1 while 3 shows");
        assert!(!elsewhere(&[3], &desktops, &[3]), "all on the Desktop shown");
        assert!(!elsewhere(&[836, 3], &desktops, &[3]), "a stage Space is no Desktop");
        assert!(!elsewhere(&[836], &desktops, &[3]), "every other window hidden: macOS goes nowhere");
        assert!(!elsewhere(&[1, 3], &desktops, &[1, 3]), "two screens, both shown");
        assert!(!elsewhere(&[], &desktops, &[3]));
    }

    #[test]
    fn an_engine_that_hid_nothing_shows_and_sweeps_without_the_window_server() {
        let e = SpacesEngine { sky: OnceLock::new(), state: Mutex::new(State::default()), stretches: Mutex::new(BTreeMap::new()), stretches_busy: AtomicBool::new(false), stretch_begun: AtomicBool::new(false) };
        assert!(e.show_window(42), "never hidden: nothing to bring out");
        assert_eq!(e.sweep("test", true), Report::default());
        assert!(e.present_off_screen().is_empty());
        assert!(e.owed().is_empty() && e.held().is_empty());
        assert!(e.sky.get().is_none(), "SkyLight is not opened until a window hides");
    }

    /// An engine whose SkyLight did not load: nothing reaches the window server.
    fn unloaded() -> SpacesEngine {
        let sky = OnceLock::new();
        let _ = sky.set(None);
        SpacesEngine { sky, state: Mutex::new(State::default()), stretches: Mutex::new(BTreeMap::new()), stretches_busy: AtomicBool::new(false), stretch_begun: AtomicBool::new(false) }
    }

    /// The live landing off (no stretch begun in this run): a hide, a show, a lend, the
    /// Desktop asked of a window and the stretches asked never take the stretches' lock. Held
    /// here by the test, any of them that asked would wait for it and mark it busy.
    #[test]
    fn with_no_stretch_begun_a_hide_takes_no_stretches_lock() {
        use crate::platform::window_engine::WindowEngine;
        let e = unloaded();
        let held = e.stretches.lock().unwrap_or_else(|p| p.into_inner());
        assert!(!e.hide_window(7), "no window server: not hidden");
        assert!(e.show_window(7), "never hidden: nothing to bring out");
        assert!(!e.off_desktop(7));
        assert_eq!(e.lend_window(7, None), Lend::default(), "not held: nothing lent");
        assert!(e.stretching().is_empty());
        e.end_stretches("a test");
        assert!(!e.stretches_busy.load(std::sync::atomic::Ordering::Relaxed), "the lock was never asked");
        drop(held);
    }

    /// Review A-3: two launch watches make the Space for new windows at once; the first noted
    /// is kept for both, the other is ended, never put in its place.
    #[test]
    fn a_stage_space_made_twice_keeps_the_first() {
        let e = unloaded();
        assert_eq!(e.claim_stage((3, NEW_STAGE), 840), (840, false));
        assert_eq!(e.claim_stage((3, NEW_STAGE), 841), (840, true), "the later one loses");
        assert_eq!(e.ours(), [840].into());
        assert_eq!(e.claim_stage((4, NEW_STAGE), 842), (842, false), "another Desktop's: its own");
    }

    /// Review A-11: a bring-back that ends the stage Spaces forgets every window it held,
    /// also those it found in no Space (lent, minimized): a stand-down then arranging again
    /// starts from nothing.
    #[test]
    fn ending_the_stage_spaces_forgets_every_window_held() {
        let e = unloaded();
        let mut st = e.state();
        st.stages.insert((3, 1), 836);
        st.held.insert(10, Held { space: 836, home: 3 });
        st.held.insert(11, Held { space: 836, home: 3 });
        st.lent.insert(11);
        st.new.insert(12);
        st.owed.insert(13);
        assert_eq!(st.end_all(), vec![836]);
        assert!(st.stages.is_empty() && st.held.is_empty() && st.lent.is_empty() && st.new.is_empty() && st.owed.is_empty());
    }

    /// Review A-5: once the engine failed, a launch's watch started before holds no new window
    /// (nothing drives the engine after the fallback); what it left behind is swept again,
    /// paced, until nothing is left.
    #[test]
    fn a_failed_engine_holds_no_new_window_and_sweeps_what_it_left() {
        let e = SpacesEngine { sky: OnceLock::new(), state: Mutex::new(State::default()), stretches: Mutex::new(BTreeMap::new()), stretches_busy: AtomicBool::new(false), stretch_begun: AtomicBool::new(false) };
        e.state().health.fail("a test".into());
        assert!(!e.hold_new(NO_WINDOW) && e.prepare_new().is_none());
        assert!(e.sky.get().is_none(), "nothing asked of the window server");
        assert!(!e.sweep_left_behind(), "nothing left: nothing swept");
        e.state().owed.insert(NO_WINDOW);
        let _ = e.sky.set(None);
        assert!(e.sweep_left_behind(), "a show owed: still left");
        assert!(e.state().afterlife.is_some(), "swept");
        let at = e.state().afterlife;
        assert!(e.sweep_left_behind());
        assert_eq!(e.state().afterlife, at, "not again within its pace");
    }

    /// Review A-13, B-5: a panic while its own thread holds the engine's state: the hook's
    /// bring-back goes on without the sweep, in a bounded time, instead of locking against
    /// itself for good (the process never exiting, the guardian never woken).
    #[test]
    fn a_bring_back_on_a_thread_holding_the_state_is_bounded() {
        let e = Arc::new(unloaded());
        let (tx, rx) = std::sync::mpsc::channel();
        let thread_e = e.clone();
        std::thread::spawn(move || {
            let _held = thread_e.state();
            let began = Instant::now();
            let swept = thread_e.sweep_bounded("panic", true);
            let briefly = thread_e.bring_back_briefly();
            let _ = tx.send((swept, briefly, began.elapsed()));
        });
        let (swept, briefly, took) = rx.recv_timeout(Duration::from_secs(3)).expect("the bring-back returned");
        assert!(swept.is_none() && briefly.is_none(), "no sweep with the state held");
        assert!(took < STATE_WAIT * 4, "bounded: {took:?}");
        assert_eq!(e.sweep_bounded("quit", true), Some(Report::default()), "free: swept as before");
    }

    /// Review A-7: a window held that the window server lists elsewhere, or in its stage
    /// Space and on a Desktop too, has escaped (the tick hides it again); one hidden alone in
    /// its Space, or on no Space (minimized, ordered out), has not.
    #[test]
    fn a_window_out_of_its_stage_space_has_escaped() {
        let h = Held { space: 836, home: 3 };
        assert!(!escaped(&[836], h));
        assert!(escaped(&[3], h), "on its Desktop");
        assert!(escaped(&[836, 3], h), "on its Desktop and still listed in the Space: it shows");
        assert!(escaped(&[900], h), "in a Space of its own");
        assert!(!escaped(&[], h), "on no Space: not shown, left alone");
    }

    /// Review A-12: the tidy's list was read before a launch's watch held a new window: the
    /// window is kept while the window server lists it when asked, forgotten once it does not.
    #[test]
    fn a_new_window_held_after_the_tidys_list_is_kept() {
        let e = unloaded();
        // A window the window server lists now (any app's), if there is one here.
        let listed = windows::every_window_id().into_iter().find(|id| !windows::describe(&[*id]).is_empty());
        for id in listed.into_iter().chain([NO_WINDOW]) {
            let mut st = e.state();
            st.held.insert(id, Held { space: 840, home: 3 });
            st.new.insert(id);
        }
        e.tidy(&HashSet::new(), |_| true);
        if let Some(id) = listed {
            assert!(e.waits_new(id) && e.holds(id), "listed when asked: kept");
        }
        assert!(!e.waits_new(NO_WINDOW) && !e.holds(NO_WINDOW), "gone: forgotten");
    }

    /// A window id the window server lists for no window.
    const NO_WINDOW: u32 = 0xFFFF_FF01;

    /// An element no app answers for (no process has this pid: macOS's highest is 99998), so
    /// every call through it fails at once.
    fn dead_element() -> AxElement {
        AxElement::application(99_999)
    }

    fn parked_lend(frame: Rect) -> ParkedLend {
        let display = crate::engine::testkit::display();
        let at = Rect::new(display.frame.max_x() - 20.0, display.frame.max_y() - 20.0, frame.w, frame.h);
        ParkedLend { park: Parked { at, zone: lend_park::Zone::Corner, frame, display }, element: dead_element() }
    }

    /// Review A-1/B-1: a window parked for ⌘Tab's lend comes out of its stage Space at the
    /// park and does not take the frame the activation's switch asks (its app busy for that
    /// one call). It is owed the frame (the tick tries it again, a quit counts it) and stays
    /// parked until then, its move notices dropped; once gone it is owed nothing.
    #[test]
    fn a_parked_lend_whose_show_missed_its_frame_is_owed_it() {
        let e = unloaded();
        let frame = Rect::new(300.0, 120.0, 1100.0, 800.0);
        e.state().parked.insert(NO_WINDOW, parked_lend(frame));
        assert!(e.show(WindowId(NO_WINDOW), frame, &dead_element(), ShowHow::Once).is_err(), "the app did not take the frame");
        assert_eq!(e.owed(), [NO_WINDOW].into(), "owed the frame");
        assert!(e.parked_lend(WindowId(NO_WINDOW)), "still at the park: its move notices are not the model's");
        assert_eq!(e.state().frames[&NO_WINDOW].frame, frame);
        let mut busy = BusyApps::default();
        assert_eq!(e.retry_owed(false, &mut busy), [NO_WINDOW].into(), "owed a moment ago: not tried yet");
        assert!(e.retry_owed(true, &mut busy).is_empty(), "tried again at once with force: the window is gone, nothing is owed");
        assert!(!e.parked_lend(WindowId(NO_WINDOW)), "the park forgotten with it");
    }

    /// Review B-1: the same for a window hidden at a minimize's dive frame (beyond the Dock's
    /// edge): brought out of its Space there, its frame not taken, it is owed the frame.
    #[test]
    fn a_window_shown_from_its_dive_frame_that_missed_its_frame_is_owed_it() {
        let e = unloaded();
        let frame = Rect::new(300.0, 120.0, 1100.0, 800.0);
        e.state().held.insert(NO_WINDOW, Held { space: 836, home: 3 });
        assert!(e.show(WindowId(NO_WINDOW), frame, &dead_element(), ShowHow::Once).is_err());
        assert_eq!(e.owed(), [NO_WINDOW].into(), "listed away from its frame: owed it");
        assert!(e.parked_lend(WindowId(NO_WINDOW)), "where it is listed is not its frame: its move notices are not the model's");
        e.state().held.remove(&NO_WINDOW);
        assert!(e.retry_owed(true, &mut BusyApps::default()).is_empty(), "gone: nothing owed");
    }

    /// The coordinator's follow-up: a frame owed to a window of an app that never answers,
    /// retried from a tick every 250 ms for a simulated minute, costs a handful of
    /// Accessibility calls, never one while the app is busy; a quit tries it once all the
    /// same; once the app answers, it is taken and forgotten.
    #[test]
    fn a_frame_owed_to_a_hung_app_costs_few_calls_a_minute() {
        let e = unloaded();
        let frame = Rect::new(300.0, 120.0, 1100.0, 800.0);
        let t0 = Instant::now();
        let owed = OwedFrame { frame, element: dead_element(), pid: Some(4242), backoff: Backoff::new(t0), dead: 0 };
        e.state().frames.insert(NO_WINDOW, owed);
        let mut busy = BusyApps::default();
        let calls = std::cell::Cell::new(0);
        let hung = |_: &OwedFrame| {
            calls.set(calls.get() + 1);
            Err(AxError::CANNOT_COMPLETE)
        };
        for tick in 0..240u64 {
            e.retry_frames(false, &mut busy, t0 + Duration::from_millis(250 * tick), |_| true, hung);
        }
        assert!(calls.get() <= 6, "a minute of a hung app: {} calls", calls.get());
        assert!(busy.not_answering(4242), "the app is known busy to the controller too");
        let before = calls.get();
        e.retry_frames(true, &mut busy, t0 + Duration::from_secs(60), |_| true, hung);
        assert_eq!(calls.get(), before + 1, "a quit tries it once");
        e.retry_frames(true, &mut busy, t0 + Duration::from_secs(61), |_| true, |_| Ok(()));
        assert!(e.owed().is_empty() && !busy.not_answering(4242), "taken: forgotten, the app answering again");
    }

    /// A log of 11-18: a frame owed to a window whose app had let it go (its element
    /// invalid), still listed off screen by the window server, was tried every second for
    /// five minutes. Tried [`DEAD_ELEMENT_TRIES`] times with an invalid element, it is owed no
    /// more; a reply of a busy app in between starts the count again.
    #[test]
    fn a_frame_owed_to_a_dead_element_is_given_up_after_a_few_tries() {
        let e = unloaded();
        let frame = Rect::new(300.0, 120.0, 1100.0, 800.0);
        let t0 = Instant::now();
        let owed = OwedFrame { frame, element: dead_element(), pid: Some(4243), backoff: Backoff::new(t0), dead: 0 };
        e.state().frames.insert(NO_WINDOW, owed);
        let mut busy = BusyApps::default();
        let calls = std::cell::Cell::new(0);
        let replies = [AxError::INVALID_ELEMENT, AxError::INVALID_ELEMENT, AxError::FAILURE, AxError::INVALID_ELEMENT, AxError::INVALID_ELEMENT];
        let dead = |_: &OwedFrame| {
            let i = calls.get();
            calls.set(i + 1);
            Err(replies.get(i).copied().unwrap_or(AxError::INVALID_ELEMENT))
        };
        for tick in 0..5u64 {
            e.retry_frames(true, &mut busy, t0 + Duration::from_secs(tick), |_| true, dead);
            assert!(e.owes_frame(NO_WINDOW), "try {}: still owed", tick + 1);
        }
        e.retry_frames(true, &mut busy, t0 + Duration::from_secs(5), |_| true, dead);
        assert!(!e.owes_frame(NO_WINDOW), "three invalid replies in a row: owed no more");
        assert_eq!(calls.get(), 6);
        for tick in 6..20u64 {
            e.retry_frames(true, &mut busy, t0 + Duration::from_secs(tick), |_| true, dead);
        }
        assert_eq!(calls.get(), 6, "never tried again");
    }
}
