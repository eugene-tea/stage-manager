//! Model operations. Each returns the actions the platform executes in order: parks first,
//! then restore frames, then raises back to front, then focus, then `StateChanged`.

use super::{
    Action, Display, DisplayId, Home, Model, NativeTarget, Observation, Pid, Reveal, SpaceId, StripOrder,
    StageId, Target, WindowId, WindowMeta, WindowRole, WindowState,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::engine::geometry::{Point, Rect};
use crate::engine::recovery::EngineKind;
use crate::engine::corner::park::TITLE_BAR_HEIGHT;
use crate::engine::placement::{CASCADE_OFFSET, cascade, center};
use crate::engine::rules::{Decision, Placement, RuleAction};
use crate::engine::settings::AppWindows;

/// Why a switch to a stage does nothing ([`Model::switch_refused`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchRefused {
    /// No such stage (it went: its windows closed, or it merged).
    Gone,
    /// Its stage is on a Desktop no screen shows now.
    OtherDesktop,
    /// It is the stage in front already.
    InFront,
}

impl SwitchRefused {
    /// The reason, for the log.
    pub fn text(self) -> &'static str {
        match self {
            SwitchRefused::Gone => "the stage is gone",
            SwitchRefused::OtherDesktop => "its stage is on a Desktop not shown",
            SwitchRefused::InFront => "its stage is in front already",
        }
    }
}

impl Model {
    /// A window appeared on the Space its display shows now (the platform offers a window
    /// only once it is on screen). `decision` comes from the rules; it is ignored for children, which
    /// follow their parent (a child whose parent is known but unmanaged stays unmanaged; one
    /// with no known parent joins the active stage). Duplicate notifications for a known
    /// `WindowId` only refresh its title.
    ///
    /// Standard windows: `native` follows Apple ([`Model::native_target`]): a window of an
    /// app with a window in the active stage (or pinned) joins the active stage; a window of
    /// an app whose windows sit only in parked stages joins the most recent of them and
    /// switches there (with one-at-a-time grouping it opens a stage of its own instead, the
    /// app's newest window shown alone); a window of an app with no managed window opens a
    /// new stage and switches to it (an empty active stage is simply used). `current` joins
    /// the active stage at the front; `new` creates a stage and switches to it;
    /// `stage:<name>` joins that stage (created if missing) and switches to it when the window
    /// is focused in `obs`, else parks it there; `float` pins it; `ignore` leaves it
    /// unmanaged. Placement (`center`, `cascade` from the stage's front window) applies before
    /// any switch.
    ///
    /// `[stages] new_apps_join_current` ([`Decision::new_app_joins_current`]): a window of an
    /// app with no managed standard window, which `native` gives a stage of its own, joins the
    /// active stage instead, unless it goes back to a saved stage (below) or the restore window
    /// is open (apps macOS reopens at a login, or that open by themselves after a launch, keep
    /// Apple's rule: piling them into one stage would undo the restore).
    ///
    /// Before Apple's default (`native`), a saved window still pending on this Space is looked
    /// for ([`Model::place_from_pending`]): a confident match goes back to its saved stage and
    /// frame; into an inactive stage it is parked there with no switch while the restore
    /// window is open, and switched to after it, as `native` joins an app's stage; a
    /// provisional Space first becomes the saved Desktop the window belongs to. A window
    /// another rule places takes its confident match out of the pending ones.
    ///
    /// A standard window of an app that quit within the last two minutes goes back to the
    /// stage it was in ([`Model::rejoin`], `[stages] restore_after_relaunch`), on the Desktop
    /// that stage is on: when that is another than the one shown (and the window can be
    /// taken there, [`Model::rejoin_home`]) the window is recorded there, hidden with a
    /// hidden stage, nothing coming in front, and [`Model::take_rejoined`] tells the platform.
    ///
    /// While the login burst settles after a restart ([`Model::settling`]) no window switches
    /// stages: one whose stage would come forward is parked in it instead (its card shows).
    /// But while the saved active stage is still empty, waiting for its windows, a window
    /// opening a stage of its own takes the front ([`Model::front_waits_empty`]): nothing is
    /// shown to animate away, and the screen is not left empty while a slow app opens; the
    /// saved stage waits, inactive and with no card, for its windows.
    pub fn add_window(
        &mut self,
        meta: WindowMeta,
        decision: &Decision,
        obs: &Observation,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        self.rejoined = None;
        if let Some(w) = self.windows.get_mut(&meta.id) {
            w.meta.title = meta.title;
            return actions;
        }
        if decision.action == RuleAction::Ignore {
            return actions;
        }
        let display = self.known_display(meta.display);
        let space = self.current_space(display);
        let mut meta = meta;
        meta.display = display;
        let id = meta.id;

        if let WindowRole::Child { parent } = meta.role {
            let (home, space) = match parent {
                Some(p) => match self.windows.get(&p) {
                    Some(pw) => {
                        meta.display = pw.meta.display;
                        (pw.home, pw.space)
                    }
                    None => return actions,
                },
                None => (Home::Stage(self.ensure_active(space)), space),
            };
            let restore = self.child_restore(&meta, parent);
            let born_parked = restore != meta.frame;
            self.windows.insert(
                id,
                WindowState {
                    meta,
                    home,
                    restore,
                    parked: false,
                    original: None,
                    space,
                    sticky: false,
                },
            );
            match home {
                Home::Stage(s) if !self.is_active(s) => self.park_window(id, &mut actions),
                _ if born_parked => actions.push(Action::SetFrame { id, frame: restore }),
                _ => {}
            }
            actions.push(Action::StateChanged);
            return actions;
        }

        // Its app is back in this session: the entries kept from its quit go (round 8H),
        // unless they bring its windows back to their stages ([`Model::rejoin`]).
        if !self.rejoins_after_relaunch() {
            self.forget_quit_of(&meta.bundle_id);
        }
        if decision.action == RuleAction::Native {
            if self.place_from_pending(&meta, space, obs, &mut actions) {
                // Its app is reopening its saved windows: one of them by Apple's rule may be
                // a saved one under another name ([`Model::rescore_siblings`]).
                if self.restored.get(&meta.id).is_some_and(|r| r.grade.confident()) {
                    let more = self.rescore_siblings(meta.pid, meta.id);
                    actions.extend(more);
                }
                self.normalize_slots();
                actions.push(Action::StateChanged);
                return actions;
            }
        } else {
            self.forget_pending_match(&meta, space, &mut actions);
        }
        // Adoption may have renamed the Space.
        let space = self.current_space(display);
        let active = self.ensure_active(space);
        // Its app quit a moment ago: back in the stage its window was in, before Apple's rule
        // for a newly opened app (`[stages] restore_after_relaunch`). Shift held as the app
        // opened keeps its meaning, as a rule's own action does (not `native`).
        let rejoin = if decision.action == RuleAction::Native && !decision.own_stage { self.rejoin(&meta, space) } else { None };
        // The Desktop its stage is on: the one shown, but for a relaunched app's window whose
        // stage is on another Desktop ([`Model::rejoin_home`]). There nothing comes in front.
        let home_space = rejoin.map_or(space, |r| r.space);
        let across = home_space != space;
        self.rejoined = rejoin.map(|r| super::Rejoined { window: meta.id, pid: meta.pid, stage: r.stage, space: r.space, crossed: across });
        if decision.action == RuleAction::Native && rejoin.is_none() {
            if self.restore.restoring {
                // Matched no saved window: Apple's rule (counted for the restore's line).
                self.note_by_apple([&meta]);
            } else {
                // After the restore window, its title may still name a saved one.
                self.note_rescore(&meta);
            }
        }
        // (home, a stage was created for it, switch to its stage when that is inactive)
        let (home, created, follow) = match &decision.action {
            RuleAction::Float => (Home::Pinned, false, false),
            RuleAction::Current | RuleAction::Ignore => (Home::Stage(active), false, false),
            RuleAction::New => (Home::Stage(self.create_stage(space, None)), true, true),
            RuleAction::Stage(name) => {
                let focused = obs.focused == Some(id);
                match self.find_named(space, name) {
                    Some(s) => (Home::Stage(s), false, focused),
                    None => (
                        Home::Stage(self.create_stage(space, Some(name.clone()))),
                        true,
                        focused,
                    ),
                }
            }
            RuleAction::Native => match rejoin {
                // Back in the stage it was in before its app quit: its stage comes in front as
                // an app's does (`Join`), no second switch. On another Desktop nothing does.
                Some(r) => (Home::Stage(r.stage), r.made, !across),
                None => match self.native_target(meta.pid, display) {
                    NativeTarget::Join(s) => (Home::Stage(s), false, true),
                    NativeTarget::Fresh if self.stage_is_empty(active) => (Home::Stage(active), false, false),
                    NativeTarget::Fresh if self.new_app_joins(&meta, decision) => (Home::Stage(active), false, false),
                    NativeTarget::Fresh => (Home::Stage(self.create_stage(space, None)), true, true),
                },
            },
        };
        let front_stage = match home {
            Home::Stage(s) if !created => s,
            _ => active,
        };
        let front = self
            .stage(front_stage)
            .and_then(|s| s.windows.first().copied())
            .and_then(|f| {
                obs.frames
                    .get(&f)
                    .copied()
                    .or(self.windows.get(&f).map(|w| w.restore))
            });
        let visible = self.display(display).visible;
        // Born in the park zone: an app that saved its own frame while the window was parked
        // at its quit; the frame it had then, kept a day, else centered below (W2). Under the
        // Spaces engine too: a Corner run before may have parked it there (C-2).
        let born = if self.found_parked(display, meta.frame) {
            self.take_quit_frame(&meta.bundle_id, &meta.title).unwrap_or(meta.frame)
        } else {
            meta.frame
        };
        let placed = match decision.placement {
            Placement::AsIs => born,
            Placement::Center => center(born, visible),
            Placement::Cascade => cascade(born, front, visible, CASCADE_OFFSET),
        };
        let restore = self.safe_restore(placed, display);
        self.windows.insert(
            id,
            WindowState {
                meta,
                home,
                restore,
                parked: false,
                original: None,
                space: home_space,
                sticky: false,
            },
        );
        if let Home::Stage(s) = home
            && let Some(stage) = self.stage_mut(s)
        {
            match rejoin.filter(|_| across) {
                // On a Desktop not shown: its place among its stage's windows as at its
                // app's quit, the stage's key window only when it was (or none is left).
                Some(r) => {
                    stage.windows.insert(r.z.min(stage.windows.len()), id);
                    if r.key || stage.key.is_none() {
                        stage.key = Some(id);
                    }
                }
                None => {
                    stage.windows.insert(0, id);
                    stage.key = Some(id);
                }
            }
        }
        self.fit_window(id);
        let restore = self.windows[&id].restore;

        let target_active = match home {
            Home::Stage(s) => self.is_active(s),
            Home::Pinned => true,
        };
        if target_active {
            // `restore` differs from the live frame when the window was born in a park zone,
            // was placed by a rule, or was fitted clear of the strip.
            if restore != self.windows[&id].meta.frame {
                actions.push(Action::SetFrame { id, frame: restore });
            }
        } else if let Home::Stage(s) = home {
            // While the login settles a new stage takes the front only from an empty saved
            // active stage still waiting for its windows (the review of 8F, M4).
            // A window on screen since the launch, found late, was there all along: no switch.
            let follow = follow && !self.listed_at_launch(id);
            if follow && (!self.settling() || (created && self.front_waits_empty(space))) {
                actions.extend(self.switch_to(s, obs));
                return actions;
            }
            self.park_window(id, &mut actions);
            self.strip_enter(home_space, s);
            if let Some(slot) = rejoin.and_then(|r| r.slot) {
                self.back_in_slot(home_space, s, slot);
            }
        }
        self.normalize_slots();
        actions.push(Action::StateChanged);
        actions
    }

    /// A window is gone (destroyed). It leaves its stage; its children are forgotten too (any
    /// that were parked are first restored, in case they outlive it). An inactive stage left
    /// with no standard window disappears; the active stage may become empty.
    ///
    /// The window itself is not restored even when parked: it no longer exists, and a frame
    /// sent to it would only fail and be retried as a window left in the corner. A window that
    /// still exists and leaves the model goes through [`Model::window_left_space`], which
    /// brings it back first (the module's invariant; review E9).
    pub fn remove_window(&mut self, id: WindowId) -> Vec<Action> {
        let mut actions = Vec::new();
        let Some(w) = self.windows.get(&id) else {
            return actions;
        };
        let home = w.home;
        for c in self.children_of(id) {
            if self.windows.get(&c).is_some_and(|w| w.parked) {
                self.restore_window(c, &mut actions);
            }
            self.windows.remove(&c);
        }
        self.windows.remove(&id);
        self.restored.remove(&id);
        self.pooled.remove(&id);
        self.setup_frames.remove(&id);
        self.setup_owed.remove(&id);
        self.handed_hidden.remove(&id);
        self.away.retain(|(w, _)| *w != id);
        // A window gone no longer vouches for a saved Desktop.
        for votes in self.adopt_votes.values_mut() {
            votes.retain(|v| v.1 != id);
        }
        self.adopt_votes.retain(|_, v| !v.is_empty());
        if let Home::Stage(s) = home {
            if let Some(stage) = self.stage_mut(s) {
                stage.windows.retain(|&w| w != id);
                if stage.key == Some(id) {
                    stage.key = stage.windows.first().copied();
                }
            }
            self.drop_if_dead(s, &mut actions);
        }
        self.prune_restore_refs();
        self.normalize_slots();
        actions.push(Action::StateChanged);
        actions
    }

