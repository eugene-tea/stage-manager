//! The stage model: displays, stages, windows, and the operations that move between them.
//!
//! The model never touches a window itself. The platform layer reports what it sees
//! ([`WindowMeta`], [`Observation`]) and executes the [`Action`]s each operation returns, in
//! order. One invariant rules everything: **every window the model parks stays recorded with a
//! safe restore frame until it is shown again**, and whenever the model forgets a parked window
//! that still exists it first emits a [`Action::SetFrame`] that brings it back (a destroyed
//! one, [`Model::remove_window`], has nothing to bring back). [`Model::unpark_all`] therefore
//! always covers every parked window.
//!
//! **Displays.** Every display has its own strip and stages, as Apple's does (round
//! displays): its own Spaces, each with its own stages, active stage and strip; its own park
//! corner and strip capacity. A window belongs to the display that shows most of it
//! ([`crate::engine::displays`]); moved to another display it starts a stage of its own there
//! ([`Model::windows_moved_to_display`]), and a display removed hands its stages to the main
//! one ([`Model::set_displays`]). Displays are told apart across reconnects by
//! [`ScreenKey`], never by `CGDirectDisplayID` alone. With `[displays] main_only`
//! ([`ModelOptions::main_only`]) only the main display is known: a window elsewhere is not
//! the model's.
//!
//! **Spaces.** Every Space (Desktop) has its own Stage Manager, as Apple's does: its own
//! stages, active stage, strip order and recency. A stage belongs to one Space ([`SpaceId`],
//! a synthetic id the model gives each Space as the platform reports visits, see
//! [`Model::arrive`]); operations act on the current Space of a display only, so nothing
//! ever raises or focuses a window on another Space (which would make macOS switch
//! Spaces). Only the safety paths ([`Model::unpark_all`]) and the arrangement of a Desktop
//! macOS is about to show for a window the user went to ([`Model::arrange_ahead`], moves
//! only, undone when another Desktop comes) touch windows of a Space not shown.
//!
//! **Pending stages.** A saved stage whose windows are not on screen yet stays alive with
//! no card, holding its saved windows as pending; a window its app opens later is matched
//! against them first ([`Model::add_window`]; `pending.rs`, [`crate::engine::restore`]).

mod ahead;
mod away;
pub(crate) mod desks;
mod dock_cycle;
mod hidden;
mod hiding;
mod minimize_group;
mod ops;
mod pending;
mod pool;
mod quit;
mod saved_size;
mod setup_frames;
mod spaces;
mod stand;
mod strip;
mod tabs;
#[cfg(test)]
mod displays_tests;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::displays::ScreenKey;
use super::geometry::Rect;
use super::corner::park::{Corner, ParkRequest, is_corner_piece_in, is_parked_in_at, onto_visible, reach_in};
use super::recovery::EngineKind;
use super::settings::NativeSettings;
use super::stage_area::{FitOptions, fit_frame, same_frame, same_size, stage_area};

pub use ahead::{Ahead, AheadMark, BeforeSwitch};
pub use dock_cycle::{CycleKind, DockCycle};
pub use pending::{PendingNote, Restored};
pub use pool::NumberRef;
pub(crate) use pool::Kin;
pub use ops::SwitchRefused;
pub use quit::{Closing, QuitWindow, Rejoined};
pub use spaces::{ArrivalNote, Space, SpaceId};
pub use stand::{AppFacts, Ask, How, Said, Stand};
pub use strip::{ActiveCard, DockApp, StripCard, StripOptions, StripOrder};

/// A process ID.
pub type Pid = i32;

/// A window's `CGWindowID`: stable for the window's lifetime and unique system-wide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct WindowId(pub u32);

/// A stage's ID, unique for the model's lifetime (never reused).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StageId(pub u64);

/// A display's `CGDirectDisplayID`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DisplayId(pub u32);

/// Whether a window is managed on its own or follows another window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowRole {
    /// An `AXStandardWindow`: a stage member.
    Standard,
    /// A sheet, dialog, popover or any other subrole. It follows its parent's stage, is parked
    /// and restored with it, never appears as a stage member and never keeps a stage alive.
    /// `parent` is `None` when the platform could not tell; such a child stays with the stage
    /// it was born in.
    Child {
        /// The window it belongs to, when known.
        parent: Option<WindowId>,
    },
}

/// What the platform knows about a window.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowMeta {
    /// The window's `CGWindowID`.
    pub id: WindowId,
    /// The owning process.
    pub pid: Pid,
    /// The owning app's bundle ID (empty when unknown).
    pub bundle_id: String,
    /// The window title.
    pub title: String,
    /// Standard window or child.
    pub role: WindowRole,
    /// The frame when observed.
    pub frame: Rect,
    /// The display the window is on.
    pub display: DisplayId,
}

/// A display: its full frame and the visible frame (minus menu bar and Dock).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Display {
    /// The display's ID (`CGDirectDisplayID`, this connection's).
    pub id: DisplayId,
    /// Its identity across reconnects and restarts ([`ScreenKey`]; `NONE` when unknown).
    pub key: ScreenKey,
    /// The full frame in global coordinates.
    pub frame: Rect,
    /// The usable frame (no menu bar, no Dock).
    pub visible: Rect,
    /// Where its inactive stages park: the corner with no other display beyond it
    /// ([`crate::engine::corner::park::choose_corner`], chosen by the platform from the arrangement).
    pub corner: Corner,
}

impl Display {
    /// The nominal display used when the platform reports none ([`FALLBACK_DISPLAY`]).
    pub const FALLBACK: Display = FALLBACK_DISPLAY;

    /// True when `frame` sits in this display's park zone at its corner, where macOS really
    /// leaves a parked window (above a bottom Dock too): the one park test
    /// ([`is_parked_in_at`]).
    pub fn parks(&self, frame: Rect) -> bool {
        is_parked_in_at(frame, self.frame, self.visible, self.corner)
    }

    /// True when `frame` shows only a piece at this display's own park corner
    /// ([`is_corner_piece_in`]): out of the park zone ([`Display::parks`]) but where a window
    /// is out of sight all the same. Never a shown frame: [`Display::reach`] brings it on
    /// screen, and a window listed there at a launch or a restore is a card
    /// ([`Display::hides`]).
    pub fn corner_piece(&self, frame: Rect) -> bool {
        is_corner_piece_in(frame, self.frame, self.visible, self.corner)
    }

