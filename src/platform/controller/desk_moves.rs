//! A window the user moved to another Desktop in Mission Control (round mc-desktop-move):
//! the window server asked at once, so that it stays there and the model follows before
//! anything of ours moves it ([`crate::engine::desk_move`] decides; the follow itself is
//! [`Controller::follow_desk_moves`], the Space check's own path).
//!
//! The Space check ([`Controller::desk_membership`]) asks where a window went, but never
//! while an overview shows nor for [`crate::engine::overview::OVERVIEW_SETTLE`] after, and
//! never for a window written to a moment ago. A switch inside that gap took the window back
//! to the Desktop the model had it on (one Mac's log, 12-09). So, under every engine:
//!
//! - **At Mission Control's close** ([`Controller::desk_moves_due`], at the next step of
//!   the Spaces engine's lends, of the Corner engine's looks, or of the Space check after the
//!   look that saw it close): each standard window of the Desktops shown, shown or put home
//!   for Mission Control (and each hidden one where hidden windows stay on their Desktop) is
//!   asked for its Desktop, about 22 µs each, no settle: the window server's word on a
//!   window's Desktop does not hang on the window list. Nothing is asked while Mission
//!   Control shows: following a window then would set frames under its layout.
//! - **Before a move of ours** ([`Controller::moved_before_ours`]), for
//!   [`crate::engine::desk_move::MOVE_WATCH`] after the close: a hide in a batch where a
//!   hide takes a window off its Desktop, a take back of a window put home for Mission
//!   Control ([`crate::engine::mission_control::Fate::Moved`]), a pick's frames, and the
//!   Spaces engine's check that hides a hidden window again. Each asks only the windows it
//!   is about to move.
//! - **A focus or an activation** of a window on a Desktop no screen shows
//!   ([`Controller::focus_on_moved_desk`]): the model follows the window first, so that its
//!   stage is no pick here; macOS is going to that Desktop and the arrival there places it.
//! - **Never a move of ours across Desktops** ([`Controller::relaunch_moving`], round
//!   relaunch-desktop): a window of an app opened again, taken to the Desktop its stage is
//!   on, is on another Desktop than the model has it for the length of that move. It is
//!   named to every ask here and passed: the model's Desktop is the truth then.
//!
//! Every line in the log starts with `desktops:`.

use std::collections::BTreeSet;
use std::time::Instant;

use serde_json::{Value, json};

use super::Controller;
use crate::engine::desk_move;
use crate::engine::model::{Action, WindowId, WindowRole};
use crate::engine::overview::Overview;
use crate::platform::clock;
use crate::platform::observe::Observer;

/// What the controller keeps for the asks ([module docs](self)).
#[derive(Debug, Default)]
pub(super) struct MoveWatch {
    /// Mission Control closed at a look; the ask at its close is not made yet.
    due: bool,
    /// When Mission Control last closed: the moves of ours ask for
    /// [`desk_move::MOVE_WATCH`] after.
    closed: Option<Instant>,
    /// Windows a check of the engine's found on another Desktop and did not hide again:
    /// followed at the next ask, where the controller can act.
    pending: Vec<u32>,
    /// Windows asked at a close, those found moved there, the moves of ours not made, and
    /// the focuses found on another Desktop.
    asked: u64,
    moved: u64,
    guarded: u64,
    elsewhere: u64,
}

impl Controller {
    /// A look found Mission Control closed at `now`: the ask is due.
    pub(super) fn mission_closed_for_moves(&mut self, now: Instant) {
        self.desk_moves.due = true;
        self.desk_moves.closed = Some(now);
    }

    /// True while a move of ours asks the window server first: Mission Control shows, or
    /// closed less than [`desk_move::MOVE_WATCH`] ago.
    pub(super) fn moves_watched(&self, now: Instant) -> bool {
        desk_move::watched(self.overview.showing() == Some(Overview::MissionControl), self.desk_moves.closed, now)
    }