    /// A new child window's restore frame: its own frame when usable; born in the park zone
    /// (or degenerate) beside a known parent, where such a window opens on its parent: centered
    /// across it, just under its title bar, within reach (E8: a dialog an app opens on a parked
    /// window lands beside it in the corner, and came back centered on the screen, away from
    /// its window); with no parent known, centered ([`Model::safe_restore`]).
    fn child_restore(&self, meta: &WindowMeta, parent: Option<WindowId>) -> Rect {
        let f = meta.frame;
        let usable = !f.is_degenerate() && !self.listed_hidden(meta.display, f);
        match parent.and_then(|p| self.windows.get(&p)) {
            Some(p) if !usable && !f.is_degenerate() => {
                let r = p.restore;
                self.within_reach(meta.display, Rect::new((r.x + (r.w - f.w) / 2.0).round(), r.y + TITLE_BAR_HEIGHT.min(r.h), f.w, f.h))
            }
            _ => self.safe_restore(f, meta.display),
        }
    }

    /// Switches the target's Space to `target`: saves the active stage's live frames, z-order
    /// and key window from `obs`, parks it, restores the target's frames, raises its windows
    /// back to front and focuses its key window last. A no-op for the active stage, an
    /// unknown one, or one on a Space its display does not show now (acting there would make
    /// macOS switch Spaces). Pinned windows are untouched. In the strip the stage left behind
    /// takes the target's slot (or enters the strip if the target had none).
    pub fn switch_to(&mut self, target: StageId, obs: &Observation) -> Vec<Action> {
        let Some(space) = self.stage(target).map(|s| s.space) else {
            return Vec::new();
        };
        if !self.is_shown_space(space) {
            return Vec::new();
        }
        let current = self.ensure_active(space);
        if current == target {
            return Vec::new();
        }
        self.switch_in(space, current, target, Some(obs))
    }

    /// Why a switch to `target` ([`Model::switch_to`], a card click) does nothing, or `None`
    /// when it switches. A card click never changes the Desktop, so a stage on a Desktop not
    /// shown is never switched to: the strip of the Desktop shown never lists one (round
    /// displays-lid-2: a strip left over from the laptop, drawn over the 5K's, showed a
    /// card of a stage macOS had put on the 5K's other Desktop; four clicks did nothing).
    pub fn switch_refused(&self, target: StageId) -> Option<SwitchRefused> {
        let Some(space) = self.stage(target).map(|s| s.space) else { return Some(SwitchRefused::Gone) };
        if !self.is_shown_space(space) {
            return Some(SwitchRefused::OtherDesktop);
        }
        (self.active.get(&space) == Some(&target)).then_some(SwitchRefused::InFront)
    }

    /// The body of a switch on `space` from its active stage `current` to `target`: `obs`
    /// saves the live state of the stage left (none for a Desktop not shown, whose windows
    /// keep the frames last recorded: [`Model::arrange_ahead`]).
    pub(crate) fn switch_in(
        &mut self,
        space: SpaceId,
        current: StageId,
        target: StageId,
        obs: Option<&Observation>,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        // Where the user saw the target's card, before anything changes (V2).
        let clicked = self.slot_showing(space, target);
        self.revealed.remove(&space);
        if let Some(obs) = obs {
            self.capture(current, obs);
        }
        self.park_stage(current, &mut actions);
        let t = self.tick();
        if let Some(s) = self.stage_mut(current) {
            s.last_active = t;
        }
        self.active.insert(space, target);
        let t = self.tick();
        if let Some(s) = self.stage_mut(target) {
            s.last_active = t;
        }
        if self.strip_eligible(current) {
            self.strip_swap(space, current, target, clicked);
        } else if let Some(slots) = self.slots.get_mut(&space) {
            slots.retain(|&s| s != target);
        }
        self.drop_if_dead(current, &mut actions);
        self.show_stage(target, &mut actions);
        self.normalize_slots();
        actions.push(Action::StateChanged);
        actions
    }

    /// Switches to stage `n` (1-based, creation order) of the Desktop the screen with the
    /// keyboard shows (`keyboard`, [`Model::keyboard_display`]; [`Model::hotkey_space`]); a
    /// no-op when there is none.
    pub fn switch_to_number(&mut self, n: usize, keyboard: DisplayId, obs: &Observation) -> Vec<Action> {
        let space = self.hotkey_space(keyboard);
        match self.stage_by_number(space, n) {
            Some(s) => self.switch_to(s, obs),
            None => Vec::new(),
        }
    }

    /// The screen the keyboard is on, for the stage hotkeys and `ctl switch N` (the owner's word,
    /// 11-06): the focused window's, as the model has it when it manages the window, else
    /// `shown_on` (the screen most of the focused window shows on, as the platform reads it:
    /// an unmanaged or full-screen window), else the main screen (no focused window).
    pub fn keyboard_display(&self, focused: Option<WindowId>, shown_on: Option<DisplayId>) -> DisplayId {
        focused
            .and_then(|id| self.windows.get(&id))
            .map(|w| w.meta.display)
            .or(shown_on)
            .map_or(self.displays[0].id, |d| self.known_display(d))
    }

    /// The Desktop whose stages the stage hotkeys and `ctl switch N` count: the one the
    /// keyboard's screen shows (`keyboard`, [`Model::keyboard_display`]). One answer for the
    /// platform's "is there a stage `n`" and the switch itself (the review's switching
    /// 4: the check read the main screen, the switch the focused one; the review's W3:
    /// the main screen's count refused a stage only the other screen has).
    pub fn hotkey_space(&self, keyboard: DisplayId) -> SpaceId {
        self.current_space(self.known_display(keyboard))
    }

