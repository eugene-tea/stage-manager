//! How long the still of the desktop in the park corner may stand before it is taken again
//! with no cause the app hears: the timer's pace ([`pace`], round corner-still-pace, 12-12).
//! Pure: [`crate::platform::desktop_shot`] asks it at every corner patch plan with what it
//! knows.
//!
//! Every cause the app hears takes a still of its own, whatever the pace: a Desktop's
//! arrival, an icon moved in the corner, a press on the desktop, the wallpaper read naming
//! another picture, frame or look, the frame the clock predicts, an unlock or a wake. The
//! timer is for what changes with no cause heard: an icon's preview, label or badge, a
//! selection made from the keyboard, a widget's content, a picture that changes by itself (a
//! shuffle, an aerial, a video, a frame picked by the clock), anything another app draws at
//! the desktop's level. Where none of them can lie in the corner, the timer rests to a
//! backstop. When in doubt it keeps its pace.
//!
//! | What is known now (the first row that holds) | The timer |
//! |---|---|
//! | Finder's icons in the corner's zone, or not known | [`REFRESH_EVERY`] |
//! | Widgets shown on the desktop (`StandardHideWidgets` off: where a widget lies and how it shows are not known) | [`REFRESH_EVERY`], [`REFRESH_FALLBACK`] through ScreenCaptureKit |
//! | A wallpaper that changes unheard ([`Wallpaper::Unheard`]), or not read lately | the same |
//! | Anything but the desktop's own windows in the block ([`desk_seen`]), the block not looked at lately, or what lies there changed since the still | the same |
//! | Otherwise: the wallpaper alone in the corner, its every change heard | [`REST_BACKSTOP`] |
//!
//! - **The desktop's own windows** ([`desk_seen`]): what the window server lists on screen
//!   below layer 0 that meets the still's block, never ours: each must be one of
//!   [`DESKTOP_OWNERS`]' and cover the whole display, or be the window server's own strip
//!   across the display's top edge (the menu bar's backdrop, [`top_strip`]). That is what
//!   one Mac listed (`probe-desktop`, 12-12, macOS 27, widgets hidden, no widget on the
//!   desktop, one display): the window server's strip at the top (2560x122 on a 2560x1440
//!   display), Finder's desktop, WindowManager's layer and the desktop picture (the window
//!   server's), the last three covering the display. Any other window with a frame of its
//!   own (a widget, if widgets are windows of their own) or of another app (a live
//!   wallpaper, a desktop gadget) keeps the timer. How a desktop widget shows in that list is
//!   not known yet
//!   (`stage-manager probe-desktop` settles it); until then widgets shown on the desktop keep
//!   the timer whatever the list says.
//! - **Looked at** ([`DeskTrack`]): the list is read every [`DESK_EVERY`] while only it
//!   stands between the corner and its rest; a change in what lies there takes a still at
//!   once, and the rest needs a still taken after what lies there was last seen to change.
//! - **The backstop**: [`REST_BACKSTOP`]. What the rest leaves to it is what the code cannot
//!   see: something macOS itself draws in one of the desktop's own windows with no read
//!   telling (WindowManager's layer is not known to draw anything there with widgets
//!   hidden), or a read that missed a change.
//! - **How old a still may get** ([`Pace::max_age`]): [`MAX_AGE`], or the pace and
//!   [`AGE_SPARE`] when that is longer, so a still at rest never falls back for its age
//!   alone; a pace that ends the rest takes a new still at once ([`rest_ended`]) and the
//!   patch holds the old one's picture for the moment it takes.

use std::time::{Duration, Instant};

use crate::engine::geometry::Rect;

/// A still this old is taken again while it is wanted: what lies in the corner can change
/// with no cause the app hears (a widget's content, an icon's preview, label or badge, a
/// selection made from the keyboard), and this is the longest such a change waits.
pub const REFRESH_EVERY: Duration = Duration::from_secs(10);

/// The same for a still that came through ScreenCaptureKit (about 0.4 s of the window
/// server's time each, UX-SPEC "Window engines measured") where Finder's icons are known and
/// none lies in the corner's zone: the wallpaper's own changes are heard (its read every 2 s,
/// the frame the clock predicts, the appearance, a Desktop's arrival), so the timer is only
/// the backstop there. Under [`MAX_AGE`] with a failed try and its retry to spare.
pub const REFRESH_FALLBACK: Duration = Duration::from_secs(30);