    /// The Desktop the model has standard window `id` on and the one the window server has
    /// it on, when the two differ ([`desk_move::moved_to`]; `listed`: every Desktop the
    /// listing names). One read of the window's Spaces.
    fn moved_desk(&self, id: WindowId, listed: &BTreeSet<u64>) -> Option<(u64, u64)> {
        // A move of ours across Desktops under way (an app opened again, its window taken to
        // the Desktop its stage is on, `relaunch.rs`): the window server's Desktop for it is
        // the stale one, and no move of the user's.
        if self.relaunch_moving(id) {
            return None;
        }
        let m = self.model.as_ref()?;
        let w = m.window(id)?;
        if w.meta.role != WindowRole::Standard || w.sticky {
            return None;
        }
        let own = m.desk_of_space(w.space)?;
        let on = self.engine.spaces_of(id)?;
        desk_move::moved_to(&on, listed, own).map(|to| (own, to))
    }

    /// The ask at Mission Control's close, when due, and the windows a check left for it:
    /// each standard window of the Desktops shown, shown, put home for Mission Control, or
    /// hidden where hidden windows stay on their Desktop; one the window server has on
    /// another Desktop is followed. Nothing while Mission Control shows (opened again).
    pub(super) fn desk_moves_due(&mut self, ob: &Observer) {
        if self.overview.showing() == Some(Overview::MissionControl) {
            return;
        }
        let due = std::mem::take(&mut self.desk_moves.due);
        let pending = std::mem::take(&mut self.desk_moves.pending);
        if !due && pending.is_empty() {
            return;
        }
        let Some(listing) = self.keyed_listing() else { return };
        let Some(m) = self.model.as_ref() else { return };
        let started = clock::now();
        let on_desktops = m.hidden_on_their_desktop();
        let mut ids: Vec<WindowId> = if due {
            m.windows()
                .filter(|w| w.meta.role == WindowRole::Standard && !w.sticky && m.is_shown_space(w.space))
                .filter(|w| !w.parked || on_desktops || self.engine.lent(w.meta.id))
                .map(|w| w.meta.id)
                .collect()
        } else {
            Vec::new()
        };
        ids.extend(pending.into_iter().map(WindowId).filter(|id| m.window(*id).is_some()));
        ids.dedup();
        let found: Vec<(u32, u64, u64)> = ids.iter().filter_map(|id| self.moved_desk(*id, &listing.1).map(|(from, to)| (id.0, from, to))).collect();
        self.desk_moves.asked += ids.len() as u64;
        self.desk_moves.moved += found.len() as u64;
        tracing::debug!(
            asked = ids.len(),
            moved = found.len(),
            us = clock::now().saturating_duration_since(started).as_micros() as u64,
            "desktops: Mission Control closed: the window server asked where the windows of the Desktops shown are"
        );
        self.follow_desk_moves(ob, found, "at Mission Control's close");
    }

    /// Of `ids`, about to be moved between Spaces by `what` (a move of ours), those the
    /// window server has on another Desktop than the model, while Mission Control shows or
    /// closed a moment ago ([`Self::moves_watched`]): the move is not made, and the model
    /// follows them. The windows found.
    pub(super) fn moved_before_ours(&mut self, ob: &Observer, ids: &[WindowId], what: &'static str) -> Vec<WindowId> {
        let found = self.moved_among(ids, what);
        let moved: Vec<WindowId> = found.iter().map(|(id, _, _)| WindowId(*id)).collect();
        self.follow_desk_moves(ob, found, what);
        moved
    }

    /// [`Self::moved_before_ours`] without the follow: the windows found, with the model's
    /// Desktop and the window server's.
    pub(super) fn moved_among(&mut self, ids: &[WindowId], what: &'static str) -> Vec<(u32, u64, u64)> {
        if ids.is_empty() || !self.moves_watched(clock::now()) {
            return Vec::new();
        }
        let Some(listing) = self.keyed_listing() else { return Vec::new() };
        let found: Vec<(u32, u64, u64)> = ids.iter().filter_map(|id| self.moved_desk(*id, &listing.1).map(|(from, to)| (id.0, from, to))).collect();
        if !found.is_empty() {
            self.desk_moves.guarded += found.len() as u64;
            tracing::info!(what, windows = ?found.iter().map(|(id, _, _)| *id).collect::<Vec<_>>(), "desktops: windows the user moved to another Desktop: this move of ours is not made");
        }
        found
    }

