//! The desktop in the park corner, as a still: the corner patch's picture whenever one can be
//! taken (round desktop-still-patch, [`crate::engine::corner::patch_still`]: exact by construction,
//! icons, widgets and any wallpaper included), and a switch's cover where a Finder desktop icon
//! lies under the corner (round 8L3), so an activation (⌘Tab, a Dock click) grows from its card
//! on a desktop with icons there too.
//!
//! For the patch ([`for_patch`]) a still is kept fresh while slivers show, even with no input
//! (only a locked screen or a sleeping display rests it), and taken again on a Desktop's
//! arrival once its slide settled, when the icons in the corner change, [`AGAIN_AFTER_TOUCH`]
//! after a press on the desktop or a release in the corner ([`touched`]), [`FADE`] after the
//! wallpaper changed ([`wallpaper_changed`]) or the frame the clock predicts is due
//! ([`set_frame_due`]), and once more after the screen was unlocked or the display woke, else
//! on the timer at the pace [`sp::pace`] gives (round corner-still-pace): every
//! [`REFRESH_EVERY`] where anything in the corner can change unheard (an icon, a widget, a
//! wallpaper that changes by itself, another app's window at the desktop's level, or any of
//! them not known; [`REFRESH_FALLBACK`] through ScreenCaptureKit with no icon there), and
//! only every [`REST_BACKSTOP`] where the wallpaper alone lies there and its every change is
//! heard ([`set_wallpaper`]; the desktop-level windows in the block looked at every
//! [`sp::DESK_EVERY`] meanwhile, [`keep_fresh`]). A pace that ends a rest takes a still at
//! once, and the pace is logged when it changes.
//!
//! The corner patch draws the desktop picture from its file, so it cannot stand for a corner
//! with icons on it ([`crate::engine::corner::corner_patch`]), and 8L2 gave such a desktop the instant
//! arrival. This keeps a still of the corner block ([`block`]) of the desktop-level windows
//! only (the picture and what lies on it, nothing else), taken by the window server's own
//! call first and through ScreenCaptureKit where that call does not work or is not proven
//! ([`super::desktop_fast::take`], round desktop-still; ScreenCaptureKit's is
//! [`super::capture::capture_desktop`]), fresh while it is wanted ([`keep_fresh`], from the WM thread at every
//! corner patch plan): macOS raises the activated windows in the corner before the app hears
//! of the activation, and a capture started then would come after the overlay's first frame.
//!
//! A still stands for the corner ([`usable`]) only for the Desktop it was taken on (the WM
//! thread's count of Space changes), the same display frame, the same icons in the corner
//! ([`zone`]; when they are not known, by its age alone), and at most as old as its pace
//! allows ([`sp::Pace::max_age`]: [`MAX_AGE`], longer at rest); an
//! appearance or display change drops it ([`forget`]). Quiet as every capture is: nothing is
//! taken while captures are off, Screen Recording is missing or window captures have not
//! worked yet ([`super::capture::desktop_may_capture`]); then a switch has no still and an
//! activation arrives at once (8L2).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use objc2_core_foundation::CFRetained;
use objc2_core_graphics::CGImage;

use super::capture::{self, DesktopStill};
use super::desktop_fast::{self, Way};
use super::{pixels, wallpaper};
use crate::engine::geometry::Rect;
use crate::engine::corner::park::Corner;
use crate::engine::corner::patch_still::{self as ps, AGAIN_AFTER_TOUCH, Block, FADE, Still};
use crate::engine::corner::still_pace::{self as sp, DeskTrack, Pace, PaceFacts, Widgets};
use crate::engine::wallpaper as wp;

/// The side (points) of the square at the display's bottom-right corner always captured: the
/// most a switch's cover paints there ([`crate::engine::corner::corner_patch::COVER_CAP`], round 8L6),
/// so a still holds any cover; it grows to hold the patch's rectangle when that is bigger
/// ([`block`]).
pub const BLOCK: f64 = crate::engine::corner::corner_patch::COVER_CAP;

/// The side (points) of the square at the corner whose icons a still is keyed by ([`zone`]):
/// any cover lies inside it with room to spare.
pub const ZONE: f64 = 640.0;

/// The timer's paces and the age a still may stand for the corner: the rule's
/// ([`sp::pace`], round corner-still-pace).
pub use sp::{MAX_AGE, REFRESH_EVERY, REFRESH_FALLBACK, REST_BACKSTOP};

/// After a capture that could not be taken or failed, the next try waits this long.
pub const RETRY: Duration = Duration::from_secs(3);

/// After a still was taken, the next one waits at least this long (a burst of reasons, an
/// icon dragged about the corner, takes one still a moment, not one each).
pub const MIN_GAP: Duration = Duration::from_millis(500);

/// A capture not answered after this long is given up (the next one may start).
const STALL: Duration = Duration::from_secs(5);

/// What a still is of, as the WM thread knows it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Key {
    /// The WM thread's count of Space changes when it was wanted.
    pub space: u64,
    /// The main display's frame (global, top-left).
    pub display: Rect,
    /// Finder's desktop icons (grown by their reach) that meet the corner's [`zone`], in the
    /// order read; `None` when they are not known.
    pub icons: Option<Vec<Rect>>,
}

impl Key {
    /// The key for `display` (its park `corner`), Desktop count `space`, from the icons known
    /// (`None`: not known).
    pub fn new(space: u64, display: Rect, corner: Corner, known: Option<&[Rect]>) -> Self {
        let zone = zone(display, corner);
        let icons = known.map(|k| k.iter().copied().filter(|i| i.intersect(&zone).is_some()).collect());
        Self { space, display, icons }
    }
}

/// A still's facts, without its pixels (for [`due`] and [`usable`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Meta {
    /// What it is of.
    pub key: Key,
    /// The block taken (global, top-left points).
    pub region: Rect,
    /// Its pixels a point.
    pub scale: f64,
    /// When its capture started (what it shows is at least that old).
    pub taken: Instant,
    /// No see-through part: the desktop picture's own window is in it. Otherwise it holds
    /// the icons only and is laid over the patch's picture of the wallpaper ([`Layers`]).
    pub opaque: bool,
    /// Counts the stills kept in this run: the patch redraws when it changes.
    pub serial: u64,
    /// The way it came: the window server's own call, or ScreenCaptureKit.
    pub route: Way,
}

/// How a still stands for the corner ([`usable`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layers {
    /// On its own.
    Alone,
    /// Laid over the corner patch's picture of the wallpaper (it holds the icons only).
    OverWallpaper,
}

/// [`usable`]'s reason when there is no still at all.
const NO_STILL: &str = "no still of the desktop yet";

/// The square of side `side` at `display`'s park `corner`, on the display. A screen whose
/// bottom-right corner has another screen beyond it parks at another corner
/// ([`crate::engine::corner::park::choose_corner`]): its still is of that corner (taken at the
/// bottom-right one, the block grown to hold the patch was the display's whole width, and an
/// icon moved under the real corner changed no key).
fn corner_square(display: Rect, side: f64, corner: Corner) -> Rect {
    let w = side.min(display.w);
    let h = side.min(display.h);
    let x = if corner.right() { display.max_x() - w } else { display.x };
    let y = if corner.bottom() { display.max_y() - h } else { display.y };
    Rect::new(x, y, w, h)
}

/// The corner whose icons key a still: [`ZONE`] square at the display's park `corner`.
pub fn zone(display: Rect, corner: Corner) -> Rect {
    corner_square(display, ZONE, corner)
}