/// The timer at rest ([`pace`]): the wallpaper alone lies in the corner and its every change
/// is heard. One still a minute in place of six.
pub const REST_BACKSTOP: Duration = Duration::from_secs(60);

/// A still older than this never stands for the corner (the picture may have moved on: a
/// dynamic desktop, an icon's label), unless the pace is longer ([`Pace::max_age`]).
pub const MAX_AGE: Duration = Duration::from_secs(45);

/// How far past its pace a still may stand ([`Pace::max_age`]): a failed try and its retry
/// (3 s each) with room to spare.
pub const AGE_SPARE: Duration = Duration::from_secs(15);

/// How often the desktop-level windows in the block are looked at while only they stand
/// between the corner and its rest ([`DeskTrack`]): a window coming there waits no longer
/// than the timer let it before.
pub const DESK_EVERY: Duration = REFRESH_EVERY;

/// How late a look may be and still count as one of an unbroken run ([`DeskTrack`]): the
/// looks come at the corner patch's plans, every 2 s at rest.
pub const DESK_SPARE: Duration = Duration::from_secs(5);

/// How old the wallpaper read may be and still say what lies in the corner (the corner
/// patch's read every 2 s while it shows, its poll each second).
pub const WALL_FRESH: Duration = Duration::from_secs(6);

/// The processes whose whole-display windows below layer 0 are the desktop's own: the
/// window server (the desktop picture), WindowManager (its layer just above it) and Finder
/// (its desktop, whose icons are read: [`Icons`]).
pub const DESKTOP_OWNERS: [&str; 3] = ["Window Server", "WindowManager", "Finder"];

/// Finder's icons in the corner's zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icons {
    /// Not known (not read yet, or the read failed).
    NotKnown,
    /// One or more lie there.
    InZone,
    /// None lies there.
    Clear,
}

impl Icons {
    /// From the icons meeting the zone as known (`None`: not known).
    pub fn of(zone: Option<&[Rect]>) -> Self {
        match zone {
            None => Icons::NotKnown,
            Some([]) => Icons::Clear,
            Some(_) => Icons::InZone,
        }
    }
}

/// Whether a desktop widget can show at all (`com.apple.WindowManager`'s
/// `StandardHideWidgets`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Widgets {
    /// Hidden on the desktop: none can lie in the corner.
    Hidden,
    /// Shown on the desktop: one may lie in the corner (where, and how it shows in the window
    /// server's list, are not known).
    Shown,
}

/// What lies in the still's block at the desktop's level ([`DeskTrack::desk`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Desk {
    /// Not looked at lately.
    NotKnown,
    /// Something but the desktop's own windows ([`desk_seen`]): why.
    Others(&'static str),
    /// The desktop's own windows only, but they changed since the still kept was taken (or
    /// no still yet).
    Changed,
    /// The desktop's own windows only, the same since before the still kept was taken.
    DesktopOnly,
}

/// The wallpaper as the last read found it ([`crate::engine::wallpaper::changes_unheard`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wallpaper {
    /// Not read lately ([`WALL_FRESH`]).
    NotKnown,
    /// It can change with no cause the read hears: why.
    Unheard(&'static str),
    /// Its every change is heard (a picture, or a dynamic one whose frame follows the look).
    Heard,
}

impl Wallpaper {
    /// From the last read (`read`: when, and why its changes are not all heard; `None`: no
    /// read yet) at `now`.
    pub fn of(read: Option<(Instant, Option<&'static str>)>, now: Instant) -> Self {
        match read {
            Some((at, why)) if now.saturating_duration_since(at) <= WALL_FRESH => why.map_or(Wallpaper::Heard, Wallpaper::Unheard),
            _ => Wallpaper::NotKnown,
        }
    }
}

/// What the rule is asked with ([`pace`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaceFacts {
    /// The still kept came through ScreenCaptureKit (the fallback).
    pub fallback: bool,
    /// Finder's icons in the corner's zone.
    pub icons: Icons,
    /// Whether widgets show on the desktop.
    pub widgets: Widgets,
    /// What lies in the block at the desktop's level.
    pub desk: Desk,
    /// The wallpaper.
    pub wallpaper: Wallpaper,
}

