//! A click on the Dock item of the app in front (round dock-cycle, `[stages]
//! dock_click_cycles`): its next stage on the same Desktop comes in front, or its last one
//! when none of its windows is in front.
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
//! **The app in front with none of its windows in front** (the desktop revealed, Finder in
//! front after a wallpaper click with its window in a card, an app left active after its
//! window in the front stage closed): macOS tells no activation for an app already active,
//! and under the Spaces engine a window in a stage Space is on no Desktop, so nothing would
//! come. The click brings the stage of the app's focused window when it waits in a stage of
//! the Desktop shown (the screen with the keyboard, else the first), else the app's **most
//! recently used** stage there: what its activation would bring ([`Model::app_activated`]:
//! the focused window's stage, else the most recent), switched as a card click on it would;
//! the focus first, because under the Corner engine macOS may raise and focus that window
//! at the click itself, and its notice must then find it in front, not be fought; with the
//! desktop revealed that switch ends the reveal as a card click's does ([`Model::switch_in`]).
//! Not when a window of the app shows there all the same (pinned: its activation brings
//! nothing then either).
//!
//! **Minimized windows** are no stops (the platform tells which, `minimized`): a stage whose
//! windows of the app are all minimized is left out, and with none left nothing comes; macOS
//! un-minimizes one at the click (the app has no window to show), and that window's notices
//! do the rest. An app with no standard window in a stage gets nothing either (macOS sends it
//! a reopen).
//!
//! Under "Show windows from an application: All at Once" an activation of an app already in
//! front gathers nothing ([`Model::app_activated`] does nothing then), and a card click gathers
//! nothing either: the cycle goes to the next stage the same way under both settings.

use super::{Action, Home, Model, Observation, Pid, SpaceId, StageId, WindowId, WindowRole};

/// Which of the two answers a click on the Dock item of the app in front gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleKind {
    /// Its window is in the stage in front: the app's next stage, in front longest ago.
    Next,
    /// None of its windows is in front: the app's last stage, used most recently.
    Last,
}

/// Where a click on the Dock item of the app in front goes ([`Model::dock_cycle_target`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DockCycle {
    /// Which answer.
    pub kind: CycleKind,
    /// The stage in front of that Desktop (for [`CycleKind::Next`] it holds the app's
    /// window; for [`CycleKind::Last`] it does not, and may be the revealed desktop's).
    pub from: StageId,
    /// The app's stage that comes in front.
    pub to: StageId,
    /// The app's window there that comes in front with the keyboard.
    pub window: WindowId,
    /// The stages of that Desktop holding a window of the app, the one in front counted.
    pub stages: usize,
}