/// The block a still takes: the [`BLOCK`] square at the display's park `corner`, grown to
/// hold `rect` (the patch's rectangle) when given, on the display, in whole points.
pub fn block(display: Rect, rect: Option<Rect>, corner: Corner) -> Rect {
    let square = corner_square(display, BLOCK, corner);
    let r = rect.and_then(|r| r.intersect(&display)).map_or(square, |r| square.union(&r));
    let (x, y) = (r.x.floor().max(display.x), r.y.floor().max(display.y));
    let (mx, my) = (r.max_x().ceil().min(display.max_x()), r.max_y().ceil().min(display.max_y()));
    Rect::new(x, y, (mx - x).max(0.0), (my - y).max(0.0))
}

/// Whether a new still is due for `key` and `region`: none yet, another Desktop, display or
/// icons, a smaller block, as old as the timer's pace `every` ([`sp::pace`]), or taken before
/// one of the moments `again` that has come (a press on the desktop, a wallpaper change or a
/// predicted frame change and its fade, an unlock, a rest ended).
pub fn due(meta: Option<&Meta>, key: &Key, region: Rect, again: &[Instant], now: Instant, every: Duration) -> bool {
    let Some(m) = meta else { return true };
    m.key != *key
        || !m.region.contains_rect(&region)
        || now.saturating_duration_since(m.taken) >= every
        || again.iter().any(|a| now >= *a && m.taken < *a)
}

/// Whether a capture may start now after the last try (`tried`, and whether it `failed`):
/// [`RETRY`] after one that failed or could not be taken, [`MIN_GAP`] after one taken.
pub fn may_try(tried: Option<Instant>, failed: bool, now: Instant) -> bool {
    let gap = if failed { RETRY } else { MIN_GAP };
    tried.is_none_or(|t| now.saturating_duration_since(t) >= gap)
}

/// Whether the still `meta` stands for the desktop at `rect` (global, top-left) now, for `key`
/// (what the WM thread knows now), at most `max_age` old ([`Pace::max_age`]), and how
/// ([`Layers`]); why not.
pub fn usable(meta: Option<&Meta>, rect: Rect, key: &Key, now: Instant, max_age: Duration) -> Result<Layers, &'static str> {
    let m = meta.ok_or(NO_STILL)?;
    if m.key.space != key.space || m.key.display != key.display {
        return Err("the desktop's still is of another Desktop or display");
    }
    if key.icons.is_some() && m.key.icons != key.icons {
        return Err("the desktop's icons changed since its still");
    }
    if now.saturating_duration_since(m.taken) > max_age {
        return Err("the desktop's still is too old");
    }
    wp::crop_px(m.region, rect, m.scale).ok_or("the desktop's still does not hold the corner")?;
    Ok(if m.opaque { Layers::Alone } else { Layers::OverWallpaper })
}

/// No still is taken after this long with no input and no switch: the cover is only needed
/// at a switch, and the first input after brings a fresh one (round 8L4).
pub const IDLE: Duration = Duration::from_secs(120);

/// A still's take is logged at most this often (its skips once per reason).
const TAKE_LOG_EVERY: Duration = Duration::from_secs(60);

/// A still whose least alpha is below this has see-through parts: the desktop picture's own
/// window was not drawn in it, and it is laid over the patch's picture of the wallpaper.
const OPAQUE_ALPHA: u8 = 250;

/// What the Mac is doing, for [`rest`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Moment {
    /// The screen is locked (or the session is not on the console).
    pub locked: bool,
    /// The main display sleeps.
    pub asleep: bool,
    /// Since the last keyboard, mouse or trackpad event.
    pub since_input: Duration,
    /// Since the last switch (`None`: none yet in this run).
    pub since_switch: Option<Duration>,
}

/// Why no still is taken now (round 8L4): the screen locked, the display asleep, or, for a
/// switch's cover alone (`patch` false: the patch does not stand on one), no input and no
/// switch for [`IDLE`]. `None`: one may be taken.
pub fn rest(m: Moment, patch: bool) -> Option<&'static str> {
    if m.locked {
        return Some("the screen is locked");
    }
    if m.asleep {
        return Some("the display sleeps");
    }
    if !patch && m.since_input >= IDLE && m.since_switch.is_none_or(|s| s >= IDLE) {
        return Some("no input and no switch for 2 min");
    }
    None
}

/// Who wants the still kept fresh ([`keep_fresh`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Wants {
    /// A switch's cover may need it (8L3).
    pub cover: bool,
    /// The corner patch draws it (slivers show).
    pub patch: bool,
}

/// Whether a still may be taken now: the capture gate first (captures on, Screen Recording,
/// window captures working: [`capture::desktop_may_capture`]), the Mac not at [`rest`], then
/// what the WM thread knows (`safety`, [`ps::may_take`]).
fn take_now(moment: Moment, patch: bool, safety: Result<(), Block>) -> Result<(), Block> {
    capture::desktop_may_capture().map_err(Block::No)?;
    if let Some(why) = rest(moment, patch) {
        return Err(Block::No(why));
    }
    safety
}

/// Whether an answer to a capture started at `started` is kept over the still `kept`: only
/// one started after it (a stalled capture answering late never replaces a newer still).
pub fn newer(kept: Option<&Meta>, started: Instant) -> bool {
    kept.is_none_or(|k| started > k.taken)
}

/// A still and its facts.
struct Shot {
    meta: Meta,
    image: CFRetained<CGImage>,
}