    /// True when a window at `frame` is out of sight at this display's park corner: in its
    /// park zone ([`Display::parks`]) or a piece at it ([`Display::corner_piece`]).
    pub fn hides(&self, frame: Rect) -> bool {
        self.parks(frame) || self.corner_piece(frame)
    }

    /// `frame` brought within reach on this display ([`reach_in`]): moved only as far as its
    /// title bar needs to be grabbed, never resized, and out of this display's own park zone
    /// (its corner, [`Display::parks`]). Where every restore of the model lands: a frame on
    /// the user's screen that another corner's zone test would catch (a window hung off the
    /// left edge in the upper half) is the user's, and stays (S2). One that would still show
    /// only a piece at the corner ([`Display::corner_piece`]: a grab's width of title bar
    /// there is no window anyone sees) comes on screen, as far as it fits
    /// ([`onto_visible`]), never resized.
    pub fn reach(&self, frame: Rect) -> Rect {
        let out = reach_in(frame, self.visible, self.frame, |f| self.parks(f));
        if !self.corner_piece(out) {
            return out;
        }
        let room = if self.visible.is_degenerate() { self.frame } else { self.visible };
        reach_in(onto_visible(out, room), self.visible, self.frame, |f| self.hides(f))
    }

    /// `frame`, a window's frame on display `from`, carried onto this display: at the same
    /// place relative to the visible frame's top-left corner. Geometry only; the model brings
    /// it within reach the engine's way ([`Model::carried`]).
    pub fn carry(&self, frame: Rect, from: &Display) -> Rect {
        frame.translate(self.visible.x - from.visible.x, self.visible.y - from.visible.y)
    }

    /// True when `key` is this display's known identity.
    pub fn is_keyed(&self, key: ScreenKey) -> bool {
        self.key.known() && self.key == key
    }
}

/// A group of windows shown together.
#[derive(Debug, Clone, PartialEq)]
pub struct Stage {
    /// The stage's ID.
    pub id: StageId,
    /// A name, from config (`[stages] names`) or a `stage:<name>` rule.
    pub name: Option<String>,
    /// The display the stage lives on.
    pub display: DisplayId,
    /// The Space (Desktop) the stage lives on; its windows are all there.
    pub space: SpaceId,
    /// Standard member windows, front to back.
    pub windows: Vec<WindowId>,
    /// The window focused last time the stage was left; focused again on return.
    pub key: Option<WindowId>,
    /// Logical time the stage was last made active.
    pub last_active: u64,
}

/// Where a managed window belongs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Home {
    /// In a stage (children: their parent's stage).
    Stage(StageId),
    /// Pinned: on no stage, visible on every stage, never parked.
    Pinned,
}

/// Everything the model keeps about one managed window.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowState {
    /// The platform's description, kept current by the model's update calls.
    pub meta: WindowMeta,
    /// Stage or pinned.
    pub home: Home,
    /// The frame to restore when the window is shown again. Never inside a park zone.
    pub restore: Rect,
    /// True while the model has the window parked.
    pub parked: bool,
    /// The frame the window had before we fitted it into the stage area (moved it clear of
    /// the strip, or narrowed it). Quit, unpark-all and every safety path put the window
    /// back here; the user resizing the window forgets it, and moving it carries it along.
    pub original: Option<Rect>,
    /// The Space the window was last seen on (for a stage member, its stage's Space).
    pub space: SpaceId,
    /// Seen on every Space ("Assign To: All Desktops"): treated as pinned, never moved
    /// between Spaces and never counted when telling Spaces apart.
    pub sticky: bool,
}

/// The platform's view at decision time.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Observation {
    /// Live frames of onscreen managed windows (parked windows included, if seen).
    pub frames: HashMap<WindowId, Rect>,
    /// Managed windows, front to back.
    pub z_order: Vec<WindowId>,
    /// The focused window, if any.
    pub focused: Option<WindowId>,
}

/// What the platform must do, in the order returned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    /// Move and resize a window (the platform sets size, position, then size again).
    SetFrame {
        /// The window.
        id: WindowId,
        /// The target frame.
        frame: Rect,
    },
    /// Hide a window of a stage not shown. How is the window engine's: the Corner engine
    /// moves it into its display's park zone ([`crate::engine::corner::park_frame`]; macOS
    /// clamps it, that is expected). The model only counts it parked.
    Hide {
        /// The window.
        id: WindowId,
    },
    /// Raise a window (`kAXRaiseAction`).
    Raise {
        /// The window.
        id: WindowId,
    },
    /// Raise, make main and bring the app to the front.
    Focus {
        /// The window.
        id: WindowId,
    },
    /// The model changed: persist state and refresh the strip. Always last.
    StateChanged,
}

/// Where [`Model::send_window`] sends a window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// Stage N (1-based, creation order). N = count + 1 creates a stage; larger is a no-op.
    Number(usize),
    /// A new stage.
    New,
    /// The stage with this name, created if missing.
    Named(String),
}

/// Where Apple's default puts a new window ([`Model::native_target`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeTarget {
    /// Join this stage (the active one, or the app's parked stage, which comes forward).
    Join(StageId),
    /// A stage of its own.
    Fresh,
}

/// Model-wide options, set at construction and updated on config or settings reload.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelOptions {
    /// Apple's Stage Manager settings.
    pub settings: NativeSettings,
    /// Strip ordering and capacity.
    pub strip: StripOptions,
    /// Bundle ids that give a stage its Dock place ([`StripOrder::Dock`]) only when no
    /// other app of the stage has a Dock icon (`[strip] dock_ignore`): an app whose windows
    /// join every stage, such as the Finder, never pulls a stage to its own place.
    pub dock_ignore: Vec<String>,
    /// Stages declared in config (`[stages] names`): created up front in this order, they keep
    /// their numbers and survive being empty.
    pub named_stages: Vec<String>,
    /// Keeping placed windows clear of the strip (off by default; the platform sets it).
    pub fit: FitOptions,
    /// Which window engine hides this model's windows: whom the model asks about frames
    /// (`model/hiding.rs`). The platform sets it from the engine that runs.
    pub engine: EngineKind,
    /// How park frames are asked (`[windows] park_inside`, `park_drop`; the Corner engine's).
    pub park: ParkRequest,
    /// Only the main display is managed (`[displays] main_only`): the model keeps the first
    /// display alone, and a window moved to another is not its own any more
    /// ([`Model::windows_moved_to_display`]).
    pub main_only: bool,
    /// Windows keep the frames their apps give them at a restore even when much smaller than
    /// saved (`[restore] saved_size = false`, Apple's plain behaviour; `saved_size.rs`).
    pub keep_app_frames: bool,
    /// An app that quits and opens again within [`crate::engine::restore::QUIT_KEEP`] gets a
    /// stage of its own, as any newly opened app (`[stages] restore_after_relaunch = false`,
    /// Apple's plain behaviour); by default its windows go back to the stages they were in
    /// ([`quit`]).
    pub relaunch_fresh: bool,
    /// Every minimized window gets a card of its own (`[windows] minimize_keeps_group =
    /// false`, Apple's as recorded for one window); by default a window minimized out of a
    /// stage joins the card of the windows minimized out of it before ([`minimize_group`]).
    /// The default lives in the config schema; this is its opposite, so `false` here is it.
    pub minimize_alone: bool,
}

