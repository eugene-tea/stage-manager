//! A press made on an arriving window's picture during a switch (round click-in-switch;
//! [`crate::engine::switch_press`] has the whole story).
//!
//! - The tap's question ([`Controller::switch_press`]): a press it holds inside a held frame
//!   lands the switch's windows at once and is answered, never waited on.
//! - The input monitor's word of a press ([`Controller::press_for_arriving`]): the one the tap
//!   held, or one inside a held frame the tap did not hold (off, refused, secure input):
//!   the windows land, one INFO line says where the press went, and when it did not reach the
//!   window the net is armed for what lay beneath ([`Causes::pressed_beneath`]).
//! - The net's catch ([`Controller::keyboard_back`]): the echo of the app beneath switched
//!   nothing; the keyboard goes back to the window the switch focused.
//!
//! [`Causes::pressed_beneath`]: crate::engine::causes::Causes::pressed_beneath

use std::time::Instant;

use super::Controller;
use crate::engine::model::{Action, WindowId};
use crate::engine::switch_landing::Landing;
use crate::engine::switch_press::{self, Answer, Button, CAUGHT_MAX, Held, HeldWindow, KeyBack, SAME_PRESS, Went};
use crate::platform::observe::Observer;
use crate::platform::switch_press_tap::{self, Caught};
use crate::platform::{apps, clock, desktop, windows};

/// The windows a switch holds, as a press on their pictures needs them: their ids (looked
/// through to find what lay beneath) and the window the switch focuses, with its app.
#[derive(Debug, Clone, Default)]
pub(super) struct Arriving {
    /// The switch.
    pub(super) switch: u64,
    /// Its windows held.
    pub(super) ids: Vec<u32>,
    /// The window the switch gives the keyboard to, and its app.
    pub(super) key: Option<(WindowId, i32)>,
}

/// A press the tap held, as the WM thread answered it, until the input monitor tells of it.
#[derive(Debug, Clone)]
pub(super) struct CaughtPress {
    caught: Caught,
    /// The switch's windows when it came (none: nothing was held there any more).
    arriving: Option<Arriving>,
    /// When the windows were landed for it (`None`: not landed for it).
    landed: Option<Instant>,
}

impl Controller {
    /// The windows the switch in flight holds, when one does.
    fn arriving(&self, ob: &Observer) -> Option<Arriving> {
        let p = self.pending.as_ref()?;
        let key = p.key.and_then(|k| ob.window(k.0).map(|w| (k, w.pid)));
        Some(Arriving { switch: p.id, ids: p.entries.keys().copied().collect(), key })
    }

    /// Tells the tap which windows the switch in flight holds (none once it has landed): the
    /// tap is on exactly while some are.
    pub(super) fn publish_held(&self, ob: &Observer) {
        let held = self.pending.as_ref().map(|p| Held {
            switch: p.id,
            windows: p
                .entries
                .iter()
                .filter(|(_, e)| !e.child)
                .filter_map(|(id, e)| ob.window(*id).map(|w| HeldWindow { id: *id, pid: w.pid, frame: e.restore }))
                .collect(),
        });
        switch_press_tap::publish(held);
    }

    /// A press its tap holds on an arriving window's picture (`WmCommand::SwitchPress`): the
    /// windows land now, and the tap is answered (module docs). Nothing here waits.
    pub fn switch_press(&mut self, ob: &mut Observer, caught: Caught) {
        let outer = self.received.replace(caught.heard.min(clock::now()));
        let answer = self.switch_press_answer(ob, caught);
        self.received = outer;
        switch_press_tap::answer(caught.seq, answer);
    }

    fn switch_press_answer(&mut self, ob: &Observer, caught: Caught) -> Answer {
        let inside = self.pending.as_ref().is_some_and(|p| p.frames.iter().any(|f| f.contains(caught.at)));
        if !inside {
            self.caught = Some(CaughtPress { caught, arriving: None, landed: None });
            return Answer::NothingHeld;
        }
        let arriving = self.arriving(ob);
        // A press on what macOS shows over the switch: its own, as before the tap.
        let why = if self.overview.showing().is_some() {
            Some("an overview shows")
        } else if self.managed_displays().into_iter().find(|d| d.frame.contains(caught.at)).is_some_and(|d| self.frozen_on(d.id)) {
            Some("the screen pressed is frozen (a full-screen Space, a Space change, the lock)")
        } else {
            None
        };
        if let Some(why) = why {
            self.caught = Some(CaughtPress { caught, arriving, landed: None });
            return Answer::Pass(why);
        }
        self.land_pending(ob, Landing::Click);
        self.caught = Some(CaughtPress { caught, arriving, landed: Some(clock::now()) });
        Answer::Landed
    }

