//! An app opened again within two minutes of its quit whose window's stage is on another
//! Desktop (round relaunch-desktop; [`crate::engine::relaunch`], `engine/model/quit.rs`).
//!
//! macOS opens a relaunched app's windows on the Desktop shown. The model gives each back to
//! the stage it was in, on the Desktop that stage is on ([`Model::rejoin`]), when the window
//! engine can take a window to a Desktop that does not show
//! ([`WindowEngine::crosses_desktops`]: the Spaces engine) and the window server lists that
//! Desktop ([`Controller::desktops_to_cross`]). What is here carries it out:
//!
//! - **The move** ([`Controller::relaunch_crossing`]), at the window's placement, before
//!   anything of its batch: a window whose stage is in front on its Desktop goes onto that
//!   Desktop ([`WindowEngine::to_desktop`]), then takes the model's frame there; one whose
//!   stage is hidden there is hidden by the batch, and the engine's hide takes the Desktop
//!   the model has it on (`spill::home_for`), so it goes into that stage's Space. A window
//!   the engine holds on its way in (the launch's watch) goes from that hold, never seen on
//!   the Desktop it opened on; one the hold missed is on screen there from its first frame
//!   until it is placed (the time from found to placed, a few tens of ms on an idle Mac), then
//!   gone with no motion.
//! - **Ours, said to the guard.** This is a move of ours across Desktops, the one case where
//!   the model's Desktop for a window is the truth and the window server's is stale. Round
//!   mc-desktop-move's asks (`desk_moves.rs`: before a hide of ours, the check's hide again,
//!   a focus, for 5 s after Mission Control's close) would take the window server's Desktop
//!   for the user's move and follow it; while the move is made the window is named to them
//!   ([`Controller::relaunch_moving`]) and passed. After it the window server and the model
//!   agree, so the Space check ([`Controller::desk_membership`]) finds the window in place.
//!   When the window server does not list it where the move put it, nothing is forced: the
//!   mark is gone, and the Space check follows the window server as for any window.
//! - **The launch's activation** ([`Controller::relaunch_step`]): judged once the app's
//!   windows are back ([`crate::engine::relaunch::judge`]). With a window here its stage is
//!   in front already (its placement brought it); when the app's key window is one taken
//!   away (the one it opened last), its window in front here is focused, so the keyboard is
//!   never with a window not seen. With none, macOS is taken to the Desktop of
//!   the app's key window as for a running app whose window waits hidden on another Desktop
//!   ([`Controller::arrange_for_hidden_focus`]: that Desktop arranged, the window raised and
//!   focused), under macOS's own setting; off, the user stays. Only for the app in front
//!   (its activation is waited for up to the judgement's cap: a window may be placed before
//!   macOS tells it), and never while a Space change settles, the screen is locked, or after
//!   a click or key press since the window went.
//! - **The app's own word at its launch.** The app's focus notice for the window it opened
//!   last, and its activation asked again, arrange nothing by themselves for a moment
//!   ([`Controller::relaunch_own_focus`], [`Controller::relaunch_own_activation`]): the
//!   judgement decided, with macOS's setting, which they do not read.
//!
//! Every line in the log starts with `relaunch:`.

use std::collections::BTreeSet;
use std::time::Instant;

use serde_json::{Value, json};

use super::{Controller, arrival};
use crate::engine::focus_replay::Wanted;
use crate::engine::model::{Action, Rejoined, WindowId};
use crate::engine::relaunch::{self, Judged, Pending, Verdict};
use crate::platform::observe::Observer;
use crate::platform::{apps, clock, input};

#[cfg(doc)]
use crate::engine::model::Model;
#[cfg(doc)]
use crate::platform::window_engine::WindowEngine;

/// What the controller keeps for it ([module docs](self)).
#[derive(Debug, Default)]
pub(super) struct Relaunch {
    /// Windows a move of ours takes to another Desktop now: the asks before a move of ours
    /// pass them.
    moving: BTreeSet<u32>,
    /// A launch whose activation is not judged yet, and its windows taken to another Desktop.
    pending: Option<(Pending, Vec<WindowId>)>,
    /// The last launch judged.
    judged: Option<Judged>,
    /// Windows taken to another Desktop, those the window server did not list there after,
    /// and the launches that took macOS to another Desktop or left the user where they were.
    crossed: u64,
    missed: u64,
    went: u64,
    stayed: u64,
}

impl Controller {
    /// The Desktops a relaunched app's window may be taken to
    /// ([`Model::set_desktops_to_cross`]): every Desktop the window server lists now, while
    /// its listing decides and the window engine can take a window to a Desktop not shown.
    pub(super) fn desktops_to_cross(&self) -> Option<BTreeSet<u64>> {
        if !self.engine.crosses_desktops() {
            return None;
        }
        self.keyed_listing().map(|l| l.1)
    }

