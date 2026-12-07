//! Arranging a Desktop ahead of its arrival: a Dock click, ⌘Tab or activation that lands on
//! a window waiting in an inactive stage of another Desktop makes macOS slide that Desktop
//! in. Apple's Stage Manager shows it with **that window's stage** already active: the
//! Desktop slides in arranged. The platform learns which window (and so which Desktop) the
//! user goes to before the Desktop is recognized by its windows ([`Model::arrive`]): the
//! focus comes first, then the Space change notice, then the recognition ~60–700 ms later.
//!
//! [`Model::arrange_ahead`] makes that window's stage the active one of its Desktop at once
//! (the stage left parked, the window's stage brought back, the strip's slots swapped as for
//! a click), without raising or focusing anything: it is the same switch an arrival would
//! make, only earlier. It returns an [`Ahead`], which says what undoes it:
//!
//! - The predicted Desktop arrives: [`Model::finish_ahead`] raises the stage's windows and
//!   focuses the window (they are on the Desktop shown by then). Nothing moves at the
//!   arrival: the windows are already where the arrival would have put them. When the
//!   window is gone from its stage by then (closed, moved), the stage that was active comes
//!   back instead (an empty one, when an empty one was left).
//! - Another Desktop arrives, the user acts on the Desktop shown, or another focus is held
//!   instead: [`Model::undo_ahead`] gives the Desktop back its previous stage, its key
//!   window, its strip slots and its recency. A Desktop shown by then is left as it is
//!   (what shows is what the user sees).
//!
//! A Desktop whose active stage holds no window (its shown window closed or moved away, the
//! Desktop left) is arranged too: the empty stage goes as a switch leaves it, and the undo
//! makes a fresh empty one. Under the Spaces engine nothing else takes macOS to it: a hidden
//! window is on no Desktop (the owner's log of 12-02).
//!
//! Every window parked here is parked in the model too (and so in the platform's safety
//! registry) for as long as it is parked; the platform's arrival matching
//! ([`Model::arrive`]: a parked window found shown is parked again, a shown one found parked
//! is brought back) covers a move macOS did not carry out on a Desktop not shown.

use super::{Action, Home, Model, Observation, SpaceId, Stage, StageId, WindowId, WindowState};

/// A stage switch made on a Desktop before it was recognized, and what undoes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ahead {
    /// The window the user went there for (a standard window).
    pub window: WindowId,
    /// Its Desktop: the one predicted to arrive.
    pub space: SpaceId,
    /// Its stage, made active there.
    pub stage: StageId,
    /// The stage that was active there, parked.
    pub previous: StageId,
    /// The Desktop's strip slots before.
    slots: Vec<StageId>,
    /// The Desktop's stages before, in their order: while they are the same, the slots
    /// before are still right for it ([`Model::restore_slots`]).
    stages: Vec<StageId>,
    /// The stage's key window before.
    key: Option<WindowId>,
    /// Both stages' recency before (`previous`, `stage`).
    recency: (u64, u64),
    /// The desktop reveal the arrangement ended there (`previous` was its empty stage, gone
    /// once left): the stage the reveal had set aside. An undo sets the reveal up again.
    reveal_from: Option<StageId>,
    /// `previous` held no window and was no reveal's (the shown window dragged to another
    /// Desktop, or closed, and the Desktop left): gone once left, unless a declared stage or
    /// one with windows waiting for it. An undo gives the Desktop an empty active stage again.
    left_empty: bool,
    /// The stage that stood right after that empty one among the stages, when one did: the
    /// undo's fresh empty stage takes the same place, so the stages keep their numbers.
    empty_before: Option<StageId>,
}

/// A stage made active ahead on its Desktop, with its recency then: the moves sent for it
/// may be checked and sent again only while it stands ([`Model::ahead_holds`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AheadMark {
    /// The Desktop arranged.
    pub space: SpaceId,
    /// The stage made active there.
    pub stage: StageId,
    /// Its recency right after: every switch to or from it, every merge or gather into
    /// it, moves it on.
    recency: u64,
}