    /// The input monitor's press (`button`: the left one, or `None` for the right or another,
    /// which the monitor does not tell apart; at `at` with `clicks`, heard at `heard`; `list`:
    /// the window list read for it before anything landed, when one was): true when it was
    /// taken for an arriving window. The one the tap held, its windows landed already; else
    /// one inside a held frame, its windows landed now. One INFO line says where it went; one
    /// that did not reach the window arms the net for what lay beneath.
    pub(super) fn press_for_arriving(&mut self, ob: &Observer, at: crate::engine::geometry::Point, button: Option<Button>, clicks: i64, list: Option<&[windows::CgWindow]>, heard: Instant) -> bool {
        switch_press_tap::refresh();
        let now = clock::now();
        let caught = self.caught.take().filter(|c| {
            (c.caught.at.x - at.x).hypot(c.caught.at.y - at.y) <= SAME_PRESS && now.saturating_duration_since(c.caught.heard) < CAUGHT_MAX
        });
        let button = caught.as_ref().map(|c| c.caught.button).or(button).map_or("right or other", Button::name);
        // The tap's word on it: landed for it, or not held there any more (no line: the
        // window was there already).
        let (arriving, went, to_landing, to_delivery, why) = match caught {
            Some(CaughtPress { landed: Some(landed), arriving: Some(arriving), caught }) => {
                let outcome = switch_press_tap::outcome(caught.seq);
                let went = outcome.map_or(Went::BoundRanOut { landed: true }, |o| o.went);
                let to_landing = landed.saturating_duration_since(caught.heard);
                (arriving, went, Some(to_landing), outcome.map(|o| o.to_delivery), None)
            }
            Some(CaughtPress { landed: None, arriving: None, .. }) => return false,
            // Not held by the tap (off, refused, secure input, or let go as it was):
            // inside a held frame, the windows land now and the press went beneath.
            other => {
                let Some(arriving) = self.arriving(ob).filter(|_| self.pending.as_ref().is_some_and(|p| p.frames.iter().any(|f| f.contains(at)))) else {
                    return false;
                };
                // A window of the switch already listed under the press (shown at once, its
                // picture skipped) took it.
                let own = std::process::id() as i32;
                let on_arriving = list.is_some_and(|l| desktop::window_clicked(l, at, &self.dock_bar_now(), Some(own)).is_some_and(|w| arriving.ids.contains(&w.id)));
                let why = match other.map(|c| switch_press_tap::outcome(c.caught.seq)) {
                    _ if on_arriving => None,
                    Some(Some(o)) => Some(o.went.name()),
                    _ if switch_press_tap::tap_on() => Some("not held by the tap"),
                    _ => Some("the tap was off (refused, secure input or not started)"),
                };
                self.land_pending(ob, Landing::Click);
                let to_landing = clock::now().saturating_duration_since(heard);
                let went = if on_arriving { Went::NothingHeld } else { Went::BoundRanOut { landed: false } };
                (arriving, went, Some(to_landing), None, why)
            }
        };
        let reached = went.reached_window() && why.is_none();
        tracing::info!(
            switch = arriving.switch,
            went = if why.is_some() { "went beneath" } else { went.name() },
            why,
            button,
            clicks,
            to_landing_ms = to_landing.map(|d| d.as_millis() as u64),
            to_delivery_ms = to_delivery.map(|d| d.as_millis() as u64),
            "a press on an arriving window during a switch"
        );
        if !reached {
            self.arm_net(at, &arriving, list, heard);
        }
        true
    }

    /// A press that did not reach the arriving window it was made on: what lay beneath it
    /// (the arriving windows looked through in `list`) owes its echo, and the keyboard goes
    /// back to the switch's window then ([`switch_press::PressEcho`]).
    fn arm_net(&mut self, at: crate::engine::geometry::Point, arriving: &Arriving, list: Option<&[windows::CgWindow]>, heard: Instant) {
        let (Some(list), Some((key, pid))) = (list, arriving.key) else {
            self.causes.beneath_over();
            return;
        };
        let looked: Vec<windows::CgWindow> = list.iter().filter(|w| !arriving.ids.contains(&w.id)).cloned().collect();
        let clicked = desktop::window_clicked(&looked, at, &self.dock_bar_now(), Some(std::process::id() as i32)).map(|w| (w.pid, w.layer));
        match switch_press::beneath(clicked, pid) {
            Some(beneath) => {
                tracing::debug!(?beneath, key = key.0, pid, "a press on an arriving window went beneath its picture: what that app does next is its echo");
                self.causes.pressed_beneath(beneath, KeyBack { pid, window: key.0 }, heard);
            }
            None => {
                self.causes.beneath_over();
            }
        }
    }

    /// The app beneath told the echo of a press that went beneath a switch's picture
    /// (`told`: its activation, or its window's focus): it switched nothing; the keyboard
    /// goes back to the switch's window, when that window is still in front and its app not
    /// the active one already.
    pub(super) fn keyboard_back(&mut self, ob: &Observer, back: KeyBack, told: &'static str) {
        let shown = self
            .model
            .as_ref()
            .and_then(|m| m.window(WindowId(back.window)).map(|w| !w.parked && m.stage_of(w.meta.id).is_none_or(|s| m.stage_in_front(s))))
            .unwrap_or(false);
        if !shown {
            tracing::debug!(window = back.window, told, "the echo of a press that went beneath a switch's picture: switched nothing; its window is not in front any more, the keyboard stays");
            return;
        }
        if apps::frontmost_pid() == Some(back.pid) {
            tracing::debug!(window = back.window, told, "the echo of a press that went beneath a switch's picture: switched nothing; the keyboard is the switch's app's already");
            return;
        }
        tracing::debug!(window = back.window, pid = back.pid, told, "the echo of a press that went beneath a switch's picture (Finder's, or the app's beneath): switched nothing; the keyboard goes back to the switch's window");
        self.execute(ob, vec![Action::Focus { id: WindowId(back.window) }]);
    }
}