/// How long a still may stand before the timer takes another ([`pace`]), and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pace {
    /// The timer's period.
    pub every: Duration,
    /// The wallpaper alone lies in the corner: only the backstop takes a still on the timer.
    pub rest: bool,
    /// Why, for the log and `ctl state`.
    pub why: &'static str,
}

impl Pace {
    /// How old a still may get and still stand for the corner: [`MAX_AGE`], or the pace with
    /// [`AGE_SPARE`] when that is longer.
    pub fn max_age(self) -> Duration {
        MAX_AGE.max(self.every + AGE_SPARE)
    }
}

/// [`pace`]'s reason at rest.
pub const AT_REST: &str = "the wallpaper alone lies in the corner, its every change heard";

/// The first of `f`'s facts after the icons that keeps the timer (module docs' table), or
/// none.
fn unheard(f: &PaceFacts) -> Option<&'static str> {
    if f.widgets == Widgets::Shown {
        return Some("widgets may show on the desktop (where one lies, and how it shows, is not known)");
    }
    match f.wallpaper {
        Wallpaper::NotKnown => return Some("the wallpaper was not read lately"),
        Wallpaper::Unheard(why) => return Some(why),
        Wallpaper::Heard => {}
    }
    match f.desk {
        Desk::NotKnown => Some("the desktop-level windows in the corner were not looked at lately"),
        Desk::Others(why) => Some(why),
        Desk::Changed => Some("the desktop-level windows in the corner changed since the still"),
        Desk::DesktopOnly => None,
    }
}

/// The timer's pace from what is known now (module docs' table).
pub fn pace(f: &PaceFacts) -> Pace {
    let timer = |every, why| Pace { every, rest: false, why };
    match f.icons {
        Icons::NotKnown => return timer(REFRESH_EVERY, "Finder's icons are not known"),
        Icons::InZone => return timer(REFRESH_EVERY, "a desktop icon lies in the corner (its preview, label or badge change unheard)"),
        Icons::Clear => {}
    }
    match unheard(f) {
        Some(why) if f.fallback => timer(REFRESH_FALLBACK, why),
        Some(why) => timer(REFRESH_EVERY, why),
        None => Pace { every: REST_BACKSTOP, rest: true, why: AT_REST },
    }
}

/// Whether the desktop-level windows in the block are worth a look ([`DeskTrack`]): only they
/// stand between the corner and its rest (the icons clear, widgets hidden, the wallpaper's
/// changes heard). Otherwise the timer keeps its pace anyway and no list is read for it.
pub fn wants_desk_look(f: &PaceFacts) -> bool {
    f.icons == Icons::Clear && f.widgets == Widgets::Hidden && f.wallpaper == Wallpaper::Heard
}

/// Whether going from pace `was` to `now` ended a rest: a still is taken at once then (what
/// ended it may already show in the corner).
pub fn rest_ended(was: Option<Pace>, now: Pace) -> bool {
    was.is_some_and(|w| w.rest) && !now.rest
}

/// One window of the window server's on-screen list, as [`desk_seen`] reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeskWindow<'a> {
    /// `CGWindowID`.
    pub id: u32,
    /// Its process's name.
    pub owner: &'a str,
    /// Its layer.
    pub layer: i64,
    /// Its frame (global, top-left).
    pub bounds: Rect,
    /// Listed on screen.
    pub onscreen: bool,
    /// One of this app's own.
    pub ours: bool,
}

/// What [`desk_seen`] found in the block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeskSeen {
    /// The desktop-level windows meeting the block, by id, sorted.
    pub ids: Vec<u32>,
    /// Why something but the desktop's own windows lies there (`None`: only they do).
    pub other: Option<&'static str>,
}

/// Whether `bounds` covers `display` (a point of rounding allowed).
pub fn covers(bounds: Rect, display: Rect) -> bool {
    bounds.x <= display.x + 1.0 && bounds.y <= display.y + 1.0 && bounds.max_x() >= display.max_x() - 1.0 && bounds.max_y() >= display.max_y() - 1.0
}