/// The still kept, the capture in flight and the last try.
#[derive(Default)]
struct State {
    shot: Option<Shot>,
    /// A capture in flight: when it started.
    taking: Option<Instant>,
    /// When the last capture was tried (taken or not).
    tried: Option<Instant>,
    /// Bumped by [`forget`]: a capture started before is not kept.
    generation: u64,
    /// The last reason no still could be taken, logged once.
    said: Option<String>,
    /// The last reason no still could be taken or is taken now, as a switch's `at_once`
    /// gives it when there is no still at all ([`ready`]).
    why_none: Option<&'static str>,
    /// A still was taken once (logged once).
    had: bool,
    /// When a take was last logged ([`TAKE_LOG_EVERY`]).
    take_logged: Option<Instant>,
    /// The last try failed or could not be taken ([`may_try`]).
    failed: bool,
    /// The stills kept in this run ([`Meta::serial`]).
    serial: u64,
    /// When the still was last dropped ([`forget`], [`wallpaper_changed`]).
    dropped_at: Option<Instant>,
    /// Moments a still taken before is taken again once they come ([`due`]): a press on the
    /// desktop ([`touched`]), a wallpaper change's fade.
    again: Vec<Instant>,
    /// The predicted frame change's moment, its fade included ([`set_frame_due`]).
    frame_at: Option<Instant>,
    /// Since when no still has stood for the patch's corner ([`ps::state`]).
    missing_since: Option<Instant>,
    /// What the patch found at the last plan, for `ctl state`.
    patch: Option<Still>,
    /// The screen was locked or the display asleep at the last plan ([`back`]).
    away: bool,
    /// Finder's icons in the corner at the last still asked for ([`icons_differ`]).
    asked_icons: Option<Option<Vec<Rect>>>,
    /// The timer's pace at the last plan with a still kept ([`set_pace`]).
    pace: Option<Pace>,
    /// The looks at the desktop-level windows in the block ([`sp::DeskTrack`]).
    desk: DeskTrack,
    /// The wallpaper's last read (main thread, [`set_wallpaper`]): when, and why what the
    /// screen shows may change unheard (`None`: every change heard).
    wall: Option<(Instant, Option<&'static str>)>,
}

/// Every screen's state, by its `CGDirectDisplayID` (round displays-2).
static STATE: Mutex<BTreeMap<u32, State>> = Mutex::new(BTreeMap::new());

/// Runs `f` on `screen`'s state (made on first use).
fn with_state<T>(screen: u32, f: impl FnOnce(&mut State) -> T) -> Option<T> {
    STATE.lock().ok().map(|mut all| f(all.entry(screen).or_default()))
}

/// Runs `f` on every screen's state.
fn with_every_state(mut f: impl FnMut(&mut State)) {
    if let Ok(mut all) = STATE.lock() {
        for s in all.values_mut() {
            f(s);
        }
    }
}

/// Logs why no still could be taken, once per reason (until one is taken).
fn say(s: &mut State, why: &str) {
    if s.said.as_deref() != Some(why) {
        tracing::debug!(why, "the desktop's still (the corner patch's picture, a switch's cover) is not taken now");
        s.said = Some(why.to_string());
    }
}

/// The moments a still taken before is due again ([`due`]): [`State::again`] and the
/// predicted frame change.
fn marks(s: &State) -> Vec<Instant> {
    s.again.iter().copied().chain(s.frame_at).collect()
}

/// What the timer's pace is decided from for `key` ([`sp::pace`]): the way the still kept
/// came, Finder's icons in the zone, whether `widgets` show on the desktop, the looks at the
/// desktop-level windows in the block, the wallpaper's last read.
fn pace_facts(s: &State, key: &Key, widgets: Widgets, now: Instant) -> PaceFacts {
    let kept = s.shot.as_ref().map(|x| &x.meta);
    PaceFacts {
        fallback: kept.is_some_and(|m| m.route == Way::ScreenCaptureKit),
        icons: sp::Icons::of(key.icons.as_deref()),
        widgets,
        desk: s.desk.desk(kept.map(|m| m.taken), now),
        wallpaper: sp::Wallpaper::of(s.wall, now),
    }
}

/// Keeps the timer's `pace` (WM thread, at a plan with a still kept): a rest ended takes a
/// still at once ([`sp::rest_ended`]: what ended it may already show in the corner), and a
/// change is logged once (at info when the period changes, the reason alone at debug).
fn set_pace(s: &mut State, screen: u32, pace: Pace, now: Instant) {
    if sp::rest_ended(s.pace, pace) {
        add_mark(s, now);
    }
    match s.pace {
        Some(was) if was == pace => {}
        Some(was) if was.every == pace.every && was.rest == pace.rest => {
            tracing::debug!(screen, every_s = pace.every.as_secs(), rest = pace.rest, why = pace.why, "the desktop's still: the timer's pace in the park corner, for another reason");
        }
        _ => tracing::info!(screen, every_s = pace.every.as_secs(), rest = pace.rest, why = pace.why, "the desktop's still: the timer's pace in the park corner"),
    }
    s.pace = Some(pace);
}

/// The max age of `s`'s still at its pace ([`Pace::max_age`]; [`MAX_AGE`] before the first).
fn max_age(s: &State) -> Duration {
    s.pace.map_or(MAX_AGE, Pace::max_age)
}

/// The window server's list of what lies at the desktop's level on screen now, read into
/// [`sp::desk_seen`] for `region` (global, top-left) of `display` (WM thread, a window list).
fn look_at_desk(region: Rect, display: Rect) -> sp::DeskSeen {
    super::costs::bump(super::costs::Cost::DesktopLook);
    let own = std::process::id() as i32;
    let listed = super::windows::on_screen_with_desktop();
    let desk: Vec<sp::DeskWindow> = listed.iter().map(|w| desk_window(w, own)).collect();
    sp::desk_seen(&desk, region, display)
}

/// One listed window as [`sp::desk_seen`] reads it (`own`: this process).
fn desk_window(w: &super::windows::CgWindow, own: i32) -> sp::DeskWindow<'_> {
    sp::DeskWindow { id: w.id, owner: &w.owner, layer: w.layer, bounds: w.bounds, onscreen: w.onscreen, ours: w.pid == own }
}

/// Keeps a still of `region` (global, top-left; [`block`]) fresh for `key` (WM thread, at every
/// corner patch plan while the patch or a switch's cover would need it, `wants`; `widgets`:
/// whether widgets show on the desktop): starts a capture when one is [`due`] at the timer's
/// pace ([`sp::pace`]), none is in flight, the last try allows it ([`may_try`]), and it may be
/// taken now (the capture gate, the Mac not at [`rest`], `safety` from the WM thread:
/// [`ps::may_take`]). While only the desktop-level windows in the block stand between the
/// corner and its rest ([`sp::wants_desk_look`]) they are looked at every [`sp::DESK_EVERY`]
/// (a window list, read outside the lock); a change there takes a still at once.
#[allow(clippy::too_many_arguments)]
pub fn keep_fresh(screen: u32, key: Key, region: Rect, moment: Moment, wants: Wants, widgets: Widgets, safety: Result<(), Block>, now: Instant) {
    if !(wants.cover || wants.patch) {
        return;
    }
    // The capture gate first (pure and cheap): with captures off that is the reason the
    // switch logs, whatever else holds (the scripts expect exactly it).
    let gate = take_now(moment, wants.patch, safety);
    let look = gate.is_ok()
        && with_state(screen, |s| sp::wants_desk_look(&pace_facts(s, &key, widgets, now)) && s.desk.due(region, now)).unwrap_or(false);
    let seen = look.then(|| look_at_desk(region, key.display));
    let start = with_state(screen, |s| {
        back(s, moment.locked || moment.asleep, now);
        if let Some(seen) = seen
            && s.desk.look(seen, region, now)
        {
            tracing::debug!(screen, "the desktop's still: the desktop-level windows in the corner changed; a still at once");
            add_mark(s, now);
        }
        // With no still kept a still is due anyway: the pace waits for one.
        if s.shot.is_some() {
            set_pace(s, screen, sp::pace(&pace_facts(s, &key, widgets, now)), now);
        }
        let every = s.pace.map_or(REFRESH_EVERY, |p| p.every);
        if let Err(block) = gate {
            if let Block::No(why) = block {
                s.why_none = Some(why);
            }
            say(s, block.why());
            return None;
        }
        if s.taking.is_some_and(|t| now.saturating_duration_since(t) < STALL) {
            return None;
        }
        if !due(s.shot.as_ref().map(|x| &x.meta), &key, region, &marks(s), now, every) {
            return None;
        }
        if !may_try(s.tried, s.failed, now) {
            return None;
        }
        s.tried = Some(now);
        s.taking = Some(now);
        // Other icons in the corner than at the last still: the window server's call is
        // proven afresh on them (an icon is drawn over the picture).
        if icons_differ(s.asked_icons.as_ref(), &key.icons) {
            desktop_fast::unproven(screen);
        }
        s.asked_icons = Some(key.icons.clone());
        Some(s.generation)
    })
    .flatten();
    let Some(generation) = start else { return };
    super::costs::bump(super::costs::Cost::DesktopStill);
    let wanted = key.clone();
    let done = Box::new(move |still: DesktopStill, way: Way| arrived(screen, still, way, wanted, region, generation, now));
    if let Err(why) = desktop_fast::take(screen, region, done) {
        with_state(screen, |s| {
            s.taking = None;
            s.failed = true;
            s.why_none = Some(why);
            say(s, why);
        });
    }
}