    /// True while a move of ours takes window `id` to another Desktop: the window server's
    /// Desktop for it is stale, and no ask takes it for the user's move.
    pub(super) fn relaunch_moving(&self, id: WindowId) -> bool {
        self.relaunch.moving.contains(&id.0)
    }

    /// Window `r.window` of an app opened again went back to a stage on another Desktop than
    /// the one it opened on (`actions`: its placement's batch): the engine takes it there
    /// ([module docs](self), "The move"), and the batch is executed, at once.
    pub(super) fn relaunch_crossing(&mut self, ob: &Observer, r: Rejoined, actions: Vec<Action>) {
        let id = r.window;
        let Some(m) = self.model.as_ref() else { return };
        let desk = m.desk_of_space(r.space);
        let hidden = m.window(id).is_some_and(|w| w.parked);
        let held_new = self.engine.about_to_show(id);
        self.relaunch.moving.insert(id.0);
        // In front on its Desktop: onto it before its frame is set there. Hidden there: the
        // batch's hide takes it into its stage's hiding place on that Desktop.
        let put = (!hidden).then(|| desk.is_some_and(|d| self.engine.to_desktop(id, d)));
        self.execute(ob, actions);
        self.relaunch.moving.remove(&id.0);
        let listed = self.engine.spaces_of(id).unwrap_or_default();
        let there = match (hidden, desk) {
            (true, Some(d)) => self.engine.home_of(id) == Some(d) && self.engine.off_every_desktop(id),
            (false, Some(d)) => put == Some(true) && listed == [d],
            _ => false,
        };
        self.relaunch.crossed += 1;
        tracing::info!(
            window = id.0,
            pid = r.pid,
            stage = r.stage.0,
            desktop = ?desk,
            hidden,
            held_new,
            ok = there,
            listed = ?listed,
            "relaunch: the window of an app opened again taken to the Desktop its stage is on"
        );
        if !there {
            self.relaunch.missed += 1;
            tracing::warn!(window = id.0, desktop = ?desk, listed = ?listed, "relaunch: the window server does not have the window where the move put it; the model follows the window server at the next check");
        }
    }

    /// Window `r.window` of an app opened again was placed, back in a stage of its quit: one
    /// taken to another Desktop opens (or joins) its launch's judgement, and the judgement
    /// is looked at ([`Self::relaunch_step`]).
    pub(super) fn relaunch_placed(&mut self, ob: &mut Observer, r: Rejoined, now: Instant) {
        if r.crossed {
            match self.relaunch.pending.as_mut() {
                Some((p, windows)) if p.pid == r.pid => windows.push(r.window),
                _ => self.relaunch.pending = Some((Pending { pid: r.pid, since: now }, vec![r.window])),
            }
            // The app's activation, asked again for its focused window, is the judgement's now.
            if self.ask_again.is_some_and(|a| a.pid == r.pid) {
                self.ask_again = None;
            }
        }
        self.relaunch_step(ob, now);
    }

    /// True while a launch waits to be judged (the fast tick looks).
    pub(super) fn relaunch_waits(&self) -> bool {
        self.relaunch.pending.is_some()
    }