/// The Desktop an activation acts on as it stood before the activation's switch
/// ([`Model::before_activation`]): with the switch made, [`Model::switch_undo`] turns it into
/// an [`Ahead`] that [`Model::undo_ahead`] takes back once macOS has left that Desktop (the
/// app's own focus went to its window hidden on another one:
/// [`crate::engine::focus_elsewhere::hidden_focus`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeforeSwitch {
    /// The Desktop.
    space: SpaceId,
    /// Its active stage.
    active: StageId,
    /// Its strip slots.
    slots: Vec<StageId>,
    /// Each of its stages' key window and recency.
    stages: Vec<(StageId, Option<WindowId>, u64)>,
    /// Its active stage held no window, child or not: a switch drops it (unless declared, or
    /// with windows waiting for it), and the undo makes a fresh empty one.
    active_empty: bool,
    /// The stage right after the active one among the stages, when there is one.
    active_before: Option<StageId>,
}

/// What [`Model::undo_ahead`] does for an arrangement, as the model stands
/// ([`Model::undo_of`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Undo {
    /// Nothing: its Desktop shows now, another stage is in front there, the stage it left
    /// (one with windows) is gone, or the stage arranged, emptied, stands as the Desktop's
    /// empty front.
    Nothing,
    /// The desktop reveal it ended is set up again, remembering this stage (the one the
    /// reveal had set aside).
    Reveal(StageId),
    /// The Desktop it found showing nothing gets a fresh empty stage in front.
    Empty,
    /// The stage it left comes back in front.
    Back,
}

/// The Desktops with an arrangement made ahead undone, read without undoing it
/// ([`Model::base`]): what [`Model::stand_for`] answers from, so that an app is never asked
/// for with another app's arrangement standing in the answer. It holds what
/// [`Model::undo_ahead`] changes of what that question reads, and nothing else: which
/// standard windows of the Desktop arranged are hidden (the stage brought goes back into
/// the strip, the stage left, when there is one, shows again), and those two stages'
/// recency and the brought stage's key window as they were before. The strip's slots, the
/// reveal and the fresh empty stage an undo makes hold no window: the question reads none
/// of them.
#[derive(Debug, Clone, Copy)]
pub(super) struct Base<'a> {
    /// The arrangement an undo would take back now, and whether the stage it left comes back
    /// in front ([`Undo::Back`]; else an empty one does). `None`: the model as it stands.
    undone: Option<(&'a Ahead, bool)>,
}

impl Base<'_> {
    /// Whether the model would count window `w` hidden.
    pub(super) fn parked(&self, w: &WindowState) -> bool {
        match (self.undone, w.home) {
            (Some((ahead, _)), Home::Stage(stage)) if stage == ahead.stage => true,
            (Some((ahead, true)), Home::Stage(stage)) if stage == ahead.previous => false,
            _ => w.parked,
        }
    }

    /// Stage `s`'s recency.
    pub(super) fn last_active(&self, s: &Stage) -> u64 {
        match self.undone {
            Some((ahead, _)) if s.id == ahead.stage => ahead.recency.1,
            Some((ahead, true)) if s.id == ahead.previous => ahead.recency.0,
            _ => s.last_active,
        }
    }

    /// Stage `s`'s key window ([`Model::restore_key`]).
    pub(super) fn key(&self, s: &Stage) -> Option<WindowId> {
        match self.undone {
            Some((ahead, _)) if s.id == ahead.stage => ahead.key.filter(|k| s.windows.contains(k)).or(s.windows.first().copied()),
            _ => s.key,
        }
    }
}

impl Model {
    /// The Desktop [`Model::app_activated`] acts on for `obs`, as it stands: `None` with a
    /// desktop reveal there (a switch ends it, and nothing sets it up again unseen) or no
    /// active stage.
    pub fn before_activation(&self, obs: &Observation) -> Option<BeforeSwitch> {
        let space = self.current_space_for(obs);
        if self.revealed.contains_key(&space) {
            return None;
        }
        let active = self.active.get(&space).copied()?;
        let stages = self.stages.iter().filter(|s| s.space == space).map(|s| (s.id, s.key, s.last_active)).collect();
        let active_empty = self.stage(active).is_some_and(|s| s.windows.is_empty()) && self.children_in(Home::Stage(active)).is_empty();
        let active_before = self.stage_after(active);
        Some(BeforeSwitch { space, active, slots: self.slots.get(&space).cloned().unwrap_or_default(), stages, active_empty, active_before })
    }