/// State of a desktop reveal, so a second reveal brings the stage back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Reveal {
    /// The stage that was active before the reveal.
    pub(crate) from: StageId,
    /// The empty stage made active by the reveal.
    pub(crate) desktop: StageId,
}

/// Nominal display used only when the platform reports none, so the model never panics.
const FALLBACK_DISPLAY: Display = Display {
    id: DisplayId(0),
    key: ScreenKey::NONE,
    frame: Rect::new(0.0, 0.0, 1440.0, 900.0),
    visible: Rect::new(0.0, 25.0, 1440.0, 875.0),
    corner: Corner::BottomRight,
};

/// The stage model. See the module docs for the contract.
#[derive(Debug, Clone)]
pub struct Model {
    /// Displays; the first is the main display.
    pub(crate) displays: Vec<Display>,
    /// How many cards each display's strip holds (its height decides), where the platform
    /// said; else [`StripOptions::capacity`].
    pub(crate) capacity: HashMap<DisplayId, usize>,
    /// How placed windows are kept clear of each display's strip (its own strip's width;
    /// round displays-2), where the platform said; else [`ModelOptions::fit`].
    pub(crate) fits: HashMap<DisplayId, FitOptions>,
    /// Stages in creation order (stage N of a Space = its Nth stage in this list).
    pub(crate) stages: Vec<Stage>,
    /// Every managed window, standard and child.
    pub(crate) windows: BTreeMap<WindowId, WindowState>,
    /// The active stage per Space.
    pub(crate) active: HashMap<SpaceId, StageId>,
    /// Strip slots per Space, top to bottom (native order).
    pub(crate) slots: HashMap<SpaceId, Vec<StageId>>,
    /// Pending desktop reveal per Space.
    pub(crate) revealed: HashMap<SpaceId, Reveal>,
    /// Spaces visited so far (and the ones of a new display), in creation order.
    pub(crate) spaces: Vec<Space>,
    /// The Space each display shows now.
    pub(crate) current: HashMap<DisplayId, SpaceId>,
    /// Next synthetic Space id.
    pub(crate) next_space: u64,
    /// Saved Spaces from `state.json` not visited yet this run: their stages are rebuilt on
    /// the first visit ([`Model::arrive`]) and saved again untouched until then.
    pub(crate) leftovers: Vec<super::persist::SavedSpace>,
    /// Windows that moved to the current Space at a Space change, with the Space they came
    /// from: seen there again later, they are on every Space (sticky).
    pub(crate) moved_from: HashMap<WindowId, SpaceId>,
    /// Windows seen on screen on a Space other than their own at consecutive arrivals: how
    /// many in a row ([`spaces::STICKY_HOPS`] make a window sticky).
    pub(crate) hops: HashMap<WindowId, u32>,
    /// Known Spaces found on screen beside the one an arrival chose (more of their windows
    /// on screen than missing) at consecutive arrivals: how many in a row
    /// ([`spaces::BESIDE_ARRIVALS`] and their windows count as moved).
    pub(crate) beside: HashMap<SpaceId, u32>,
    /// What the last arrival did, for the log.
    pub(crate) last_arrival: spaces::ArrivalNote,
    /// Saved windows not on screen yet, per stage, front to back: the stage stays alive with
    /// no card until they come or are given up ([`crate::engine::restore`]).
    pub(crate) pending: HashMap<StageId, Vec<super::persist::SavedWindow>>,
    /// The saved strip order per Space, pending stages included, while any is pending: a
    /// stage that comes back takes its saved place.
    pub(crate) slot_order: HashMap<SpaceId, Vec<StageId>>,
    /// Spaces made from an empty screen while the restore window was open, not adopted yet:
    /// a window matching a saved Desktop's with confidence makes the Space that Desktop (one
    /// for the Desktop shown when saved, two for another).
    pub(crate) provisional: BTreeSet<SpaceId>,
    /// Per provisional Space, the windows that matched a saved Desktop not shown when saved
    /// (its id, the window): a second one adopts it. Only while the restore window is open
    /// (cleared at its end); a window gone takes its vote with it.
    pub(crate) adopt_votes: HashMap<SpaceId, Vec<(u64, WindowId)>>,
    /// Windows placed from a saved entry: how sure the match was and their saved place.
    pub(crate) restored: HashMap<WindowId, Restored>,
    /// The saved stage each stage stands for (built from it, or its part on another Desktop
    /// after a restart; `pool.rs`).
    pub(crate) kin: HashMap<StageId, pool::Kin>,
    /// Parts of another Desktop's saved stage (`pool.rs`): their place among the parts in the
    /// strip.
    pub(crate) pool_rank: HashMap<StageId, pool::Rank>,
    /// Windows placed from another Desktop's saved entry (`pool.rs`), with the saved stage
    /// they stand for.
    pub(crate) pooled: HashMap<WindowId, pool::Kin>,
    /// Windows the pool placed from another Desktop's saved entry, with that saved Desktop,
    /// in the order they came back, for the restore's line (`away.rs`).
    pub(crate) away: Vec<(WindowId, u64)>,
    /// Stages of saved Desktops not visited that the pool emptied (moved whole to a part):
    /// kept in place so stage indices hold, left out of `state.json`.
    pub(crate) pooled_out: HashSet<(u64, usize)>,
    /// Saved stages merged into another stage (the review of 10-21, R5): a stray of one
    /// (`pool.rs`) joins the stage it was merged into, when that is on its Desktop, instead
    /// of making the old stage again.
    pub(crate) merged: HashMap<pool::Kin, StageId>,
    /// Windows the window server listed on screen when the model was built that Accessibility
    /// did not list then (their app did not answer at launch): found later, they were there all
    /// along, so they never bring their stage forward ([`Model::set_launch_listed`]).
    pub(crate) launch_listed: HashSet<WindowId>,
    /// Standard windows of the Desktop a removed display showed, moved onto the main
    /// display's Desktop (`adopt_display`), until an arrival on the main display carries
    /// them or shows another Desktop without them (a notice of their own Desktop keeps them),
    /// or a screen comes or goes (the same screens reported again, their Dock or resolution
    /// changed, keep them): macOS may put them on another Desktop of the main display
    /// and show that one, where their stages come whole ([`Model::carry_adopted`]).
    pub(crate) adopted: BTreeSet<WindowId>,
    /// Windows hidden in a stage of a Desktop of a screen that went, at that change (but those
    /// [`Self::adopted`], whose stages [`Model::carry_adopted`] takes whole): one listed on
    /// another Desktop while the Spaces engine watches the screen gone stays in its stage,
    /// hidden again ([`ArrivalNote::kept_hidden`]). Set again at each change of the screens;
    /// cleared when the watch ends ([`Model::set_display_watch`]); a window gone leaves it.
    pub(crate) handed_hidden: HashSet<WindowId>,
    /// Desktops not shown whose front stage left them (the lid closed: the laptop's front,
    /// brought in front on the 5K's first Desktop, carried whole to the second one macOS
    /// slid to, [`Model::carry_adopted`]): their most recent card comes forward when they
    /// show again, never an empty front ([`Model::forward_after_emptied`]).
    pub(crate) front_owed: BTreeSet<SpaceId>,
    /// An arrival leaves out windows first seen on the Desktop still shown
    /// ([`Model::set_hold_arrivals`]).
    pub(crate) hold_arrivals: bool,
    /// The Spaces engine watches a screen gone: [`Self::handed_hidden`] windows listed on
    /// another Desktop stay in their stages ([`Model::set_display_watch`]).
    pub(crate) display_watch: bool,
    /// Windows the platform's own switch just showed while macOS slid to another Desktop,
    /// for the next arrival only ([`Model::set_slide_carried`]).
    pub(crate) slide_carried: HashSet<WindowId>,
    /// Windows the launch's first arrival moved to the screen their saved stage is on (that
    /// screen's Desktop not formed yet; `pool.rs`, [`Model::screen_claims`]), at their saved
    /// frame there: that screen's arrival takes them with its own ([`Model::arrive`]).
    pub(crate) travellers: Vec<WindowMeta>,
    /// How many Desktops macOS keeps for each screen, by the screen's identity, as the
    /// platform read them (`com.apple.spaces`, read only; [`Model::set_desktop_counts`]):
    /// a screen with one Desktop is the one its single saved Desktop was on, whatever the
    /// windows listed on it ([`Model::arrive`]). Empty when unknown.
    pub(crate) desktop_counts: HashMap<ScreenKey, u32>,
    /// Standard windows placed by Apple's rule while restore re-matches run
    /// ([`crate::engine::restore::Restore::rematching`]; they matched no saved window then):
    /// scored again when their title changes ([`Model::window_retitled`]).
    pub(crate) rescore: HashSet<WindowId>,
    /// Windows the user touched (focused by a click or key, moved or resized, their stage
    /// switched to): never moved by a re-match ([`Model::touch_window`]).
    pub(crate) touched: HashSet<WindowId>,
    /// Stages that went when the restore window's end moved their voter into its saved stage
    /// (`pool.rs`), with that window: a card click or a number pressed for one follows it
    /// ([`Model::follow_stage`]).
    pub(crate) followed: HashMap<StageId, WindowId>,
    /// Saved entries of windows whose app quit, kept a while for `state.json` and for the
    /// app's windows if it opens again (round 8H, [`quit`]).
    pub(crate) quit: Vec<QuitWindow>,
    /// The wall clock (Unix seconds) as the platform last gave it to [`Model::prune_quit`]:
    /// how old the entries of [`Model::quit`] are when a relaunched app's window shows.
    pub(crate) quit_clock: u64,
    /// The frames of windows whose app quit, kept a day for a window it opens again in the
    /// park zone (W2, [`quit`]).
    pub(crate) quit_frames: Vec<quit::QuitFrame>,
    /// The Desktops a relaunched app's window may be taken to, by the window server's ids:
    /// every Desktop it lists now, when the window engine can put a window on a Desktop that
    /// does not show; `None` when it cannot ([`Model::set_desktops_to_cross`]).
    pub(crate) cross_desks: Option<BTreeSet<u64>>,
    /// What the last new window of a relaunched app did ([`Model::take_rejoined`]).
    pub(crate) rejoined: Option<quit::Rejoined>,
    /// The restore's session and mode.
    pub(crate) restore: super::restore::Restore,
    /// Windows owed their saved frame when first shown (`saved_size.rs`).
    pub(crate) owed: HashMap<WindowId, saved_size::Owed>,
    /// Each standard window's frame per screen setup, the most recent setup first
    /// (`[displays] frames_per_setup`, `setup_frames.rs`).
    pub(crate) setup_frames: HashMap<WindowId, Vec<super::setup_frames::SetupFrame>>,
    /// Windows a settle found on another screen than their frame's for the setup now, with
    /// that frame: kept as it is until the window is on that screen again or the person
    /// moves, resizes or clicks it (`setup_frames.rs`).
    pub(crate) setup_owed: HashMap<WindowId, super::setup_frames::SetupFrame>,
    /// What the last placement from a pending entry did, for the log.
    pub(crate) last_pending: Option<PendingNote>,
    /// The Dock's application items in order, as the platform last read them ("Follow the
    /// Dock", [`StripOrder::Dock`]).
    pub(crate) dock: Vec<DockApp>,
    /// Apps hidden now (⌘H, Hide Others, an app hiding itself; `hidden.rs`): their windows
    /// show on no card, and a stage of theirs alone leaves the strip until they are unhidden.
    pub(crate) hidden_apps: HashSet<Pid>,
    /// Stages that left their strip slot because their apps were hidden, with that slot's
    /// index: unhidden, they come back there (`hidden.rs`).
    pub(crate) hidden_slots: HashMap<StageId, usize>,
    /// The cards minimizes made, one per stage the windows came out of, as the last minimize
    /// left each ([`minimize_group`]; not saved).
    pub(crate) minimized: Vec<minimize_group::MinimizedCard>,
    /// Logical clock for stage recency.
    pub(crate) clock: u64,
    /// Next stage ID.
    pub(crate) next_stage: u64,
    /// The window server's Desktops bound to the model's Spaces, by the window server's id
    /// (`desks.rs`): one id, one Space. Empty under an engine with no listing.
    pub(crate) desks: BTreeMap<u64, desks::Bound>,
    /// The bindings `state.json` saved, kept to be written again for the saved Spaces not
    /// visited yet (`desks.rs`).
    pub(crate) saved_desks: Vec<desks::SavedDesk>,
    /// Options.
    pub(crate) options: ModelOptions,
}

