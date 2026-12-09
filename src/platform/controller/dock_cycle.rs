//! A click on the Dock item of the app in front (round dock-cycle, `[stages]
//! dock_click_cycles`, on by default): the app's next stage on the same Desktop comes in
//! front, as a card click on it would (the model's part: `engine/model/dock_cycle.rs`).
//!
//! macOS does nothing at such a click when the app has no window on another Desktop, and
//! Apple's Stage Manager adds nothing (UX-SPEC, "Activation"). With a window of the app on
//! another Desktop macOS goes there; that stays as it is (the press's prediction,
//! `arrival.rs`) and wins over the stages here.
//!
//! **When.** The release decides, once: [`Controller::dock_released`] notes a click on the
//! item of the app that was in front at the press ([`CycleAsk`]), and the input handler
//! judges it right after ([`Controller::dock_cycle_after_release`]): every gate of
//! [`cycle_gate`] passed, then the model's ([`crate::engine::model::Model::dock_cycle_target`]).
//! A press that was no click (a modifier held, held past [`crate::platform::dock::CLICK_MAX`],
//! dragged off the item) notes nothing. macOS sends no activation for an app already active,
//! and an activation or focus notice that came anyway finds the app's window in the stage
//! now in front: neither switches again (the model's activation does nothing for an app
//! whose focused window is in the stage in front, and the focus is ours by the cause ledger).
//!
//! **A second click while the switch plays.** As for a card click: the press lands the switch
//! playing (its windows at their frames, its focus dropped: `flush_superseded` at every
//! press), and the release goes on to the next stage from there. Nothing is queued and no
//! click is dropped.
//!
//! The fed click of `ctl debug-dock-click` without `real` brings no next stage: only a click
//! the input monitor hears does.

use std::time::Instant;

use super::Controller;
use crate::engine::model::DockCycle;
use crate::engine::overview::{self, Sighting};
use crate::platform::observe::Observer;
use crate::platform::{apps, windows};

/// A click on the Dock item of the app that was in front at its press, released and not yet
/// judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CycleAsk {
    /// The app.
    pub(super) pid: i32,
    /// The item's path (the log's).
    pub(super) path: String,
    /// The press predicted a Desktop macOS goes to for the click.
    pub(super) predicted: bool,
}

/// What the release of a click on the app in front's item finds, for [`cycle_gate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct CycleFacts {
    /// `[stages] dock_click_cycles`.
    pub(super) on: bool,
    /// macOS goes to another Desktop for the click: one predicted at the press, or a window
    /// of the app counted on a Desktop not shown with "switch to a Space with open windows
    /// for the application" on (`Model::dock_gates` passes).
    pub(super) macos_goes: bool,
    /// The app is still the one in front at the release.
    pub(super) front: bool,
    /// The app is hidden (⌘H).
    pub(super) hidden: bool,
    /// The screen of the stage in front is frozen: a full-screen app's Space, a Space change
    /// settling, the screen locked.
    pub(super) frozen: bool,
    /// Mission Control, App Exposé or Show Desktop shows, is expected, or closed a moment ago.
    pub(super) overview: bool,
    /// A switch plays.
    pub(super) switching: bool,
    /// Something waits on macOS for an earlier input: a Desktop arranged ahead, a window put
    /// home, a focus or an activation held.
    pub(super) waiting: bool,
}

/// Whether a click on the item of the app in front may bring its next stage: `Err` with why
/// not, in this order (a window of the app on another Desktop first: macOS goes there
/// whatever the key says).
pub(super) fn cycle_gate(f: CycleFacts) -> Result<(), &'static str> {
    if f.macos_goes {
        return Err("a window of the app is on another Desktop: macOS goes there");
    }
    if !f.on {
        return Err("[stages] dock_click_cycles is off (Apple's: nothing changes)");
    }
    if !f.front {
        return Err("the app is no longer the one in front");
    }
    if f.hidden {
        return Err("the app is hidden");
    }
    if f.frozen {
        return Err("the screen is frozen (a full-screen app's Space, a Space change settling, or locked)");
    }
    if f.overview {
        return Err("Mission Control, App Exposé or Show Desktop shows");
    }
    if f.switching {
        return Err("a switch plays");
    }
    if f.waiting {
        return Err("something waits on macOS for an earlier input (a Desktop arranged ahead, a window put home, a focus held)");
    }
    Ok(())
}

