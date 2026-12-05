//! The reconciler (round switcher-rework, stage 2, 12-04): what stands for the input still
//! open, moved to what should stand.
//!
//! While ⌘Tab's switcher is up or a press is down on a Dock item, the app it selects is the
//! one macOS is about to be asked for. Something may have to stand for that app before
//! macOS picks a Desktop: a window of it put home (the lend), or its Desktop arranged ahead.
//! Until this round each caller planned its acts from what the selection before had left
//! standing, one question at a time (`switcher::plan` and `plan_ahead`, an undo moved ahead
//! of both, an answer kept per selection; the lend-or-arrange branches of a Dock press and
//! of its release). Here there is one way:
//!
//! 1. **What stands** for the input ([`Standing`]: [`Controller::standing_of_switcher`],
//!    [`Controller::standing_of_press`]): the window put home for it and the Desktop
//!    arranged for it, with the app each is for. Only what this input put up and its own
//!    next selection or end takes down. What an input already *ended* on (a window waiting
//!    for its app's activation, a Desktop waiting to arrive after ⌘ was let go or the
//!    click) is not in it: nothing takes that down before macOS answers, macOS is on its
//!    way, and it is read as it stands, part of the Desktops as they are.
//! 2. **The target**: [`Model::stand_for`] for the app selected, asked of the Desktops with
//!    what stands for this input left out (its arrangement read as if undone, its window
//!    put home not counted as a window on screen here). So the answer for an app is the
//!    same whatever stood for the app before, and the lend's own app stays "put this window
//!    home" when asked again.
//! 3. **The difference**, carried out ([`reconcile::step`], pure; the acts are the
//!    engines' lend and take-back, `arrange_ahead` and `undo_ahead`, as before).
//!
//! **Three triggers.**
//!
//! - *The selection* told or moved ([`Controller::reconcile_switcher`] from the switcher's
//!   keys and the Dock's notices; [`Controller::reconcile_press`] at a press).
//! - *The base changed*: a Space change settled while the switcher is up or the button down
//!   ([`Controller::desktop_settled`]). The target is asked again and the difference
//!   carried out: an app with a window in front on the Desktop left may have its window
//!   here in a card (nothing to put home there; a window to put home here). A press made
//!   while the change settled, when nothing could be asked, is read then. And at the
//!   change's notice, before the Desktop is recognized, a Desktop arranged for the input
//!   still open is undone ([`Controller::open_ahead_goes`]): it was arranged for a release
//!   that has not come, and the Desktop sliding in is another input's or the user's own
//!   way; left standing, the arrival took it for its own, focused its window, and the app
//!   selected was in front with ⌘ still held.
//! - *The end*: ⌘ let go, Escape, the keys lost, a click, a press that is no click.
//!
//! **Bound for a Desktop** ([`Bound`]). An input that ended on an app macOS slides to
//! another Desktop for leaves, as a rule, that Desktop arranged and waiting, and nothing is
//! arranged over it. When the app's stage was in front there already nothing was arranged
//! and nothing stood, yet macOS is as much on its way. That is noted, and until the Desktop
//! comes (or [`DOCK_SWITCH_CAP`] passes) nothing is arranged on it for the next input: its
//! windows are sliding into view, and what the next input needs there is asked once it is
//! the one shown.
//!
//! What this did not take over: the key follower (`engine/switcher.rs`), the lend's wait
//! ([`crate::engine::lend_wait`]), the engines, [`Model::arrange_ahead`] and its undo and
//! confirmation, and everything after the release (`controller/arrival.rs`).
//!
//! [`Model::stand_for`]: crate::engine::model::Model::stand_for
//! [`Model::arrange_ahead`]: crate::engine::model::Model::arrange_ahead

use std::time::Instant;

use super::Controller;
use super::arrival::DOCK_SWITCH_CAP;
use crate::engine::model::{SpaceId, Stand, WindowId};
use crate::engine::reconcile::{self, Input, Standing, Trigger};
use crate::platform::observe::Observer;
use crate::platform::{clock, input, windows};

/// A Desktop macOS is on its way to for an input that ended on an app whose stage is in
/// front there already (module docs): nothing was arranged for it, and nothing is arranged
/// on it for the next input until it comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Bound {
    /// The Desktop.
    pub(super) space: SpaceId,
    /// When the input ended.
    pub(super) since: Instant,
}