/// The still for the corner patch at `rect` (WM thread, at every plan while slivers show):
/// one that stands for it now ([`usable`], whole: the desktop picture's window in it), else
/// whether one is coming ([`ps::state`]: it may be taken now or shortly, for at most
/// [`ps::HOLD_MAX`]), redrawn when the icons changed under `rect` ([`ps::redraw`]: the patch
/// hides meanwhile). Call after [`keep_fresh`] with the same `key`.
pub fn for_patch(screen: u32, rect: Rect, key: &Key, moment: Moment, safety: Result<(), Block>, now: Instant) -> Still {
    let take = take_now(moment, true, safety);
    with_state(screen, |s| {
        let meta = s.shot.as_ref().map(|x| &x.meta);
        let ready = match usable(meta, rect, key, now, max_age(s)) {
            Ok(Layers::Alone) => meta.map(|m| m.serial),
            // A still of the icons only is laid over the file's picture by a switch's cover;
            // the patch draws the file's picture then, as without one.
            Ok(Layers::OverWallpaper) => None,
            Err(_) => None,
        };
        let still = match ready {
            Some(serial) => {
                s.missing_since = None;
                Still::Ready(serial)
            }
            None => {
                let since = *s.missing_since.get_or_insert(now);
                let opaque_known = meta.is_none_or(|m| m.opaque);
                let still = if opaque_known { ps::state(None, take, now.saturating_duration_since(since)) } else { Still::Absent };
                // An icon changed under the patch itself: hidden until the new still (fixes-151).
                ps::redraw(still, ps::icons_changed_under(meta.and_then(|m| m.key.icons.as_deref()), key.icons.as_deref(), rect))
            }
        };
        if s.patch.as_ref().map(std::mem::discriminant) != Some(std::mem::discriminant(&still)) {
            tracing::debug!(?still, why = take.err().map(Block::why), "corner patch: the desktop's still for the patch");
        }
        s.patch = Some(still);
        still
    })
    .unwrap_or_default()
}

/// The still kept, its block (global, top-left points) and its pixels a point, for the corner
/// patch (main thread), when it is the one with `serial` and stands alone; the patch crops it
/// ([`crop`]) and keeps it to hold while the next one comes.
pub fn patch_still(screen: u32, serial: u64) -> Option<(CFRetained<CGImage>, Rect, f64)> {
    with_state(screen, |s| s.shot.as_ref().filter(|x| x.meta.serial == serial && x.meta.opaque).map(|x| (x.image.clone(), x.meta.region, x.meta.scale)))
        .flatten()
}

/// The block (global, top-left points) of the still kept, when it stands alone (the patch's
/// picture can be cropped from it): what the patch may cover while Show Desktop is up, when
/// no new still is taken.
pub fn kept_region(screen: u32) -> Option<Rect> {
    with_state(screen, |s| s.shot.as_ref().filter(|x| x.meta.opaque).map(|x| x.meta.region)).flatten()
}

/// The pixels of `rect` (global, top-left, whole points) out of a still of `region` at
/// `scale`; `None` unless the still holds it.
pub fn crop(still: &CGImage, region: Rect, scale: f64, rect: Rect) -> Option<CFRetained<CGImage>> {
    let px = wp::crop_px(region, rect, scale)?;
    wallpaper::crop(still, px)
}

/// A press on the desktop, or a release in the corner of `screen` (WM thread): a still taken
/// before is taken again [`AGAIN_AFTER_TOUCH`] later (an icon selected, deselected or
/// dropped).
pub fn touched(screen: u32, now: Instant) {
    with_state(screen, |s| add_mark(s, now + AGAIN_AFTER_TOUCH));
}

/// Whether Finder's icons in the corner now (`now`) are others than at the last still asked
/// for (`asked`; `None`: none asked yet in this run, nothing to compare).
fn icons_differ(asked: Option<&Option<Vec<Rect>>>, now: &Option<Vec<Rect>>) -> bool {
    asked.is_some_and(|a| a != now)
}

/// The screen is unlocked or the display awake again after being `away` (WM thread, at every
/// plan): a still is taken again once the fade is over and once more a refresh later, as the
/// timer took them before this round whatever the way (an aerial picture comes to rest for a
/// while after an unlock, with nothing the app hears).
fn back(s: &mut State, away: bool, now: Instant) {
    if std::mem::replace(&mut s.away, away) && !away {
        add_mark(s, now + FADE);
        add_mark(s, now + REFRESH_EVERY);
    }
}

/// Keeps a moment in [`State::again`] (a few at most: the older ones a still has passed go).
fn add_mark(s: &mut State, at: Instant) {
    let taken = s.shot.as_ref().map(|x| x.meta.taken);
    s.again.retain(|a| taken.is_none_or(|t| *a > t));
    if !s.again.contains(&at) {
        s.again.push(at);
    }
    if s.again.len() > 8 {
        s.again.remove(0);
    }
}

/// The wallpaper read names another picture, placement or look (main thread): the still is
/// of the old one; dropped, and taken again once the fade is over ([`FADE`]). The window
/// server's call is proven afresh on the new picture ([`desktop_fast::unproven`]).
pub fn wallpaper_changed(screen: u32, now: Instant) {
    desktop_fast::unproven(screen);
    with_state(screen, |s| {
        forget_one(s);
        add_mark(s, now + FADE);
    });
}

/// When the clock predicts the next frame of a dynamic wallpaper (main thread, at every
/// wallpaper read; `None`: none): a still taken before is taken again once it and its fade
/// ([`FADE`]) are past ([`next_frame_mark`]).
pub fn set_frame_due(screen: u32, due: Option<Instant>) {
    let now = Instant::now();
    with_state(screen, |s| {
        let taken = s.shot.as_ref().map(|x| x.meta.taken);
        s.frame_at = next_frame_mark(s.frame_at, due.map(|d| d + FADE), now, taken);
    });
}

/// The predicted frame change to wait for: one still ahead (`kept`, later than `now`) stays
/// unless the new prediction (`new`) is sooner, so a read every few seconds of a clock that
/// says "look again in a minute" (a solar frame) does not push it ahead for ever; one come
/// but not yet served (no still `taken` after it) stays until a still is.
pub fn next_frame_mark(kept: Option<Instant>, new: Option<Instant>, now: Instant, taken: Option<Instant>) -> Option<Instant> {
    match kept {
        Some(k) if k > now => Some(new.map_or(k, |n| k.min(n))),
        Some(k) if taken.is_none_or(|t| t < k) => Some(k),
        _ => new,
    }
}

/// The wallpaper read (main thread, at every read of `screen`'s; `at`: when): why what the
/// screen shows may change with no cause the read hears (`unheard`; `None`: its every change
/// is heard, [`crate::engine::wallpaper::changes_unheard`]), for the timer's pace
/// ([`sp::Wallpaper`]: not known once [`sp::WALL_FRESH`] old, as when the reads stop).
pub fn set_wallpaper(screen: u32, unheard: Option<&'static str>, at: Instant) {
    with_state(screen, |s| s.wall = Some((at, unheard)));
}

/// Since the still was last dropped (a Space, appearance, display or picture change), for
/// [`ps::TakeFacts::since_dropped`].
pub fn since_dropped(screen: u32, now: Instant) -> Option<Duration> {
    with_state(screen, |s| s.dropped_at.map(|t| now.saturating_duration_since(t))).flatten()
}