impl Model {
    /// Where a click on the Dock item of app `pid`, the app in front, goes (module docs).
    /// With a shown standard window of the app in the stage in front of a Desktop shown (the
    /// one holding `focused` when there are several, else the first screen's): the app's
    /// stage of the same Desktop in front longest ago ([`CycleKind::Next`]). With none: on the
    /// Desktop shown on the screen with the keyboard (that of `focused`, else the first), the
    /// stage of `focused` when it is the app's, else the app's most recent stage
    /// ([`CycleKind::Last`]). A window `minimized` says is minimized
    /// makes no stage a stop. `Err` with why there is none.
    pub fn dock_cycle_target(&self, pid: Pid, focused: Option<WindowId>, minimized: &dyn Fn(WindowId) -> bool) -> Result<DockCycle, &'static str> {
        let mine = |id: &WindowId| self.windows.get(id).is_some_and(|w| w.meta.pid == pid && w.meta.role == WindowRole::Standard && !w.sticky);
        let shown = |id: &WindowId| mine(id) && self.windows.get(id).is_some_and(|w| !w.parked);
        let usable = |id: &WindowId| mine(id) && !minimized(*id);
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
        let front = fronts.iter().copied().find(|(_, stage)| Some(*stage) == focused_stage).or_else(|| fronts.first().copied());
        let (kind, space, from) = match front {
            Some((space, from)) => (CycleKind::Next, space, from),
            None => {
                let display = focused.and_then(|f| self.windows.get(&f)).map_or(self.displays[0].id, |w| self.known_display(w.meta.display));
                let space = self.current_space(display);
                let from = self.active.get(&space).copied().ok_or("the Desktop shown has no stage in front")?;
                let pinned_here = self.windows.values().any(|w| {
                    w.meta.pid == pid && w.meta.role == WindowRole::Standard && w.home == Home::Pinned && !w.parked && (w.space == space || w.sticky)
                });
                if pinned_here {
                    return Err("a pinned window of the app shows on the Desktop shown");
                }
                (CycleKind::Last, space, from)
            }
        };
        let others: Vec<&super::Stage> = self.stages.iter().filter(|s| s.space == space && s.id != from && s.windows.iter().any(mine)).collect();
        let stops: Vec<&&super::Stage> = others.iter().filter(|s| s.windows.iter().any(usable)).collect();
        let focused_mine = focused.and_then(|f| self.resolve_standard(f)).filter(|f| usable(f));
        let to = match kind {
            CycleKind::Next => stops.iter().min_by_key(|s| (s.last_active, s.id.0)),
            CycleKind::Last => stops
                .iter()
                .find(|s| focused_mine.is_some_and(|f| s.windows.contains(&f)))
                .or_else(|| stops.iter().max_by_key(|s| (s.last_active, s.id.0))),
        };
        let to = to.ok_or(match (kind, others.is_empty()) {
            (CycleKind::Next, true) => "the app has no window in another stage of the Desktop shown",
            (CycleKind::Last, true) => "the app has no window shown in the stage in front, and none in a stage of the Desktop shown",
            (_, false) => "the app's windows in the other stages of the Desktop shown are all minimized: macOS brings one back",
        })?;
        let key = focused_mine.filter(|f| kind == CycleKind::Last && to.windows.contains(f)).or(to.key.filter(|k| to.windows.contains(k) && usable(k)));
        let window = key.or_else(|| to.windows.iter().copied().find(|id| usable(id))).ok_or("the app has no window in another stage of the Desktop shown")?;
        Ok(DockCycle { kind, from, to: to.id, window, stages: others.len() + usize::from(kind == CycleKind::Next) })
    }

    /// True when app `pid` has a shown standard window in the stage in front of a Desktop
    /// shown: a click on its Dock item gets [`CycleKind::Next`] then, else [`CycleKind::Last`].
    pub fn dock_front_shown(&self, pid: Pid) -> bool {
        self.active.iter().any(|(space, stage)| {
            self.is_shown_space(*space)
                && self.stage(*stage).is_some_and(|s| {
                    s.windows.iter().any(|id| self.windows.get(id).is_some_and(|w| w.meta.pid == pid && w.meta.role == WindowRole::Standard && !w.sticky && !w.parked))
                })
        })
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

        /// Where a click on app `pid`'s Dock item goes, no window minimized.
        fn target(&self, pid: Pid) -> Result<DockCycle, &'static str> {
            self.m.dock_cycle_target(pid, self.d.obs().focused, &|_| false)
        }

        /// A click on app `pid`'s Dock item, as the platform carries it out.
        fn click(&mut self, pid: Pid) -> Result<DockCycle, &'static str> {
            let obs = self.d.obs();
            let cycle = self.target(pid)?;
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
        assert_eq!(e.target(11), Err("the app has no window in another stage of the Desktop shown"), "one stage only");
        assert_eq!(e.target(99), Err("the app has no window shown in the stage in front, and none in a stage of the Desktop shown"), "an app the model does not know");
        // Another app's stages are no stops.
        e.add(4, 12, RuleAction::New);
        assert!(e.target(12).is_err());
    }

    #[test]
    fn with_none_of_its_windows_in_front_the_apps_most_recent_stage_comes() {
        let mut e = Env::new(AppWindows::AllAtOnce);
        e.add(1, 10, RuleAction::Current);
        e.add(2, 10, RuleAction::New);
        e.add(3, 11, RuleAction::New);
        // In front: 11's; app 10's stage of window 2 was in front after window 1's.
        let c = e.target(10).expect("the app's last stage");
        assert_eq!((c.kind, c.window, c.stages), (CycleKind::Last, w(2), 2));
        e.click(10).expect("it comes");
        assert_eq!(e.front(), vec![2], "the more recent of its two stages");
        assert_eq!(e.d.focused, Some(w(2)), "its window has the keyboard");
        // From the other app's stage again, after window 1's stage was used: that one.
        let one = e.m.stage_of(w(1)).expect("its stage");
        let a = e.m.switch_to(one, &e.d.obs());
        e.d.apply(&e.m, &a);
        let three = e.m.stage_of(w(3)).expect("its stage");
        let a = e.m.switch_to(three, &e.d.obs());
        e.d.apply(&e.m, &a);
        e.click(10).expect("it comes");
        assert_eq!(e.front(), vec![1], "the most recent, not the longest ago");
    }

    #[test]
    fn with_none_of_its_windows_in_front_its_focused_windows_stage_comes_first() {
        let mut e = Env::new(AppWindows::AllAtOnce);
        e.add(1, 10, RuleAction::Current);
        e.add(2, 10, RuleAction::New);
        e.add(3, 11, RuleAction::New);
        // Window 1 the app's focused one (macOS raised it, say): its stage, not 2's.
        let c = e.m.dock_cycle_target(10, Some(w(1)), &|_| false).expect("window 1's stage");
        assert_eq!((c.kind, c.window, e.m.stage_of(w(1)) == Some(c.to)), (CycleKind::Last, w(1), true));
        // Another app's focused window says nothing of the app's.
        let c = e.m.dock_cycle_target(10, Some(w(3)), &|_| false).expect("the most recent");
        assert_eq!(c.window, w(2));
    }

    #[test]
    fn with_the_desktop_revealed_its_last_stage_comes_and_the_reveal_ends() {
        let mut e = Env::new(AppWindows::AllAtOnce);
        e.add(1, 10, RuleAction::Current);
        e.add(2, 11, RuleAction::New);
        e.add(3, 10, RuleAction::New);
        let a = e.m.reveal_desktop(&e.d.obs());
        e.d.apply(&e.m, &a);
        assert!(e.m.desktop_revealed(), "the desktop revealed");
        let c = e.click(10).expect("the app's last stage");
        assert_eq!(c.kind, CycleKind::Last);
        assert_eq!(e.front(), vec![3], "the stage left by the reveal, the app's most recent");
        assert!(!e.m.desktop_revealed(), "the reveal ended, as at a card click");
        assert!(e.m.stages().iter().all(|s| !s.windows.is_empty() || e.m.is_active(s.id)), "the revealed desktop's empty stage went");
    }

    #[test]
    fn minimized_windows_are_no_stops_and_with_all_minimized_nothing_comes() {
        let mut e = Env::new(AppWindows::AllAtOnce);
        e.add(1, 10, RuleAction::Current);
        e.add(2, 10, RuleAction::New);
        e.add(3, 11, RuleAction::New);
        let obs = e.d.obs();
        // Window 2 minimized: window 1's stage comes, though 2's is more recent.
        let c = e.m.dock_cycle_target(10, obs.focused, &|id| id == w(2)).expect("window 1's stage");
        assert_eq!(e.m.stage_of(w(1)), Some(c.to));
        // Both minimized: macOS brings one back; nothing of ours.
        assert_eq!(
            e.m.dock_cycle_target(10, obs.focused, &|id| id == w(1) || id == w(2)),
            Err("the app's windows in the other stages of the Desktop shown are all minimized: macOS brings one back")
        );
        // The cycle skips a stage whose app windows are all minimized too.
        e.click(10).expect("window 2's stage");
        e.add(4, 10, RuleAction::New);
        let obs = e.d.obs();
        let c = e.m.dock_cycle_target(10, obs.focused, &|id| id == w(1)).expect("the next stop");
        assert_eq!((c.kind, e.m.stage_of(w(2)) == Some(c.to)), (CycleKind::Next, true), "window 1's stage skipped");
    }

    #[test]
    fn a_pinned_window_shown_or_no_window_in_a_stage_brings_nothing() {
        let mut e = Env::new(AppWindows::AllAtOnce);
        e.add(1, 10, RuleAction::Float);
        e.add(2, 10, RuleAction::New);
        e.add(3, 11, RuleAction::New);
        assert_eq!(e.target(10), Err("a pinned window of the app shows on the Desktop shown"), "its activation brings nothing either");
        e.add(4, 12, RuleAction::Float);
        assert!(e.target(13).is_err(), "an app with no window");
    }

    #[test]
    fn a_pinned_window_is_no_stage_and_a_stale_target_switches_nothing() {
        let mut e = Env::new(AppWindows::AllAtOnce);
        e.add(1, 10, RuleAction::Current);
        e.add(2, 10, RuleAction::Float);
        assert!(e.target(10).is_err(), "a pinned window is in no stage");
        e.add(3, 10, RuleAction::New);
        let c = e.target(10).expect("the first stage");
        // The stage in front changed since (another input): the target is no longer good.
        let obs = e.d.obs();
        let other = e.m.stage_of(w(1)).expect("its stage");
        let a = e.m.switch_to(other, &obs);
        e.d.apply(&e.m, &a);
        assert!(e.m.dock_cycle(c, &e.d.obs()).is_empty());
    }
    }
}