impl Model {
    /// A model for `displays` (the first is the main display), each showing a Space of its
    /// own. Declared named stages are created on the main display's Space; the first becomes
    /// active, else an empty stage does. Every other display gets an empty active stage.
    pub fn new(displays: Vec<Display>, options: ModelOptions) -> Self {
        let mut displays = if displays.is_empty() {
            vec![FALLBACK_DISPLAY]
        } else {
            displays
        };
        if options.main_only {
            displays.truncate(1);
        }
        let mut model = Self {
            displays,
            capacity: HashMap::new(),
            fits: HashMap::new(),
            stages: Vec::new(),
            windows: BTreeMap::new(),
            active: HashMap::new(),
            slots: HashMap::new(),
            revealed: HashMap::new(),
            spaces: Vec::new(),
            current: HashMap::new(),
            next_space: 1,
            leftovers: Vec::new(),
            moved_from: HashMap::new(),
            hops: HashMap::new(),
            beside: HashMap::new(),
            last_arrival: spaces::ArrivalNote::default(),
            pending: HashMap::new(),
            slot_order: HashMap::new(),
            provisional: BTreeSet::new(),
            adopt_votes: HashMap::new(),
            restored: HashMap::new(),
            kin: HashMap::new(),
            pool_rank: HashMap::new(),
            pooled: HashMap::new(),
            away: Vec::new(),
            pooled_out: HashSet::new(),
            merged: HashMap::new(),
            launch_listed: HashSet::new(),
            adopted: BTreeSet::new(),
            handed_hidden: HashSet::new(),
            front_owed: BTreeSet::new(),
            hold_arrivals: false,
            display_watch: false,
            slide_carried: HashSet::new(),
            travellers: Vec::new(),
            desktop_counts: HashMap::new(),
            rescore: HashSet::new(),
            touched: HashSet::new(),
            followed: HashMap::new(),
            quit: Vec::new(),
            quit_clock: 0,
            quit_frames: Vec::new(),
            cross_desks: None,
            rejoined: None,
            restore: super::restore::Restore::default(),
            owed: HashMap::new(),
            setup_frames: HashMap::new(),
            setup_owed: HashMap::new(),
            last_pending: None,
            dock: Vec::new(),
            hidden_apps: HashSet::new(),
            hidden_slots: HashMap::new(),
            minimized: Vec::new(),
            clock: 0,
            next_stage: 1,
            desks: BTreeMap::new(),
            saved_desks: Vec::new(),
            options,
        };
        let ids: Vec<DisplayId> = model.displays.iter().map(|d| d.id).collect();
        for id in &ids {
            let space = model.new_space(*id);
            model.current.insert(*id, space);
        }
        let names = model.options.named_stages.clone();
        let main = model.current_space(ids[0]);
        model.declare_stages(main, &names);
        for id in ids {
            let space = model.current_space(id);
            model.ensure_active(space);
        }
        model.normalize_slots();
        model
    }

