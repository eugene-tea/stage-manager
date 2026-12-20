//! The still of the desktop in the park corner, on the WM thread (round desktop-still-patch,
//! [`crate::engine::corner::patch_still`]; round 8L3 for a switch's cover): kept fresh at every corner
//! patch plan while the patch or a switch's cover wants it, and what the patch finds of it
//! ([`Controller::corner_still`]); a press on the desktop or a release in the corner takes a
//! new one shortly ([`Controller::corner_touched`]).

use std::time::Instant;

use super::super::{Controller, input};
use super::cover::cover_desktop_forced;
use crate::engine::geometry::{Point, Rect};
use crate::engine::model::Display;
use crate::engine::corner::patch_still::{self as ps, Still, TakeFacts};
use crate::engine::corner::still_pace::Widgets;
use crate::platform::{desktop, desktop_shot, windows};

/// What [`Controller::corner_still`] found.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct CornerStill {
    /// The still for the patch: ready, coming or absent.
    pub still: Still,
    /// A switch's cover may need the patch's picture under a still of the icons only (8L4):
    /// the patch keeps it rendered while hidden.
    pub picture: bool,
}

impl Controller {
    /// Keeps the still of the desktop in the park corner fresh, at every corner patch plan
    /// with slivers there (`rect`, the patch's rectangle; `items`, Finder's icons as last
    /// read), and says what the patch finds of it.
    ///
    /// - **The patch** (`[windows] corner_patch`) wants it whenever slivers show: drawn from
    ///   a still where one can be taken (Screen Recording, window captures working), it is
    ///   exact whatever the wallpaper and whatever lies on the desktop.
    /// - **A switch's cover** (an activation may grow: `[animation] activation_grows`, motion
    ///   on, the strip shown) wants it where the file's picture may not stand for the corner a
    ///   switch covers (8L3): a desktop icon in the still's block around the corner, not just
    ///   under the patch (10-16), the icons not known, or no picture of it now.
    ///
    /// Never taken while a switch runs, an overview is up, a Space change is being recognized
    /// or a Desktop slides, nor just after a Space change or a drop ([`ps::may_take`]); none on
    /// a full-screen Space, and none at rest ([`desktop_shot::rest`]: the screen locked, the
    /// display asleep; for a cover alone, also no input and no switch for 2 min). The timer's
    /// pace is the rule's ([`crate::engine::corner::still_pace`]): it rests where the
    /// wallpaper alone lies in the corner, widgets hidden on the desktop among its facts.
    pub(super) fn corner_still(&self, d: &Display, rect: Option<Rect>, items: Option<&[Rect]>, now: Instant) -> CornerStill {
        let config = self.store.config();
        let Some(rect) = rect.filter(|_| config.windows.corner_patch) else { return CornerStill::default() };
        if self.model.is_none() {
            return CornerStill::default();
        }
        let screen = d.id.0;
        let key = self.shot_key(d);
        let block = desktop_shot::block(d.frame, Some(rect), d.corner);
        let anim = &config.style.animation;
        let grows = anim.activation_grows && anim.animates() && self.strip_visible;
        let icons = items.is_none_or(|i| i.iter().any(|i| i.intersect(&block).is_some()));
        let cover = grows && (icons || cover_desktop_forced() || crate::ui::corner_patch::cover_ready(screen, rect).is_err());
        let overview = self.overview.showing_or_expected(now);
        let safety = ps::may_take(&TakeFacts {
            switching: self.phase.switching().is_some(),
            overview,
            space_pending: self.phase.changing(),
            slide: self.phase.sliding(),
            fullscreen: self.phase.fullscreen(),
            since_space_change: self.phase.since_change(now),
            since_dropped: desktop_shot::since_dropped(screen, now),
        });
        let moment = desktop_shot::Moment {
            locked: self.locked,
            asleep: objc2_core_graphics::CGDisplayIsAsleep(screen),
            since_input: input::since_last_input(),
            since_switch: self.last_switch.map(|t| now.saturating_duration_since(t)),
        };
        // Widgets hidden on the desktop: none can lie in the corner (round corner-still-pace:
        // the timer may rest where the wallpaper alone lies there).
        let widgets = if self.settings.hide_widgets_standard { Widgets::Hidden } else { Widgets::Shown };
        desktop_shot::keep_fresh(screen, key.clone(), block, moment, desktop_shot::Wants { cover, patch: true }, widgets, safety, now);
        let still = desktop_shot::for_patch(screen, rect, &key, moment, safety, now);
        // As before this round: the file's picture is kept rendered for a cover's still of the
        // icons only, never during an overview, a Space change, a full-screen Space or a
        // switch, nor at rest.
        let busy = overview || self.phase.changing() || self.phase.fullscreen() || self.phase.switching().is_some();
        let picture = cover && !busy && desktop_shot::rest(moment, false).is_none();
        CornerStill { still, picture }
    }

    /// A mouse-up at `at` (WM thread): while the patch draws a still, one in the corner or on
    /// the desktop (no window there) takes a new still shortly: an icon selected, deselected
    /// or dropped there shows as it is.
    pub(in crate::platform::controller) fn corner_touched(&self, at: Point, now: Instant) {
        // The screen pressed on: its own still (round displays-2).
        let Some(d) = self.model.as_ref().and_then(|m| m.displays().iter().find(|d| d.frame.contains(at)).copied()) else { return };
        let screen = d.id.0;
        if !self.corner.patches.get(&screen).and_then(|t| t.sent.as_ref()).is_some_and(|p| p.still.is_some() || p.hold) {
            return;
        }
        let in_corner = desktop_shot::zone(d.frame, d.corner).contains(at);
        let on_desktop = in_corner || {
            let own = std::process::id() as i32;
            let list: Vec<_> = windows::list_windows().into_iter().filter(|w| w.pid != own).collect();
            desktop::is_wallpaper_click(&list, at, &self.dock_bar_now())
        };
        if on_desktop {
            desktop_shot::touched(screen, now);
        }
    }
}