/// Whether a window of `owner` at `bounds` is the window server's own strip across the top
/// edge of `display` (the menu bar's backdrop): the window server's, the display's full width
/// from its top edge, and shorter than the display (a point of rounding allowed). Nothing
/// else with a frame of its own counts as the desktop's.
pub fn top_strip(owner: &str, bounds: Rect, display: Rect) -> bool {
    owner == "Window Server"
        && (bounds.x - display.x).abs() <= 1.0
        && (bounds.y - display.y).abs() <= 1.0
        && (bounds.w - display.w).abs() <= 1.0
        && bounds.h < display.h - 1.0
}

/// The desktop-level windows of `listed` that meet `block` on `display` (on screen, below
/// layer 0, never ours: what a still of the block shows), and whether each is the desktop's
/// own (one of [`DESKTOP_OWNERS`]', covering the display, or the window server's strip at
/// its top, [`top_strip`]). None at all is a failed read (the desktop picture always lies
/// there): not the desktop's own.
pub fn desk_seen(listed: &[DeskWindow], block: Rect, display: Rect) -> DeskSeen {
    let mut ids = Vec::new();
    let mut other = None;
    for w in listed.iter().filter(|w| w.onscreen && w.layer < 0 && !w.ours && w.bounds.intersect(&block).is_some()) {
        ids.push(w.id);
        if other.is_some() {
            continue;
        }
        if !DESKTOP_OWNERS.contains(&w.owner) {
            other = Some("another app's window lies at the desktop's level in the corner");
        } else if !covers(w.bounds, display) && !top_strip(w.owner, w.bounds, display) {
            other = Some("a desktop-level window with a frame of its own lies in the corner (a widget's?)");
        }
    }
    if ids.is_empty() {
        other = Some("no desktop-level window listed in the corner (a failed read)");
    }
    ids.sort_unstable();
    DeskSeen { ids, other }
}

/// The looks at the desktop-level windows in the block, for [`Desk`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeskTrack {
    /// The last look's finding.
    seen: Option<DeskSeen>,
    /// The block it looked at.
    block: Option<Rect>,
    /// When it was.
    at: Option<Instant>,
    /// Since when the looks, unbroken, have found the same windows in the same block.
    since: Option<Instant>,
}

impl DeskTrack {
    /// Whether a look at `block` is due at `now`: none yet, another block, or the last one
    /// [`DESK_EVERY`] old.
    pub fn due(&self, block: Rect, now: Instant) -> bool {
        self.block != Some(block) || self.at.is_none_or(|a| now.saturating_duration_since(a) >= DESK_EVERY)
    }

    /// Keeps a look at `block` at `now` that found `seen`. True when the windows differ from
    /// the last look of an unbroken run: something came into the block or left it, and a
    /// still is taken at once.
    pub fn look(&mut self, seen: DeskSeen, block: Rect, now: Instant) -> bool {
        let unbroken = self.block == Some(block) && self.at.is_some_and(|a| now.saturating_duration_since(a) <= DESK_EVERY + DESK_SPARE);
        let same = self.seen.as_ref().is_some_and(|s| s.ids == seen.ids);
        let changed = unbroken && !same;
        if !(unbroken && same) {
            self.since = Some(now);
        }
        self.seen = Some(seen);
        self.block = Some(block);
        self.at = Some(now);
        changed
    }

    /// What lies in the block for a still taken at `taken` (`None`: none kept), at `now`.
    pub fn desk(&self, taken: Option<Instant>, now: Instant) -> Desk {
        let (Some(seen), Some(at), Some(since)) = (&self.seen, self.at, self.since) else { return Desk::NotKnown };
        if now.saturating_duration_since(at) > DESK_EVERY + DESK_SPARE {
            return Desk::NotKnown;
        }
        if let Some(why) = seen.other {
            return Desk::Others(why);
        }
        if taken.is_none_or(|t| t < since) {
            return Desk::Changed;
        }
        Desk::DesktopOnly
    }