    // ----- read access -------------------------------------------------------------------

    /// The displays; the first is the main display.
    pub fn displays(&self) -> &[Display] {
        &self.displays
    }

    /// The main display.
    pub fn main_display(&self) -> &Display {
        &self.displays[0]
    }

    /// The display with this identity, when connected.
    pub fn display_keyed(&self, key: ScreenKey) -> Option<&Display> {
        self.displays.iter().find(|d| d.is_keyed(key))
    }

    /// The display a Space belongs to (the main one for an unknown Space).
    pub fn display_of_space(&self, space: SpaceId) -> DisplayId {
        self.space_display(space)
    }

    /// The strip capacity of a Space's display ([`Model::set_display_capacity`], else
    /// [`StripOptions::capacity`]).
    pub fn capacity_of(&self, space: SpaceId) -> usize {
        let display = self.space_display(space);
        self.capacity.get(&display).copied().unwrap_or(self.options.strip.capacity)
    }

    /// Stages of every Space in creation order (see [`Model::stages_in`] for one Space's).
    pub fn stages(&self) -> &[Stage] {
        &self.stages
    }

    /// A stage by ID.
    pub fn stage(&self, id: StageId) -> Option<&Stage> {
        self.stages.iter().find(|s| s.id == id)
    }

    /// The 1-based hotkey number of a stage: its place among its Space's stages
    /// ([`Model::place_order`]).
    pub fn stage_number(&self, id: StageId) -> Option<usize> {
        let space = self.stage(id)?.space;
        self.place_order(space).iter().position(|s| s.id == id).map(|i| i + 1)
    }

    /// The active stage of a display (on the Space it shows now).
    pub fn active_stage(&self, display: DisplayId) -> Option<StageId> {
        self.active.get(&self.current_space(display)).copied()
    }

    /// The active stage of a Space.
    pub fn active_stage_in(&self, space: SpaceId) -> Option<StageId> {
        self.active.get(&space).copied()
    }

    /// The active stage of the main display.
    pub fn main_active_stage(&self) -> Option<StageId> {
        self.active_stage(self.main_display().id)
    }

    /// True when `stage` is the front stage of a Desktop some screen shows now, whichever
    /// screen: its windows are on screen, not cards (the review's switching 1: the
    /// main screen's front alone made every window of the laptop's front "elsewhere").
    pub fn stage_in_front(&self, stage: StageId) -> bool {
        self.stage(stage).is_some_and(|s| self.is_shown_space(s.space) && self.active.get(&s.space) == Some(&stage))
    }

    /// True while the main display shows the desktop a wallpaper click revealed: the empty
    /// stage the reveal made active is still active and still empty.
    pub fn desktop_revealed(&self) -> bool {
        let space = self.current_space(self.main_display().id);
        self.revealed.get(&space).is_some_and(|r| {
            self.active.get(&space) == Some(&r.desktop) && self.stage(r.desktop).is_some_and(|s| s.windows.is_empty())
        })
    }

    /// A managed window by ID.
    pub fn window(&self, id: WindowId) -> Option<&WindowState> {
        self.windows.get(&id)
    }

