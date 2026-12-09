//! A click on the Dock item of the app in front (round dock-cycle, `[stages]
//! dock_click_cycles`): its next stage on the same Desktop comes in front.
//!
//! macOS does nothing at such a click when the app has no window on another Desktop, and
//! Apple's Stage Manager neither cycles nor brings the app's other window (measured 11-19,
//! `scripts/probe_apple.py dock-front`). Ours goes to the app's next stage on the Desktop
//! shown, as a card click on it would: the same switch and motion, with the app's window there
//! in front with the keyboard, as an activation of an app in a shared stage gives it
//! ([`Model::activated_key`]). The platform decides whether the click is one to act on (a
//! plain click on the item, the app active at the press, nothing of macOS's own to come); the
//! model says where it goes ([`Model::dock_cycle_target`]) and switches
//! ([`Model::dock_cycle`]).
//!
//! **Which stage is next.** The stages of that Desktop holding a standard window of the app,
//! the one in front left out, the one in front longest ago first (its `last_active`, which a
//! switch stamps on the stage it leaves and on the stage it shows; a stage never in front has
//! 0, and the lower id goes first on a tie). The stage left takes the newest stamp, so the
//! others keep their order and every stage of the app is reached in turn: with two stages
//! the click flips between them, with three (A in front, B, then C left before) it goes to the
//! one left longest ago, then the next, then back to A.
//!
//! Under "Show windows from an application: All at Once" an activation of an app already in
//! front gathers nothing ([`Model::app_activated`] does nothing then), and a card click gathers
//! nothing either: the cycle goes to the next stage the same way under both settings.

use super::{Action, Model, Observation, Pid, SpaceId, StageId, WindowId, WindowRole};

/// Where a click on the Dock item of the app in front goes ([`Model::dock_cycle_target`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DockCycle {
    /// The stage in front holding the app's window.
    pub from: StageId,
    /// The app's next stage on the same Desktop.
    pub to: StageId,
    /// The app's window there that comes in front with the keyboard.
    pub window: WindowId,
    /// The stages of that Desktop holding a window of the app, the one in front counted.
    pub stages: usize,
}