    /// Why [`Model::send_window`] (and a drop on the strip, [`Model::drop_window_on_strip`])
    /// would do nothing for window `id`, for the platform's log: a user's act never does
    /// nothing silently (round stage-lost). `None` when it acts.
    pub fn send_refused(&self, id: WindowId) -> Option<&'static str> {
        let Some(std) = self.resolve_standard(id) else {
            return Some(if self.windows.contains_key(&id) { "a child window with no parent managed" } else { "the window is not managed" });
        };
        let w = &self.windows[&std];
        (!w.sticky && !self.is_shown_space(w.space)).then_some("its Desktop is not the one shown")
    }

    /// A window the user sees on screen that the model does not manage (stranded, round
    /// stage-lost: [`crate::engine::stranded`]) joins the stage in front on its screen,
    /// shown where it is, as Apple's Stage Manager counts every window on screen in the
    /// stage in front. The platform does this before a switch whose front stage shows
    /// nothing, so the window leaves with that stage, and before the user's act on it (a drop
    /// on the strip, a send), which then goes on as for any managed window. Returns the
    /// actions; nothing for a window managed already or not a standard one.
    pub fn adopt_stranded(&mut self, meta: WindowMeta, obs: &Observation) -> Vec<Action> {
        if self.windows.contains_key(&meta.id) || meta.role != WindowRole::Standard {
            return Vec::new();
        }
        let decision = Decision { action: RuleAction::Current, ..Default::default() };
        self.add_window(meta, &decision, obs)
    }

    /// True when the stage in front on `display`'s Desktop shows no window (none, or every
    /// member parked): a switch then has nothing to take out ([`Model::adopt_stranded`]).
    pub fn front_shows_nothing(&self, display: DisplayId) -> bool {
        let display = self.known_display(display);
        let Some(front) = self.active_stage(display) else { return true };
        self.stage(front).is_none_or(|s| s.windows.iter().all(|id| self.windows.get(id).is_none_or(|w| w.parked)))
    }

    /// Sends a standard window (a child stands for its parent) and its children to another
    /// stage, at the front, as its key window. The view does not switch: if the target is
    /// inactive the window is parked; if the source is the active stage and the window was
    /// focused, the source's next front window takes focus. A pinned window is unpinned.
    /// Stages are those of the window's Space: `Target::Number(n)` creates a stage only when
    /// `n == count + 1`, else is a no-op for a missing stage. Sending the last window out
    /// leaves the active stage empty.
    pub fn send_window(&mut self, id: WindowId, target: Target, obs: &Observation) -> Vec<Action> {
        let actions = Vec::new();
        let Some(id) = self.resolve_standard(id) else {
            return actions;
        };
        let mut space = self.windows[&id].space;
        if !self.is_shown_space(space) && self.windows[&id].sticky {
            // On every Desktop: it is on the one shown too, so it is sent from there (round
            // stage-lost: a drag of such a window onto the strip did nothing).
            let here = self.current_space(self.windows[&id].meta.display);
            let mut group = vec![id];
            group.extend(self.children_of(id));
            self.set_space(&group, here);
            space = here;
        }
        if !self.is_shown_space(space) {
            // Its Desktop is not shown: moving, raising or focusing it there could make macOS
            // switch Desktops (L2; only `ctl send` by window id can ask this).
            return actions;
        }
        let count = self.stages_in(space).count();
        let dest = match target {
            Target::Number(n) if n >= 1 && n <= count => match self.stage_by_number(space, n) {
                Some(s) => s,
                None => return actions,
            },
            Target::Number(n) if n == count + 1 => self.create_stage(space, None),
            Target::Number(_) => return actions,
            Target::New => self.create_stage(space, None),
            Target::Named(name) => match self.find_named(space, &name) {
                Some(s) => s,
                None => self.create_stage(space, Some(name)),
            },
        };
        self.send_into(id, space, dest, false, obs)
    }

    /// The body of [`Model::send_window`]: standard window `id` of shown Space `space`, with
    /// its children, into stage `dest` of that Space. `behind` puts it after `dest`'s windows,
    /// whose key stays (a minimize joining its group's card, [`Model::minimize_joins`]);
    /// otherwise it goes in front as the key window.
    fn send_into(&mut self, id: WindowId, space: SpaceId, dest: StageId, behind: bool, obs: &Observation) -> Vec<Action> {
        let mut actions = Vec::new();
        let src = self.windows[&id].home;
        let src_display = self.space_display(space);
        if src == Home::Stage(dest) {
            return actions;
        }
        let mut group = vec![id];
        group.extend(self.children_of(id));
        for &w in &group {
            if let Some(&f) = obs.frames.get(&w) {
                self.record_frame(w, f);
            }
        }
        let was_focused = obs.focused.and_then(|f| self.resolve_standard(f)) == Some(id);
        if let Home::Stage(s) = src
            && let Some(stage) = self.stage_mut(s)
        {
            stage.windows.retain(|&w| w != id);
            if stage.key == Some(id) {
                stage.key = stage.windows.first().copied();
            }
        }
        let dest_display = self.stage(dest).map_or(src_display, |s| s.display);
        if let Some(stage) = self.stage_mut(dest) {
            if behind {
                stage.windows.push(id);
                stage.key = stage.key.or(Some(id));
            } else {
                stage.windows.insert(0, id);
                stage.key = Some(id);
            }
        }
        self.set_home(id, Home::Stage(dest), dest_display);

        let dest_active = self.is_active(dest);
        if dest_active {
            let parked: Vec<WindowId> = group
                .iter()
                .copied()
                .filter(|w| self.windows.get(w).is_some_and(|w| w.parked))
                .collect();
            for &w in &parked {
                self.restore_window(w, &mut actions);
            }
            for &w in &parked {
                actions.push(Action::Raise { id: w });
            }
        } else {
            for &w in &group {
                self.park_window(w, &mut actions);
            }
        }
        if let Home::Stage(s) = src {
            if self.is_active(s)
                && was_focused
                && !dest_active
                && let Some(next) = self.stage(s).and_then(|st| st.windows.first().copied())
            {
                actions.push(Action::Focus { id: next });
            }
            self.drop_if_dead(s, &mut actions);
        }
        if !dest_active {
            self.strip_enter(space, dest);
        }
        self.normalize_slots();
        actions.push(Action::StateChanged);
        actions
    }

    /// Moves every window of `stage` into the active stage of its Space (a shift-click on a
    /// strip card). The moved windows go in front, keep their order, are restored and raised
    /// back to front, and the moved stage's key window is focused last. The emptied stage
    /// goes away unless it is declared in config. Its windows still awaited after a restart
    /// move with it, in front, in saved order (R5). A no-op for the active stage, an unknown
    /// one or one on a Space not shown now. Pinned windows are untouched.
    pub fn merge_into_active(&mut self, stage: StageId, obs: &Observation) -> Vec<Action> {
        let mut actions = Vec::new();
        let Some(src) = self.stage(stage) else {
            return actions;
        };
        let display = src.display;
        let space = src.space;
        let members = src.windows.clone();
        let src_key = src.key;
        if !self.is_shown_space(space) {
            return actions;
        }
        let active = self.ensure_active(space);
        if active == stage {
            return actions;
        }
        self.revealed.remove(&space);
        self.capture(active, obs);
        self.merge_pending(stage, active, true);
        let orphans: Vec<WindowId> = self
            .children_in(Home::Stage(stage))
            .into_iter()
            .filter(|&c| self.resolve_standard(c).is_none())
            .collect();
        if let Some(s) = self.stage_mut(stage) {
            s.windows.clear();
            s.key = None;
        }
        for &id in &members {
            self.set_home(id, Home::Stage(active), display);
        }
        for &c in &orphans {
            if let Some(w) = self.windows.get_mut(&c) {
                w.home = Home::Stage(active);
                w.meta.display = display;
            }
        }
        let key = self.focus_key(src_key, &members);
        let t = self.tick();
        if let Some(a) = self.stage_mut(active) {
            let mut windows = members.clone();
            windows.append(&mut a.windows);
            a.windows = windows;
            if key.is_some() {
                a.key = key;
            }
            a.last_active = t;
        }
        let mut order = Vec::new();
        for &m in members.iter().rev() {
            order.push(m);
            order.extend(self.children_of(m));
        }
        order.extend(orphans);
        for &id in &order {
            if self.windows.get(&id).is_some_and(|w| w.parked) {
                self.restore_window(id, &mut actions);
            }
        }
        for &id in &order {
            actions.push(Action::Raise { id });
        }
        if let Some(k) = key {
            actions.push(Action::Focus { id: k });
        }
        self.drop_if_dead(stage, &mut actions);
        self.normalize_slots();
        actions.push(Action::StateChanged);
        actions
    }

    /// A Shift-click on `stage`'s card, as Apple's does (measured 11-09): the card's front
    /// window alone (its stage's last used, drawn in front, with its children) joins the
    /// active stage of its Space, in front and focused, whatever part of the card the pointer
    /// was on; the rest of the card stays in the strip, in its slot, with its number (its key
    /// moves to its next window). A stage of one window is [`Model::merge_into_active`] of it.
    /// A no-op as [`Model::merge_into_active`].
    pub fn add_card_front_to_active(&mut self, stage: StageId, obs: &Observation) -> Vec<Action> {
        let front = self.stage(stage).and_then(|s| {
            s.windows
                .iter()
                .copied()
                .find(|w| self.windows.get(w).is_some_and(|w| w.meta.role == WindowRole::Standard && !self.hidden_apps.contains(&w.meta.pid)))
        });
        let Some(front) = front else {
            return self.merge_into_active(stage, obs);
        };
        let Some((id, home, space)) = self.card_window(stage, front) else { return Vec::new() };
        if self.alone_in(home, id) {
            return self.merge_into_active(home, obs);
        }
        self.bring_into_active(space, &[id], &[home], obs)
    }

    /// Pins a window (a child stands for its parent) so it shows on every stage of its Space
    /// and is never parked, or unpins it into the active stage of its Space. A window seen on
    /// every Space (sticky) stays pinned.
    pub fn toggle_pin(&mut self, id: WindowId, obs: &Observation) -> Vec<Action> {
        let mut actions = Vec::new();
        let Some(id) = self.resolve_standard(id) else {
            return actions;
        };
        if self.windows[&id].sticky {
            return actions;
        }
        let display = self.known_display(self.windows[&id].meta.display);
        let space = self.windows[&id].space;
        if !self.is_shown_space(space) {
            // As in `send_window`: never act on another Desktop's window (L2).
            return actions;
        }
        let mut group = vec![id];
        group.extend(self.children_of(id));
        match self.windows[&id].home {
            Home::Pinned => {
                let stage = self.ensure_active(space);
                if let Some(s) = self.stage_mut(stage) {
                    s.windows.insert(0, id);
                    s.key = Some(id);
                }
                self.set_home(id, Home::Stage(stage), display);
            }
            Home::Stage(s) => {
                for &w in &group {
                    if let Some(&f) = obs.frames.get(&w) {
                        self.record_frame(w, f);
                    }
                }
                if let Some(stage) = self.stage_mut(s) {
                    stage.windows.retain(|&w| w != id);
                    if stage.key == Some(id) {
                        stage.key = stage.windows.first().copied();
                    }
                }
                self.set_home(id, Home::Pinned, display);
                let parked: Vec<WindowId> = group
                    .iter()
                    .copied()
                    .filter(|w| self.windows.get(w).is_some_and(|w| w.parked))
                    .collect();
                for &w in &parked {
                    self.restore_window(w, &mut actions);
                }
                for &w in &parked {
                    actions.push(Action::Raise { id: w });
                }
                self.drop_if_dead(s, &mut actions);
            }
        }
        self.normalize_slots();
        actions.push(Action::StateChanged);
        actions
    }

    /// Where Apple puts a new standard window of app `pid` (the window itself not yet
    /// managed) on the Space `display` shows: see [`Model::add_window`] for `native`. The
    /// app's windows on other Spaces do not count (each Space has its own stages).
    pub fn native_target(&self, pid: Pid, display: DisplayId) -> NativeTarget {
        self.native_target_in(pid, self.current_space(display))
    }

    /// [`Model::native_target`] on `space`: where a standard window of app `pid` goes when it
    /// shows there (opened, or moved there from another Desktop).
    pub(crate) fn native_target_in(&self, pid: Pid, space: SpaceId) -> NativeTarget {
        let active = self.active_stage_in(space);
        let app: Vec<&WindowState> = self
            .windows
            .values()
            .filter(|w| w.meta.pid == pid && w.meta.role == WindowRole::Standard)
            .filter(|w| w.space == space || w.sticky)
            .collect();
        if app
            .iter()
            .any(|w| w.home == Home::Pinned || Some(w.home) == active.map(Home::Stage))
        {
            return match active {
                Some(a) => NativeTarget::Join(a),
                None => NativeTarget::Fresh,
            };
        }
        if self.options.settings.app_windows == AppWindows::OneAtATime {
            return NativeTarget::Fresh;
        }
        app.iter()
            .filter_map(|w| match w.home {
                Home::Stage(s) => self.stage(s),
                Home::Pinned => None,
            })
            .filter(|s| s.space == space)
            .max_by_key(|s| s.last_active)
            .map_or(NativeTarget::Fresh, |s| NativeTarget::Join(s.id))
    }

    /// True when app `pid` has no managed standard window (on any Desktop): a window of it
    /// shows a newly opened app (or one whose windows were all closed).
    pub fn app_is_new(&self, pid: Pid) -> bool {
        !self.windows.values().any(|w| w.meta.pid == pid && w.meta.role == WindowRole::Standard)
    }

    /// Whether `meta`'s window, which Apple's rule gives a stage of its own, joins the active
    /// stage instead ([`Decision::new_app_joins_current`]): its app is new and the restore
    /// window is closed.
    fn new_app_joins(&self, meta: &WindowMeta, decision: &Decision) -> bool {
        decision.new_app_joins_current && !self.restore.restoring && self.app_is_new(meta.pid)
    }

    /// True when a stage has no window and none pending (a stage waiting for its windows is
    /// not an empty stage to reuse).
    pub(crate) fn stage_is_empty(&self, stage: StageId) -> bool {
        self.stage(stage).is_some_and(|s| s.windows.is_empty()) && !self.has_pending(stage)
    }

    /// Brings app `pid`'s windows from other stages into the active stage instead of
    /// switching (Shift held on a Dock click or ⌘Tab). With [`AppWindows::AllAtOnce`] every
    /// standard window of the app in an inactive stage of the current Space comes, most recently
    /// active stage first and front to back within each; with [`AppWindows::OneAtATime`] only
    /// the app's most recent one. They go in front of the active stage's windows, are restored
    /// and raised, and the first is focused. Stages left empty go away. A no-op (no actions)
    /// when the app has no window elsewhere.
    pub fn bring_app_here(&mut self, pid: Pid, obs: &Observation) -> Vec<Action> {
        let one = self.options.settings.app_windows == AppWindows::OneAtATime;
        let space = self.current_space_for(obs);
        self.gather_app(pid, space, obs, one)
    }

    /// A click on a card's app icon: switch to the card's stage, then bring every window of
    /// app `pid` from the other stages there too (Apple: the icon shows all of the app's
    /// windows, including those in other sets). With nothing elsewhere it is a plain switch.
    /// The windows come from the card's own Desktop, on whichever screen its strip is (the
    /// focus, still the stage left's, says nothing of where the card was clicked).
    pub fn show_app_everywhere(&mut self, stage: StageId, pid: Pid, obs: &Observation) -> Vec<Action> {
        let Some(space) = self.stage(stage).map(|s| s.space) else { return Vec::new() };
        let mut actions = self.switch_to(stage, obs);
        if !self.stage_in_front(stage) {
            // Not switched to (a Desktop not shown): nothing gathers on that Desktop either.
            return actions;
        }
        actions.retain(|a| *a != Action::StateChanged);
        // The stage just shown has no live frames to save yet.
        let mut more = self.gather_app(pid, space, &Observation::default(), false);
        actions.append(&mut more);
        if actions.last() != Some(&Action::StateChanged) {
            actions.push(Action::StateChanged);
        }
        actions
    }

    /// A minimize of a shown window (`[windows] minimize_to_strip`): instead of the Dock, the
    /// window goes to the strip as a stage of its own, as Apple's does; the view does not
    /// switch. With `[windows] minimize_keeps_group` (the default) a window minimized out of
    /// a stage whose windows were minimized before it goes into their card instead, behind
    /// them ([`Model::minimize_joins`]). Its card takes the top slot and the other cards move
    /// down one, as Apple's (recorded 11-09; in place, `[strip] order`, it takes its own
    /// place). Caught before macOS's genie (the yellow button, ⌘M:
    /// [`crate::engine::minimize_press`]) nothing else is needed; after it, the platform
    /// un-minimizes the window once parked. A no-op for pinned, parked or unknown windows.
    pub fn minimize_to_strip(&mut self, id: WindowId, obs: &Observation) -> Vec<Action> {
        let Some(id) = self.resolve_standard(id) else { return Vec::new() };
        let Some(w) = self.windows.get(&id) else { return Vec::new() };
        let Home::Stage(source) = w.home else { return Vec::new() };
        if w.parked {
            return Vec::new();
        }
        let space = w.space;
        // A window on every Desktop is sent from the one shown ([`Model::send_window`]): it
        // never joins a card.
        let joins = if w.sticky || !self.is_shown_space(space) { None } else { self.minimize_joins(source) };
        let actions = match joins {
            Some(card) => self.send_into(id, space, card, true, obs),
            None => self.send_window(id, Target::New, obs),
        };
        let Some(Home::Stage(stage)) = self.windows.get(&id).map(|w| w.home) else { return actions };
        if !self.options.strip.order.in_place()
            && let Some(slots) = self.slots.get_mut(&space)
            && let Some(i) = slots.iter().position(|&s| s == stage)
        {
            let s = slots.remove(i);
            slots.insert(0, s);
        }
        if stage != source {
            self.note_minimized(source, stage);
        }
        actions
    }

    /// The windows a minimize is caught on before macOS's genie
    /// ([`crate::engine::minimize_press`]): standard, shown in their stage on a shown Desktop,
    /// not pinned and not on every Desktop. A minimize of any other goes to macOS.
    pub fn minimizable_windows(&self) -> impl Iterator<Item = WindowId> + '_ {
        self.windows
            .values()
            .filter(|w| {
                w.meta.role == WindowRole::Standard
                    && !w.parked
                    && !w.sticky
                    && matches!(w.home, Home::Stage(_))
                    && self.is_shown_space(w.space)
            })
            .map(|w| w.meta.id)
    }

    /// Moves app `pid`'s windows from `space`'s inactive stages into its active one (only the
    /// most recent one when `one`); see [`Model::bring_app_here`].
    fn gather_app(&mut self, pid: Pid, space: SpaceId, obs: &Observation, one: bool) -> Vec<Action> {
        let active = self.ensure_active(space);
        let mut sources: Vec<(u64, StageId, Vec<WindowId>)> = self
            .stages
            .iter()
            .filter(|s| s.space == space && s.id != active)
            .map(|s| {
                let mine: Vec<WindowId> = s
                    .windows
                    .iter()
                    .copied()
                    .filter(|w| self.windows.get(w).is_some_and(|w| w.meta.pid == pid))
                    .collect();
                (s.last_active, s.id, mine)
            })
            .filter(|(_, _, mine)| !mine.is_empty())
            .collect();
        sources.sort_by_key(|s| std::cmp::Reverse(s.0));
        let mut moving: Vec<WindowId> = sources.iter().flat_map(|s| s.2.clone()).collect();
        if one {
            moving.truncate(1);
        }
        let sources: Vec<StageId> = sources.into_iter().map(|s| s.1).collect();
        self.bring_into_active(space, &moving, &sources, obs)
    }

    /// Moves `moving` (standard windows of inactive stages of `space`, front first) into
    /// `space`'s active stage, in front and in their order, each with its children: their old
    /// stages keep their other windows (an old key moves to the next window), the moved ones
    /// are restored and raised, and the first is focused. `sources` are the stages they came
    /// from: an emptied one goes away. No actions when `moving` is empty.
    fn bring_into_active(&mut self, space: SpaceId, moving: &[WindowId], sources: &[StageId], obs: &Observation) -> Vec<Action> {
        let mut actions = Vec::new();
        if moving.is_empty() {
            return actions;
        }
        let display = self.space_display(space);
        let active = self.ensure_active(space);
        self.revealed.remove(&space);
        self.capture(active, obs);
        for &id in moving {
            if let Some(Home::Stage(s)) = self.windows.get(&id).map(|w| w.home)
                && let Some(stage) = self.stage_mut(s)
            {
                stage.windows.retain(|&w| w != id);
                if stage.key == Some(id) {
                    stage.key = stage.windows.first().copied();
                }
            }
            self.set_home(id, Home::Stage(active), display);
        }
        let t = self.tick();
        if let Some(a) = self.stage_mut(active) {
            let mut windows = moving.to_vec();
            windows.append(&mut a.windows);
            a.windows = windows;
            a.key = moving.first().copied();
            a.last_active = t;
        }
        let mut order = Vec::new();
        for &m in moving.iter().rev() {
            order.push(m);
            order.extend(self.children_of(m));
        }
        for &id in &order {
            if self.windows.get(&id).is_some_and(|w| w.parked) {
                self.restore_window(id, &mut actions);
            }
        }
        for &id in &order {
            actions.push(Action::Raise { id });
        }
        if let Some(&first) = moving.first() {
            actions.push(Action::Focus { id: first });
        }
        for &s in sources {
            self.drop_if_dead(s, &mut actions);
        }
        self.normalize_slots();
        actions.push(Action::StateChanged);
        actions
    }

    /// A card dragged out of the strip and dropped in the main area: like
    /// [`Model::merge_into_active`], but the stage's front window lands with its top-left
    /// corner at `top_left` (its size kept, moved left onto the visible frame when it fits,
    /// within reach: [`Display::reach`]) and its children move with it. The other windows keep
    /// their saved frames. The new place counts as the user's move ([`Model::move_restore`]):
    /// a pre-fit frame moves along, so no safety path returns the window to where it was
    /// before the drag (E4).
    pub fn merge_into_active_at(
        &mut self,
        stage: StageId,
        top_left: Point,
        obs: &Observation,
    ) -> Vec<Action> {
        let Some(s) = self.stage(stage) else {
            return Vec::new();
        };
        if self.is_active(stage) {
            return Vec::new();
        }
        if let Some(front) = s.windows.first().copied() {
            self.place_dropped(front, top_left);
        }
        self.merge_into_active(stage, obs)
    }

    /// Puts `id`'s saved frame where a drop at `top_left` lands it ([`Model::merge_into_active_at`]):
    /// its size kept, moved left onto the visible frame when it fits, within reach
    /// ([`Display::reach`]), its children moved by the same offset, each as the user's move.
    fn place_dropped(&mut self, id: WindowId, top_left: Point) {
        let Some(w) = self.windows.get(&id) else { return };
        let d = *self.display(w.meta.display);
        let old = w.restore;
        let v = d.visible;
        // A fresh placement, not a frame the user left: the whole width on screen when it
        // fits, as before.
        let x = if old.w <= v.w { top_left.x.min(v.max_x() - old.w).max(v.x) } else { top_left.x };
        let placed = self.within_reach(d.id, Rect::new(x, top_left.y, old.w, old.h));
        let (dx, dy) = (placed.x - old.x, placed.y - old.y);
        self.move_restore(id, placed);
        for c in self.children_of(id) {
            let Some(cw) = self.windows.get(&c) else { continue };
            let moved = self.within_reach(cw.meta.display, cw.restore.translate(dx, dy));
            self.move_restore(c, moved);
        }
    }

    /// One window dragged out of a card of several and dropped in the main area, as Apple's
    /// does with each window of a combined card: `id` alone (with its children) joins the
    /// active stage of the card's Space in front, focused, with its top-left corner at
    /// `top_left` as [`Model::merge_into_active_at`] places it. The stage it came from keeps
    /// its other windows in their order, its slot and its number (its key moves to its next
    /// window when it was this one). `stage` is the card's: the window's own stage may be
    /// another of the card's (a "One at a Time" group). The window alone in its stage is
    /// [`Model::merge_into_active_at`] of that stage. A no-op for an unknown window or stage,
    /// a window not in an inactive stage of the card's Space, or a Space not shown now.
    pub fn move_window_into_active_at(&mut self, stage: StageId, id: WindowId, top_left: Point, obs: &Observation) -> Vec<Action> {
        let Some((id, home, space)) = self.card_window(stage, id) else { return Vec::new() };
        if self.alone_in(home, id) {
            return self.merge_into_active_at(home, top_left, obs);
        }
        self.place_dropped(id, top_left);
        self.bring_into_active(space, &[id], &[home], obs)
    }

    /// One window dragged off a card of several and dropped into a gap between the strip's
    /// cards (an extension, as a window dragged by its title bar onto the strip,
    /// [`Model::drop_window_on_strip`]): `id` (with its children) goes into a new stage of its
    /// own, parked with its saved frame, whose card takes the slot right above `before`'s card
    /// (the bottom for `None`) by [`Model::move_card`]'s rule (following the Dock, its Dock
    /// place). Nothing moves on screen and the view does not switch. The stage it left keeps
    /// its other windows in their order, its slot and its number (its key moves to its next
    /// window when it was this one). The window alone in its stage is that card moved
    /// ([`Model::move_card`]). A no-op as [`Model::move_window_into_active_at`].
    pub fn move_window_to_new_stage(&mut self, stage: StageId, id: WindowId, before: Option<StageId>) -> Vec<Action> {
        let Some((id, home, space)) = self.card_window(stage, id) else { return Vec::new() };
        if self.alone_in(home, id) {
            return self.move_card(home, before);
        }
        let Some((display, recency)) = self.stage(home).map(|s| (s.display, s.last_active)) else { return Vec::new() };
        let new = self.create_stage(space, None);
        self.take_off(home, id);
        self.set_home(id, Home::Stage(new), display);
        // As recent as the stage it came from: a full strip never drops its card first.
        if let Some(s) = self.stage_mut(new) {
            s.windows = vec![id];
            s.key = Some(id);
            s.last_active = recency;
        }
        self.strip_enter(space, new);
        if before != Some(new) {
            self.place_card(new, before, false);
        }
        self.normalize_slots();
        vec![Action::StateChanged]
    }

    /// One window dragged off a card of several and dropped onto another card (`[strip]
    /// merge_on_drop`, an extension): `id` alone (with its children) joins `into`'s stage in
    /// front of its windows, its key window, as a card dropped there would
    /// ([`Model::merge_stages`]): the window just moved is the one cared about, drawn at the
    /// card's front and raised last and focused when that stage shows (the owner, 11-09: it went
    /// behind them all). Both stages are inactive, so nothing moves on screen: the window
    /// stays parked with its saved frame. `into` keeps its slot, number and name; the stage it left keeps
    /// its other windows in their order, its slot and its number (its key moves on when it was
    /// this one). Into the active stage (a card of it shows only with `[strip] active =
    /// "card"`) the window comes forward, as when dragged out ([`Model::move_window_into_active_at`]
    /// without the drop point). The window alone in its stage merges that stage. With "One at
    /// a Time", a grouped card's window goes into the stage whose slot that card sits in. A
    /// no-op as [`Model::move_window_into_active_at`], and onto its own stage or a stage of
    /// another Space.
    pub fn move_window_to_stage(&mut self, stage: StageId, id: WindowId, into: StageId, obs: &Observation) -> Vec<Action> {
        let Some((id, home, space)) = self.card_window(stage, id) else { return Vec::new() };
        let into = if self.options.settings.app_windows == AppWindows::OneAtATime { self.slot_showing(space, into).unwrap_or(into) } else { into };
        let Some(display) = self.stage(into).filter(|d| d.space == space).map(|d| d.display) else { return Vec::new() };
        if into == home {
            return Vec::new();
        }
        if self.alone_in(home, id) {
            return self.merge_one(home, into, obs);
        }
        if self.is_active(into) {
            return self.bring_into_active(space, &[id], &[home], obs);
        }
        self.take_off(home, id);
        self.set_home(id, Home::Stage(into), display);
        if let Some(d) = self.stage_mut(into) {
            d.windows.insert(0, id);
            d.key = Some(id);
        }
        self.normalize_slots();
        vec![Action::StateChanged]
    }

    /// The window `id` of `stage`'s card, the inactive stage it lives in (another of the
    /// card's with "One at a Time") and their Space, when that Space shows now: what the ops
    /// that take one window off a card of several act on.
    fn card_window(&self, stage: StageId, id: WindowId) -> Option<(WindowId, StageId, SpaceId)> {
        let space = self.stage(stage)?.space;
        let id = self.resolve_standard(id)?;
        let Home::Stage(home) = self.windows.get(&id)?.home else { return None };
        let src = self.stage(home)?;
        (src.space == space && self.is_shown_space(space) && !self.is_active(home) && src.windows.contains(&id)).then_some((id, home, space))
    }

    /// `id` is the only window of `stage`.
    fn alone_in(&self, stage: StageId, id: WindowId) -> bool {
        self.stage(stage).is_some_and(|s| s.windows.iter().all(|&w| w == id))
    }

    /// Takes `id` off `stage`'s windows; the stage's key moves to its next window when it was
    /// this one.
    fn take_off(&mut self, stage: StageId, id: WindowId) {
        if let Some(s) = self.stage_mut(stage) {
            s.windows.retain(|&w| w != id);
            if s.key == Some(id) {
                s.key = s.windows.first().copied();
            }
        }
    }

    /// A card dragged out of one screen's strip and dropped on screen `to`: what a drop in its
    /// own screen's main area does ([`Model::merge_into_active_at`], or with `window`, one
    /// window of a card of several, [`Model::move_window_into_active_at`]), on that screen. The
    /// windows join the active stage of the Desktop `to` shows, in front, the first focused,
    /// the front one with its top-left corner at `top_left`; the others keep their places
    /// relative to the visible frame ([`Model::carried`]). They are that screen's from now on;
    /// the stage they leave goes when emptied, its card with it, and nothing else changes on
    /// the screen they left (Apple's, 11-09: a card dragged from the 5K's strip onto the
    /// laptop opened its window there). Windows of the card still awaited after a restart stay
    /// with its stage. `to` the card's own screen (or unknown) is the drop on its own screen.
    /// A no-op for an unknown stage or window, the active stage, or a card on
    /// a Desktop not shown.
    pub fn drop_card_on_display(
        &mut self,
        stage: StageId,
        window: Option<WindowId>,
        top_left: Point,
        to: DisplayId,
        obs: &Observation,
    ) -> Vec<Action> {
        let Some(src) = self.stage(stage) else { return Vec::new() };
        let (from, space) = (src.display, src.space);
        if to == from || !self.displays.iter().any(|d| d.id == to) {
            return match window {
                Some(w) => self.move_window_into_active_at(stage, w, top_left, obs),
                None => self.merge_into_active_at(stage, top_left, obs),
            };
        }
        if !self.is_shown_space(space) {
            return Vec::new();
        }
        // The windows that go and the stages they leave: one window of a card of several (its
        // own stage may be another of the card's, a "One at a Time" group), else the card's.
        let alone = window.and_then(|w| self.resolve_standard(w)).and_then(|id| match self.windows.get(&id).map(|w| w.home) {
            Some(Home::Stage(home)) => Some((id, home)),
            _ => None,
        });
        let (moving, home) = match alone {
            Some((id, home)) if self.stage(home).is_some_and(|h| h.windows.len() > 1 && h.windows.contains(&id)) => (vec![id], home),
            Some((_, home)) => (self.stage(home).map(|h| h.windows.clone()).unwrap_or_default(), home),
            None => (self.stage(stage).map(|s| s.windows.clone()).unwrap_or_default(), stage),
        };
        let Some(h) = self.stage(home) else { return Vec::new() };
        if moving.is_empty() || h.space != space || self.is_active(home) {
            return Vec::new();
        }
        let target = self.current_space(to);
        let (there, here) = (*self.display(to), *self.display(from));
        let engine = self.options.engine;
        for &id in &moving {
            let mut group = vec![id];
            group.extend(self.children_of(id));
            for g in &group {
                if let Some(w) = self.windows.get_mut(g) {
                    w.restore = Self::carried(engine, w.restore, &there, &here);
                    w.original = w.original.map(|o| Self::carried(engine, o, &there, &here));
                    w.meta.display = to;
                }
            }
            self.set_space(&group, target);
        }
        self.place_dropped(moving[0], top_left);
        self.bring_into_active(target, &moving, &[home], obs)
    }

    /// A card dropped onto another card (`[strip] merge_on_drop`, an extension: Apple's strip
    /// does not merge): every window of `stage` joins `into`, in front of `into`'s own windows
    /// and in its own order, each child with its parent: the card just dropped is the one
    /// cared about (the owner, 11-09), so its key window (or its first) is `into`'s key, raised
    /// last and focused when that stage shows. Both stages are inactive, so nothing moves on
    /// screen: the windows stay parked with their saved frames. `into` keeps its slot and name
    /// and takes the more recent of the two recencies; `stage`'s slot frees by the slot rule
    /// (the cards below close up, and a free slot takes the most recent stage out of view).
    /// `stage`'s windows still awaited after a restart move with it, in front, in saved order
    /// (R5). The emptied stage goes away
    /// unless it is declared in config. Into the active stage (a card of it shows only in
    /// place with `[strip] active = "card"`) it is [`Model::merge_into_active`]. A no-op for one
    /// stage onto itself, an unknown stage, the active stage dropped on a card, stages of two
    /// Spaces, or a Space not shown now.
    ///
    /// With "One at a Time" both ids are cards' stages, and a grouped card carries the app's
    /// least recently shown stage while sitting in the group's first slot
    /// ([`Model::slot_showing`]): a grouped card dropped on a card merges every stage of its
    /// app's group (the card shows them all), and a card dropped on a grouped card merges
    /// into the stage whose slot that card sits in, so the merged card is where it was
    /// dropped (review R2 V6).
    pub fn merge_stages(&mut self, stage: StageId, into: StageId, obs: &Observation) -> Vec<Action> {
        let (sources, into) = self.merge_sources(stage, into);
        let mut actions = Vec::new();
        let mut changed = false;
        for source in sources {
            let done = self.merge_one(source, into, obs);
            changed |= !done.is_empty();
            actions.extend(done.into_iter().filter(|a| *a != Action::StateChanged));
        }
        if changed {
            actions.push(Action::StateChanged);
        }
        actions
    }

    /// The stages a card drop of `stage` onto `into` merges, and the stage they merge into
    /// ([`Model::merge_stages`]).
    fn merge_sources(&self, stage: StageId, into: StageId) -> (Vec<StageId>, StageId) {
        if self.options.settings.app_windows != AppWindows::OneAtATime {
            return (vec![stage], into);
        }
        let Some(space) = self.stage(stage).map(|s| s.space) else { return (vec![stage], into) };
        let into = self.slot_showing(space, into).unwrap_or(into);
        let single_app = |id: StageId| {
            let s = self.stage(id)?;
            let pid = self.windows.get(s.windows.first()?)?.meta.pid;
            s.windows.iter().all(|w| self.windows.get(w).is_some_and(|w| w.meta.pid == pid)).then_some(pid)
        };
        let Some(pid) = single_app(stage).filter(|_| !self.is_active(stage)) else { return (vec![stage], into) };
        let mut group: Vec<(u64, StageId)> = self
            .stages
            .iter()
            .filter(|s| s.space == space && s.id != into && !self.is_active(s.id) && single_app(s.id) == Some(pid))
            .map(|s| (s.last_active, s.id))
            .collect();
        group.sort();
        if group.is_empty() {
            return (vec![stage], into);
        }
        (group.into_iter().map(|g| g.1).collect(), into)
    }

    /// Merges one stage's windows into `into` ([`Model::merge_stages`] for one card).
    fn merge_one(&mut self, stage: StageId, into: StageId, obs: &Observation) -> Vec<Action> {
        let mut actions = Vec::new();
        let (Some(src), Some(dest)) = (self.stage(stage), self.stage(into)) else {
            return actions;
        };
        if stage == into || src.space != dest.space || !self.is_shown_space(src.space) || self.is_active(stage) {
            return actions;
        }
        if self.is_active(into) {
            return self.merge_into_active(stage, obs);
        }
        let display = dest.display;
        let members = src.windows.clone();
        let src_key = src.key.filter(|k| members.contains(k));
        let recency = src.last_active.max(dest.last_active);
        self.merge_pending(stage, into, true);
        let orphans: Vec<WindowId> = self
            .children_in(Home::Stage(stage))
            .into_iter()
            .filter(|&c| self.resolve_standard(c).is_none())
            .collect();
        if let Some(s) = self.stage_mut(stage) {
            s.windows.clear();
            s.key = None;
        }
        for &id in &members {
            self.set_home(id, Home::Stage(into), display);
        }
        for &c in &orphans {
            if let Some(w) = self.windows.get_mut(&c) {
                w.home = Home::Stage(into);
                w.meta.display = display;
            }
        }
        if let Some(d) = self.stage_mut(into) {
            let behind = std::mem::take(&mut d.windows);
            d.windows = members.iter().copied().chain(behind).collect();
            if let Some(key) = src_key.or(members.first().copied()) {
                d.key = Some(key);
            } else if d.key.is_none_or(|k| !d.windows.contains(&k)) {
                d.key = d.windows.first().copied();
            }
            d.last_active = recency;
        }
        self.drop_if_dead(stage, &mut actions);
        self.normalize_slots();
        actions.push(Action::StateChanged);
        actions
    }

    /// A window dragged by its title bar and dropped on the strip: it goes to a new stage of
    /// its own (parked, its card in the strip), and its restore frame is `pre_drag`, the
    /// frame it had before the drag, not where it was dropped. Its children move back by the
    /// same offset. Its card takes the slot it was dropped into: right above `before`'s card,
    /// or the bottom when `before` is `None` (see [`Model::move_card`]); following the Dock
    /// ([`StripOrder::Dock`]) its Dock place instead. Same as [`Model::send_window`] with
    /// [`Target::New`] otherwise.
    pub fn drop_window_on_strip(
        &mut self,
        id: WindowId,
        pre_drag: Rect,
        before: Option<StageId>,
        obs: &Observation,
    ) -> Vec<Action> {
        let actions = self.drop_window_on_strip_as_new(id, pre_drag, obs);
        if let Some(stage) = self.stage_of(id).filter(|s| !self.is_active(*s))
            && before != Some(stage)
        {
            // A new stage, not a card dragged among the cards shown: in place it moves in
            // creation order; following the Dock it takes its Dock place.
            self.place_card(stage, before, false);
        }
        actions
    }

    fn drop_window_on_strip_as_new(
        &mut self,
        id: WindowId,
        pre_drag: Rect,
        obs: &Observation,
    ) -> Vec<Action> {
        let Some(id) = self.resolve_standard(id) else {
            return Vec::new();
        };
        let mut obs = obs.clone();
        let dropped = obs
            .frames
            .get(&id)
            .copied()
            .or(self.windows.get(&id).map(|w| w.meta.frame));
        if let Some(d) = dropped {
            let (dx, dy) = (pre_drag.x - d.x, pre_drag.y - d.y);
            for c in self.children_of(id) {
                if let Some(f) = obs.frames.get_mut(&c) {
                    *f = f.translate(dx, dy);
                }
            }
        }
        obs.frames.insert(id, pre_drag);
        self.send_window(id, Target::New, &obs)
    }

    /// A card dragged to another slot of the strip (`[strip] reorder`): it goes right above
    /// `before`'s card, or to the bottom when `before` is `None`. In Apple's order the slots
    /// change and the slot-stable rule carries on from them (a full strip drops its least
    /// recently used card, never the moved one); in place the stage moves in creation
    /// order, so hotkey numbers follow what the strip shows: among the places of the cards
    /// shown when both cards are in the strip ([`Model::reorder_shown`]), so the strip shows
    /// the same stages after the drop as it drew at the release. Following the Dock
    /// ([`StripOrder::Dock`]) nothing moves: the Dock decides, and the card springs back.
    /// Returns [`Action::StateChanged`] when anything moved (the order is saved with the
    /// state).
    pub fn move_card(&mut self, stage: StageId, before: Option<StageId>) -> Vec<Action> {
        if before == Some(stage) || !self.place_card(stage, before, true) {
            return Vec::new();
        }
        vec![Action::StateChanged]
    }

    /// [`Model::move_card`]'s move; `among_shown`: in place, a card dragged within the strip
    /// trades places with the cards shown ([`Model::reorder_shown`]).
    fn place_card(&mut self, stage: StageId, before: Option<StageId>, among_shown: bool) -> bool {
        let Some(space) = self.stage(stage).map(|s| s.space) else {
            return false;
        };
        match self.options.strip.order {
            StripOrder::Native => {
                let capacity = self.capacity_of(space);
                if capacity == 0 || self.is_active(stage) {
                    return false;
                }
                let recency: Vec<(StageId, u64)> =
                    self.stages.iter().map(|s| (s.id, s.last_active)).collect();
                let age = |id: StageId| recency.iter().find(|r| r.0 == id).map_or(0, |r| r.1);
                let slots = self.slots.entry(space).or_default();
                let old = slots.clone();
                slots.retain(|&s| s != stage);
                let at = before
                    .and_then(|b| slots.iter().position(|&s| s == b))
                    .unwrap_or(slots.len());
                slots.insert(at, stage);
                while slots.len() > capacity {
                    let oldest = slots
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| **s != stage)
                        .min_by_key(|(_, s)| age(**s))
                        .map(|(i, _)| i);
                    match oldest {
                        Some(i) => {
                            slots.remove(i);
                        }
                        None => break,
                    }
                }
                *slots != old
            }
            StripOrder::InPlace => {
                // A card dragged among the cards shown: the strip comes out as drawn.
                if among_shown && let Some(moved) = self.reorder_shown(space, stage, before) {
                    return moved;
                }
                let Some(from) = self.stages.iter().position(|s| s.id == stage) else {
                    return false;
                };
                let moved = self.stages.remove(from);
                let at = before
                    .and_then(|b| self.stages.iter().position(|s| s.id == b))
                    .unwrap_or(self.stages.len());
                self.stages.insert(at, moved);
                // Put where the user can see it: past the capacity the bottom places go
                // by recency, so a card dragged (or a window dropped) there keeps showing.
                if !self.is_active(stage) {
                    self.touch(stage);
                }
                at != from
            }
            StripOrder::Dock => {
                // The Dock decides the place. A window dropped on the strip still counts as
                // used, so past the capacity its new stage shows (see the arm above).
                if !among_shown && !self.is_active(stage) {
                    self.touch(stage);
                }
                false
            }
        }
    }

    /// An app became frontmost (Dock click, ⌘Tab).
    ///
    /// Only the current Space counts: an app with no window here is left to macOS (which
    /// may switch Spaces, following "When switching to an application, switch to a Space
    /// with open windows for the application"; the arrival there is [`Model::arrive`]).
    /// The candidate is the stage of the app's focused window in `obs` (when it is inactive),
    /// else the most recently active stage holding a window of the app. With
    /// [`AppWindows::AllAtOnce`] nothing happens while the active stage holds a window of the
    /// app (or the app has a pinned window); with [`AppWindows::OneAtATime`] the focused
    /// window's stage wins even then. Nothing while the login burst settles
    /// ([`Model::settling`]).
    pub fn app_activated(&mut self, pid: Pid, obs: &Observation) -> Vec<Action> {
        if self.settling() {
            // A launch-time activation at login is the app's, not the user's (a click or a
            // key press would have ended the settling).
            return Vec::new();
        }
        let display = self.current_display(obs);
        let space = self.current_space(display);
        let active = self.ensure_active(space);
        let present = self.windows.values().any(|w| {
            w.meta.pid == pid
                && w.meta.role == WindowRole::Standard
                && (w.home == Home::Stage(active)
                    || (w.home == Home::Pinned && (w.space == space || w.sticky)))
        });
        let focused_stage = obs
            .focused
            .and_then(|f| self.resolve_standard(f))
            .and_then(|f| self.windows.get(&f))
            .filter(|w| w.meta.pid == pid && w.space == space)
            .and_then(|w| match w.home {
                Home::Stage(s) if !self.is_active(s) => Some(s),
                _ => None,
            });
        let most_recent = || {
            self.stages
                .iter()
                .filter(|s| s.space == space && !self.is_active(s.id))
                .filter(|s| {
                    s.windows
                        .iter()
                        .any(|w| self.windows.get(w).is_some_and(|w| w.meta.pid == pid))
                })
                .max_by_key(|s| s.last_active)
                .map(|s| s.id)
        };
        let target = match self.options.settings.app_windows {
            AppWindows::AllAtOnce if present => None,
            AppWindows::AllAtOnce => focused_stage.or_else(most_recent),
            AppWindows::OneAtATime => {
                focused_stage.or_else(|| if present { None } else { most_recent() })
            }
        };
        match target {
            Some(s) => {
                // The user asked for this app: its window comes in front with the keyboard,
                // whatever window of another app the stage had last (Apple's does so).
                if let Some(k) = self.activated_key(s, pid, obs.focused) {
                    self.make_key(s, k);
                }
                self.switch_to(s, obs)
            }
            None => Vec::new(),
        }
    }

    /// The window of app `pid` an activation that shows `stage` makes its key: its focused
    /// window (`focused`, a child standing for its parent) when that is a member of the stage,
    /// else the stage's key when it is the app's, else the app's front member. None when the
    /// stage holds no standard window of the app.
    pub(super) fn activated_key(&self, stage: StageId, pid: Pid, focused: Option<WindowId>) -> Option<WindowId> {
        let s = self.stage(stage)?;
        let mine = |id: &WindowId| self.windows.get(id).is_some_and(|w| w.meta.pid == pid);
        focused
            .and_then(|f| self.resolve_standard(f))
            .filter(|f| s.windows.contains(f) && mine(f))
            .or(s.key.filter(|k| s.windows.contains(k) && mine(k)))
            .or_else(|| s.windows.iter().copied().find(|id| mine(id)))
    }

    /// Whether [`Self::app_activated`]'s answer for app `pid` depends on the focused window
    /// (`obs.focused`). It does only when the focus could pick among stages: the app's windows
    /// sit in more than one inactive stage of the shown Space, or, showing one app's windows
    /// at a time, it has a window here and one in an inactive stage. Otherwise the answer is
    /// the same whatever the focus, so the platform need not ask the app (busy activating)
    /// for it. The display is [`Self::app_activated`]'s own ([`Self::current_display`]):
    /// without a focus that is the main display, so an app with a window on another display
    /// (whose focus would move the answer there) needs the focus too.
    pub fn activation_needs_focus(&self, pid: Pid) -> bool {
        let display = self.current_display(&Observation::default());
        if self.windows.values().any(|w| w.meta.pid == pid && self.known_display(w.meta.display) != display) {
            return true;
        }
        let space = self.current_space(display);
        let Some(&active) = self.active.get(&space) else { return true };
        let present = self.windows.values().any(|w| {
            w.meta.pid == pid
                && w.meta.role == WindowRole::Standard
                && (w.home == Home::Stage(active) || (w.home == Home::Pinned && (w.space == space || w.sticky)))
        });
        let candidates = self
            .stages
            .iter()
            .filter(|s| s.space == space && !self.is_active(s.id))
            .filter(|s| s.windows.iter().any(|w| self.windows.get(w).is_some_and(|w| w.meta.pid == pid)))
            .count();
        match self.options.settings.app_windows {
            AppWindows::AllAtOnce if present => false,
            AppWindows::AllAtOnce => candidates > 1,
            AppWindows::OneAtATime if present => candidates >= 1,
            AppWindows::OneAtATime => candidates > 1,
        }
    }

    /// A window got focus (for example through ⌘` or a click on a sliver). If it sits in an
    /// inactive stage of a Space shown now, switch to that stage so the focused window is
    /// never left parked. Focus on another Space's window is left to the Space change.
    /// Nothing while the login burst settles ([`Model::settling`]).
    pub fn window_focused(&mut self, id: WindowId, obs: &Observation) -> Vec<Action> {
        if self.settling() {
            // As for an activation: at login a focus is the app's, not the user's.
            return Vec::new();
        }
        let Some(standard) = self.resolve_standard(id) else { return Vec::new() };
        match self.stage_of(standard) {
            Some(s) if !self.is_active(s) => {
                // The focused window is the one the user went for: it comes in front with
                // the keyboard, not the stage's last key.
                self.make_key(s, standard);
                self.switch_to(s, obs)
            }
            _ => Vec::new(),
        }
    }

    /// True when window `id` (or the window a child of it follows) is managed and lives on a
    /// Space no display shows now (sticky windows are on every Space): its focus cannot act
    /// until that Space is recognized ([`crate::engine::focus_replay`]).
    pub fn waits_on_another_space(&self, id: WindowId) -> bool {
        self.resolve_standard(id)
            .and_then(|w| self.windows.get(&w))
            .is_some_and(|w| !w.sticky && !self.is_shown_space(w.space))
    }

    /// True when `held` is a window focus that can act now with no Space change: its window
    /// is known and on a Space shown now (the "a wait ended" replay; one of a Desktop not
    /// shown stays held for its arrival, an unknown one until it is found).
    pub fn held_focus_acts_now(&self, held: Option<crate::engine::focus_replay::Wanted>) -> bool {
        matches!(held, Some(crate::engine::focus_replay::Wanted::Window { id, .. })
            if self.window(id).is_some() && !self.waits_on_another_space(id))
    }

    /// A Desktop was just recognized (or a wait ended): show the stage of the window the user
    /// went there for, as Apple's Stage Manager does when a Dock click, ⌘Tab or an activation
    /// lands on a window of another Desktop. `focused` is the frontmost app's focused window
    /// asked now; when it is a managed window of a Space shown now in an inactive stage, its
    /// stage comes, whatever order the events came in. When it is already shown, AX may be
    /// stale (the activation not complete: the previous frontmost app's window): a held
    /// window of **another app** than AX's, on a Space shown now, still brings its stage; a
    /// held window of AX's own app, or a held activation, changes nothing. When AX names no
    /// window here, `held`, the focus or activation that came while the Space was changing
    /// ([`crate::engine::focus_replay::FocusReplay`]), decides: a window of a shown Space
    /// brings its stage; an app is [`Model::app_activated`] again. A window or app with
    /// nothing on a shown Space changes nothing.
    pub fn bring_focus_forward(
        &mut self,
        focused: Option<WindowId>,
        held: Option<crate::engine::focus_replay::Wanted>,
        obs: &Observation,
    ) -> Vec<Action> {
        use crate::engine::focus_replay::Wanted;
        let here = |m: &Self, id: WindowId| m.resolve_standard(id).is_some() && !m.waits_on_another_space(id);
        if let Some(f) = focused.filter(|f| here(self, *f)) {
            let actions = self.window_focused(f, obs);
            if !actions.is_empty() {
                return actions;
            }
            let ax_pid = self.resolve_standard(f).and_then(|w| self.windows.get(&w)).map(|w| w.meta.pid);
            return match held {
                Some(Wanted::Window { id, pid }) if Some(pid) != ax_pid && here(self, id) => self.window_focused(id, obs),
                _ => Vec::new(),
            };
        }
        match held {
            Some(Wanted::Window { id, .. }) if here(self, id) => self.window_focused(id, obs),
            Some(Wanted::Window { pid, .. } | Wanted::App(pid)) => self.app_activated(pid, obs),
            None => Vec::new(),
        }
    }

    /// A parked window the user grabbed by its sliver and let go (the button is up again)
    /// at `frame`. Apple's parked windows cannot be grabbed, so nothing switched while the
    /// drag went on; now its stage comes as for any focus ([`Model::window_focused`]), with
    /// this window as the stage's key window and, when it was dropped outside the park zone,
    /// at the frame it was dropped at (its new restore frame), so it does not jump back. Let
    /// go still in the park zone, it comes at its old frame: a sliver grabbed and barely
    /// moved is a press on a hidden window, not a place the user chose.
    pub fn parked_window_dropped(&mut self, id: WindowId, frame: Rect, obs: &Observation) -> Vec<Action> {
        if self.settling() {
            // No stage switch while the login settles (as for any focus), but the window the
            // user dragged out of the corner must not sit shown while counted parked until
            // `match_screen` parks it again (the review's E7): it joins the active
            // stage where it was dropped.
            return self.adopt_shown(id, frame, obs);
        }
        if let Some(standard) = self.resolve_standard(id)
            && self.windows.get(&standard).is_some_and(|w| w.parked)
        {
            if standard == id && !self.listed_hidden(self.windows[&id].meta.display, frame) {
                self.record_frame(id, frame);
            }
            if let Some(stage) = self.stage_of(standard) {
                self.make_key(stage, standard);
            }
        }
        self.window_focused(id, obs)
    }

    /// A parked window the screen shows out of the park zone where the user wants it (the
    /// focused window, one they moved; a drop while the login settles) joins the active stage
    /// of its Space as shown, at `frame` (its restore frame from now on), with no move and no
    /// raise: it is there already, in front of the user (the review's L1: the model's
    /// parked flag and the screen agree). Its children come back beside it. Its stage, left
    /// empty, goes unless declared. The key window when it is the focused one. Nothing for a
    /// window not parked, pinned, or on a Space not shown.
    pub fn adopt_shown(&mut self, id: WindowId, frame: Rect, obs: &Observation) -> Vec<Action> {
        let mut actions = Vec::new();
        let Some(id) = self.resolve_standard(id) else { return actions };
        let Some(w) = self.windows.get(&id) else { return actions };
        if !w.parked || w.home == Home::Pinned {
            return actions;
        }
        let (src, space) = (w.home, w.space);
        if !self.is_shown_space(space) {
            return actions;
        }
        let active = self.ensure_active(space);
        self.record_frame(id, frame);
        if let Some(w) = self.windows.get_mut(&id) {
            w.parked = false;
        }
        if src != Home::Stage(active) {
            if let Home::Stage(s) = src
                && let Some(stage) = self.stage_mut(s)
            {
                stage.windows.retain(|&x| x != id);
                if stage.key == Some(id) {
                    stage.key = stage.windows.first().copied();
                }
            }
            let display = self.stage(active).map_or(self.space_display(space), |s| s.display);
            if let Some(stage) = self.stage_mut(active) {
                stage.windows.insert(0, id);
            }
            self.set_home(id, Home::Stage(active), display);
        }
        if obs.focused.and_then(|f| self.resolve_standard(f)) == Some(id) {
            self.make_key(active, id);
        }
        for c in self.children_of(id) {
            if self.windows.get(&c).is_some_and(|w| w.parked) {
                self.restore_window(c, &mut actions);
            }
        }
        if let Home::Stage(s) = src
            && s != active
        {
            self.drop_if_dead(s, &mut actions);
        }
        self.normalize_slots();
        actions.push(Action::StateChanged);
        actions
    }

    /// Click on the wallpaper. Parks the active stage (it enters the strip) and makes a fresh
    /// empty stage active, as Apple's reveal does. A second reveal, while that empty stage is
    /// still active and the revealed stage is still the most recent, brings the stage back.
    /// A no-op when the active stage is empty and nothing is pending.
    pub fn reveal_desktop(&mut self, obs: &Observation) -> Vec<Action> {
        self.reveal_desktop_on(None, obs)
    }

    /// [`Model::reveal_desktop`] on the Space `display` shows (a wallpaper click on that
    /// screen); `None`: the focused window's display, else the main one.
    pub fn reveal_desktop_on(&mut self, display: Option<DisplayId>, obs: &Observation) -> Vec<Action> {
        let mut actions = Vec::new();
        let space = match display {
            Some(d) => self.current_space(d),
            None => self.current_space_for(obs),
        };
        let current = self.ensure_active(space);
        let current_empty = self.stage(current).is_some_and(|s| s.windows.is_empty());
        if let Some(r) = self.revealed.get(&space).copied()
            && r.desktop == current
            && current_empty
            && self.is_most_recent_inactive(space, r.from)
        {
            return self.switch_to(r.from, obs);
        }
        if current_empty {
            return actions;
        }
        self.capture(current, obs);
        self.park_stage(current, &mut actions);
        let t = self.tick();
        if let Some(s) = self.stage_mut(current) {
            s.last_active = t;
        }
        self.reveal_with(space, current, current);
        actions.push(Action::StateChanged);
        actions
    }

    /// The body of a reveal on `space` once stage `left`'s windows are parked: a fresh empty
    /// stage made active, `left` entering the strip, the reveal remembering `from` (the stage
    /// a second wallpaper click brings back).
    pub(crate) fn reveal_with(&mut self, space: SpaceId, left: StageId, from: StageId) {
        let desktop = self.empty_stage_in(space, left);
        self.revealed.insert(space, Reveal { from, desktop });
        self.normalize_slots();
    }

    /// A fresh empty stage made active on `space` once stage `left`'s windows are parked,
    /// `left` entering the strip; the slots are not normalized yet. Returns the new stage.
    pub(crate) fn empty_stage_in(&mut self, space: SpaceId, left: StageId) -> StageId {
        let desktop = self.create_stage(space, None);
        self.active.insert(space, desktop);
        let t = self.tick();
        if let Some(s) = self.stage_mut(desktop) {
            s.last_active = t;
        }
        self.strip_enter(space, left);
        desktop
    }

    /// True when `stage`, the empty stage a reveal made active on `space`, is still that: on
    /// `space`, no window in it or waiting for it.
    pub(crate) fn reveal_stands_empty(&self, space: SpaceId, stage: StageId) -> bool {
        self.stage(stage).is_some_and(|s| s.space == space && s.windows.is_empty()) && !self.has_pending(stage)
    }

    fn is_most_recent_inactive(&self, space: SpaceId, stage: StageId) -> bool {
        let Some(s) = self.stage(stage) else {
            return false;
        };
        !self.is_active(stage)
            && self
                .stages
                .iter()
                .filter(|o| o.space == space && !self.is_active(o.id))
                .all(|o| o.last_active <= s.last_active)
    }

    /// A window moved or resized. The frame becomes its restore frame unless it lies in a park
    /// zone (our own parks report back here) or is degenerate. Ignored while the model has
    /// the window parked: macOS may clamp a parked window to a spot outside the park zone,
    /// and that spot must never become its restore frame.
    pub fn window_frame_changed(&mut self, id: WindowId, frame: Rect) {
        if self.windows.get(&id).is_some_and(|w| w.parked) {
            return;
        }
        self.record_frame(id, frame);
    }

    /// Like [`Model::window_frame_changed`] for the result of our own action (a frame we just
    /// set, maybe clamped by the app): it never counts as the user's resize.
    pub fn window_frame_settled(&mut self, id: WindowId, frame: Rect) {
        if self.windows.get(&id).is_some_and(|w| w.parked) {
            return;
        }
        self.record_own_frame(id, frame);
    }

    /// A window's title changed. Returns true when the window is managed.
    pub fn window_title_changed(&mut self, id: WindowId, title: &str) -> bool {
        match self.windows.get_mut(&id) {
            Some(w) => {
                w.meta.title = title.to_string();
                true
            }
            None => false,
        }
    }

    /// Brings every parked window back to its restore frame, clamped onto its display's
    /// visible frame, and every window we fitted into the stage area back to the exact frame
    /// it had before ([`Model::safety_targets`]). Used on quit and by safety code; the stages
    /// stay as they are, and the pre-fit frames become the restore frames.
    pub fn unpark_all(&mut self) -> Vec<Action> {
        let mut actions = Vec::new();
        for (id, frame) in self.safety_targets() {
            if let Some(w) = self.windows.get_mut(&id) {
                w.parked = false;
                if w.original.take().is_some() {
                    w.restore = frame;
                }
            }
            actions.push(Action::SetFrame { id, frame });
        }
        actions
    }

    /// Replaces the displays (the first is the main one): a display plugged in again under
    /// a new id is known by its identity ([`ScreenKey`]), as is the main display when neither
    /// id survives (docking moves the menu bar to the 5K; the review's V1-B); a display
    /// removed (the lid closed) hands its stages to the main display
    /// ([`Model::adopt_display`]); a display added gets a Space and an empty front stage (the
    /// stages macOS moves back onto it come with their windows,
    /// [`Model::windows_moved_to_display`]). A display whose frame or visible frame changed
    /// (resolution, scaling, a Dock moved) re-parks the parked windows of a Space shown on it
    /// at its corner (V1-A) and keeps every restore frame out of its park zone; parked
    /// windows of Spaces not shown are parked again when their Space shows
    /// ([`Model::arrive`]). A display whose origin moved (the main display changed) moves its
    /// parked windows' restore and pre-fit frames by the same offset, as macOS moves the
    /// windows. With `[displays] main_only` only the first display is kept. An empty list is
    /// ignored.
    ///
    /// [`ScreenKey`]: crate::engine::displays::ScreenKey
    pub fn set_displays(&mut self, displays: Vec<Display>) -> Vec<Action> {
        let mut actions = Vec::new();
        // A report with a frame that is not finite is garbled: every restore frame would be
        // clamped against it.
        if displays.is_empty() || displays.iter().any(|d| !d.frame.is_finite() || !d.visible.is_finite()) {
            return actions;
        }
        let mut displays = displays;
        if self.options.main_only {
            displays.truncate(1);
        }
        let mut before = std::mem::take(&mut self.displays);
        // The same display under a new id: by its identity, else the main display when
        // neither id survives.
        for d in &displays {
            if before.iter().any(|o| o.id == d.id) {
                continue;
            }
            let again = before.iter().position(|o| o.is_keyed(d.key) && !displays.iter().any(|n| n.id == o.id));
            if let Some(i) = again {
                let old = before[i].id;
                self.relabel_display(old, d.id);
                before[i].id = d.id;
            }
        }
        let (old_main, new_main) = (before[0].id, displays[0].id);
        if old_main != new_main
            && !displays.iter().any(|d| d.id == old_main)
            && !before.iter().any(|d| d.id == new_main)
        {
            self.relabel_display(old_main, new_main);
            before[0].id = new_main;
        }
        let moved_frames: Vec<DisplayId> = displays
            .iter()
            .filter(|d| before.iter().any(|o| o.id == d.id && (o.frame != d.frame || o.visible != d.visible || o.corner != d.corner)))
            .map(|d| d.id)
            .collect();
        // A display whose origin moved (the menu bar went to another screen: global
        // coordinates start at the main display's top-left; the arrangement changed) has
        // its windows moved along by macOS, on every Desktop. A parked window's frames are
        // not read while it is parked, so its restore and pre-fit frames move by the same
        // offset here, before a removed display's windows are carried onto it (theirs are
        // in the new coordinates already). A shown window's are read again as it is seen.
        for d in &displays {
            let Some(o) = before.iter().find(|o| o.id == d.id) else { continue };
            let (dx, dy) = (d.frame.x - o.frame.x, d.frame.y - o.frame.y);
            if dx == 0.0 && dy == 0.0 {
                continue;
            }
            for w in self.windows.values_mut().filter(|w| w.parked && w.meta.display == d.id) {
                w.restore = w.restore.translate(dx, dy);
                w.original = w.original.map(|f| f.translate(dx, dy));
            }
            self.move_pending_frames(d.id, dx, dy);
            self.move_owed_frames(d.id, dx, dy);
        }
        let gone: Vec<Display> = before.iter().filter(|o| !displays.iter().any(|d| d.id == o.id)).copied().collect();
        let removed = !gone.is_empty();
        // Windows adopted at an earlier change are not that any more once a screen comes (the
        // lid opened) or another goes. The same screens reported again (the Dock moved onto
        // the remaining one a moment after the lid closed, a resolution) keep them: macOS's
        // slide to another Desktop with the closed screen's windows may still come.
        if removed || displays.iter().any(|d| !before.iter().any(|o| o.id == d.id)) {
            self.adopted.clear();
            self.handed_hidden.clear();
        }
        // The windows hidden on the Desktops of a screen going (Spaces engine): the window
        // server may let them out onto another Desktop as it goes; they stay in their stages.
        if self.options.engine == EngineKind::Spaces {
            let gone_ids: Vec<DisplayId> = gone.iter().map(|g| g.id).collect();
            let spaces = &self.spaces;
            self.handed_hidden = self
                .windows
                .values()
                .filter(|w| w.parked && spaces.iter().any(|s| s.id == w.space && gone_ids.contains(&s.display)))
                .map(|w| w.meta.id)
                .chain(self.handed_hidden.iter().copied())
                .collect();
        }
        self.displays = displays;
        let live: Vec<DisplayId> = self.displays.iter().map(|d| d.id).collect();
        self.capacity.retain(|d, _| live.contains(d));
        let main = self.displays[0].id;
        if !self.current.contains_key(&main) {
            let s = self.new_space(main);
            self.current.insert(main, s);
        }
        for g in gone {
            self.adopt_display(g, &mut actions);
        }
        // Those of the Desktop it showed go with their stages wherever macOS shows them
        // ([`Model::carry_adopted`]).
        let adopted = &self.adopted;
        self.handed_hidden.retain(|id| !adopted.contains(id));
        for d in live {
            if !self.current.contains_key(&d) {
                let s = self.new_space(d);
                self.current.insert(d, s);
            }
            let space = self.current_space(d);
            self.ensure_active(space);
        }
        let parked_again: Vec<WindowId> = actions
            .iter()
            .filter_map(|a| match a {
                Action::Hide { id } => Some(*id),
                _ => None,
            })
            .collect();
        // A restore frame that falls in a changed display's park zone now (the display shrank,
        // the Dock grew) is replaced, so no window is ever brought back into hiding: still on
        // the visible frame, it moves only as far as reach needs ([`Display::reach`]: a window
        // tucked by the corner stays by it, W5, where it used to be centered); wholly off it
        // (the display shrank under it), it is centered at its own size.
        let stale: Vec<(WindowId, Rect)> = self
            .windows
            .values()
            .filter(|w| moved_frames.contains(&w.meta.display) && self.no_restore(w.meta.display, w.restore))
            .map(|w| (w.meta.id, self.within_reach(w.meta.display, w.restore)))
            .collect();
        for (id, restore) in stale {
            if let Some(w) = self.windows.get_mut(&id) {
                w.restore = restore;
            }
        }
        // A display removed: macOS puts the windows hanging off the screens left fully on
        // them (11-05 20:01:38, the lid closed: six of the 5K's cards were listed whole at
        // its bottom-right corner, a pile of windows over its front stage), so every parked
        // window of a Desktop shown is parked again, as on a display that moved.
        let repark: Vec<WindowId> = self
            .windows
            .values()
            .filter(|w| w.parked && (removed || moved_frames.contains(&w.meta.display)) && self.is_shown_space(w.space))
            .map(|w| w.meta.id)
            .filter(|id| !parked_again.contains(id))
            .collect();
        for id in repark {
            self.park_window(id, &mut actions);
        }
        self.normalize_slots();
        self.settle_saved_origins();
        actions.push(Action::StateChanged);
        actions
    }

    /// A display removed (the lid closed; `gone` is no longer in [`Model::displays`]): what
    /// Apple's Stage Manager does, measured 11-05. The Desktop it showed joins the one the
    /// main display shows: its front stage comes in front there (at its own size: macOS
    /// moves the windows, their frames are read back), the main display's front stage goes to
    /// a card, and its other stages become stages there too, parked at the main corner, after
    /// the main display's own cards (past the capacity they are hidden). An empty front stage
    /// on the main display gives way instead of taking a card. Its other Desktops stay
    /// Desktops, of the main display now, recognized by their windows when they show. Every
    /// restore frame of its windows is carried onto the main display ([`Model::carried`]).
    /// The windows of the Desktop it showed are noted as adopted (`adopted`): macOS may put
    /// them on another Desktop of the main display and show that one (11-05 16:27: the 5K
    /// slid to its second Desktop), where their stages come whole, by the same rule
    /// ([`Model::carry_adopted`]).
    fn adopt_display(&mut self, gone: Display, actions: &mut Vec<Action>) {
        let main = *self.main_display();
        let main_space = self.current_space(main.id);
        let shown = self.current.remove(&gone.id);
        for s in &mut self.spaces {
            if s.display == gone.id {
                s.display = main.id;
            }
        }
        for s in &mut self.stages {
            if s.display == gone.id {
                s.display = main.id;
            }
        }
        let engine = self.options.engine;
        for w in self.windows.values_mut() {
            if w.meta.display == gone.id {
                w.meta.display = main.id;
                w.restore = Self::carried(engine, w.restore, &main, &gone);
                w.original = w.original.map(|o| Self::carried(engine, o, &main, &gone));
            }
        }
        let Some(shown) = shown.filter(|s| *s != main_space) else { return };
        self.adopted = self
            .windows
            .values()
            .filter(|w| w.space == shown && w.meta.role == WindowRole::Standard)
            .map(|w| w.meta.id)
            .collect();
        self.merge_space(shown, main_space, actions);
    }

    /// Space `from` joins Space `into` whole and is forgotten (a gone screen's Desktop taken
    /// into the main screen's, [`Self::adopt_display`]; a Desktop macOS ended, taken into the
    /// one its windows landed on, [`Model::desk_ended`]): its front stage comes in front
    /// there (its windows are where macOS put them: no frame of theirs is set), the front
    /// stage of `into` goes to a card, and its other stages become stages there too, hidden,
    /// after the cards `into` has (past the capacity they are hidden). An empty front stage
    /// gives way instead of taking a card. The Desktop bound to `from` is bound to nothing.
    pub(crate) fn merge_space(&mut self, from: SpaceId, into: SpaceId, actions: &mut Vec<Action>) {
        let front = self.active.remove(&from);
        let mut order = self.slots.remove(&from).unwrap_or_default();
        self.revealed.remove(&from);
        self.slot_order.remove(&from);
        self.provisional.remove(&from);
        self.adopt_votes.remove(&from);
        self.beside.remove(&from);
        self.spaces.retain(|s| s.id != from);
        self.unbind_space(from);
        self.front_owed.remove(&from);
        self.moved_from.retain(|_, was| *was != from);
        for q in &mut self.quit {
            if q.space == from {
                q.space = into;
            }
        }
        let stages_gone: Vec<StageId> = self.stages.iter().filter(|s| s.space == from).map(|s| s.id).collect();
        for s in &stages_gone {
            if let Some(st) = self.stage_mut(*s) {
                st.space = into;
            }
        }
        for w in self.windows.values_mut() {
            if w.space == from {
                w.space = into;
            }
        }
        let rest: Vec<StageId> = stages_gone.iter().copied().filter(|s| !order.contains(s)).collect();
        order.extend(rest);
        let front = front.filter(|f| self.stage(*f).is_some_and(|s| !s.windows.is_empty()));
        if let Some(f) = front {
            // Its windows are where macOS put them: no frame
            // of theirs is set here (the next observation records them).
            let members: Vec<WindowId> = self.stage(f).map(|s| s.windows.clone()).unwrap_or_default();
            let visible: Vec<WindowId> = members
                .into_iter()
                .flat_map(|id| std::iter::once(id).chain(self.children_of(id)))
                .filter(|id| self.windows.get(id).is_some_and(|w| !w.parked))
                .collect();
            let mut more = Vec::new();
            self.bring_front(into, f, &mut more);
            actions.extend(more.into_iter().filter(|a| !matches!(a, Action::SetFrame { id, .. } if visible.contains(id))));
        }
        let capacity = self.capacity_of(into);
        for s in order {
            if Some(s) == front || self.stage(s).is_none() {
                continue;
            }
            if self.is_active(s) {
                continue;
            }
            // Parked at the main corner now (a Park for every window, parked before or not).
            self.park_stage(s, actions);
            self.drop_if_dead(s, actions);
            if self.stage(s).is_some()
                && let Some(slots) = self.slots.get_mut(&into)
                && slots.len() < capacity
                && !slots.contains(&s)
            {
                slots.push(s);
            }
        }
    }

    /// Makes `stage` the front stage of `space` (one it is on): an empty, unnamed front stage
    /// with nothing pending gives way and goes (a display with nothing on it yet, as a carried
    /// Desktop's placeholder does); else the usual switch, the front stage going to a card.
    /// Parked windows of `stage` come back ([`Model::restore_window`]).
    pub(crate) fn bring_front(&mut self, space: SpaceId, stage: StageId, actions: &mut Vec<Action>) {
        let active = self.ensure_active(space);
        let placeholder = active != stage
            && self.stage_is_empty(active)
            && self.children_in(Home::Stage(active)).is_empty()
            && self.stage(active).is_some_and(|s| s.name.is_none());
        if active != stage && !placeholder {
            let more = self.switch_in(space, active, stage, None);
            actions.extend(more.into_iter().filter(|a| *a != Action::StateChanged));
            return;
        }
        if placeholder {
            self.active.insert(space, stage);
            self.touch(stage);
            self.stages.retain(|s| s.id != active);
            if let Some(sl) = self.slots.get_mut(&space) {
                sl.retain(|&x| x != active && x != stage);
            }
        }
        let mut ids: Vec<WindowId> = self.stage(stage).map(|s| s.windows.clone()).unwrap_or_default();
        ids.extend(self.children_in(Home::Stage(stage)));
        for id in ids {
            if self.windows.get(&id).is_some_and(|w| w.parked) {
                self.restore_window(id, actions);
            }
        }
    }

    /// Managed standard windows that show mostly on another display now (`moves`: each with
    /// the display that shows most of it and its frame there): the user's drag across the
    /// seam, or macOS's own move (the lid opened: windows go back to the screen they were on).
    /// What Apple's Stage Manager does, measured 11-05:
    ///
    /// - A window moved to another display starts **a stage of its own there**, in front;
    ///   the stage that was in front there goes to a card (an empty front stage gives way).
    ///   Of several windows moved at once, the frontmost's stage (`z_order`) comes in front,
    ///   the others wait in the strip.
    /// - A stage whose every standard window moved together stays one stage (the lid
    ///   opened: that screen's stages are its own again, grouping, key window and name kept).
    /// - A window dragged out of a stage of several leaves the rest in their stage
    ///   (unmeasured; the natural reading of "a stage of its own").
    /// - The display it left, its front stage now empty, brings its most recent card
    ///   forward ([`Model::forward_after_emptied`]).
    ///
    /// Where the window is listed on the new display says whether it shows (the lid opened,
    /// 11-05 16:27:31: macOS put a window it had on the 5K back on the laptop at the frame
    /// it had there, and a parked one at the laptop's old park corner): listed in that
    /// display's park zone, or as a piece at its corner ([`Display::hides`]), it is a card,
    /// parked there with its restore frame carried over
    /// ([`Model::carried`]), whether the model had it parked or shown (a card of that screen
    /// before the close, shown on the other since); listed outside, it shows at that frame, the user's (its
    /// restore frame), whether the model had it parked or not, and is never moved. Only a
    /// shown window's stage comes in front: a card put back brings nothing forward, and
    /// nothing comes forward when only cards came. A window moved to a display the model
    /// does not know (`[displays] main_only`) is not its own any more: it leaves its stage
    /// as a window that left its Space does ([`Model::window_left_space`]). Children follow
    /// their parents and are never moved on their own. Returns the actions and every window
    /// the model forgot (the platform takes one in again once it shows on a display it
    /// manages).
    pub fn windows_moved_to_display(&mut self, moves: &[(WindowId, DisplayId, Rect)], z_order: &[WindowId]) -> (Vec<Action>, Vec<WindowId>) {
        let mut actions = Vec::new();
        let mut forgotten = Vec::new();
        let mut by_target: BTreeMap<DisplayId, Vec<WindowId>> = BTreeMap::new();
        let mut frames: HashMap<WindowId, Rect> = HashMap::new();
        for &(id, to, frame) in moves {
            let Some(w) = self.windows.get(&id) else { continue };
            if w.meta.role != WindowRole::Standard {
                continue;
            }
            if !self.displays.iter().any(|d| d.id == to) {
                let (more, gone) = self.window_left_space(id);
                actions.extend(more.into_iter().filter(|a| *a != Action::StateChanged));
                forgotten.extend(gone);
                continue;
            }
            if w.meta.display == to || by_target.values().any(|v| v.contains(&id)) {
                continue;
            }
            by_target.entry(to).or_default().push(id);
            frames.insert(id, frame);
        }
        if by_target.is_empty() {
            if !forgotten.is_empty() {
                actions.push(Action::StateChanged);
            }
            return (actions, forgotten);
        }
        let mut left: BTreeSet<SpaceId> = BTreeSet::new();
        for (to, ids) in by_target {
            let target = self.current_space(to);
            let display = *self.display(to);
            let engine = self.options.engine;
            for &id in &ids {
                let from = *self.display(self.windows[&id].meta.display);
                let at_corner = frames.get(&id).is_some_and(|f| self.listed_out_of_sight(to, *f));
                let mut group = vec![id];
                group.extend(self.children_of(id));
                for g in group {
                    if let Some(w) = self.windows.get_mut(&g) {
                        w.meta.display = to;
                        // A shown one put back at the corner is a card from now on: its
                        // restore frame is carried over as a parked one's.
                        if w.parked || at_corner {
                            w.restore = Self::carried(engine, w.restore, &display, &from);
                        }
                        w.original = w.original.map(|o| Self::carried(engine, o, &display, &from));
                    }
                }
                let Some(&f) = frames.get(&id) else { continue };
                if at_corner {
                    // A card (macOS put the window back at that display's corner, where it
                    // was a card before the lid closed): one the model had shown on the other
                    // screen is a card too (11-06 12:00:52: Deep House, a laptop card shown on
                    // the 5K by a click there, came back to the laptop's corner and was taken
                    // as shown, its stage in front, invisible). Its children park with it
                    // below, its stage stays in the strip.
                    if let Some(w) = self.windows.get_mut(&id) {
                        w.parked = true;
                    }
                    continue;
                }
                // Shown there, at that frame: a parked one macOS put back where it was is
                // not parked any more (no action: it is where the user sees it).
                if let Some(w) = self.windows.get_mut(&id) {
                    w.parked = false;
                }
                self.record_frame(id, f);
            }
            let whole: Vec<StageId> = self
                .stages
                .iter()
                .filter(|s| s.space != target && !s.windows.is_empty() && s.windows.iter().all(|w| ids.contains(w)))
                .map(|s| s.id)
                .collect();
            let mut went: Vec<(WindowId, StageId)> = Vec::new();
            for &id in &ids {
                let Some(w) = self.windows.get(&id) else { continue };
                let (from_space, home) = (w.space, w.home);
                // A window carried here already with its stage's first window (a stage of
                // two cards) left nothing here: the display it came to is not one it left,
                // whose empty front would take its card forward.
                if from_space != target {
                    left.insert(from_space);
                }
                let mut group = vec![id];
                group.extend(self.children_of(id));
                match home {
                    Home::Pinned => {
                        self.set_home(id, Home::Pinned, to);
                        self.set_space(&group, target);
                        for &g in &group {
                            if self.windows.get(&g).is_some_and(|w| w.parked) {
                                self.restore_window(g, &mut actions);
                            }
                        }
                    }
                    Home::Stage(s) if whole.contains(&s) => {
                        if self.stage(s).is_some_and(|st| st.space != target) {
                            self.carry_stage_to(s, target, to);
                        }
                        went.push((id, s));
                    }
                    Home::Stage(s) => {
                        if let Some(st) = self.stage_mut(s) {
                            st.windows.retain(|&x| x != id);
                            if st.key == Some(id) {
                                st.key = st.windows.first().copied();
                            }
                        }
                        let dest = self.create_stage(target, None);
                        if let Some(st) = self.stage_mut(dest) {
                            st.windows.push(id);
                            st.key = Some(id);
                        }
                        self.set_home(id, Home::Stage(dest), to);
                        self.set_space(&group, target);
                        self.drop_if_dead(s, &mut actions);
                        went.push((id, dest));
                    }
                }
            }
            if went.is_empty() {
                continue;
            }
            // The frontmost moved window that shows: its stage comes in front. A card put
            // back at the corner brings nothing forward, whatever its place in the order.
            let is_shown = |id: &WindowId| self.windows.get(id).is_some_and(|w| !w.parked);
            let front = z_order
                .iter()
                .find_map(|z| went.iter().find(|(id, _)| id == z && is_shown(id)))
                .or_else(|| went.iter().rev().find(|(id, _)| is_shown(id)))
                .map(|(_, d)| *d);
            // A window shown where the user put it is not moved: only parked ones come back.
            let shown: Vec<WindowId> = ids
                .iter()
                .flat_map(|id| std::iter::once(*id).chain(self.children_of(*id)))
                .filter(|id| self.windows.get(id).is_some_and(|w| !w.parked))
                .collect();
            if let Some(front) = front {
                let mut more = Vec::new();
                self.bring_front(target, front, &mut more);
                actions.extend(more.into_iter().filter(|a| !matches!(a, Action::SetFrame { id, .. } if shown.contains(id))));
            }
            let mut waiting: Vec<StageId> = Vec::new();
            for &(id, dest) in &went {
                if Some(dest) == front {
                    continue;
                }
                // Parked at this display's corner now, one parked before too (macOS moved it
                // onto this display, out of the corner it was in).
                let mut group = vec![id];
                group.extend(self.children_of(id));
                for g in group {
                    self.park_window(g, &mut actions);
                }
                if !waiting.contains(&dest) {
                    waiting.push(dest);
                }
            }
            for stage in waiting {
                self.touch(stage);
                self.strip_enter(target, stage);
            }
        }
        for space in left {
            self.forward_after_emptied(space, &mut actions);
        }
        self.normalize_slots();
        actions.push(Action::StateChanged);
        (actions, forgotten)
    }

    /// Carries `stage` whole to `target` (a Space of `display`): members, children, key
    /// window, name; its card leaves its old Space's strip, and the old Space loses it as its
    /// front stage if it was ([`Model::forward_after_emptied`] then brings a card forward).
    pub(crate) fn carry_stage_to(&mut self, stage: StageId, target: SpaceId, display: DisplayId) {
        let Some(from) = self.stage(stage).map(|s| s.space) else { return };
        if let Some(sl) = self.slots.get_mut(&from) {
            sl.retain(|&x| x != stage);
        }
        if self.active.get(&from) == Some(&stage) {
            self.active.remove(&from);
        }
        let mut group: Vec<WindowId> = self.stage(stage).map(|s| s.windows.clone()).unwrap_or_default();
        group.extend(self.children_in(Home::Stage(stage)));
        self.set_space(&group, target);
        for g in group {
            if let Some(w) = self.windows.get_mut(&g) {
                w.meta.display = display;
            }
        }
        if let Some(st) = self.stage_mut(stage) {
            st.space = target;
            st.display = display;
        }
    }

    /// A shown Space whose front stage is empty (its windows left for another display, or
    /// it lost its front stage) brings its most recently used stage with windows forward, as
    /// Apple's does (measured 11-05: Music came in front, and a hidden card took the freed
    /// slot). A Space with no stage with windows keeps an empty front stage (a fresh one
    /// when it has none: never a parked stage made active without its windows shown). A
    /// Space not shown owes its front (`front_owed`): it comes forward by this rule when the
    /// Space shows again ([`Model::arrive`]; the lid closed, 11-05 20:25:47: the 5K's first
    /// Desktop lost the laptop's front to the second one and would have shown nothing).
    pub(crate) fn forward_after_emptied(&mut self, space: SpaceId, actions: &mut Vec<Action>) {
        if !self.has_space(space) {
            return;
        }
        if !self.is_shown_space(space) {
            if self.active.get(&space).is_none_or(|a| self.stage_is_empty(*a)) {
                self.front_owed.insert(space);
            }
            return;
        }
        self.front_owed.remove(&space);
        let active = match self.active.get(&space).copied() {
            Some(a) => a,
            None => self.fresh_active(space),
        };
        if !self.stage_is_empty(active) {
            return;
        }
        let pick = self
            .stages
            .iter()
            .filter(|s| s.space == space && s.id != active && !s.windows.is_empty())
            .max_by_key(|s| s.last_active)
            .map(|s| s.id);
        let Some(pick) = pick else { return };
        let more = self.switch_in(space, active, pick, None);
        actions.extend(more.into_iter().filter(|a| *a != Action::StateChanged));
        self.drop_if_dead(active, actions);
    }

    /// Renames display `old` to `new` everywhere (the main display under a new id).
    fn relabel_display(&mut self, old: DisplayId, new: DisplayId) {
        for s in &mut self.spaces {
            if s.display == old {
                s.display = new;
            }
        }
        for s in &mut self.stages {
            if s.display == old {
                s.display = new;
            }
        }
        for w in self.windows.values_mut() {
            if w.meta.display == old {
                w.meta.display = new;
            }
        }
        if let Some(space) = self.current.remove(&old) {
            self.current.insert(new, space);
        }
        self.relabel_owed(old, new);
    }

    /// Replaces the declared stage names (config reload). New names get a stage; stages whose
    /// name is no longer declared lose their protection and go away if empty and inactive.
    pub fn set_named_stages(&mut self, names: Vec<String>) -> Vec<Action> {
        let mut actions = Vec::new();
        self.options.named_stages = names.clone();
        let spaces: Vec<SpaceId> = self.spaces.iter().map(|s| s.id).collect();
        for space in spaces {
            self.declare_stages(space, &names);
        }
        let ids: Vec<StageId> = self.stages.iter().map(|s| s.id).collect();
        for s in ids {
            self.drop_if_dead(s, &mut actions);
        }
        self.normalize_slots();
        actions.push(Action::StateChanged);
        actions
    }

    /// The display other than `except` whose park zone holds `frame`: where macOS put a
    /// parked window back when a screen came back (the lid opened, 11-05 20:26:05: the
    /// laptop's two cards, counted on the 5K, listed at the laptop's bottom-left corner,
    /// where they were before the close). Such a window is that display's card
    /// ([`Model::windows_moved_to_display`]), never parked again on the other.
    pub fn park_zone_display(&self, frame: Rect, except: DisplayId) -> Option<DisplayId> {
        self.displays.iter().find(|d| d.id != except && self.listed_hidden(d.id, frame)).map(|d| d.id)
    }

    /// The display other than `except` (the one the model has a parked window on) that macOS
    /// put the window back on as a screen came back: the one whose park zone holds `frame`
    /// ([`Model::park_zone_display`], a card there), else, out of `except`'s own park zone, a
    /// display of `returned` (those added in the change settling now) that shows most of it
    /// (shown there at that frame). The lid opened 11-06 12:00:51: Chrome, a card on the 5K
    /// since a switch there, was listed at its pre-close frame on the laptop and parked again
    /// at the 5K's corner before the display reconcile saw it; it is the laptop's front
    /// ([`Model::windows_moved_to_display`]).
    pub fn returned_display(&self, frame: Rect, except: DisplayId, returned: &[DisplayId]) -> Option<DisplayId> {
        if let Some(d) = self.park_zone_display(frame, except) {
            return Some(d);
        }
        if returned.is_empty() || self.listed_hidden(except, frame) {
            return None;
        }
        let rects: Vec<(DisplayId, Rect)> = self.displays.iter().map(|d| (d.id, d.frame)).collect();
        crate::engine::displays::display_of(frame, &rects).filter(|d| *d != except && returned.contains(d))
    }
}
