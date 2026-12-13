//! Windows minimized out of one stage share a card (`[windows] minimize_keeps_group`, on by
//! default; [`super::ModelOptions::minimize_alone`] off).
//!
//! The rule, in plain words: a window minimized out of a stage joins the card of the windows
//! minimized out of that same stage before it, behind them, as long as that card is still as
//! those minimizes left it; otherwise it gets a card of its own, as Apple's does for one
//! window (recorded 11-09). So a stage whose windows are minimized one after another, front
//! window first, ends as one card that comes back in the order the stage had.
//!
//! "As the minimizes left it" is two facts the model keeps anyway, checked against what the
//! last minimize left ([`MinimizedCard`]): the card's windows, front to back (a window of it
//! closed, or gone from the model, is passed over), and its recency (`last_active`, which
//! every way of showing a stage moves on). So the memory ends when the card's stage is shown,
//! when a window goes into it or out of it by anything but this rule (a drag, a drop, a merge,
//! a send, a new window opening there), when it is merged or dropped on, or when it goes; a
//! window of it closing does not end it. Time plays no part. The facts are checked at each
//! minimize ([`Model::minimize_joins`]), and the operations that move windows between stages
//! or switch end in [`Model::normalize_slots`], which forgets the cards no longer as left
//! ([`Model::forget_changed_minimized`]): a card changed and changed back stays forgotten.
//! The memory also ends once the stage the windows came out of holds none.
//!
//! The memory does not outlive the app: it is not in `state.json`, so after a restart the
//! next minimize out of a stage makes a card of its own.

use super::{Model, StageId, WindowId};

/// A card that minimizes out of one stage made, as the last of them left it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MinimizedCard {
    /// The stage the windows were minimized out of.
    pub(crate) source: StageId,
    /// The stage of the card they went into.
    pub(crate) card: StageId,
    /// That stage's windows then, front to back.
    pub(crate) windows: Vec<WindowId>,
    /// That stage's recency then (`last_active`): shown since, it is another.
    pub(crate) recency: u64,
}

impl Model {
    /// Where a window minimized out of `source` goes: `Some(card)`, the stage of the card
    /// the windows minimized out of `source` before it went into, when that card is still as
    /// those minimizes left it, is not in front and is on `source`'s Desktop; `None` for a
    /// stage of its own (the key off, a first minimize, a card changed since). Pure.
    pub(crate) fn minimize_joins(&self, source: StageId) -> Option<StageId> {
        if self.options.minimize_alone {
            return None;
        }
        let space = self.stage(source)?.space;
        let left = self.minimized.iter().find(|m| m.source == source)?;
        (self.stage(left.card).is_some_and(|c| c.space == space) && self.as_minimizes_left(left)).then_some(left.card)
    }

    /// `left`'s card is as the minimizes left it: there, not in front, never shown since, and
    /// holding exactly the windows they left in it, in their order, but those gone.
    fn as_minimizes_left(&self, left: &MinimizedCard) -> bool {
        let Some(card) = self.stage(left.card) else { return false };
        if self.is_active(left.card) || card.last_active != left.recency {
            return false;
        }
        let kept = left.windows.iter().filter(|w| self.windows.contains_key(w));
        card.windows.iter().eq(kept)
    }

    /// Notes what a minimize out of `source` left in `card` (the last minimize out of a stage
    /// is the one remembered). Nothing with the key off.
    pub(crate) fn note_minimized(&mut self, source: StageId, card: StageId) {
        self.minimized.retain(|m| m.source != source && m.card != card);
        if self.options.minimize_alone || !self.has_windows(source) {
            return;
        }
        let Some(c) = self.stage(card) else { return };
        let left = MinimizedCard { source, card, windows: c.windows.clone(), recency: c.last_active };
        self.minimized.push(left);
    }

    /// Forgets the cards no longer as the minimizes left them, and those whose source stage
    /// went or holds no window (the group's last window is out of it; a window that opens in
    /// the empty stage in front later is not of the group). Part of [`Model::normalize_slots`].
    pub(crate) fn forget_changed_minimized(&mut self) {
        if self.minimized.is_empty() {
            return;
        }
        let all = std::mem::take(&mut self.minimized);
        self.minimized = all.into_iter().filter(|m| self.has_windows(m.source) && self.as_minimizes_left(m)).collect();
    }

    /// `stage` is there and holds a standard window.
    fn has_windows(&self, stage: StageId) -> bool {
        self.stage(stage).is_some_and(|s| !s.windows.is_empty())
    }

    /// `[windows] minimize_keeps_group` as config says now
    /// ([`super::ModelOptions::minimize_alone`]). Off, the memory goes.
    pub fn set_minimize_keeps_group(&mut self, on: bool) {
        self.options.minimize_alone = !on;
        if !on {
            self.minimized.clear();
        }
    }
}

#[cfg(test)]
mod tests;