    /// The last look's finding, for `ctl state`.
    pub fn seen(&self) -> Option<&DeskSeen> {
        self.seen.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: Rect = Rect::new(0.0, 0.0, 2560.0, 1440.0);
    const BLOCK: Rect = Rect::new(2240.0, 1120.0, 320.0, 320.0);

    fn calm() -> PaceFacts {
        PaceFacts { fallback: false, icons: Icons::Clear, widgets: Widgets::Hidden, desk: Desk::DesktopOnly, wallpaper: Wallpaper::Heard }
    }

    /// Every row of the module's table, through both ways a still comes.
    #[test]
    fn the_timer_rests_only_where_the_wallpaper_alone_lies_and_is_heard() {
        let rest = pace(&calm());
        assert_eq!(rest, Pace { every: REST_BACKSTOP, rest: true, why: AT_REST });
        assert_eq!(pace(&PaceFacts { fallback: true, ..calm() }), rest, "the rest whatever the way");
        for fallback in [false, true] {
            let f = PaceFacts { fallback, ..calm() };
            // Icons: as before this round, whatever the way.
            for icons in [Icons::InZone, Icons::NotKnown] {
                let p = pace(&PaceFacts { icons, ..f });
                assert_eq!((p.every, p.rest), (REFRESH_EVERY, false), "{icons:?}, fallback {fallback}");
            }
            // Anything else that may change unheard: as before this round (30 s through
            // ScreenCaptureKit with no icon in the corner).
            let before = if fallback { REFRESH_FALLBACK } else { REFRESH_EVERY };
            let others = [
                PaceFacts { widgets: Widgets::Shown, ..f },
                PaceFacts { wallpaper: Wallpaper::NotKnown, ..f },
                PaceFacts { wallpaper: Wallpaper::Unheard("a shuffling wallpaper"), ..f },
                PaceFacts { desk: Desk::NotKnown, ..f },
                PaceFacts { desk: Desk::Changed, ..f },
                PaceFacts { desk: Desk::Others("another app's window"), ..f },
            ];
            for o in others {
                let p = pace(&o);
                assert_eq!((p.every, p.rest), (before, false), "{o:?}");
            }
        }
        // The first reason is the one given.
        assert_eq!(pace(&PaceFacts { icons: Icons::NotKnown, widgets: Widgets::Shown, ..calm() }).why, "Finder's icons are not known");
        assert_eq!(pace(&PaceFacts { wallpaper: Wallpaper::Unheard("an aerial wallpaper"), desk: Desk::NotKnown, ..calm() }).why, "an aerial wallpaper");
        assert_eq!(pace(&PaceFacts { desk: Desk::Others("another app's window"), ..calm() }).why, "another app's window");
    }

    /// A still at rest never falls back for its age alone; the timer's stills keep the age
    /// they had, each with a failed try and its retry to spare.
    #[test]
    fn a_still_may_stand_past_its_pace_with_a_retry_to_spare() {
        let rest = pace(&calm());
        assert_eq!(rest.max_age(), REST_BACKSTOP + AGE_SPARE);
        let timer = pace(&PaceFacts { widgets: Widgets::Shown, ..calm() });
        assert_eq!(timer.max_age(), MAX_AGE, "as before this round");
        assert_eq!(pace(&PaceFacts { widgets: Widgets::Shown, fallback: true, ..calm() }).max_age(), MAX_AGE);
        let retry = Duration::from_secs(3);
        for p in [rest, timer, pace(&PaceFacts { fallback: true, desk: Desk::Changed, ..calm() })] {
            assert!(p.every + retry * 2 < p.max_age(), "{p:?}");
        }
    }

    #[test]
    fn a_rest_ends_when_the_pace_quickens() {
        let rest = pace(&calm());
        let timer = pace(&PaceFacts { icons: Icons::InZone, ..calm() });
        assert!(rest_ended(Some(rest), timer));
        assert!(!rest_ended(Some(timer), rest), "a rest begun waits for its backstop");
        assert!(!rest_ended(Some(timer), timer));
        assert!(!rest_ended(Some(rest), rest));
        assert!(!rest_ended(None, timer), "the first pace of a run");
    }

    /// The list is read for the rest only when nothing else keeps the timer.
    #[test]
    fn the_desktop_windows_are_looked_at_only_when_they_alone_decide() {
        assert!(wants_desk_look(&PaceFacts { desk: Desk::NotKnown, ..calm() }));
        assert!(wants_desk_look(&PaceFacts { fallback: true, ..calm() }));
        assert!(!wants_desk_look(&PaceFacts { icons: Icons::InZone, ..calm() }));
        assert!(!wants_desk_look(&PaceFacts { icons: Icons::NotKnown, ..calm() }));
        assert!(!wants_desk_look(&PaceFacts { widgets: Widgets::Shown, ..calm() }));
        assert!(!wants_desk_look(&PaceFacts { wallpaper: Wallpaper::NotKnown, ..calm() }));
        assert!(!wants_desk_look(&PaceFacts { wallpaper: Wallpaper::Unheard("an aerial wallpaper"), ..calm() }));
    }

    #[test]
    fn the_facts_are_read_from_the_icons_and_the_wallpaper_read() {
        assert_eq!(Icons::of(None), Icons::NotKnown);
        assert_eq!(Icons::of(Some(&[])), Icons::Clear);
        assert_eq!(Icons::of(Some(&[BLOCK])), Icons::InZone);
        let t0 = Instant::now();
        assert_eq!(Wallpaper::of(None, t0), Wallpaper::NotKnown);
        assert_eq!(Wallpaper::of(Some((t0, None)), t0 + WALL_FRESH), Wallpaper::Heard);
        assert_eq!(Wallpaper::of(Some((t0, Some("a shuffling wallpaper"))), t0), Wallpaper::Unheard("a shuffling wallpaper"));
        assert_eq!(Wallpaper::of(Some((t0, None)), t0 + WALL_FRESH + Duration::from_millis(1)), Wallpaper::NotKnown, "the reads stopped");
    }

    fn win(id: u32, owner: &str, layer: i64, bounds: Rect) -> DeskWindow<'_> {
        DeskWindow { id, owner, layer, bounds, onscreen: true, ours: false }
    }