    /// Every managed window, by ID.
    pub fn windows(&self) -> impl Iterator<Item = &WindowState> {
        self.windows.values()
    }

    /// The stage a window belongs to (`None` for pinned or unknown windows).
    pub fn stage_of(&self, id: WindowId) -> Option<StageId> {
        match self.windows.get(&id)?.home {
            Home::Stage(s) => Some(s),
            Home::Pinned => None,
        }
    }

    /// Pinned standard windows.
    pub fn pinned(&self) -> Vec<WindowId> {
        self.windows
            .values()
            .filter(|w| w.home == Home::Pinned && w.meta.role == WindowRole::Standard)
            .map(|w| w.meta.id)
            .collect()
    }

    /// Every window a safety path must move back, with where to: parked windows and windows
    /// we fitted into the stage area. The target is the window's pre-fit frame when it has one
    /// (exactly, so its size comes back), else its restore frame brought within reach
    /// ([`Display::reach`]).
    pub fn safety_targets(&self) -> Vec<(WindowId, Rect)> {
        self.windows
            .values()
            .filter(|w| w.parked || w.original.is_some())
            .map(|w| (w.meta.id, self.safety_target(w)))
            .collect()
    }

    pub(crate) fn safety_target(&self, w: &WindowState) -> Rect {
        let d = w.meta.display;
        match w.original {
            Some(o) if !o.is_degenerate() && !self.no_restore(d, o) => o,
            Some(o) => self.within_reach(d, o),
            None => self.within_reach(d, w.restore),
        }
    }

    /// Sets how placed windows are kept clear of the strip (every display's, unless
    /// [`Model::set_display_fit`] said otherwise for one).
    pub fn set_fit(&mut self, fit: FitOptions) {
        self.options.fit = fit;
        self.fits.clear();
    }

    /// Sets how placed windows are kept clear of one display's strip (its own column:
    /// `[windows] fit` against the strip of the window's own screen, round displays-2).
    pub fn set_display_fit(&mut self, display: DisplayId, fit: FitOptions) {
        self.fits.insert(display, fit);
    }

    /// The fit in force on `display` ([`Model::set_display_fit`], else [`ModelOptions::fit`]).
    pub fn fit_of(&self, display: DisplayId) -> FitOptions {
        self.fits.get(&self.known_display(display)).copied().unwrap_or(self.options.fit)
    }

    /// How park frames are asked from now on (windows parked already stay where they are).
    pub fn set_park_request(&mut self, req: ParkRequest) {
        self.options.park = req;
    }

    /// Which window engine's answers the model asks from now on ([`ModelOptions::engine`]):
    /// the controller's fallback mid-run to the Corner engine. Windows hidden stay counted
    /// hidden; the controller hides them again the new engine's way.
    ///
    /// The Desktops' bindings stay: the window server's Desktops are read under every engine
    /// (`desks.rs`), and a Desktop is the same one whichever engine hides its windows.
    pub fn set_engine(&mut self, engine: crate::engine::recovery::EngineKind) {
        self.options.engine = engine;
    }

    /// Every parked window with its restore frame.
    pub fn parked_windows(&self) -> Vec<(WindowId, Rect)> {
        self.windows
            .values()
            .filter(|w| w.parked)
            .map(|w| (w.meta.id, w.restore))
            .collect()
    }

    /// The options in force.
    pub fn options(&self) -> &ModelOptions {
        &self.options
    }

    /// Replaces Apple's settings after the platform re-read them.
    pub fn set_settings(&mut self, settings: NativeSettings) {
        self.options.settings = settings;
    }

    // ----- internal helpers --------------------------------------------------------------

    pub(crate) fn display(&self, id: DisplayId) -> &Display {
        self.displays
            .iter()
            .find(|d| d.id == id)
            .unwrap_or(&self.displays[0])
    }

    pub(crate) fn known_display(&self, id: DisplayId) -> DisplayId {
        self.display(id).id
    }

    pub(crate) fn stage_mut(&mut self, id: StageId) -> Option<&mut Stage> {
        self.stages.iter_mut().find(|s| s.id == id)
    }

    pub(crate) fn is_active(&self, stage: StageId) -> bool {
        self.active.values().any(|&s| s == stage)
    }

    pub(crate) fn is_declared(&self, name: &str) -> bool {
        self.options
            .named_stages
            .iter()
            .any(|n| n.eq_ignore_ascii_case(name))
    }

    /// The stage of `space` named `name` (case-insensitive).
    pub(crate) fn find_named(&self, space: SpaceId, name: &str) -> Option<StageId> {
        self.stages
            .iter()
            .find(|s| {
                s.space == space
                    && s.name
                        .as_deref()
                        .is_some_and(|n| n.eq_ignore_ascii_case(name))
            })
            .map(|s| s.id)
    }

    /// The display an operation acts on: the focused window's, else the main display.
    pub(crate) fn current_display(&self, obs: &Observation) -> DisplayId {
        obs.focused
            .and_then(|id| self.windows.get(&id))
            .map(|w| self.known_display(w.meta.display))
            .unwrap_or(self.displays[0].id)
    }

    /// The Space an operation acts on: the one the current display shows.
    pub(crate) fn current_space_for(&self, obs: &Observation) -> SpaceId {
        self.current_space(self.current_display(obs))
    }

    pub(crate) fn tick(&mut self) -> u64 {
        self.clock += 1;
        self.clock
    }

    /// A new stage on `space` (and its display).
    pub(crate) fn create_stage(&mut self, space: SpaceId, name: Option<String>) -> StageId {
        let id = StageId(self.next_stage);
        self.next_stage += 1;
        let display = self.space_display(space);
        self.stages.push(Stage {
            id,
            name,
            display,
            space,
            windows: Vec::new(),
            key: None,
            last_active: 0,
        });
        id
    }

    /// Creates any declared stage that does not exist yet on `space`.
    pub(crate) fn declare_stages(&mut self, space: SpaceId, names: &[String]) {
        for name in names {
            if self.find_named(space, name).is_none() {
                self.create_stage(space, Some(name.clone()));
            }
        }
    }

    /// Gives `space` an active stage if it has none: its first stage if any, else a new one.
    pub(crate) fn ensure_active(&mut self, space: SpaceId) -> StageId {
        if let Some(&s) = self.active.get(&space) {
            return s;
        }
        let stage = match self.stages.iter().find(|s| s.space == space) {
            Some(s) => s.id,
            None => self.create_stage(space, None),
        };
        self.active.insert(space, stage);
        let t = self.tick();
        if let Some(s) = self.stage_mut(stage) {
            s.last_active = t;
        }
        stage
    }