/// A capture started at `started` answered, the way `route` (the still's own thread, or a
/// ScreenCaptureKit queue): kept unless [`forget`] came since or a newer still is kept
/// ([`newer`]); stamped with its start (what it shows is at least that old).
fn arrived(screen: u32, still: DesktopStill, route: Way, key: Key, region: Rect, generation: u64, started: Instant) {
    // Judged before the lock: a small draw.
    let still = still.map(|(image, scale)| {
        let opaque = pixels::min_alpha(&image).is_some_and(|a| a >= OPAQUE_ALPHA);
        (image, scale, opaque)
    });
    with_state(screen, |s| {
        if s.taking == Some(started) {
            s.taking = None;
        }
        s.failed = still.is_err();
        match still {
            Ok(_) if s.generation != generation => tracing::trace!("a desktop still from before a change: dropped"),
            Ok(_) if !newer(s.shot.as_ref().map(|x| &x.meta), started) => {
                tracing::debug!("a desktop still older than the one kept: dropped");
            }
            Ok((image, scale, opaque)) => {
                if !s.had {
                    s.had = true;
                    tracing::info!(screen, %region, opaque, route = route.as_str(), "a still of the desktop stands for the park corner (the corner patch's picture, a switch's cover)");
                }
                let now = Instant::now();
                if s.take_logged.is_none_or(|t| now.saturating_duration_since(t) >= TAKE_LOG_EVERY) {
                    s.take_logged = Some(now);
                    tracing::debug!(%region, opaque, route = route.as_str(), took_ms = now.saturating_duration_since(started).as_millis() as u64, "the desktop's still taken (logged at most once a minute)");
                }
                s.said = None;
                s.why_none = None;
                s.serial = s.serial.wrapping_add(1);
                s.again.retain(|a| *a > started);
                s.shot = Some(Shot { meta: Meta { key, region, scale, taken: started, opaque, serial: s.serial, route }, image });
            }
            Err(why) => say(s, &why),
        }
    });
}