/// True while `bound` (noted at `since`) holds at `now` for a window on Desktop `space`:
/// the same Desktop, and no longer than an arrangement waits for its Space change
/// ([`DOCK_SWITCH_CAP`]: a slide that never came is waited for no longer).
fn bound_holds(bound: Option<Bound>, space: Option<SpaceId>, now: Instant) -> bool {
    bound.is_some_and(|b| Some(b.space) == space && now.saturating_duration_since(b.since) < DOCK_SWITCH_CAP)
}

impl Controller {
    /// What stands for ⌘Tab's switcher: the window put home for it, and the Desktop arranged
    /// for it while it is up (one that ⌘ was let go on stands as any other from then on,
    /// [`Self::ahead_of_switcher`]).
    pub(super) fn standing_of_switcher(&self) -> Standing {
        Standing { lent: self.lent.filter(|l| l.switcher).map(|l| (l.pid, l.window)), arranged: self.ahead_of_switcher() }
    }

    /// What stands for the Dock press made at `when`: the window put home at it, and the
    /// Desktop arranged at it. By its time: what an earlier press left standing for its
    /// click (a window waiting for its app's activation, a Desktop for its arrival) is not
    /// this press's.
    pub(super) fn standing_of_press(&self, when: Instant) -> Standing {
        Standing {
            lent: self.lent.filter(|l| !l.switcher && l.at >= when).map(|l| (l.pid, l.window)),
            arranged: self.ahead_of_press(when),
        }
    }

    /// True when the arrangement standing was made for an input still open: for ⌘Tab's
    /// switcher, still up with ⌘ held, or at a Dock press still kept (by its time, as
    /// [`Self::standing_of_press`]) with the button down. By the live keys and button: a
    /// switcher or a press kept past a release never heard has ended, on its app for all
    /// that is known, and the Desktop sliding in is its own.
    pub(super) fn ahead_is_open(&self) -> bool {
        if self.ahead_of_switcher().is_some() {
            return input::command_held();
        }
        self.dock_press.as_ref().is_some_and(|p| self.ahead_of_press(p.when).is_some()) && input::left_button_down()
    }

    /// The Space change's notice, before anything is read for it: a Desktop arranged for an
    /// input still open is undone (module docs, the second trigger).
    pub(super) fn open_ahead_goes(&mut self, ob: &Observer) {
        if self.ahead_is_open() {
            self.undo_ahead(ob, "a Space change came while the input it was arranged for is still open: asked again once the Desktop is recognized");
        }
    }

    /// True while macOS is on its way to `window`'s Desktop for the input before
    /// ([`Bound`]): nothing is arranged there for this one.
    pub(super) fn bound_for(&self, window: WindowId, now: Instant) -> bool {
        let space = self.model.as_ref().and_then(|m| m.space_of(window));
        let bound = bound_holds(self.bound, space, now);
        if bound {
            tracing::debug!(window = window.0, "macOS is on its way to the window's Desktop for the input before: nothing arranged there; asked again once it is the one shown");
        }
        bound
    }

    /// What stands for ⌘Tab's switcher moved to what the app it selects needs, or kept or
    /// taken down at its end (module docs; `first`: the switcher's first selection;
    /// `by_key`: told by a key the monitor or the key tap heard).
    pub(super) fn reconcile_switcher(&mut self, ob: &Observer, trigger: Trigger, first: bool, by_key: bool, now: Instant) {
        let selected = self.switcher.selected.map(|(pid, _)| pid);
        // What an app said is for that selection and those Desktops.
        if trigger == Trigger::Arrived || self.switcher.answer.is_some_and(|(pid, _)| Some(pid) != selected) {
            self.switcher.answer = None;
        }
        if trigger == Trigger::Arrived || self.switcher.goes.is_some_and(|(pid, _)| Some(pid) != selected) {
            self.switcher.goes = None;
        }
        let asks = matches!(trigger, Trigger::Selected | Trigger::Arrived);
        let standing = self.standing_of_switcher();
        let target = selected.filter(|_| asks).map(|pid| self.switcher_target(ob, pid, standing, trigger, true));
        let mut home = true;
        for act in reconcile::step(Input::Switcher, standing, selected, target, trigger) {
            home &= self.switcher_act(ob, act, first, by_key, now);
        }
        if let (false, Some(pid)) = (home, selected) {
            // Put home it could not be: where macOS goes with none, and what that needs.
            let standing = self.standing_of_switcher();
            let target = self.switcher_target(ob, pid, standing, trigger, false);
            for act in reconcile::step(Input::Switcher, standing, selected, Some(target), trigger) {
                self.switcher_act(ob, act, first, by_key, now);
            }
        }
        if let Trigger::EndedOn { heard: true } = trigger
            && let Some((_, space)) = self.switcher.goes.take().filter(|(pid, _)| Some(*pid) == selected)
        {
            // ⌘ let go on an app whose Desktop needed nothing arranged: macOS goes there.
            self.bound = Some(Bound { space, since: now });
        }
    }