impl Model {
    /// Where a click on the Dock item of app `pid`, the app in front, goes (module docs):
    /// the stage in front of a Desktop shown that holds a shown standard window of the app
    /// (the one holding `focused` when there are several, else the first screen's), and the
    /// app's stage of the same Desktop in front longest ago. `Err` with why there is none.
    pub fn dock_cycle_target(&self, pid: Pid, focused: Option<WindowId>) -> Result<DockCycle, &'static str> {
        let mine = |id: &WindowId| self.windows.get(id).is_some_and(|w| w.meta.pid == pid && w.meta.role == WindowRole::Standard && !w.sticky);
        let shown = |id: &WindowId| mine(id) && self.windows.get(id).is_some_and(|w| !w.parked);
        // The fronts holding a shown window of the app, the screens in the model's order.
        let display_rank = |space: SpaceId| {
            let display = self.space_display(space);
            self.displays.iter().position(|d| d.id == display).unwrap_or(usize::MAX)
        };
        let mut fronts: Vec<(SpaceId, StageId)> = self
            .active
            .iter()
            .filter(|(space, stage)| self.is_shown_space(**space) && self.stage(**stage).is_some_and(|s| s.windows.iter().any(shown)))
            .map(|(space, stage)| (*space, *stage))
            .collect();
        fronts.sort_by_key(|(space, stage)| (display_rank(*space), stage.0));
        let focused_stage = focused.and_then(|f| self.resolve_standard(f)).and_then(|f| self.stage_of(f));
        let (space, from) = fronts
            .iter()
            .copied()
            .find(|(_, stage)| Some(*stage) == focused_stage)
            .or_else(|| fronts.first().copied())
            .ok_or("the app has no window shown in the stage in front")?;
        let others: Vec<&super::Stage> = self.stages.iter().filter(|s| s.space == space && s.id != from && s.windows.iter().any(mine)).collect();
        let to = others.iter().min_by_key(|s| (s.last_active, s.id.0)).ok_or("the app has no window in another stage of the Desktop shown")?;
        let window = self.activated_key(to.id, pid, None).ok_or("the app has no window in another stage of the Desktop shown")?;
        Ok(DockCycle { from, to: to.id, window, stages: others.len() + 1 })
    }

    /// The switch for `cycle` ([`Model::dock_cycle_target`]): the app's window in the stage
    /// it goes to is made that stage's key, then the stage comes in front as at a card click
    /// ([`Model::switch_to`]). Nothing when the stage in front is no longer `cycle.from`.
    pub fn dock_cycle(&mut self, cycle: DockCycle, obs: &Observation) -> Vec<Action> {
        let Some(space) = self.stage(cycle.from).map(|s| s.space) else { return Vec::new() };
        if self.active.get(&space) != Some(&cycle.from) {
            return Vec::new();
        }
        self.make_key(cycle.to, cycle.window);
        self.switch_to(cycle.to, obs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::model::ModelOptions;
    use crate::engine::rules::{Decision, RuleAction};
    use crate::engine::settings::AppWindows;
    use crate::engine::testkit::*;

    /// A model and a desk that runs its actions.
    struct Env {
        m: Model,
        d: Desk,
    }

    impl Env {
        fn new(app_windows: AppWindows) -> Self {
            let mut options = ModelOptions::default();
            options.settings.app_windows = app_windows;
            Self { m: model_with(options), d: Desk::default() }
        }

        /// Window `id` of app `pid` opened in the stage in front (`Current`) or a new one.
        fn add(&mut self, id: u32, pid: Pid, action: RuleAction) {
            let meta = meta(id, pid, "com.example.app");
            self.d.open(&meta);
            let obs = self.d.obs();
            let a = self.m.add_window(meta, &Decision { action, ..Decision::default() }, &obs);
            self.d.apply(&self.m, &a);
        }

        fn front(&self) -> Vec<u32> {
            let s = self.m.stage(self.m.main_active_stage().expect("a stage in front")).expect("the stage");
            let mut ids: Vec<u32> = s.windows.iter().map(|w| w.0).collect();
            ids.sort_unstable();
            ids
        }

        /// A click on app `pid`'s Dock item, as the platform carries it out.
        fn click(&mut self, pid: Pid) -> Result<DockCycle, &'static str> {
            let obs = self.d.obs();
            let cycle = self.m.dock_cycle_target(pid, obs.focused)?;
            let a = self.m.dock_cycle(cycle, &obs);
            assert!(!a.is_empty(), "a target found switches");
            self.d.apply(&self.m, &a);
            Ok(cycle)
        }
    }

    both_engines! {
    #[test]
    fn two_stages_of_the_app_flip_at_each_click_the_keyboard_on_its_window() {
        for setting in [AppWindows::AllAtOnce, AppWindows::OneAtATime] {
            let mut e = Env::new(setting);
            e.add(1, 10, RuleAction::Current);
            e.add(2, 10, RuleAction::New);
            assert_eq!(e.front(), vec![2]);
            let c = e.click(10).expect("a next stage");
            assert_eq!(c.stages, 2);
            assert_eq!(e.front(), vec![1], "{setting:?}: the other stage in front");
            assert_eq!(e.d.focused, Some(w(1)), "the keyboard on the app's window there");
            e.click(10).expect("back");
            assert_eq!(e.front(), vec![2], "{setting:?}: a flip");
            assert_eq!(e.d.focused, Some(w(2)));
        }
    }

    #[test]
    fn three_stages_go_round_in_three_clicks_the_one_in_front_longest_ago_first() {
        let mut e = Env::new(AppWindows::AllAtOnce);
        e.add(1, 10, RuleAction::Current);
        e.add(2, 10, RuleAction::New);
        e.add(3, 10, RuleAction::New);
        // In front: 3; left before: 2, then 1 before that.
        let mut seen = vec![e.front()];
        for _ in 0..3 {
            let c = e.click(10).expect("a next stage");
            assert_eq!(c.stages, 3);
            seen.push(e.front());
        }
        assert_eq!(seen, vec![vec![3], vec![1], vec![2], vec![3]], "a full round, back where it began");
    }

    #[test]
    fn the_apps_window_comes_in_front_in_a_stage_shared_with_another_app() {
        let mut e = Env::new(AppWindows::AllAtOnce);
        e.add(1, 10, RuleAction::Current);
        e.add(2, 11, RuleAction::Current);
        // The shared stage's key: the other app's window.
        e.add(3, 10, RuleAction::New);
        e.click(10).expect("the shared stage");
        assert_eq!(e.front(), vec![1, 2]);
        assert_eq!(e.d.focused, Some(w(1)), "the clicked app's window has the keyboard, not the stage's last key");
    }

    #[test]
    fn nothing_without_another_stage_or_a_window_in_front() {
        let mut e = Env::new(AppWindows::AllAtOnce);
        e.add(1, 10, RuleAction::Current);
        e.add(2, 10, RuleAction::Current);
        e.add(3, 11, RuleAction::New);
        assert_eq!(e.m.dock_cycle_target(11, None), Err("the app has no window in another stage of the Desktop shown"), "one stage only");
        assert_eq!(e.m.dock_cycle_target(10, None), Err("the app has no window shown in the stage in front"), "its stage not in front");
        assert_eq!(e.m.dock_cycle_target(99, None), Err("the app has no window shown in the stage in front"), "an app the model does not know");
        // Another app's stages are no stops.
        e.add(4, 12, RuleAction::New);
        assert!(e.m.dock_cycle_target(12, None).is_err());
    }

    #[test]
    fn a_pinned_window_is_no_stage_and_a_stale_target_switches_nothing() {
        let mut e = Env::new(AppWindows::AllAtOnce);
        e.add(1, 10, RuleAction::Current);
        e.add(2, 10, RuleAction::Float);
        assert!(e.m.dock_cycle_target(10, None).is_err(), "a pinned window is in no stage");
        e.add(3, 10, RuleAction::New);
        let c = e.m.dock_cycle_target(10, None).expect("the first stage");
        // The stage in front changed since (another input): the target is no longer good.
        let obs = e.d.obs();
        let other = e.m.stage_of(w(1)).expect("its stage");
        let a = e.m.switch_to(other, &obs);
        e.d.apply(&e.m, &a);
        assert!(e.m.dock_cycle(c, &e.d.obs()).is_empty());
    }
    }
}