    /// One Mac's list (`probe-desktop`, 12-12, macOS 27, widgets hidden, no widget on the
    /// desktop, one 2560x1440 display), front to back: the window server's strip across the
    /// top (the menu bar's backdrop), Finder's desktop, WindowManager's layer, the desktop
    /// picture; and our own panel. Every corner holds the desktop's own windows only.
    #[test]
    fn only_the_desktops_own_windows_in_the_corner_let_it_rest() {
        let strip = Rect::new(0.0, 0.0, 2560.0, 122.0);
        let mut list = vec![
            DeskWindow { ours: true, ..win(9, "Stage Manager", -1, Rect::new(2500.0, 1350.0, 60.0, 90.0)) },
            win(4, "Window Server", -2_147_483_602, strip),
            win(3, "Finder", -2_147_483_603, MAIN),
            win(2, "WindowManager", -2_147_483_624, MAIN),
            win(1, "Window Server", -2_147_483_626, MAIN),
            win(8, "SomeApp", 0, Rect::new(2300.0, 1200.0, 600.0, 400.0)),
        ];
        assert_eq!(desk_seen(&list, BLOCK, MAIN), DeskSeen { ids: vec![1, 2, 3], other: None }, "never ours, never an app's at layer 0");
        let top_right = Rect::new(2240.0, 0.0, 320.0, 320.0);
        assert_eq!(desk_seen(&list, top_right, MAIN), DeskSeen { ids: vec![1, 2, 3, 4], other: None }, "the menu bar's backdrop is the desktop's");
        let top_left = Rect::new(0.0, 0.0, 320.0, 320.0);
        assert_eq!(desk_seen(&list, top_left, MAIN), DeskSeen { ids: vec![1, 2, 3, 4], other: None });
        // Narrow: only the window server's, only full width at the top edge.
        let framed = "a desktop-level window with a frame of its own lies in the corner (a widget's?)";
        for (owner, bounds) in [
            ("WindowManager", strip),
            ("Finder", strip),
            ("Window Server", Rect::new(0.0, 0.0, 2000.0, 122.0)),
            ("Window Server", Rect::new(0.0, 40.0, 2560.0, 122.0)),
            ("Window Server", Rect::new(0.0, 1318.0, 2560.0, 122.0)),
        ] {
            let other = [win(1, "Window Server", -2_147_483_626, MAIN), win(5, owner, -2_147_483_602, bounds)];
            let corner = Rect::new(bounds.x, bounds.y, 320.0, 120.0);
            assert_eq!(desk_seen(&other, corner, MAIN).other, Some(framed), "{owner} at {bounds:?}");
        }
        let side = Rect::new(2560.0, 0.0, 1920.0, 1080.0);
        assert!(top_strip("Window Server", Rect::new(2560.0, 0.0, 1920.0, 74.0), side), "another display's own strip");
        assert!(!top_strip("Window Server", strip, side), "another display's strip is not this one's");
        // A window of the widget's frame in the corner, whoever's: the timer.
        list.push(win(5, "WindowManager", -2_147_483_600, Rect::new(2300.0, 1200.0, 160.0, 160.0)));
        assert!(desk_seen(&list, BLOCK, MAIN).other.is_some());
        list.pop();
        // Another app's window at the desktop's level (a live wallpaper), even whole-display.
        list.push(win(6, "SomeWallpaperApp", -2_147_483_610, MAIN));
        assert_eq!(desk_seen(&list, BLOCK, MAIN).other, Some("another app's window lies at the desktop's level in the corner"));
        list.pop();
        // Off screen, or elsewhere on the display: not in the still.
        list.push(DeskWindow { onscreen: false, ..win(7, "SomeWallpaperApp", -2_147_483_610, MAIN) });
        list.push(win(10, "SomeWallpaperApp", -2_147_483_610, Rect::new(100.0, 100.0, 200.0, 200.0)));
        assert_eq!(desk_seen(&list, BLOCK, MAIN), DeskSeen { ids: vec![1, 2, 3], other: None });
        // A second display's own: covering it is what counts (a point of rounding).
        let side = Rect::new(2560.0, 0.0, 1920.0, 1080.0);
        let finder = win(11, "Finder", -2_147_483_603, Rect::new(2560.0, 0.0, 1920.0, 1079.5));
        assert_eq!(desk_seen(&[finder], Rect::new(4160.0, 760.0, 320.0, 320.0), side).other, None);
        assert!(desk_seen(&[], BLOCK, MAIN).other.is_some(), "a failed read");
    }