    /// The standard window a window stands for: itself, or the parent chain of a child.
    pub(crate) fn resolve_standard(&self, id: WindowId) -> Option<WindowId> {
        let mut cur = id;
        for _ in 0..8 {
            let w = self.windows.get(&cur)?;
            match w.meta.role {
                WindowRole::Standard => return Some(cur),
                WindowRole::Child { parent: Some(p) } if self.windows.contains_key(&p) => cur = p,
                WindowRole::Child { .. } => return None,
            }
        }
        None
    }

    /// The windows [`Model::window_left_space`] lets go of for `id`: the standard window it
    /// stands for and that window's children (empty when it has none).
    pub fn group_of(&self, id: WindowId) -> Vec<u32> {
        let Some(top) = self.resolve_standard(id) else { return Vec::new() };
        std::iter::once(top).chain(self.children_of(top)).map(|w| w.0).collect()
    }

    /// Children (direct and nested) of a window, in ID order.
    pub(crate) fn children_of(&self, id: WindowId) -> Vec<WindowId> {
        let mut out = Vec::new();
        let mut frontier = vec![id];
        while let Some(p) = frontier.pop() {
            for w in self.windows.values() {
                if w.meta.role == (WindowRole::Child { parent: Some(p) })
                    && !out.contains(&w.meta.id)
                {
                    out.push(w.meta.id);
                    frontier.push(w.meta.id);
                }
            }
        }
        out
    }

    /// Children whose home is `home` (all children follow their parent's home).
    pub(crate) fn children_in(&self, home: Home) -> Vec<WindowId> {
        self.windows
            .values()
            .filter(|w| matches!(w.meta.role, WindowRole::Child { .. }) && w.home == home)
            .map(|w| w.meta.id)
            .collect()
    }

    /// Sets the home of a window and all its children.
    pub(crate) fn set_home(&mut self, id: WindowId, home: Home, display: DisplayId) {
        let mut ids = self.children_of(id);
        ids.push(id);
        for i in ids {
            if let Some(w) = self.windows.get_mut(&i) {
                w.home = home;
                w.meta.display = display;
            }
        }
    }

    /// Records `frame` as a window's restore frame unless it is unusable (degenerate, or one
    /// of our own hides: [`Model::lands_hidden`]). Returns whether it was taken.
    ///
    /// A frame that differs from the restore frame is the user's: resizing forgets the
    /// window's pre-fit frame, moving carries it along by the same offset. A frame in the park
    /// zone that is not where a park of the window lands is the user's too (S3: a window
    /// pushed into the corner by hand is recorded there, and comes back pulled just within
    /// reach, [`Model::within_reach`], not at an older frame). Under the Spaces engine the
    /// one frame never taken is a lend's park ([`Model::lend_parked`]).
    pub(crate) fn record_frame(&mut self, id: WindowId, frame: Rect) -> bool {
        self.record(id, frame, true)
    }

    /// Like [`Model::record_frame`] for a frame that results from our own action (macOS may
    /// have clamped what we asked for): the pre-fit frame is kept as it is, and no frame in
    /// the park zone is taken (our own parks report back here).
    pub(crate) fn record_own_frame(&mut self, id: WindowId, frame: Rect) -> bool {
        self.record(id, frame, false)
    }

    fn record(&mut self, id: WindowId, frame: Rect, by_user: bool) -> bool {
        // A frame that is not finite (a garbled Accessibility answer) never enters the
        // model: nothing could save it (`state.json` has no NaN) or park against it.
        if !frame.is_finite() {
            return false;
        }
        let Some(w) = self.windows.get(&id) else {
            return false;
        };
        // A lend's park (the Spaces engine): the engine's frame, on its way to the one the
        // window's switch sets, never its restore frame. It is where the window is counted:
        // a Corner copy's park lands at the same frame, and a window counted at its own frame
        // there was never moved out of the corner (a Corner copy's window handed to a Spaces
        // run, live 11-28); counted in the corner, its show sets its own frame.
        if self.lend_parked(w, frame) {
            if let Some(w) = self.windows.get_mut(&id) {
                w.meta.frame = frame;
            }
            return false;
        }
        let ours = self.no_restore(w.meta.display, frame) && (!by_user || self.lands_hidden(w, frame));
        let usable = !frame.is_degenerate() && !ours;
        if let Some(w) = self.windows.get_mut(&id) {
            w.meta.frame = frame;
        }
        if usable {
            if by_user {
                self.forgive_saved_size(id);
                self.move_restore(id, frame);
            } else if let Some(w) = self.windows.get_mut(&id) {
                w.restore = frame;
            }
        }
        usable
    }

    /// Makes `frame` window `id`'s restore frame as the user's move or resize: a resize
    /// forgets its pre-fit frame (`original`), a move carries it along by the same offset, so
    /// a safety path never returns the window to where it was before (E4).
    pub(crate) fn move_restore(&mut self, id: WindowId, frame: Rect) {
        let Some(w) = self.windows.get_mut(&id) else { return };
        if let Some(o) = w.original
            && !same_frame(frame, w.restore)
        {
            w.original = if !same_size(frame, w.restore) || same_size(frame, o) {
                None
            } else {
                Some(o.translate(frame.x - w.restore.x, frame.y - w.restore.y))
            };
        }
        w.restore = frame;
    }

    /// Fits a standard, non-pinned window's restore frame into the stage area
    /// ([`fit_frame`]) when fitting is on; remembers the frame it had before (once). Returns
    /// true when the restore frame changed.
    pub(crate) fn fit_window(&mut self, id: WindowId) -> bool {
        let Some(w) = self.windows.get(&id) else {
            return false;
        };
        // The window's own display's strip (round displays-2).
        let fit = self.fit_of(w.meta.display);
        if !fit.active() {
            return false;
        }
        if w.meta.role != WindowRole::Standard || w.home == Home::Pinned {
            return false;
        }
        let (visible, from) = (self.display(w.meta.display).visible, self.within_reach(w.meta.display, w.restore));
        let to = fit_frame(from, stage_area(visible, fit.inset), fit.shrink);
        if same_frame(to, from) {
            return false;
        }
        if let Some(w) = self.windows.get_mut(&id) {
            w.original.get_or_insert(w.restore);
            w.restore = to;
        }
        true
    }