    /// The switch made since `before` as an arrangement [`Model::undo_ahead`] takes back: its
    /// Desktop gets its stage (or, when it was an empty one the switch dropped, a fresh empty
    /// one), key windows, recency and strip slots back, with moves only. `None` when no
    /// switch was made there, or the stage left had windows and is gone or emptied since.
    pub fn switch_undo(&self, before: BeforeSwitch) -> Option<Ahead> {
        let space = before.space;
        let stage = self.active.get(&space).copied()?;
        if stage == before.active {
            return None;
        }
        let left_empty = before.active_empty;
        match self.stage(before.active) {
            Some(s) if s.space != space || (s.windows.is_empty() && !left_empty) => return None,
            None if !left_empty => return None,
            _ => {}
        }
        let was = |id: StageId| before.stages.iter().find(|(s, _, _)| *s == id).copied();
        let (_, key, recency) = was(stage)?;
        let (_, _, previous_recency) = was(before.active)?;
        let window = self.stage(stage).and_then(|s| s.key.or(s.windows.first().copied()))?;
        Some(Ahead {
            window,
            space,
            stage,
            previous: before.active,
            slots: before.slots,
            stages: before.stages.iter().map(|(id, _, _)| *id).collect(),
            key,
            recency: (previous_recency, recency),
            reveal_from: None,
            left_empty,
            empty_before: before.active_before.filter(|_| left_empty),
        })
    }

    /// The stage that stands right after `stage` among the stages (of any Desktop), when one
    /// does.
    fn stage_after(&self, stage: StageId) -> Option<StageId> {
        let at = self.stages.iter().position(|s| s.id == stage)?;
        self.stages.get(at + 1).map(|s| s.id)
    }

    /// The mark of `ahead` as the model stands now (right after it was arranged).
    pub fn ahead_mark(&self, ahead: &Ahead) -> AheadMark {
        AheadMark { space: ahead.space, stage: ahead.stage, recency: self.stage(ahead.stage).map_or(0, |s| s.last_active) }
    }

    /// True while the stage `mark` names is still the active one of its Desktop and no switch
    /// (to another stage and back, an undo, a merge, a reveal) touched it since: what was
    /// arranged ahead is what the model shows there.
    pub fn ahead_holds(&self, mark: &AheadMark) -> bool {
        self.active.get(&mark.space) == Some(&mark.stage)
            && self.stage(mark.stage).is_some_and(|s| s.last_active == mark.recency && s.space == mark.space)
    }

    /// True while the model still has window `id` as a move made ahead left it: parked or
    /// shown as `park` says, in stage `stage` (`None`: pinned).
    pub fn move_holds(&self, id: WindowId, park: bool, stage: Option<StageId>) -> bool {
        self.windows.get(&id).is_some_and(|w| w.parked == park) && self.stage_of(id) == stage
    }