    fn seen(ids: &[u32]) -> DeskSeen {
        DeskSeen { ids: ids.to_vec(), other: None }
    }

    #[test]
    fn the_rest_needs_a_still_taken_since_the_corner_last_changed() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        let mut d = DeskTrack::default();
        assert_eq!(d.desk(Some(t0), t0), Desk::NotKnown);
        assert!(d.due(BLOCK, t0));
        assert!(!d.look(seen(&[1, 2, 3]), BLOCK, at(1)), "the first look: nothing to compare");
        assert_eq!(d.desk(Some(t0), at(1)), Desk::Changed, "the still is older than the first look");
        assert_eq!(d.desk(None, at(1)), Desk::Changed, "no still");
        assert_eq!(d.desk(Some(at(1)), at(1)), Desk::DesktopOnly, "a still taken at the look");
        assert!(!d.due(BLOCK, at(5)));
        assert!(d.due(BLOCK, at(11)));
        assert!(d.due(Rect::new(2100.0, 1120.0, 460.0, 320.0), at(5)), "another block");
        assert!(!d.look(seen(&[1, 2, 3]), BLOCK, at(11)));
        assert_eq!(d.desk(Some(at(2)), at(11)), Desk::DesktopOnly, "unchanged since before the still");
        // A window came into the block: a still at once, and none of the old ones stands.
        assert!(d.look(seen(&[1, 2, 3, 5]), BLOCK, at(21)));
        assert_eq!(d.desk(Some(at(2)), at(21)), Desk::Changed);
        assert_eq!(d.desk(Some(at(21)), at(22)), Desk::DesktopOnly, "the still after it");
        // The looks stopped (the timer had its pace for another reason): not known, and the
        // run starts afresh, for the windows may have come and gone meanwhile.
        assert_eq!(d.desk(Some(at(21)), at(21) + DESK_EVERY + DESK_SPARE + Duration::from_secs(1)), Desk::NotKnown);
        assert!(!d.look(seen(&[1, 2, 3, 5]), BLOCK, at(60)), "a broken run: nothing compared");
        assert_eq!(d.desk(Some(at(30)), at(60)), Desk::Changed, "the still is older than the new run");
        // Something else there: the timer whatever the still.
        d.look(DeskSeen { ids: vec![1, 2, 3, 6], other: Some("another app's") }, BLOCK, at(70));
        assert_eq!(d.desk(Some(at(80)), at(80)), Desk::Others("another app's"));
    }
}