impl Controller {
    /// Right after a left button's release is handled: a click on the Dock item of the app
    /// in front ([`CycleAsk`]) brings the app's next stage on the same Desktop in front when
    /// every gate passes ([`cycle_gate`], then the model's); else a debug line says why not.
    pub(super) fn dock_cycle_after_release(&mut self, ob: &mut Observer, now: Instant) {
        let Some(ask) = self.dock_cycle_ask.take() else { return };
        let Some(m) = self.model.as_ref() else { return };
        let pid = ask.pid;
        let target = m.dock_cycle_target(pid, None);
        let display = target.ok().and_then(|c| m.stage(c.from)).map_or_else(|| m.main_display().id, |s| s.display);
        let main = m.main_display().frame;
        let list = windows::list_windows();
        let sighting = list.iter().map(|w| Sighting { owner: &w.owner, layer: w.layer, bounds: w.bounds, onscreen: w.onscreen });
        let facts = CycleFacts {
            on: self.store.config().stages.dock_click_cycles,
            macos_goes: ask.predicted || m.dock_gates(pid).is_ok(),
            front: apps::frontmost_pid() == Some(pid),
            hidden: apps::is_hidden(pid) == Some(true),
            frozen: self.frozen_on(display),
            overview: self.overview.showing_or_expected(now) || self.overview.freezes(now) || overview::overview_in(sighting, main).overview.is_some(),
            switching: self.phase.switching().is_some() || self.pending.is_some(),
            waiting: self.ahead.is_some() || self.lent.is_some() || self.focus_replay.peek(now).is_some(),
        };
        if let Err(why) = cycle_gate(facts).and(target.map(|_| ())) {
            tracing::debug!(pid, path = ask.path, why, "dock: the app in front's item clicked: no stage comes");
            return;
        }
        // As a card click: a tab selected just now goes with its stage, a window no stage
        // holds is taken in first.
        self.take_tabs(ob, &list);
        self.adopt_stranded_before_switch(ob, "a Dock click on the app in front");
        let obs = self.observe(ob);
        let Some(m) = self.model.as_mut() else { return };
        // Asked again with the focus read now: on two screens, the screen with the keyboard.
        let cycle: DockCycle = match m.dock_cycle_target(pid, obs.focused) {
            Ok(cycle) => cycle,
            Err(why) => {
                tracing::debug!(pid, path = ask.path, why, "dock: the app in front's item clicked: no stage comes");
                return;
            }
        };
        let (from_number, to_number) = (m.stage_number(cycle.from), m.stage_number(cycle.to));
        let actions = m.dock_cycle(cycle, &obs);
        tracing::info!(
            pid,
            path = ask.path,
            from = cycle.from.0,
            to = cycle.to.0,
            from_number,
            to_number,
            stages = cycle.stages,
            window = cycle.window.0,
            "dock: the app in front's item clicked: its next stage comes in front"
        );
        self.forget_held(ob);
        // The user's own click: what it switches is theirs by its cause, as a card click's.
        let outer = std::mem::replace(&mut self.users_word, true);
        self.execute_animated(ob, actions);
        self.users_word = outer;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passing() -> CycleFacts {
        CycleFacts { on: true, front: true, ..CycleFacts::default() }
    }

    #[test]
    fn a_plain_click_on_the_app_in_front_with_nothing_in_the_way_passes() {
        assert_eq!(cycle_gate(passing()), Ok(()));
    }

    /// A gate's words in its refusal, and the one fact that closes it.
    type Case = (&'static str, fn(&mut CycleFacts));

    #[test]
    fn each_gate_alone_refuses_and_a_window_elsewhere_comes_first() {
        let cases: [Case; 8] = [
            ("another Desktop", |f| f.macos_goes = true),
            ("off", |f| f.on = false),
            ("no longer the one in front", |f| f.front = false),
            ("hidden", |f| f.hidden = true),
            ("frozen", |f| f.frozen = true),
            ("Mission Control", |f| f.overview = true),
            ("a switch plays", |f| f.switching = true),
            ("waits on macOS", |f| f.waiting = true),
        ];
        for (words, edit) in cases {
            let mut f = passing();
            edit(&mut f);
            let why = cycle_gate(f).expect_err(words);
            assert!(why.contains(words), "{words}: {why}");
        }
        // macOS's own move wins over everything, the key off included.
        let f = CycleFacts { macos_goes: true, on: false, front: false, overview: true, ..CycleFacts::default() };
        assert!(cycle_gate(f).expect_err("refused").contains("another Desktop"));
    }
}