/// Whether the still kept stands for the desktop at `rect` now ([`usable`]; any thread),
/// with `wallpaper` (whether the patch's picture holds `rect`) for a still that holds the
/// icons only. With no still at all, why none was taken ([`decide`]).
pub fn ready(screen: u32, rect: Rect, key: &Key, wallpaper: impl FnOnce(Rect) -> Result<(), &'static str>) -> Result<(), &'static str> {
    let (found, why_none) = with_state(screen, |s| (usable(s.shot.as_ref().map(|x| &x.meta), rect, key, Instant::now(), max_age(s)), s.why_none))
        .ok_or("the desktop's still is not readable")?;
    decide(found, why_none, || wallpaper(rect))
}

/// [`ready`]'s answer from [`usable`]'s (`found`), why no still was taken (`why_none`) and
/// whether the patch's picture holds the corner (`wallpaper`, asked only for a still that
/// holds the icons only).
fn decide(
    found: Result<Layers, &'static str>,
    why_none: Option<&'static str>,
    wallpaper: impl FnOnce() -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    match found {
        Ok(Layers::Alone) => Ok(()),
        Ok(Layers::OverWallpaper) => {
            wallpaper().map_err(|_| "the desktop's still holds the icons only and the patch has no picture of the wallpaper")
        }
        Err(NO_STILL) => Err(why_none.unwrap_or(NO_STILL)),
        Err(why) => Err(why),
    }
}

/// The still's pixels of `rect` (global, top-left, whole points) and its scale, when it holds
/// them (the strip, main thread, drawing a switch's cover the WM thread found [`ready`]); one
/// that holds the icons only is laid over the patch's picture of the wallpaper. Logs why
/// not when it finds nothing.
pub fn image(screen: u32, rect: Rect) -> Option<(CFRetained<CGImage>, f64)> {
    let found = with_state(screen, |s| s.shot.as_ref().map(|x| (x.image.clone(), x.meta.region, x.meta.scale, x.meta.opaque))).flatten();
    let picture = (|| {
        let (image, region, scale, opaque) = found.ok_or("no still of the desktop now (dropped since it was ready)")?;
        let px = wp::crop_px(region, rect, scale).ok_or("the still does not hold the corner")?;
        let top = wallpaper::crop(&image, px).ok_or("the still's crop failed")?;
        if opaque {
            return Ok((top, scale));
        }
        let (base, base_scale) = crate::ui::corner_patch::cover_image(screen, rect).ok_or("no picture of the wallpaper to lay the icons on")?;
        pixels::over(&base, &top).map(|i| (i, base_scale)).ok_or("the icons could not be laid on the wallpaper")
    })();
    picture
        .inspect_err(|why| tracing::debug!(%rect, why, "the desktop's still was ready for the switch but gives no picture of the corner now"))
        .ok()
}

/// Whether a switch's cover may need the corner patch's picture under the still: none taken
/// yet (it may hold the icons only), or the one kept does (WM thread: the patch keeps its
/// picture rendered while hidden then).
pub fn needs_wallpaper(screen: u32) -> bool {
    with_state(screen, |s| s.shot.as_ref().is_none_or(|x| !x.meta.opaque)).unwrap_or(false)
}

/// Drops every screen's still (a Space, appearance or display change: no notice says which
/// screen's); a capture in flight is not kept. The patch holds what a still drew for a
/// moment ([`ps::HOLD_MAX`]) while the next one comes ([`ps::SETTLE`] later).
pub fn forget() {
    with_every_state(forget_one);
}

/// [`forget`] for one screen's state. The looks at the desktop-level windows start afresh
/// too (another Desktop's may be other windows): the next is taken with the next still, so
/// the rest goes on from it.
fn forget_one(s: &mut State) {
    s.shot = None;
    s.desk = DeskTrack::default();
    s.generation = s.generation.wrapping_add(1);
    s.tried = None;
    s.failed = false;
    s.dropped_at = Some(Instant::now());
    s.missing_since = None;
}

/// `stage-manager probe-desktop` (round corner-still-pace): what lies at the desktop's level
/// on screen now, for one run to settle how a desktop widget shows in the window server's
/// list (a window of its own with the widget's frame, or drawn inside one of the
/// whole-display windows). Every window listed on screen below layer 0 with its owner's
/// process name, pid, layer, frame and alpha (never a title), and the display it covers if
/// any; for each display, what a still of each corner's block would show and whether the
/// timer could rest on it ([`sp::desk_seen`]: the desktop's own windows only, or why not);
/// and `StandardHideWidgets` as `com.apple.WindowManager` holds it (absent: widgets shown).
/// Reads only: no window moves, nothing is captured.
pub fn probe() -> serde_json::Value {
    use serde_json::json;
    let own = std::process::id() as i32;
    let listed = super::windows::on_screen_with_desktop();
    let displays = super::desktop::cg_displays();
    let desk: Vec<sp::DeskWindow> = listed.iter().map(|w| desk_window(w, own)).collect();
    let windows: Vec<serde_json::Value> = listed
        .iter()
        .filter(|w| w.layer < 0)
        .map(|w| {
            json!({
                "id": w.id,
                "pid": w.pid,
                "owner": w.owner,
                "ours": w.pid == own,
                "layer": w.layer,
                "bounds": w.bounds,
                "onscreen": w.onscreen,
                "alpha": w.alpha,
                "covers_display": displays.iter().find(|(_, d)| sp::covers(w.bounds, *d)).map(|(id, _)| *id),
            })
        })
        .collect();
    let screens: Vec<serde_json::Value> = displays
        .iter()
        .map(|(id, frame)| {
            let corners: Vec<serde_json::Value> = [Corner::BottomRight, Corner::BottomLeft, Corner::TopRight, Corner::TopLeft]
                .into_iter()
                .map(|c| {
                    let b = block(*frame, None, c);
                    let seen = sp::desk_seen(&desk, b, *frame);
                    json!({ "corner": format!("{c:?}"), "block": b, "windows": seen.ids, "desktop_only": seen.other.is_none(), "other": seen.other })
                })
                .collect();
            json!({ "id": id, "frame": frame, "corners": corners })
        })
        .collect();
    let settings = super::native_settings::read();
    json!({
        "ok": true,
        "standard_hide_widgets": settings.get("StandardHideWidgets"),
        "desktop_owners": sp::DESKTOP_OWNERS,
        "windows": windows,
        "displays": screens,
    })
}

/// The still of `screen` for `ctl state` (tests): its block, age, whether it stands alone,
/// the way it came and what the window server's call says of itself, why none.
pub fn status(screen: u32) -> serde_json::Value {
    let window_server = desktop_fast::status(screen);
    with_state(screen, |s| {
        serde_json::json!({
            "route": s.shot.as_ref().map(|x| x.meta.route.as_str()),
            "window_server": window_server,
            "region": s.shot.as_ref().map(|x| x.meta.region),
            "age_ms": s.shot.as_ref().map(|x| x.meta.taken.elapsed().as_millis() as u64),
            "opaque": s.shot.as_ref().map(|x| x.meta.opaque),
            "taking": s.taking.is_some(),
            "why_none": s.why_none,
            "serial": s.shot.as_ref().map(|x| x.meta.serial),
            // The timer's pace (round corner-still-pace): its period, whether at rest, why.
            "pace": s.pace.map(|p| serde_json::json!({ "every_s": p.every.as_secs(), "rest": p.rest, "why": p.why })),
            // The last look at the desktop-level windows in the block: how many, and why
            // something but the desktop's own lies there.
            "desk": s.desk.seen().map(|d| serde_json::json!({ "windows": d.ids.len(), "other": d.other })),
            "wallpaper": s.wall.map(|(_, why)| why.unwrap_or("every change heard")),
            // What the corner patch found at the last plan: ready (drawn from the still),
            // coming (held) or absent (the file's picture, as without Screen Recording).
            "patch": s.patch.map(|p| match p {
                Still::Ready(_) => "ready",
                Still::Coming => "coming",
                Still::Redrawing => "redrawing",
                Still::Absent => "absent",
            }),
        })
    })
    .unwrap_or(serde_json::Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: Rect = Rect::new(0.0, 0.0, 2560.0, 1440.0);

    fn meta(key: Key, taken: Instant) -> Meta {
        Meta { key, region: block(MAIN, None, Corner::BottomRight), scale: 2.0, taken, opaque: true, serial: 1, route: Way::WindowServer }
    }

    #[test]
    fn the_still_takes_the_corner_block_grown_to_hold_the_patch() {
        assert_eq!(block(MAIN, None, Corner::BottomRight), Rect::new(2240.0, 1120.0, 320.0, 320.0));
        let big = Rect::new(2100.5, 1300.0, 480.0, 140.0);
        let b = block(MAIN, Some(big), Corner::BottomRight);
        let on = big.intersect(&MAIN).expect("on the display");
        assert!(b.contains_rect(&on) && b.contains_rect(&block(MAIN, None, Corner::BottomRight)), "{b:?}");
        assert_eq!((b.x, b.max_x(), b.max_y()), (2100.0, 2560.0, 1440.0));
        // A display smaller than the block: the display.
        let small = Rect::new(0.0, 0.0, 200.0, 150.0);
        assert_eq!(block(small, None, Corner::BottomRight), small);
    }

    #[test]
    fn the_key_holds_only_the_icons_in_the_corner() {
        let near = Rect::new(2400.0, 1300.0, 100.0, 100.0);
        let far = Rect::new(100.0, 100.0, 100.0, 100.0);
        assert_eq!(Key::new(3, MAIN, Corner::BottomRight, Some(&[far, near])).icons, Some(vec![near]));
        assert_eq!(Key::new(3, MAIN, Corner::BottomRight, None).icons, None);
    }

    /// A screen that parks at its bottom-left corner (another screen right of it): the still
    /// is of that corner, and the icons there key it.
    #[test]
    fn the_block_and_the_icons_are_the_park_corners() {
        assert_eq!(block(MAIN, None, Corner::BottomLeft), Rect::new(0.0, 1120.0, 320.0, 320.0));
        let patch = Rect::new(0.0, 1180.0, 40.0, 260.0);
        assert_eq!(block(MAIN, Some(patch), Corner::BottomLeft), Rect::new(0.0, 1120.0, 320.0, 320.0), "never the display's whole width");
        assert_eq!(block(MAIN, None, Corner::TopRight), Rect::new(2240.0, 0.0, 320.0, 320.0));
        let left = Rect::new(100.0, 1300.0, 100.0, 100.0);
        let right = Rect::new(2400.0, 1300.0, 100.0, 100.0);
        assert_eq!(Key::new(3, MAIN, Corner::BottomLeft, Some(&[left, right])).icons, Some(vec![left]));
    }

    #[test]
    fn a_still_is_due_when_missing_stale_or_for_another_key() {
        let now = Instant::now();
        let key = Key::new(1, MAIN, Corner::BottomRight, Some(&[]));
        let region = block(MAIN, None, Corner::BottomRight);
        assert!(due(None, &key, region, &[], now, REFRESH_EVERY));
        let m = meta(key.clone(), now);
        assert!(!due(Some(&m), &key, region, &[], now + Duration::from_secs(2), REFRESH_EVERY));
        assert!(due(Some(&m), &key, region, &[], now + REFRESH_EVERY, REFRESH_EVERY));
        assert!(due(Some(&m), &Key { space: 2, ..key.clone() }, region, &[], now, REFRESH_EVERY));
        let moved = Key::new(1, MAIN, Corner::BottomRight, Some(&[Rect::new(2400.0, 1300.0, 100.0, 100.0)]));
        assert!(due(Some(&m), &moved, region, &[], now, REFRESH_EVERY), "an icon came into the corner");
        assert!(due(Some(&m), &key, Rect::new(2000.0, 1120.0, 560.0, 320.0), &[], now, REFRESH_EVERY), "a bigger block");
    }

    /// Round corner-still-pace: the timer's pace is the rule's, and a still is due as old as
    /// it; a cause takes one at once whatever the pace.
    #[test]
    fn a_still_is_due_at_the_timers_pace_and_at_once_for_a_cause() {
        let now = Instant::now();
        let calm = Key::new(1, MAIN, Corner::BottomRight, Some(&[]));
        let region = block(MAIN, None, Corner::BottomRight);
        let m = meta(calm.clone(), now);
        assert!(!due(Some(&m), &calm, region, &[], now + REFRESH_EVERY, REST_BACKSTOP), "at rest");
        assert!(due(Some(&m), &calm, region, &[], now + REST_BACKSTOP, REST_BACKSTOP), "the backstop");
        assert!(!due(Some(&m), &calm, region, &[], now + REFRESH_EVERY, REFRESH_FALLBACK));
        assert!(due(Some(&m), &calm, region, &[], now + REFRESH_FALLBACK, REFRESH_FALLBACK));
        let touch = now + Duration::from_secs(1);
        assert!(due(Some(&m), &calm, region, &[touch], touch, REST_BACKSTOP), "a press on the desktop at rest");
        let icon = Key::new(1, MAIN, Corner::BottomRight, Some(&[Rect::new(2400.0, 1300.0, 100.0, 100.0)]));
        assert!(due(Some(&m), &icon, region, &[], now + Duration::from_secs(1), REST_BACKSTOP), "an icon came into the corner");
        assert!(due(Some(&m), &Key { space: 2, ..calm.clone() }, region, &[], now, REST_BACKSTOP), "a Desktop arrived");
    }

    fn calm_facts() -> PaceFacts {
        PaceFacts { fallback: false, icons: sp::Icons::Clear, widgets: Widgets::Hidden, desk: sp::Desk::DesktopOnly, wallpaper: sp::Wallpaper::Heard }
    }

    /// A rest ended (an icon, widgets switched on, a wallpaper that changes by itself, a
    /// window at the desktop's level in the corner) takes a still at once, however young the
    /// one kept; a rest begun waits for its backstop.
    #[test]
    fn a_rest_ended_takes_a_still_at_once() {
        let t0 = Instant::now();
        let calm = Key::new(1, MAIN, Corner::BottomRight, Some(&[]));
        let region = block(MAIN, None, Corner::BottomRight);
        let mut s = State { shot: None, ..State::default() };
        let rest = sp::pace(&calm_facts());
        set_pace(&mut s, 1, rest, t0);
        assert!(s.again.is_empty(), "the first pace");
        let kept = meta(calm.clone(), t0);
        let quick = [
            PaceFacts { widgets: Widgets::Shown, ..calm_facts() },
            PaceFacts { icons: sp::Icons::InZone, ..calm_facts() },
            PaceFacts { wallpaper: sp::Wallpaper::Unheard("a shuffling wallpaper"), ..calm_facts() },
            PaceFacts { desk: sp::Desk::Changed, ..calm_facts() },
            PaceFacts { desk: sp::Desk::NotKnown, ..calm_facts() },
        ];
        for (n, f) in quick.iter().enumerate() {
            let at = t0 + Duration::from_secs(2 + n as u64 * 100);
            let mut s = State { pace: Some(rest), ..State::default() };
            let p = sp::pace(f);
            set_pace(&mut s, 1, p, at);
            assert_eq!(s.again, vec![at], "{f:?}");
            let young = Meta { taken: at - Duration::from_secs(1), ..kept.clone() };
            assert!(due(Some(&young), &calm, region, &marks(&s), at, p.every), "a still at once: {f:?}");
            // The still a moment old stands while the new one comes only if its age allows.
            assert_eq!(max_age(&s), MAX_AGE);
        }
        let mut s = State { pace: Some(sp::pace(&quick[0])), ..State::default() };
        set_pace(&mut s, 1, rest, t0);
        assert!(s.again.is_empty(), "a rest begun: no still at once");
        assert_eq!(max_age(&s), REST_BACKSTOP + sp::AGE_SPARE, "a still at rest stands past MAX_AGE");
        assert_eq!(max_age(&State::default()), MAX_AGE, "before the first pace");
    }

    /// A still at rest stands for the corner past MAX_AGE, up to its pace's age; the
    /// timer's stills as before.
    #[test]
    fn a_still_at_rest_stands_past_the_timers_age() {
        let now = Instant::now();
        let key = Key::new(1, MAIN, Corner::BottomRight, Some(&[]));
        let m = meta(key.clone(), now);
        let corner = Rect::new(2499.0, 1348.0, 61.0, 92.0);
        let rest = sp::pace(&calm_facts());
        let late = now + MAX_AGE + Duration::from_secs(5);
        assert_eq!(usable(Some(&m), corner, &key, late, rest.max_age()), Ok(Layers::Alone));
        assert_eq!(usable(Some(&m), corner, &key, late, MAX_AGE), Err("the desktop's still is too old"));
        assert_eq!(usable(Some(&m), corner, &key, now + rest.max_age() + Duration::from_secs(1), rest.max_age()), Err("the desktop's still is too old"));
    }

    /// Another Desktop, picture, appearance or display: the looks start afresh with the next
    /// still, so the rest goes on from it (no still and no pace change for the old looks).
    #[test]
    fn a_dropped_still_starts_the_looks_afresh() {
        let t0 = Instant::now();
        let region = block(MAIN, None, Corner::BottomRight);
        let mut s = State::default();
        s.desk.look(sp::DeskSeen { ids: vec![1, 2, 3], other: None }, region, t0);
        assert!(!s.desk.due(region, t0 + Duration::from_secs(1)));
        forget_one(&mut s);
        assert!(s.desk.due(region, t0 + Duration::from_secs(1)), "looked at again before the next still");
        assert_eq!(s.desk.desk(Some(t0), t0), sp::Desk::NotKnown);
    }

    #[test]
    fn the_wallpaper_read_reaches_the_pace_until_it_goes_stale() {
        let t0 = Instant::now();
        let key = Key::new(1, MAIN, Corner::BottomRight, Some(&[]));
        let mut s = State::default();
        assert_eq!(pace_facts(&s, &key, Widgets::Hidden, t0).wallpaper, sp::Wallpaper::NotKnown);
        s.wall = Some((t0, None));
        let f = pace_facts(&s, &key, Widgets::Hidden, t0 + Duration::from_secs(2));
        assert_eq!((f.wallpaper, f.icons, f.fallback, f.desk), (sp::Wallpaper::Heard, sp::Icons::Clear, false, sp::Desk::NotKnown));
        assert_eq!(pace_facts(&s, &key, Widgets::Hidden, t0 + sp::WALL_FRESH * 2).wallpaper, sp::Wallpaper::NotKnown);
        s.shot = None;
        let none = Key::new(1, MAIN, Corner::BottomRight, None);
        assert_eq!(pace_facts(&s, &none, Widgets::Shown, t0).icons, sp::Icons::NotKnown);
    }

    #[test]
    fn other_icons_in_the_corner_prove_the_window_servers_still_afresh() {
        let icon = Some(vec![Rect::new(2400.0, 1300.0, 100.0, 100.0)]);
        assert!(!icons_differ(None, &icon), "the first still of the run is proven anyway");
        assert!(!icons_differ(Some(&icon), &icon));
        assert!(icons_differ(Some(&Some(vec![])), &icon), "an icon came into the corner");
        assert!(icons_differ(Some(&icon), &Some(vec![])));
        assert!(icons_differ(Some(&None), &icon), "not known then, known now");
    }

    /// After an unlock or a wake a still is taken again once the fade is over and once more
    /// a refresh later, as the timer did before the fallback's pace grew.
    #[test]
    fn an_unlock_takes_the_still_again_twice() {
        let t0 = Instant::now();
        let mut s = State::default();
        back(&mut s, false, t0);
        assert!(s.again.is_empty(), "never away");
        back(&mut s, true, t0);
        assert!(s.again.is_empty(), "locked: nothing yet");
        let t1 = t0 + Duration::from_secs(60);
        back(&mut s, false, t1);
        assert_eq!(s.again, vec![t1 + FADE, t1 + REFRESH_EVERY]);
        back(&mut s, false, t1 + Duration::from_secs(1));
        assert_eq!(s.again.len(), 2, "once an unlock");
    }

    #[test]
    fn a_still_stands_for_the_corner_only_for_its_desktop_icons_and_age() {
        let now = Instant::now();
        let icon = Rect::new(2400.0, 1300.0, 100.0, 100.0);
        let key = Key::new(1, MAIN, Corner::BottomRight, Some(&[icon]));
        let m = meta(key.clone(), now);
        let corner = Rect::new(2499.0, 1348.0, 61.0, 92.0);
        assert_eq!(usable(Some(&m), corner, &key, now, MAX_AGE), Ok(Layers::Alone));
        assert_eq!(usable(Some(&Meta { opaque: false, ..m.clone() }), corner, &key, now, MAX_AGE), Ok(Layers::OverWallpaper), "the icons only");
        assert_eq!(usable(None, corner, &key, now, MAX_AGE), Err("no still of the desktop yet"));
        assert_eq!(
            usable(Some(&m), corner, &Key { space: 2, ..key.clone() }, now, MAX_AGE),
            Err("the desktop's still is of another Desktop or display")
        );
        assert_eq!(usable(Some(&m), corner, &Key::new(1, MAIN, Corner::BottomRight, Some(&[])), now, MAX_AGE), Err("the desktop's icons changed since its still"));
        // Icons not known now: its age alone.
        assert_eq!(usable(Some(&m), corner, &Key::new(1, MAIN, Corner::BottomRight, None), now, MAX_AGE), Ok(Layers::Alone));
        assert_eq!(usable(Some(&m), corner, &key, now + MAX_AGE + Duration::from_secs(1), MAX_AGE), Err("the desktop's still is too old"));
        let outside = Rect::new(1900.0, 1348.0, 660.0, 92.0);
        assert_eq!(usable(Some(&m), outside, &key, now, MAX_AGE), Err("the desktop's still does not hold the corner"));
    }

    #[test]
    fn no_still_while_locked_asleep_or_idle_and_one_at_the_first_input_after() {
        let busy = Moment { locked: false, asleep: false, since_input: Duration::from_secs(1), since_switch: None };
        assert_eq!(rest(busy, false), None);
        assert_eq!(rest(Moment { locked: true, ..busy }, false), Some("the screen is locked"));
        assert_eq!(rest(Moment { asleep: true, ..busy }, false), Some("the display sleeps"));
        let idle = Moment { since_input: IDLE, ..busy };
        assert_eq!(rest(idle, false), Some("no input and no switch for 2 min"), "no switch yet in the run");
        assert_eq!(rest(Moment { since_switch: Some(IDLE + Duration::from_secs(5)), ..idle }, false), Some("no input and no switch for 2 min"));
        // A switch (a ctl switch, a test's) counts as being in use.
        assert_eq!(rest(Moment { since_switch: Some(Duration::from_secs(30)), ..idle }, false), None);
        // The first input after: a still again (the old one is past REFRESH_EVERY, so due).
        assert_eq!(rest(Moment { since_input: Duration::from_millis(200), ..idle }, false), None);
        // The patch drawn from a still is kept fresh with no input (a film watched), never
        // while the screen is locked or the display sleeps.
        assert_eq!(rest(idle, true), None);
        assert_eq!(rest(Moment { locked: true, ..idle }, true), Some("the screen is locked"));
        assert_eq!(rest(Moment { asleep: true, ..idle }, true), Some("the display sleeps"));
    }

    #[test]
    fn a_still_is_taken_again_after_a_touch_a_wallpaper_change_or_a_predicted_frame() {
        let t0 = Instant::now();
        let key = Key::new(1, MAIN, Corner::BottomRight, Some(&[]));
        let region = block(MAIN, None, Corner::BottomRight);
        let m = meta(key.clone(), t0);
        let soon = t0 + Duration::from_secs(1);
        // A press on the desktop at t0 + 1 s: due once its moment came, not before.
        let touch = soon + crate::engine::corner::patch_still::AGAIN_AFTER_TOUCH;
        assert!(!due(Some(&m), &key, region, &[touch], soon, REFRESH_EVERY));
        assert!(due(Some(&m), &key, region, &[touch], touch, REFRESH_EVERY));
        // Taken after the moment: not due again for it.
        let after = meta(key.clone(), touch + Duration::from_millis(1));
        assert!(!due(Some(&after), &key, region, &[touch], touch + Duration::from_secs(2), REFRESH_EVERY));
        // A predicted frame change in an hour, its fade after it.
        let frame = t0 + Duration::from_secs(3600) + crate::engine::corner::patch_still::FADE;
        assert!(!due(Some(&m), &key, region, &[frame], t0 + Duration::from_secs(5), REFRESH_EVERY));
        assert!(due(Some(&m), &key, region, &[frame], frame, REFRESH_EVERY));
    }

    #[test]
    fn a_predicted_frame_change_is_not_pushed_ahead_by_every_read() {
        let t0 = Instant::now();
        let at = |s: u64| Some(t0 + Duration::from_secs(s));
        let taken = at(0);
        assert_eq!(next_frame_mark(None, at(60), t0, taken), at(60));
        // Read again 2 s later: "in a minute" again; the first stands.
        assert_eq!(next_frame_mark(at(60), at(62), t0 + Duration::from_secs(2), taken), at(60));
        assert_eq!(next_frame_mark(at(60), at(30), t0 + Duration::from_secs(2), taken), at(30), "a sooner one");
        assert_eq!(next_frame_mark(at(60), None, t0 + Duration::from_secs(2), taken), at(60));
        // Come, but no still since (a switch ran): it stays due.
        assert_eq!(next_frame_mark(at(60), at(121), t0 + Duration::from_secs(61), taken), at(60));
        // Served by a still: the next prediction.
        assert_eq!(next_frame_mark(at(60), at(121), t0 + Duration::from_secs(62), at(61)), at(121));
        assert_eq!(next_frame_mark(at(60), None, t0 + Duration::from_secs(62), at(61)), None);
    }

    #[test]
    fn a_capture_waits_long_after_a_failure_and_briefly_after_a_still() {
        let t0 = Instant::now();
        assert!(may_try(None, false, t0));
        assert!(!may_try(Some(t0), false, t0 + Duration::from_millis(100)), "a burst of reasons: one still");
        assert!(may_try(Some(t0), false, t0 + MIN_GAP), "an icon moved right after a refresh: at once");
        assert!(!may_try(Some(t0), true, t0 + MIN_GAP), "after a failure");
        assert!(may_try(Some(t0), true, t0 + RETRY));
    }

    #[test]
    fn an_answer_older_than_the_still_kept_is_dropped() {
        let t0 = Instant::now();
        let kept = meta(Key::new(1, MAIN, Corner::BottomRight, Some(&[])), t0 + Duration::from_secs(6));
        assert!(newer(None, t0));
        assert!(!newer(Some(&kept), t0), "a stalled capture started before the kept still");
        assert!(!newer(Some(&kept), kept.taken));
        assert!(newer(Some(&kept), t0 + Duration::from_secs(7)));
    }

    #[test]
    fn with_no_still_the_reason_none_was_taken_is_given() {
        let ok = || Ok(());
        let no = || Err("an aerial");
        // A scripted run with captures off: the switch's at_once names it.
        assert_eq!(decide(Err(NO_STILL), Some("window captures are off"), ok), Err("window captures are off"));
        assert_eq!(decide(Err(NO_STILL), None, ok), Err(NO_STILL));
        assert_eq!(decide(Err("the desktop's still is too old"), Some("the screen is locked"), ok), Err("the desktop's still is too old"));
        assert_eq!(decide(Ok(Layers::Alone), None, no), Ok(()), "a whole still needs no wallpaper");
        assert_eq!(decide(Ok(Layers::OverWallpaper), None, ok), Ok(()));
        assert_eq!(
            decide(Ok(Layers::OverWallpaper), None, no),
            Err("the desktop's still holds the icons only and the patch has no picture of the wallpaper")
        );
    }
}