    /// Parks one window (no-op for pinned windows).
    pub(crate) fn park_window(&mut self, id: WindowId, actions: &mut Vec<Action>) {
        let Some(w) = self.windows.get(&id) else {
            return;
        };
        if w.home == Home::Pinned {
            return;
        }
        if let Some(w) = self.windows.get_mut(&id) {
            w.parked = true;
        }
        actions.push(Action::Hide { id });
    }

    /// Brings one window to its restore frame, fitted into the stage area first, within reach
    /// ([`Display::reach`]: exactly its own frame unless its title bar could not be grabbed).
    pub(crate) fn restore_window(&mut self, id: WindowId, actions: &mut Vec<Action>) {
        // A window its app reopened much smaller than saved: its saved frame, once.
        self.pay_saved_size(id);
        self.fit_window(id);
        let Some(w) = self.windows.get(&id) else {
            return;
        };
        let frame = self.within_reach(w.meta.display, w.restore);
        if let Some(w) = self.windows.get_mut(&id) {
            w.parked = false;
        }
        actions.push(Action::SetFrame { id, frame });
    }

    /// Saves the live state of a stage from `obs`: frames, z-order, key window.
    pub(crate) fn capture(&mut self, stage: StageId, obs: &Observation) {
        let Some(s) = self.stage(stage) else { return };
        let mut ids = s.windows.clone();
        ids.extend(self.children_in(Home::Stage(stage)));
        for id in ids {
            if let Some(&f) = obs.frames.get(&id) {
                self.record_frame(id, f);
            }
        }
        let focused_member = obs.focused.and_then(|f| self.resolve_standard(f));
        let Some(s) = self.stage_mut(stage) else {
            return;
        };
        let z = |id: &WindowId| {
            obs.z_order
                .iter()
                .position(|x| x == id)
                .unwrap_or(usize::MAX)
        };
        s.windows.sort_by_key(z);
        s.key = match focused_member {
            Some(f) if s.windows.contains(&f) => Some(f),
            _ => s.windows.first().copied(),
        };
    }

    /// Makes standard member `id` of `stage` its key window and its front member (first in
    /// `windows`), as the user asked for it (an activation of its app, its focus, a sliver let
    /// go): the stage's next show raises it last and focuses it. A no-op for a window that is
    /// not a standard member of `stage`.
    pub(crate) fn make_key(&mut self, stage: StageId, id: WindowId) {
        let Some(s) = self.stage_mut(stage) else { return };
        let Some(at) = s.windows.iter().position(|&w| w == id) else { return };
        let w = s.windows.remove(at);
        s.windows.insert(0, w);
        s.key = Some(id);
    }

    /// Parks a stage's members and children.
    pub(crate) fn park_stage(&mut self, stage: StageId, actions: &mut Vec<Action>) {
        let Some(s) = self.stage(stage) else { return };
        let mut ids = s.windows.clone();
        ids.extend(self.children_in(Home::Stage(stage)));
        for id in ids {
            self.park_window(id, actions);
        }
    }

    /// The window a show of `members` (a stage's standard windows, front to back) raises last
    /// and focuses: `key` when it is one of them, else their first. Never a hidden app's
    /// window while another member's app is not hidden ([`Model::app_hidden`]): its focus
    /// would make the hidden app frontmost and unhide it, where Apple's shows such a stage by
    /// its other windows and leaves the app hidden. A stage of hidden apps alone keeps its
    /// key: asked for (by its number), it comes with its app.
    pub(crate) fn focus_key(&self, key: Option<WindowId>, members: &[WindowId]) -> Option<WindowId> {
        let key = key.filter(|k| members.contains(k)).or(members.first().copied());
        if self.hidden_apps.is_empty() {
            return key;
        }
        let shown = |id: &WindowId| self.windows.get(id).is_some_and(|w| !self.hidden_apps.contains(&w.meta.pid));
        key.filter(shown).or_else(|| members.iter().copied().find(shown)).or(key)
    }

    /// Shows a stage: restore frames, raise back to front (each window's children right after
    /// it), the key window and its children raised last whatever their place in the order,
    /// then focus the key window: no other window, of its app or another, is raised between
    /// the key's raise and its focus.
    pub(crate) fn show_stage(&mut self, stage: StageId, actions: &mut Vec<Action>) {
        let Some(s) = self.stage(stage) else { return };
        let members = s.windows.clone();
        let key = self.focus_key(s.key, &members);
        let orphans: Vec<WindowId> = self
            .children_in(Home::Stage(stage))
            .into_iter()
            .filter(|&c| self.resolve_standard(c).is_none())
            .collect();
        let mut order = Vec::new();
        for &m in members.iter().rev().filter(|&&m| Some(m) != key) {
            order.push(m);
            order.extend(self.children_of(m));
        }
        order.extend(orphans);
        if let Some(k) = key {
            order.push(k);
            order.extend(self.children_of(k));
        }
        for &id in &order {
            self.restore_window(id, actions);
        }
        for &id in &order {
            actions.push(Action::Raise { id });
        }
        if let Some(k) = key {
            actions.push(Action::Focus { id: k });
        }
    }

    /// True when a stage must be kept: active, has a standard member or a pending window, or
    /// is declared.
    pub(crate) fn stage_is_alive(&self, stage: StageId) -> bool {
        let Some(s) = self.stage(stage) else {
            return false;
        };
        self.is_active(stage)
            || !s.windows.is_empty()
            || self.has_pending(stage)
            || s.name.as_deref().is_some_and(|n| self.is_declared(n))
    }

    /// Removes a stage that is no longer alive. Children left in it (orphans) move to the
    /// Space's active stage and are shown, so no parked window is ever forgotten.
    pub(crate) fn drop_if_dead(&mut self, stage: StageId, actions: &mut Vec<Action>) {
        let Some(space) = self.stage(stage).map(|s| s.space) else {
            return;
        };
        if self.stage_is_alive(stage) {
            return;
        }
        let leftovers = self.children_in(Home::Stage(stage));
        self.stages.retain(|s| s.id != stage);
        self.pending.remove(&stage);
        self.kin.remove(&stage);
        self.pool_rank.remove(&stage);
        self.revealed
            .retain(|_, r| r.from != stage && r.desktop != stage);
        if let Some(slots) = self.slots.get_mut(&space) {
            slots.retain(|&s| s != stage);
        }
        let to = self.ensure_active(space);
        for c in leftovers {
            if let Some(w) = self.windows.get_mut(&c) {
                w.home = Home::Stage(to);
                if w.parked {
                    self.restore_window(c, actions);
                }
            }
        }
    }
}