    /// The launch's activation judged when due ([`Pending::due`]: no window of the app is
    /// expected on a Desktop shown any more, or its cap), and carried out
    /// ([module docs](self), "The launch's activation").
    pub(super) fn relaunch_step(&mut self, ob: &mut Observer, now: Instant) {
        let Some((p, windows)) = self.relaunch.pending.clone() else { return };
        let Some(m) = self.model.as_ref() else {
            self.relaunch.pending = None;
            return;
        };
        let pid = p.pid;
        let here = m.relaunch_facts(pid, None).here;
        // With none of its windows here, the app's activation may still be on its way (a
        // window placed before macOS told the launch's activation): waited for as a window
        // expected here is, up to the same cap.
        let active = apps::frontmost_pid() == Some(pid);
        if !p.due(m.relaunch_expected_here(pid) || !(here || active), now) {
            return;
        }
        self.relaunch.pending = None;
        // The app in front is asked its key window: with none of its windows here it says
        // which Desktop the launch belongs to; with one here, whether the keyboard is with
        // a window taken away.
        let said = if active { arrival::focused_window_of(pid) } else { None };
        let facts = m.relaunch_facts(pid, said);
        let since_press = input::since_last_press();
        let acted = since_press < now.saturating_duration_since(p.since);
        // The app's window in front here, when its key window is one taken to another
        // Desktop (and no click or key press came since: then the keyboard is the user's).
        let key_here = facts.key.filter(|_| !acted).and_then(|_| m.relaunch_window_here(pid));
        let verdict = match relaunch::judge(facts) {
            Verdict::Goes(_) if !active => Verdict::Stays("the app is not the one in front"),
            Verdict::Goes(_) if acted => Verdict::Stays("a click or key press came since its window opened"),
            Verdict::Goes(_) if self.locked || self.phase.changing() || self.phase.fullscreen() || m.settling() => {
                Verdict::Stays("a Space change or the login settles, a full-screen app shows, or the screen is locked")
            }
            v => v,
        };
        self.relaunch.judged = Some(Judged { pid, at: clock::now(), windows: windows.clone() });
        let waited_ms = now.saturating_duration_since(p.since).as_millis() as u64;
        let moved: Vec<u32> = windows.iter().map(|w| w.0).collect();
        match verdict {
            Verdict::Here => {
                self.relaunch.stayed += 1;
                tracing::info!(pid, ?moved, waited_ms, key_here = ?key_here.map(|w| w.0), "relaunch: the app's launch judged: a window of it is in a stage of the Desktop shown; the user stays, that stage in front");
                if let Some(window) = key_here {
                    // The app made the window it opened last its key one, and that window
                    // is on another Desktop now: the keyboard goes to its window in front
                    // here, as a stage brought in front gives it.
                    self.execute(ob, vec![Action::Focus { id: window }]);
                }
            }
            Verdict::Stays(why) => {
                self.relaunch.stayed += 1;
                tracing::info!(pid, ?moved, waited_ms, why, said = ?said.map(|w| w.0), "relaunch: the app's launch judged: no window of it is here; the user stays");
            }
            Verdict::Goes(window) => {
                let went = self.relaunch_goes(ob, window, pid, now);
                if went {
                    self.relaunch.went += 1;
                } else {
                    self.relaunch.stayed += 1;
                }
                tracing::info!(pid, window = window.0, ?moved, waited_ms, said = ?said.map(|w| w.0), went, "relaunch: the app's launch judged: no window of it is here; macOS is taken to its window's Desktop");
            }
        }
    }

    /// macOS taken to window `window` of app `pid` on a Desktop not shown: hidden in a stage
    /// there, its Desktop is arranged for it and the window raised and focused
    /// ([`Self::arrange_for_hidden_focus`]); in front there already (on that Desktop for
    /// macOS), it is raised and focused. The focus is held for the arrival either way. False
    /// when nothing was done (another arrangement stands, or the window is not there).
    fn relaunch_goes(&mut self, ob: &Observer, window: WindowId, pid: i32, now: Instant) -> bool {
        if self.arrange_for_hidden_focus(ob, window, pid, now) {
            return true;
        }
        let Some(m) = self.model.as_ref() else { return false };
        if self.ahead.is_some() || !m.waits_on_another_space(window) || self.engine.off_every_desktop(window) {
            return false;
        }
        self.focus_replay.hold(Wanted::Window { id: window, pid }, now);
        self.execute(ob, vec![Action::Raise { id: window }, Action::Focus { id: window }]);
        true
    }

    /// True when a focus notice of app `pid` for its window `window` is its launch's own (the
    /// app saying which window it opened last, a window taken to another Desktop): it arranges
    /// nothing by itself ([`Judged::own_focus`]; also while the launch waits to be judged).
    pub(super) fn relaunch_own_focus(&self, pid: i32, window: WindowId, now: Instant) -> bool {
        let pending = self.relaunch.pending.as_ref().is_some_and(|(p, windows)| p.pid == pid && windows.contains(&window));
        pending || self.relaunch.judged.as_ref().is_some_and(|j| j.own_focus(pid, window, input::since_last_press(), now))
    }

    /// True when an activation of app `pid` is still its launch's ([`Judged::own_activation`];
    /// also while the launch waits to be judged): its focused window on another Desktop
    /// arranges nothing by itself.
    pub(super) fn relaunch_own_activation(&self, pid: i32, now: Instant) -> bool {
        let pending = self.relaunch.pending.as_ref().is_some_and(|(p, _)| p.pid == pid);
        pending || self.relaunch.judged.as_ref().is_some_and(|j| j.own_activation(pid, input::since_last_press(), now))
    }

    /// `ctl state`'s `relaunch`.
    pub(super) fn relaunch_json(&self) -> Value {
        let r = &self.relaunch;
        let now = clock::now();
        json!({
            "crosses": self.engine.crosses_desktops(),
            "crossed": r.crossed,
            "missed": r.missed,
            "went": r.went,
            "stayed": r.stayed,
            "pending": r.pending.as_ref().map(|(p, w)| json!({ "pid": p.pid, "windows": w.iter().map(|w| w.0).collect::<Vec<_>>(), "waited_ms": now.saturating_duration_since(p.since).as_millis() as u64 })),
            "judged": r.judged.as_ref().map(|j| json!({ "pid": j.pid, "windows": j.windows.iter().map(|w| w.0).collect::<Vec<_>>(), "ms_ago": now.saturating_duration_since(j.at).as_millis() as u64 })),
            "settle_ms": relaunch::SETTLE.as_millis() as u64,
        })
    }
}