    /// What must stand for app `pid`, selected in the switcher ([`Stand`]), with the reads
    /// the two questions had before this round and no other: the window to put home is
    /// asked first, without the app's word ([`Self::switcher_home`]; with `lend` false it is
    /// skipped: the window could not be put home), and only with none to put home is the
    /// app asked where ⌘'s release takes macOS ([`Self::switcher_slides`]).
    ///
    /// At a selection told again ([`Trigger::Selected`]) what stands for this app is its
    /// target still and nothing is read for it: a window put home stays, a Desktop arranged
    /// stays unless a window is to be put home; and an answer that needs no Desktop arranged
    /// is kept for the selection ([`super::switcher::SwitcherWatch::answer`]), so the Dock's
    /// notices ask no app twice. When a Desktop arrived ([`Trigger::Arrived`]) everything is
    /// asked again, with this app's own window put home left out of what is on screen here.
    fn switcher_target(&mut self, ob: &Observer, pid: i32, standing: Standing, trigger: Trigger, lend: bool) -> Stand {
        let stands = trigger == Trigger::Selected;
        let lent = standing.lent.filter(|(for_pid, _)| *for_pid == pid).map(|(_, window)| window);
        if lend {
            if let (true, Some(window)) = (stands, lent) {
                return Stand::Home(window);
            }
            if let Some(window) = self.switcher_home(ob, pid, lent) {
                return Stand::Home(window);
            }
        }
        if let (true, Some((_, window))) = (stands, standing.arranged.filter(|(for_pid, _)| *for_pid == pid)) {
            return Stand::Arrange(window);
        }
        if let Some((_, stand)) = self.switcher.answer.filter(|(for_pid, _)| *for_pid == pid) {
            return stand;
        }
        let stand = self.switcher_slides(ob, pid, lent);
        // A Desktop to arrange is asked for again while it does not stand (another
        // arrangement in its way may have gone by the next notice).
        if !matches!(stand, Stand::Arrange(_)) {
            self.switcher.answer = Some((pid, stand));
        }
        stand
    }

    /// The second trigger: a Space change settled (a Desktop was recognized, or the change
    /// came to none). With ⌘Tab's switcher up, the app it selects is asked again and what
    /// stands for it moved to the answer. With the left button down: a press made while the
    /// change settled is read now ([`Controller::dock_pressed`] kept where and when); one
    /// kept from before it has its app asked again. Nothing is read with no input open.
    pub(super) fn desktop_settled(&mut self, ob: &Observer) {
        if self.model.is_none() {
            return;
        }
        let now = clock::now();
        if self.switcher_is_up() {
            self.reconcile_switcher(ob, Trigger::Arrived, false, false, now);
        }
        let waits = self.press_waits.take();
        if (waits.is_none() && self.dock_press.is_none()) || !input::left_button_down() {
            return;
        }
        let list = windows::list_windows();
        if let Some((p, when)) = waits {
            tracing::debug!(x = p.x, y = p.y, "dock: a press made while the Space change settled is read now, the button still down");
            self.press_on_dock(ob, &list, p, when);
        } else if let Some(press) = self.dock_press.clone() {
            let prediction = self.reconcile_press(ob, &list, &press.item, press.when, Trigger::Arrived);
            tracing::debug!(path = press.item.path, prediction = ?prediction.map(|(_, w)| w.0), "dock: a Desktop arrived with the press still down: its app asked again");
            if let Some(kept) = self.dock_press.as_mut() {
                kept.prediction = prediction;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn macos_is_bound_for_a_desktop_until_it_comes_or_the_wait_for_its_slide_is_over() {
        let t = Instant::now();
        let bound = Some(Bound { space: SpaceId(2), since: t });
        assert!(bound_holds(bound, Some(SpaceId(2)), t + Duration::from_millis(70)), "the next input, 70 ms into the slide");
        assert!(!bound_holds(bound, Some(SpaceId(3)), t + Duration::from_millis(70)), "another Desktop than the one macOS goes to");
        assert!(!bound_holds(bound, None, t), "a window the model does not place");
        assert!(!bound_holds(None, Some(SpaceId(2)), t));
        assert!(bound_holds(bound, Some(SpaceId(2)), t + DOCK_SWITCH_CAP - Duration::from_millis(1)));
        assert!(!bound_holds(bound, Some(SpaceId(2)), t + DOCK_SWITCH_CAP), "no slide came: as an arrangement with no Space change");
    }
}