    /// Makes the stage of window `id` (or of the window a child of it follows) the active
    /// stage of its Desktop, which no display shows now, with `id` as its key window: the
    /// stage active there is parked, `id`'s stage brought back (no raise, no focus: nothing
    /// acts on a Desktop not shown but moves). `obs`, when the Desktop is already on screen
    /// (the Space change notice), saves the stage left as a switch does: its windows' order
    /// as the window list shows them and its front window as its key. A desktop reveal there
    /// (its empty stage active) ends: the stage it set aside, or another, comes in front, as
    /// Apple's does for an app's activation on a revealed Desktop; an undo reveals again.
    /// A stage active there that holds no window and is no reveal's (its shown window
    /// dragged to another Desktop or closed, the Desktop left) is left as a switch leaves
    /// it, gone unless declared; an undo gives the Desktop an empty active stage again. Under
    /// the Spaces engine a hidden window is on no Desktop, so with nothing arranged macOS has
    /// none to go to and a Dock click or ⌘Tab to its app does nothing (the owner's log of
    /// 12-02 10:49–10:53).
    /// A Desktop with no active stage at all (its front stage left for another display while
    /// it was not shown, the lid closed: it owes its front, [`Model::forward_after_emptied`])
    /// gets the empty one its next showing would make, and is arranged as one left empty; it
    /// still owes its front after an undo.
    /// `Err`, changing nothing (but that empty front, made before the last two refusals),
    /// with why, when there is nothing to arrange or it could not be undone: an unknown,
    /// pinned or sticky window, a Desktop shown now, a stage already active, a reveal there
    /// that no longer stands empty, or an empty stage active there with windows waiting for
    /// it or child windows in it.
    pub fn arrange_ahead(&mut self, id: WindowId, obs: Option<&Observation>) -> Result<(Ahead, Vec<Action>), &'static str> {
        let window = self.resolve_standard(id).ok_or(if self.windows.contains_key(&id) {
            "a child window with no parent managed"
        } else {
            "the window is not managed"
        })?;
        let w = self.windows.get(&window).ok_or("the window is not managed")?;
        if w.sticky {
            return Err("the window is on every Desktop");
        }
        let Home::Stage(stage) = w.home else { return Err("the window is pinned") };
        let space = w.space;
        if self.is_shown_space(space) {
            return Err("its Desktop is the one shown");
        }
        let previous = match self.active.get(&space).copied() {
            Some(previous) => previous,
            None if self.revealed.contains_key(&space) => return Err("its Desktop has a reveal and no active stage"),
            // Its front stage left for another display while the Desktop was not shown: the
            // empty front its next showing would make ([`Model::arrive`]), made now. Under
            // the Spaces engine nothing else takes macOS to this Desktop (a review, 12-02).
            None => self.fresh_active(space),
        };
        if previous == stage {
            return Err("its stage is already the active one on its Desktop");
        }
        // A wallpaper click there set every window aside: the window's app is activated
        // (a Dock click, ⌘Tab), and Apple's ends the reveal and shows the stage. Left, the
        // reveal's empty stage goes; an undo sets the reveal up again.
        let reveal_from = match self.revealed.get(&space).copied() {
            Some(r) if r.desktop == previous && self.reveal_stands_empty(space, previous) => Some(r.from),
            Some(_) => return Err("the desktop reveal there no longer stands empty"),
            None => None,
        };
        let Some(left) = self.stage(previous).filter(|s| s.space == space) else {
            return Err("the stage active there is not on its Desktop");
        };
        // An empty stage left: it goes as a switch leaves it (unless declared), and an undo
        // makes a fresh one. One with windows waiting for it is kept (they would land in it),
        // and children in it would be carried into the stage brought: neither undone.
        let left_empty = reveal_from.is_none() && left.windows.is_empty();
        if left_empty && self.has_pending(previous) {
            return Err("the empty stage active there has windows waiting for it");
        }
        if left_empty && !self.children_in(Home::Stage(previous)).is_empty() {
            return Err("the empty stage active there holds child windows");
        }
        let last = |m: &Self, s: StageId| m.stage(s).map_or(0, |s| s.last_active);
        let empty_before = if left_empty { self.stage_after(previous) } else { None };
        let ahead = Ahead {
            window,
            space,
            stage,
            previous,
            slots: self.slots.get(&space).cloned().unwrap_or_default(),
            stages: self.stages.iter().filter(|s| s.space == space).map(|s| s.id).collect(),
            key: self.stage(stage).and_then(|s| s.key),
            recency: (last(self, previous), last(self, stage)),
            reveal_from,
            left_empty,
            empty_before,
        };
        if let Some(s) = self.stage_mut(stage) {
            s.key = Some(window);
        }
        let mut actions = self.switch_in(space, previous, stage, obs);
        actions.retain(|a| !matches!(a, Action::Raise { .. } | Action::Focus { .. }));
        Ok((ahead, actions))
    }

    /// The Desktop of window `id`, when no display shows it and the window's stage is the one
    /// in front there already: a Desktop macOS slides to for the window as it is, with
    /// nothing to arrange ([`Model::arrange_ahead`] refuses it: "its stage is already the
    /// active one on its Desktop"). `None` for any other window.
    pub fn ahead_as_it_is(&self, id: WindowId) -> Option<SpaceId> {
        let w = self.windows.get(&self.resolve_standard(id)?)?;
        let Home::Stage(stage) = w.home else { return None };
        (!w.sticky && !self.is_shown_space(w.space) && self.active.get(&w.space) == Some(&stage)).then_some(w.space)
    }

    /// The predicted Desktop arrived with the stage arranged ahead still active: raises its
    /// windows back to front and focuses the window the user went there for (on the Desktop
    /// shown now). When that window is no longer in the stage (closed or moved meanwhile), the
    /// stage that was active comes back instead, with its strip slots, as a switch does (the
    /// reveal it ended is set up again; an empty stage left, an empty one again: nothing
    /// when the stage is empty already).
    /// Nothing when the Desktop is not shown or its active stage changed since.
    pub fn finish_ahead(&mut self, ahead: &Ahead) -> Vec<Action> {
        if !self.is_shown_space(ahead.space) || self.active.get(&ahead.space) != Some(&ahead.stage) {
            return Vec::new();
        }
        if !self.stage(ahead.stage).is_some_and(|s| s.windows.contains(&ahead.window)) {
            if let Some(from) = ahead.reveal_from {
                // Emptied, the stage active is a bare desktop already.
                if self.stage(ahead.stage).is_some_and(|s| s.windows.is_empty()) {
                    return Vec::new();
                }
                return self.reveal_ahead_again(ahead, from);
            }
            if self.stage(ahead.previous).is_none_or(|s| s.space != ahead.space) {
                // The empty stage left went with the switch: emptied, the stage active shows
                // nothing already; else the Desktop gets an empty one again.
                if !ahead.left_empty || self.stage(ahead.stage).is_some_and(|s| s.windows.is_empty()) {
                    return Vec::new();
                }
                return self.empty_ahead_again(ahead);
            }
            let actions = self.switch_in(ahead.space, ahead.stage, ahead.previous, None);
            self.restore_slots(ahead);
            return actions;
        }
        let mut actions: Vec<Action> = self.front_order(ahead.stage).into_iter().map(|id| Action::Raise { id }).collect();
        actions.push(Action::Focus { id: ahead.window });
        actions
    }

    /// The prediction was wrong (another Desktop arrived, the user acted on the Desktop
    /// shown, another focus came): the Desktop gets back the stage that was active (an empty
    /// one left: a fresh empty one, as a reveal's without the reveal), its strip slots,
    /// recency and the stage's key window. Nothing when the Desktop shows now (what shows is
    /// right), or its stages changed since (its active stage is another one, or the stage
    /// that was active, with windows, is gone): [`Model::undo_of`].
    pub fn undo_ahead(&mut self, ahead: &Ahead) -> Vec<Action> {
        let space = ahead.space;
        match self.undo_of(ahead) {
            Undo::Nothing => Vec::new(),
            Undo::Reveal(from) => {
                let actions = self.reveal_ahead_again(ahead, from);
                self.restore_key(ahead);
                actions
            }
            Undo::Empty => {
                let actions = self.empty_ahead_again(ahead);
                self.restore_key(ahead);
                actions
            }
            Undo::Back => {
                let mut actions = self.switch_in(space, ahead.stage, ahead.previous, None);
                actions.retain(|a| !matches!(a, Action::Raise { .. } | Action::Focus { .. }));
                self.restore_key(ahead);
                if let Some(s) = self.stage_mut(ahead.previous) {
                    s.last_active = ahead.recency.0;
                }
                self.restore_slots(ahead);
                actions
            }
        }
    }

    /// What [`Model::undo_ahead`] does for `ahead` as the model stands now: one reading for
    /// the undo itself and for the model asked as if it were undone ([`Model::base`]).
    fn undo_of(&self, ahead: &Ahead) -> Undo {
        let space = ahead.space;
        if self.is_shown_space(space) || self.active.get(&space) != Some(&ahead.stage) {
            return Undo::Nothing;
        }
        // Emptied meanwhile (its window closed, or taken as moved to another Desktop), the
        // stage arranged shows nothing already: it stands as the Desktop's empty front. Set
        // aside for a fresh empty one it would be left with no window and no card, keeping a
        // number (a review, 12-02).
        let emptied = self.stage(ahead.stage).is_some_and(|s| s.windows.is_empty());
        if let Some(from) = ahead.reveal_from {
            return if emptied { Undo::Nothing } else { Undo::Reveal(from) };
        }
        if self.stage(ahead.previous).is_none_or(|s| s.space != space) {
            return if !ahead.left_empty || emptied { Undo::Nothing } else { Undo::Empty };
        }
        Undo::Back
    }

    /// The Desktops as they stand with `standing`, the arrangement made ahead that stands
    /// now, undone ([`Base`]); with none, or one whose undo changes nothing
    /// ([`Model::undo_of`]), as the model has them.
    pub(super) fn base<'a>(&self, standing: Option<&'a Ahead>) -> Base<'a> {
        let undone = standing.and_then(|ahead| match self.undo_of(ahead) {
            Undo::Nothing => None,
            Undo::Back => Some((ahead, true)),
            Undo::Reveal(_) | Undo::Empty => Some((ahead, false)),
        });
        Base { undone }
    }

    /// The key window and recency `ahead`'s stage had before it was arranged.
    fn restore_key(&mut self, ahead: &Ahead) {
        if let Some(s) = self.stage_mut(ahead.stage) {
            s.key = ahead.key.filter(|k| s.windows.contains(k)).or(s.windows.first().copied());
            s.last_active = ahead.recency.1;
        }
    }

    /// The desktop reveal `ahead` ended, set up again on its Desktop: its stage parked into
    /// the strip, a fresh empty stage active, the reveal remembering `from` (the stage it had
    /// set aside, when still there; else `ahead`'s stage), the strip's slots as before. No
    /// raise or focus.
    fn reveal_ahead_again(&mut self, ahead: &Ahead, from: StageId) -> Vec<Action> {
        let space = ahead.space;
        let mut actions = Vec::new();
        self.park_stage(ahead.stage, &mut actions);
        let from = if self.stage(from).is_some_and(|s| s.space == space) { from } else { ahead.stage };
        self.reveal_with(space, ahead.stage, from);
        self.restore_slots(ahead);
        actions.push(Action::StateChanged);
        actions
    }

    /// The empty active stage `ahead` left (and dropped), back on its Desktop: its stage
    /// parked into the strip, a fresh empty stage active with the recency the one left had,
    /// the strip's slots as before. No raise or focus.
    fn empty_ahead_again(&mut self, ahead: &Ahead) -> Vec<Action> {
        let mut actions = Vec::new();
        self.park_stage(ahead.stage, &mut actions);
        let empty = self.empty_stage_in(ahead.space, ahead.stage);
        if let Some(s) = self.stage_mut(empty) {
            s.last_active = ahead.recency.0;
        }
        // Where the one left stood among the stages: the stages after it keep their numbers.
        if let Some(next) = ahead.empty_before
            && let Some(from) = self.stages.iter().position(|s| s.id == empty)
        {
            let made = self.stages.remove(from);
            let at = self.stages.iter().position(|s| s.id == next).unwrap_or(self.stages.len());
            self.stages.insert(at, made);
        }
        self.restore_slots(ahead);
        actions.push(Action::StateChanged);
        actions
    }

    /// The Desktop's strip slots as they were before `ahead`, when the same stages fill them,
    /// or when the Desktop has the stages it had then (none came or went; the fresh empty
    /// stage an undo made counts as the empty one left, whose place it took). On a full
    /// strip the two differ: the stage brought had no card, the stage left took the place of
    /// the least recently used card (an empty one left: the most recent card out of view
    /// took the place the stage brought freed), and the stage brought, put back, took the
    /// place freed then; the cards showed the app passed over in ⌘Tab's switcher, or pressed
    /// in the Dock and not clicked, in place of another (found by the sweep, 12-04).
    fn restore_slots(&mut self, ahead: &Ahead) {
        let now: Vec<StageId> = self.slots.get(&ahead.space).cloned().unwrap_or_default();
        let same = |a: &[StageId], b: &[StageId]| a.len() == b.len() && a.iter().all(|s| b.contains(s));
        let stages: Vec<StageId> = self.stages.iter().filter(|s| s.space == ahead.space).map(|s| s.id).collect();
        // The empty stage left went with the switch: the one active now stands for it.
        let stood = |s: &StageId| match self.active.get(&ahead.space) {
            Some(active) if ahead.left_empty && *s == ahead.previous && self.stage(*s).is_none() => *active,
            _ => *s,
        };
        let before: Vec<StageId> = ahead.stages.iter().map(stood).collect();
        if same(&now, &ahead.slots) || stages == before {
            self.slots.insert(ahead.space, ahead.slots.clone());
        }
        self.normalize_slots();
    }

    /// A stage's windows in the order a switch raises them: back to front, each followed by
    /// its children ([`Model::show_stage`]).
    pub(crate) fn front_order(&self, stage: StageId) -> Vec<WindowId> {
        let Some(s) = self.stage(stage) else { return Vec::new() };
        let mut order = Vec::new();
        for &m in s.windows.iter().rev() {
            order.push(m);
            order.extend(self.children_of(m));
        }
        order
    }
}