    /// The hides of a batch (`actions`) that would take a window the user moved to another
    /// Desktop back to the Desktop the model has it on: left out, while
    /// [`Self::moves_watched`] and where a hide takes a window off its Desktop. The batch
    /// without them, and the windows found with their Desktops (followed after the batch).
    pub(super) fn hides_moved_away(&mut self, actions: Vec<Action>) -> (Vec<Action>, Vec<(u32, u64, u64)>) {
        if self.model.as_ref().is_none_or(|m| m.hidden_on_their_desktop()) || !self.moves_watched(clock::now()) {
            return (actions, Vec::new());
        }
        let hides: Vec<WindowId> = actions.iter().filter_map(|a| if let Action::Hide { id } = a { Some(*id) } else { None }).collect();
        let found = self.moved_among(&hides, "a hide of ours");
        if found.is_empty() {
            return (actions, found);
        }
        let kept = actions.into_iter().filter(|a| !matches!(a, Action::Hide { id } if found.iter().any(|(f, _, _)| *f == id.0))).collect();
        (kept, found)
    }

    /// The Spaces engine's check is about to hide window `id` again: true when the window
    /// server has it on another Desktop than the model while [`Self::moves_watched`]; then
    /// it is not hidden, and is followed at the next ask ([`Self::desk_moves_due`]).
    pub(super) fn hide_again_moved(&mut self, id: u32) -> bool {
        if self.moved_among(&[WindowId(id)], "the check's hide again").is_empty() {
            return false;
        }
        self.desk_moves.pending.push(id);
        true
    }

    /// A focus or an activation of window `focused` while [`Self::moves_watched`]: when the
    /// window server has it on a Desktop no screen shows ([`desk_move::picked_elsewhere`])
    /// and the model has it on another one, macOS is going to where it is: the model
    /// follows it first, so that what the focus decides next takes it for that Desktop's (no
    /// pick of its stage here; the arrival there places it). True when it was followed.
    pub(super) fn focus_on_moved_desk(&mut self, ob: &Observer, focused: WindowId, why: &'static str) -> bool {
        if !self.moves_watched(clock::now()) || self.model.as_ref().is_none_or(|m| m.window(focused).is_none()) {
            return false;
        }
        let Some(listing) = self.keyed_listing() else { return false };
        let Some(on) = self.engine.spaces_of(focused) else { return false };
        let shown: Vec<u64> = listing.shown().into_iter().map(|(_, d)| d).collect();
        let Some(to) = desk_move::picked_elsewhere(&on, &listing.1, &shown) else { return false };
        let Some((from, moved)) = self.moved_desk(focused, &listing.1) else { return false };
        self.desk_moves.elsewhere += 1;
        tracing::info!(window = focused.0, to, why, "desktops: a window focused after Mission Control is on a Desktop no screen shows: macOS goes there; the model follows it, no pick here");
        self.follow_desk_moves(ob, vec![(focused.0, from, moved)], why);
        true
    }

    /// `ctl state`'s `desks.moves`.
    pub(super) fn desk_moves_json(&self) -> Value {
        let w = &self.desk_moves;
        let now = clock::now();
        json!({
            "watched": self.moves_watched(now),
            "closed_ms_ago": w.closed.map(|t| now.saturating_duration_since(t).as_millis() as u64),
            "asked": w.asked,
            "moved": w.moved,
            "guarded": w.guarded,
            "focused_elsewhere": w.elsewhere,
            "watch_ms": desk_move::MOVE_WATCH.as_millis() as u64,
        })
    }
}
