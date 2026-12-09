//! An app that quits and opens again within two minutes gets its windows back into the stages
//! they were in (round relaunch-rejoin, `[stages] restore_after_relaunch`). The cases of the
//! owner's logs, 11-24 to 12-07: a chat app that restarts itself for an update (a new process,
//! a new window id, another title, its frame the same or moved by about 50 pt) and an app
//! that crashed and reopened at a quite different frame. Made-up titles.

use super::*;
use crate::engine::geometry::Rect;
use crate::engine::model::{Action, Model, ModelOptions, Observation, StageId, WindowMeta};
use crate::engine::persist::LaunchHints;
use crate::engine::relaunch::{Verdict, judge};
use crate::engine::restore::QUIT_KEEP;
use crate::engine::rules::{Decision, RuleAction};
use crate::engine::settings::{AppWindows, NativeSettings};
use crate::engine::testkit::*;

const EDITOR: &str = "com.example.editor";
const CHAT: &str = "com.example.chat";
const BROWSER: &str = "com.example.browser";

const F_PLAN: Rect = Rect::new(100.0, 80.0, 600.0, 400.0);
const F_TEAM: Rect = Rect::new(720.0, 100.0, 600.0, 500.0);
const F_RANDOM: Rect = Rect::new(400.0, 160.0, 640.0, 420.0);
const F_RECIPES: Rect = Rect::new(250.0, 150.0, 900.0, 600.0);

/// When the chat app quits (Unix seconds).
const T: u64 = 1_765_000_000;

/// The chat app's process after its relaunch.
const NEW_PID: i32 = 25;

fn win(id: u32, pid: i32, bundle: &str, title: &str, frame: Rect) -> WindowMeta {
    WindowMeta { title: title.into(), frame, ..meta(id, pid, bundle) }
}

fn add(m: &mut Model, x: WindowMeta) -> Vec<Action> {
    m.add_window(x, &Decision::default(), &Observation::default())
}

fn add_with(m: &mut Model, x: WindowMeta, decision: Decision) -> Vec<Action> {
    m.add_window(x, &decision, &Observation::default())
}

fn with(action: RuleAction) -> Decision {
    Decision { action, ..Decision::default() }
}

/// The app of the windows `ids` quits at `at`: each read as it goes, then kept.
fn quit_app(m: &mut Model, ids: &[u32], at: u64) {
    let mut closing = Vec::new();
    for &id in ids {
        if let Some(c) = m.closing(w(id)) {
            closing.push(c);
        }
        m.remove_window(w(id));
    }
    m.keep_quit(closing, at);
}

/// The editor's window and the chat app's in one stage, in front (the group); the browser in
/// a stage of its own. Returns the model, the group's stage and the browser's.
fn group() -> (Model, StageId, StageId) {
    let mut m = model();
    add(&mut m, win(11, 10, EDITOR, "Plan.txt", F_PLAN));
    let g = m.stage_of(w(11)).expect("the editor's stage");
    add_with(&mut m, win(21, 20, CHAT, "Team", F_TEAM), with(RuleAction::Current));
    add(&mut m, win(31, 30, BROWSER, "Recipes — Example Browser", F_RECIPES));
    let b = m.stage_of(w(31)).expect("the browser's stage");
    m.switch_to(g, &Observation::default());
    assert_eq!(m.stage_of(w(21)), Some(g), "the chat window joined the editor's stage");
    assert_eq!(m.main_active_stage(), Some(g));
    (m, g, b)
}

/// True when `actions` switch stages: a window of another stage hidden.
fn hides(actions: &[Action], id: u32) -> bool {
    actions.iter().any(|a| matches!(a, Action::Hide { id: x } if *x == w(id)))
}

both_engines! {
#[test]
fn the_apps_only_window_rejoins_its_group_whatever_its_title_and_frame() {
    // A chat app restarting itself for an update: 2 s later, a new process, a new window id,
    // the title it has at launch, its frame moved by about 50 pt.
    let (mut m, g, _) = group();
    let stages = m.stages().len();
    quit_app(&mut m, &[21], T);
    m.prune_quit(T + 2);
    let moved = Rect { x: F_TEAM.x - 50.0, y: F_TEAM.y + 40.0, ..F_TEAM };
    let actions = add(&mut m, win(22, NEW_PID, CHAT, "Example Chat", moved));
    assert_eq!(m.stage_of(w(22)), Some(g), "back in the group");
    assert_eq!(m.stages().len(), stages, "no stage of its own");
    assert_eq!(m.main_active_stage(), Some(g), "the group stays in front: nothing switches");
    assert!(!hides(&actions, 11), "the editor's window stays shown");
    assert_eq!(m.window(w(22)).map(|x| x.restore), Some(moved), "the frame its app gave it");
    assert!(m.quit_windows().is_empty(), "the entry is used");

    // The crash: opened again 6 s later at a quite different frame (near the whole screen).
    let (mut m, g, _) = group();
    quit_app(&mut m, &[21], T);
    m.prune_quit(T + 6);
    let big = Rect::new(10.0, 30.0, 1400.0, 780.0);
    add(&mut m, win(22, NEW_PID, CHAT, "Team", big));
    assert_eq!(m.stage_of(w(22)), Some(g));
    assert_eq!(m.window(w(22)).map(|x| x.restore.size()), Some(big.size()), "its own size, not the saved one");
}

#[test]
fn the_group_not_in_front_comes_in_front_with_one_switch() {
    // The relaunched app is activated: its stage comes in front as an app's does, once.
    let (mut m, g, b) = group();
    m.switch_to(b, &Observation::default());
    let stages = m.stages().len();
    quit_app(&mut m, &[21], T);
    m.prune_quit(T + 3);
    let actions = add(&mut m, win(22, NEW_PID, CHAT, "Example Chat", F_TEAM));
    assert_eq!(m.stage_of(w(22)), Some(g));
    assert_eq!(m.main_active_stage(), Some(g), "the group in front");
    assert_eq!(m.stages().len(), stages, "no stage made on the way");
    assert!(hides(&actions, 31), "the browser's stage left");
    assert!(!hides(&actions, 22) && !hides(&actions, 11), "the group shown");
}

#[test]
fn a_stage_that_went_with_the_app_is_made_again_with_its_name_and_number() {
    // The chat app alone in its stage "Chat" (between the editor's and the browser's): the
    // stage went with its window; it is made again, named, in its place, and in front.
    let mut m = model();
    add(&mut m, win(11, 10, EDITOR, "Plan.txt", F_PLAN));
    let e = m.stage_of(w(11)).expect("the editor's stage");
    add_with(&mut m, win(21, 20, CHAT, "Team", F_TEAM), with(RuleAction::Stage("Chat".into())));
    add(&mut m, win(31, 30, BROWSER, "Recipes — Example Browser", F_RECIPES));
    let b = m.stage_of(w(31)).expect("the browser's stage");
    m.switch_to(e, &Observation::default());
    let before: Vec<Option<String>> = m.stages().iter().map(|s| s.name.clone()).collect();
    assert_eq!(before, [None, Some("Chat".to_string()), None]);
    quit_app(&mut m, &[21], T);
    assert_eq!(m.stages().len(), 2, "the stage went with its window, as Apple's");
    m.prune_quit(T + 1);
    add(&mut m, win(22, NEW_PID, CHAT, "Example Chat", F_RANDOM));
    let chat = m.stage_of(w(22)).expect("managed");
    assert_ne!(chat, e);
    assert_ne!(chat, b);
    let after: Vec<(Option<String>, Vec<WindowId>)> = m.stages().iter().map(|s| (s.name.clone(), s.windows.clone())).collect();
    assert_eq!(after, [(None, vec![w(11)]), (Some("Chat".to_string()), vec![w(22)]), (None, vec![w(31)])], "its number and name kept");
    assert_eq!(m.main_active_stage(), Some(chat), "in front, as the app's stage comes in front");
}

#[test]
fn a_stage_made_again_out_of_front_takes_its_card_slot_back() {
    // The only case where it stays out of front in a session: the window was on screen at
    // our launch (no one's action). Its card goes back to the slot it had.
    let mut m = model();
    add(&mut m, win(11, 10, EDITOR, "Plan.txt", F_PLAN));
    let e = m.stage_of(w(11)).expect("the editor's stage");
    add_with(&mut m, win(21, 20, CHAT, "Team", F_TEAM), with(RuleAction::Stage("Chat".into())));
    add(&mut m, win(31, 30, BROWSER, "Recipes — Example Browser", F_RECIPES));
    m.switch_to(e, &Observation::default());
    let chat_slot = m.strip().iter().filter(|c| !c.gap && !c.active).position(|c| c.name.as_deref() == Some("Chat"));
    assert!(chat_slot.is_some(), "its card shows");
    quit_app(&mut m, &[21], T);
    m.set_launch_listed([w(22)]);
    add(&mut m, win(22, NEW_PID, CHAT, "Example Chat", F_TEAM));
    assert_eq!(m.main_active_stage(), Some(e), "nothing switched");
    let after = m.strip().iter().filter(|c| !c.gap && !c.active).position(|c| c.name.as_deref() == Some("Chat"));
    assert_eq!(after, chat_slot, "its card where it was");
}

#[test]
fn two_windows_in_two_stages_each_go_back() {
    // The chat app's "Team" in the group, its "Random" in a stage of its own; both titles
    // held at the relaunch: each by title and frame.
    let (mut m, g, _) = group();
    add_with(&mut m, win(23, 20, CHAT, "Random", F_RANDOM), with(RuleAction::New));
    let r = m.stage_of(w(23)).expect("its stage");
    m.switch_to(g, &Observation::default());
    let names_before = m.stages().len();
    quit_app(&mut m, &[21, 23], T);
    assert_eq!(m.quit_windows().len(), 2);
    m.prune_quit(T + 2);
    add(&mut m, win(22, NEW_PID, CHAT, "Team", F_TEAM));
    assert_eq!(m.stage_of(w(22)), Some(g), "Team to the group");
    assert_eq!(m.main_active_stage(), Some(g));
    add(&mut m, win(24, NEW_PID, CHAT, "Random", F_RANDOM));
    let back = m.stage_of(w(24)).expect("managed");
    assert_ne!(back, g, "Random to its own stage, not the group");
    assert_ne!(back, r, "made again (its stage went with it)");
    assert_eq!(m.stages().len(), names_before, "as many stages as before the quit");
    assert!(m.quit_windows().is_empty());
}

#[test]
fn entries_the_match_cannot_tell_apart_follow_the_restores_rule() {
    // Two windows of the chat app, the same title and frame, in the group and in a stage of
    // its own: the relaunched window matches both alike. The restore's rule: a low match
    // goes only into the stage shown (its entry kept); else no guess, Apple's rule.
    let setup = || {
        let (mut m, g, b) = group();
        add_with(&mut m, win(23, 20, CHAT, "Team", F_TEAM), with(RuleAction::New));
        m.switch_to(g, &Observation::default());
        quit_app(&mut m, &[21, 23], T);
        m.prune_quit(T + 2);
        (m, g, b)
    };
    let (mut m, g, _) = setup();
    add(&mut m, win(22, NEW_PID, CHAT, "Team", F_TEAM));
    assert_eq!(m.stage_of(w(22)), Some(g), "into the stage shown, which one of them was");
    assert_eq!(m.quit_windows().len(), 2, "a low match leaves its entry");
    // The browser's stage in front: neither is shown, nothing is guessed.
    let (mut m, g, b) = setup();
    m.switch_to(b, &Observation::default());
    let stages = m.stages().len();
    add(&mut m, win(22, NEW_PID, CHAT, "Team", F_TEAM));
    let s = m.stage_of(w(22)).expect("managed");
    assert!(s != g && s != b, "a stage of its own (Apple's)");
    assert_eq!(m.stages().len(), stages + 1);
}

#[test]
fn an_entry_is_used_once() {
    // One window at a time ("Show windows from an application: One at a Time"): Apple's rule
    // gives each new window a stage of its own, so a second window shows whether the entry
    // still counted.
    let settings = NativeSettings { app_windows: AppWindows::OneAtATime, ..NativeSettings::default() };
    let mut m = model_with(ModelOptions { settings, ..ModelOptions::default() });
    add(&mut m, win(11, 10, EDITOR, "Plan.txt", F_PLAN));
    let g = m.stage_of(w(11)).expect("the editor's stage");
    add_with(&mut m, win(21, 20, CHAT, "Team", F_TEAM), with(RuleAction::Current));
    quit_app(&mut m, &[21], T);
    m.prune_quit(T + 2);
    add(&mut m, win(22, NEW_PID, CHAT, "Team", F_TEAM));
    assert_eq!(m.stage_of(w(22)), Some(g), "the first window takes the entry");
    // The browser opens (its stage in front), then the chat app's second window, which the
    // entry would send back to the group.
    add(&mut m, win(31, 30, BROWSER, "Recipes — Example Browser", F_RECIPES));
    assert_ne!(m.main_active_stage(), Some(g));
    add(&mut m, win(26, NEW_PID, CHAT, "Team", F_TEAM));
    let s = m.stage_of(w(26)).expect("managed");
    assert_ne!(s, g, "the second goes by the usual rules: a stage of its own");
}

#[test]
fn after_two_minutes_nothing_rejoins() {
    let (mut m, g, _) = group();
    let stages = m.stages().len();
    quit_app(&mut m, &[21], T);
    m.prune_quit(T + QUIT_KEEP.as_secs());
    assert_eq!(m.quit_windows().len(), 1, "two minutes: kept");
    m.prune_quit(T + QUIT_KEEP.as_secs() + 1);
    add(&mut m, win(22, NEW_PID, CHAT, "Team", F_TEAM));
    let s = m.stage_of(w(22)).expect("managed");
    assert_ne!(s, g, "a stage of its own, as any newly opened app");
    assert_eq!(m.stages().len(), stages + 1);
    assert_eq!(m.main_active_stage(), Some(s));
}

#[test]
fn the_key_off_is_apples_rule_as_before() {
    let (mut m, g, _) = group();
    m.set_restore_after_relaunch(false);
    let stages = m.stages().len();
    quit_app(&mut m, &[21], T);
    m.prune_quit(T + 2);
    add(&mut m, win(22, NEW_PID, CHAT, "Team", F_TEAM));
    let s = m.stage_of(w(22)).expect("managed");
    assert_ne!(s, g, "a stage of its own");
    assert_eq!(m.stages().len(), stages + 1);
    assert_eq!(m.main_active_stage(), Some(s), "switched there, Apple's");
    assert!(m.quit_windows().is_empty(), "its entries went as its app showed a window");
    assert!(!ModelOptions::default().relaunch_fresh && model().rejoins_after_relaunch(), "on by default");
}

#[test]
fn shift_and_a_rule_win_over_the_memory_and_the_join_key_does_not() {
    let relaunched = |b_in_front: bool| {
        let (mut m, g, b) = group();
        if b_in_front {
            m.switch_to(b, &Observation::default());
        }
        quit_app(&mut m, &[21], T);
        m.prune_quit(T + 2);
        (m, g, b)
    };
    let team = || win(22, NEW_PID, CHAT, "Team", F_TEAM);
    // Shift held, `[stages] new_apps_join_current` off: the window joins the stage in front.
    let (mut m, _, b) = relaunched(true);
    let (shifted, _) = Decision::default().for_new_window(true, false, true);
    add_with(&mut m, team(), shifted);
    assert_eq!(m.stage_of(w(22)), Some(b), "here, as Shift asked");
    assert_eq!(m.quit_windows().len(), 1, "the memory not used");
    // Shift held with the key on: a stage of its own.
    let (mut m, g, b) = relaunched(true);
    let (own, _) = Decision::default().for_new_window(true, true, true);
    add_with(&mut m, team(), own);
    let s = m.stage_of(w(22)).expect("managed");
    assert!(s != g && s != b, "a stage of its own, as Shift asked");
    // A rule's own action.
    let (mut m, g, _) = relaunched(false);
    add_with(&mut m, team(), with(RuleAction::Stage("Talk".into())));
    assert_ne!(m.stage_of(w(22)), Some(g), "the rule's stage");
    let (mut m, g, _) = relaunched(false);
    add_with(&mut m, team(), with(RuleAction::New));
    assert_ne!(m.stage_of(w(22)), Some(g), "the rule's new stage");
    // `[stages] new_apps_join_current`: the app is back, not new; the memory wins.
    let (mut m, g, _) = relaunched(true);
    let (joins, _) = Decision::default().for_new_window(true, true, false);
    assert!(joins.new_app_joins_current);
    add_with(&mut m, team(), joins);
    assert_eq!(m.stage_of(w(22)), Some(g), "back in the group, not the stage in front");
    assert_eq!(m.main_active_stage(), Some(g));
}

#[test]
fn a_non_standard_window_takes_no_entry() {
    let (mut m, g, _) = group();
    quit_app(&mut m, &[21], T);
    m.prune_quit(T + 2);
    // A panel the app shows first (no parent known): it joins the stage in front as a child
    // does; the entry waits for the app's window.
    add(&mut m, child(27, NEW_PID, None));
    assert_eq!(m.quit_windows().len(), 1, "no entry taken");
    add(&mut m, win(22, NEW_PID, CHAT, "Example Chat", F_RANDOM));
    assert_eq!(m.stage_of(w(22)), Some(g), "the app's window takes it");
}

#[test]
fn a_window_the_user_closed_rejoins_nothing() {
    // No quit: the user closed the chat app's window, and the app opens a new one. Apple's
    // rule (a stage of its own), the closed window not kept at all.
    let (mut m, g, _) = group();
    m.remove_window(w(21));
    assert!(m.quit_windows().is_empty());
    add(&mut m, win(22, 20, CHAT, "Team", F_TEAM));
    assert_ne!(m.stage_of(w(22)), Some(g), "a stage of its own");
    // A window of the very process the quit was heard from is no relaunch either.
    let (mut m, g, _) = group();
    quit_app(&mut m, &[21], T);
    add(&mut m, win(22, 20, CHAT, "Team", F_TEAM));
    assert_ne!(m.stage_of(w(22)), Some(g), "not the app's new process");
}

#[test]
fn opened_again_on_another_desktop_its_stage_is_made_there_and_the_group_stays_behind() {
    // macOS opens the relaunched app where the user is: on another Desktop than its group's.
    // Under an engine that moves no window to a Desktop not shown (the platform never said
    // it can: the Accessibility mode), as the restore after a restart makes a part of a saved
    // stage on the Desktop where its window showed, the window gets a stage there, named as
    // its stage was; the group (the editor's window) stays on its own Desktop, without it.
    let mut m = model();
    add(&mut m, win(11, 10, EDITOR, "Plan.txt", F_PLAN));
    add_with(&mut m, win(21, 20, CHAT, "Team", F_TEAM), with(RuleAction::Current));
    let g = m.stage_of(w(11)).expect("the group");
    let home = m.current_space(MAIN);
    quit_app(&mut m, &[21], T);
    // The user goes to another Desktop (its windows: none known; the group's missing).
    m.arrive(MAIN, &[], &[w(11)], &LaunchHints::default());
    let other = m.current_space(MAIN);
    assert_ne!(other, home, "another Desktop");
    m.prune_quit(T + 2);
    add(&mut m, win(22, NEW_PID, CHAT, "Example Chat", F_TEAM));
    let s = m.stage_of(w(22)).expect("managed");
    assert_ne!(s, g, "not the group: it is on the other Desktop");
    assert_eq!(m.stage(s).map(|st| st.space), Some(other), "a stage where it showed");
    assert_eq!(m.stage(g).map(|st| st.windows.clone()), Some(vec![w(11)]), "the group without it");
    assert!(m.quit_windows().is_empty(), "its entry used: the group is lost (PLAN)");
    assert_eq!(m.take_rejoined().map(|r| (r.window, r.crossed)), Some((w(22), false)), "nothing for the engine to move");
}

#[test]
fn a_window_of_another_desktop_goes_back_to_its_stage_there_in_front_or_hidden() {
    // The 12-09 shape: the chat app's "Team" in the group on Desktop 1, its "Random" on
    // Desktop 2; quit and opened again from Desktop 1, where macOS opens both windows.
    // Random shared the stage in front on Desktop 2 with the browser's window: the stage is
    // still there, and takes it; nothing is hidden, nothing switches, nothing comes in front
    // on the Desktop shown for it.
    let (mut m, d) = two_desktops(with(RuleAction::Current));
    let there = m.stage_of(w(31)).expect("the browser's stage on Desktop 2");
    let stages = m.stages().len();
    relaunched_from_desktop_1(&mut m);
    add(&mut m, win(22, NEW_PID, CHAT, "Team", F_TEAM));
    assert_eq!(m.stage_of(w(22)), Some(d.group), "Team back in the group here");
    let actions = add(&mut m, win(24, NEW_PID, CHAT, "Random", F_RANDOM));
    assert_eq!(m.stage_of(w(24)), Some(there), "Random back in its stage on Desktop 2");
    assert_eq!(m.window(w(24)).map(|x| (x.space, x.parked, x.restore)), Some((d.two, false, F_RANDOM)), "on Desktop 2, shown there, the frame its app gave it");
    assert_eq!(m.take_rejoined(), Some(Rejoined { window: w(24), pid: NEW_PID, stage: there, space: d.two, crossed: true }), "the platform has the engine take it there");
    assert!(actions.iter().all(|a| matches!(a, Action::StateChanged)), "no hide, no frame, no focus: {actions:?}");
    assert_eq!(m.stage(there).map(|s| (s.windows.clone(), s.key)), Some((vec![w(31), w(24)], Some(w(31)))), "behind the browser's window, as at the quit; the stage's key as it was");
    assert_eq!((m.main_active_stage(), m.active_stage_in(d.two)), (Some(d.group), Some(there)), "each Desktop's front as it was");
    assert_eq!(m.stages().len(), stages, "no stage made");
    assert!(m.quit_windows().is_empty());

    // Random alone in a stage hidden on Desktop 2: the stage went with it. It is made again
    // there, in its place among the stages and in the strip, and the window is hidden in it.
    let (mut m, d) = two_desktops(with(RuleAction::New));
    let before: Vec<Vec<WindowId>> = m.stages_in(d.two).map(|s| s.windows.clone()).collect();
    assert_eq!(before, [vec![w(31)], vec![w(23)]]);
    let cards = |m: &Model| m.slots.get(&d.two).cloned().unwrap_or_default().len();
    let cards_before = cards(&m);
    relaunched_from_desktop_1(&mut m);
    assert_eq!(m.stages_in(d.two).count(), 1, "the stage went with its window");
    let actions = add(&mut m, win(24, NEW_PID, CHAT, "Random", F_RANDOM));
    let again = m.stage_of(w(24)).expect("managed");
    let after: Vec<Vec<WindowId>> = m.stages_in(d.two).map(|s| s.windows.clone()).collect();
    assert_eq!(after, [vec![w(31)], vec![w(24)]], "made again on Desktop 2, where it stood");
    assert_eq!(m.window(w(24)).map(|x| (x.space, x.parked)), Some((d.two, true)), "hidden in it");
    assert!(hides(&actions, 24) && !hides(&actions, 11) && !hides(&actions, 31), "its own hide only: {actions:?}");
    assert!(!actions.iter().any(|a| matches!(a, Action::Focus { .. } | Action::Raise { .. } | Action::SetFrame { .. })), "{actions:?}");
    assert_eq!(cards(&m), cards_before, "its card back in Desktop 2's strip");
    assert_eq!(m.take_rejoined().map(|r| (r.stage, r.space, r.crossed)), Some((again, d.two, true)));
    assert_eq!(m.main_active_stage(), Some(d.group), "nothing switched on the Desktop shown");
    assert_eq!(m.stages_in(d.one).count(), 1, "no stage made where it opened");
}

#[test]
fn a_named_stage_there_takes_it_and_a_stage_in_front_there_stays_in_front() {
    // Random in a stage named "Talk" on Desktop 2, hidden there; after the quit another
    // window is put into a stage of that name there: the relaunched window joins it.
    let (mut m, d) = two_desktops(with(RuleAction::Stage("Talk".into())));
    quit_app(&mut m, &[21, 23], T);
    go_to(&mut m, 2, &[31], &[11]);
    add_with(&mut m, win(41, 40, EDITOR, "Notes.txt", F_PLAN), with(RuleAction::Stage("Talk".into())));
    let talk = m.stage_of(w(41)).expect("the stage named again");
    go_to(&mut m, 1, &[11], &[31, 41]);
    m.prune_quit(T + 2);
    m.set_desktops_to_cross(Some([1, 2].into()));
    add(&mut m, win(24, NEW_PID, CHAT, "Random", F_RANDOM));
    assert_eq!(m.stage_of(w(24)), Some(talk), "the stage of its name on Desktop 2");
    assert_eq!(m.space_of(w(24)), Some(d.two));

    // Random alone in the stage in front on Desktop 2 when the app quit: an active stage
    // stays, empty; the window goes back into it, shown there.
    let (mut m, d) = two_desktops(with(RuleAction::New));
    go_to(&mut m, 2, &[31], &[11, 21]);
    let random = m.stage_of(w(23)).expect("its stage");
    m.switch_to(random, &Observation::default());
    go_to(&mut m, 1, &[11, 21], &[31, 23]);
    relaunched_from_desktop_1(&mut m);
    assert_eq!(m.active_stage_in(d.two), Some(random), "in front there, empty");
    let actions = add(&mut m, win(24, NEW_PID, CHAT, "Random", F_RANDOM));
    assert_eq!((m.stage_of(w(24)), m.window(w(24)).map(|x| x.parked)), (Some(random), Some(false)));
    assert!(!hides(&actions, 24));
    assert_eq!(m.stage(random).and_then(|s| s.key), Some(w(24)), "the stage's key window: none was left");
}

#[test]
fn a_desktop_listed_no_more_an_engine_unable_and_the_key_off_keep_the_window_where_it_opened() {
    let opened_here = |m: &mut Model, d: &Desktops| {
        let stages = m.stages_in(d.one).count();
        add(m, win(24, NEW_PID, CHAT, "Random", F_RANDOM));
        let s = m.stage_of(w(24)).expect("managed");
        assert_eq!(m.space_of(w(24)), Some(d.one), "on the Desktop it opened on");
        assert_eq!(m.stages_in(d.one).count(), stages + 1, "a stage made here");
        assert_eq!(m.main_active_stage(), Some(s), "in front, as an app's stage comes");
        assert_eq!(m.stages_in(d.two).count(), 1, "Desktop 2 keeps nothing of it");
        assert_eq!(m.take_rejoined().map(|r| r.crossed), Some(false));
    };
    // The window server lists Desktop 2 no more (macOS ended it).
    let (mut m, d) = two_desktops(with(RuleAction::New));
    relaunched_from_desktop_1(&mut m);
    m.set_desktops_to_cross(Some([1].into()));
    assert_eq!(m.rejoin_home(d.two, d.one), Err("the window server lists its Desktop no more"));
    opened_here(&mut m, &d);
    // The engine moves no window to a Desktop not shown (the Accessibility mode), or the
    // listing does not decide now.
    let (mut m, d) = two_desktops(with(RuleAction::New));
    relaunched_from_desktop_1(&mut m);
    m.set_desktops_to_cross(None);
    assert_eq!(m.rejoin_home(d.two, d.one), Err("the window engine takes no window to a Desktop not shown, or the window server's listing does not decide now"));
    opened_here(&mut m, &d);
    // A Desktop the model no longer has, and one it never bound.
    let (mut m, d) = two_desktops(with(RuleAction::New));
    m.set_desktops_to_cross(Some([1, 2].into()));
    assert_eq!(m.rejoin_home(SpaceId(999), d.one), Err("its Desktop is gone"));
    assert_eq!(m.rejoin_home(d.one, d.one), Ok(d.one), "the Desktop it opened on");
    assert_eq!(m.rejoin_home(d.two, d.one), Ok(d.two));
    m.unbind_space(d.two);
    assert_eq!(m.rejoin_home(d.two, d.one), Err("its Desktop is not one the window server's listing named"));
    // `[stages] restore_after_relaunch` off: nothing of it runs, Apple's rule.
    let (mut m, d) = two_desktops(with(RuleAction::New));
    m.set_restore_after_relaunch(false);
    relaunched_from_desktop_1(&mut m);
    add(&mut m, win(24, NEW_PID, CHAT, "Random", F_RANDOM));
    assert_eq!(m.space_of(w(24)), Some(d.one));
    assert_eq!(m.take_rejoined(), None, "no entry was used");
    assert!(m.quit_windows().is_empty(), "its entries went as its app showed a window");
}

#[test]
fn the_launchs_facts_say_what_is_here_what_is_expected_and_which_window_decides() {
    // Two windows going to two Desktops. Random (Desktop 2) opens first: Team is still
    // expected on the Desktop shown, and nothing of the app is here yet.
    let (mut m, d) = two_desktops(with(RuleAction::New));
    relaunched_from_desktop_1(&mut m);
    add(&mut m, win(24, NEW_PID, CHAT, "Random", F_RANDOM));
    assert_eq!(m.space_of(w(24)), Some(d.two));
    assert!(m.relaunch_expected_here(NEW_PID), "Team's entry on the Desktop shown is not taken yet");
    let facts = m.relaunch_facts(NEW_PID, Some(w(24)));
    assert_eq!((facts.here, facts.key, facts.recent, facts.switches_spaces), (false, Some(w(24)), Some(w(24)), true));
    assert_eq!(judge(facts), Verdict::Goes(w(24)), "judged now, macOS would go: so it waits for Team");
    // Team opens: here, in the group, in front. The user stays whatever the key window.
    add(&mut m, win(22, NEW_PID, CHAT, "Team", F_TEAM));
    assert_eq!(m.stage_of(w(22)), Some(d.group));
    assert!(!m.relaunch_expected_here(NEW_PID));
    assert_eq!(judge(m.relaunch_facts(NEW_PID, Some(w(24)))), Verdict::Here);

    // The app's only window lived on Desktop 2: none here, macOS goes for it under its own
    // setting; the app not saying, the stage's own key decides.
    let (mut m, d) = two_desktops(with(RuleAction::New));
    quit_app(&mut m, &[23], T);
    m.remove_window(w(21));
    m.prune_quit(T + 2);
    m.set_desktops_to_cross(Some([1, 2].into()));
    add(&mut m, win(24, NEW_PID, CHAT, "Example Chat", F_TEAM));
    assert_eq!(m.space_of(w(24)), Some(d.two), "the app's only entry, whatever its title");
    assert!(!m.relaunch_expected_here(NEW_PID));
    assert_eq!(judge(m.relaunch_facts(NEW_PID, None)), Verdict::Goes(w(24)));
    let mut off = m.clone();
    off.set_settings(NativeSettings { switch_to_app_space: false, ..NativeSettings::default() });
    assert!(matches!(judge(off.relaunch_facts(NEW_PID, Some(w(24)))), Verdict::Stays(_)), "the setting off: the user stays");
    // A window the app names that is on the Desktop shown is no key elsewhere.
    assert_eq!(m.relaunch_facts(NEW_PID, Some(w(11))).key, None);
}
}

/// The two Desktops of [`two_desktops`], and the group's stage on the first.
struct Desktops {
    one: SpaceId,
    two: SpaceId,
    group: StageId,
}

/// An arrival on Desktop `desk` (the window server's id) with windows `live` on screen and
/// `absent` gone from it.
fn go_to(m: &mut Model, desk: u64, live: &[u32], absent: &[u32]) {
    use crate::engine::model::desks::Desk;
    let live: Vec<WindowMeta> = live.iter().filter_map(|id| m.window(w(*id)).map(|x| x.meta.clone())).collect();
    let absent: Vec<WindowId> = absent.iter().map(|id| w(*id)).collect();
    m.arrive_on(MAIN, Some(&Desk { id: desk, uuid: format!("U{desk}") }), None, &live, &absent, &LaunchHints::default());
}

/// Two Desktops, each bound to the window server's (1 and 2). On the first, shown: the
/// editor's window and the chat app's "Team" in one stage, in front (the group). On the
/// second: the browser's window in the stage in front there, and the chat app's "Random",
/// placed there by `random` (`Current`: in the browser's stage; `New` or a named stage: in a
/// stage of its own, hidden there).
fn two_desktops(random: Decision) -> (Model, Desktops) {
    let mut m = model();
    go_to(&mut m, 1, &[], &[]);
    let one = m.current_space(MAIN);
    add(&mut m, win(11, 10, EDITOR, "Plan.txt", F_PLAN));
    add_with(&mut m, win(21, 20, CHAT, "Team", F_TEAM), with(RuleAction::Current));
    let group = m.stage_of(w(11)).expect("the group");
    go_to(&mut m, 2, &[], &[11, 21]);
    let two = m.current_space(MAIN);
    assert_ne!(one, two, "another Desktop");
    let browser = win(31, 30, BROWSER, "Recipes — Example Browser", F_RECIPES);
    if random.action == RuleAction::Current {
        // The browser's window in front of it in the one stage, and that stage's key.
        add_with(&mut m, win(23, 20, CHAT, "Random", F_RANDOM), random);
        add_with(&mut m, browser, with(RuleAction::Current));
    } else {
        add(&mut m, browser);
        add_with(&mut m, win(23, 20, CHAT, "Random", F_RANDOM), random);
    }
    let browser = m.stage_of(w(31)).expect("the browser's stage");
    m.switch_to(browser, &Observation::default());
    go_to(&mut m, 1, &[11, 21], &[31, 23]);
    assert_eq!((m.current_space(MAIN), m.desk_of_space(one), m.desk_of_space(two)), (one, Some(1), Some(2)), "each Desktop bound");
    assert_eq!((m.space_of(w(21)), m.space_of(w(23))), (Some(one), Some(two)));
    (m, Desktops { one, two, group })
}

/// The chat app quits and is opened again 2 s later from Desktop 1, under an engine that can
/// take a window to a Desktop not shown, both Desktops listed.
fn relaunched_from_desktop_1(m: &mut Model) {
    quit_app(m, &[21, 23], T);
    m.prune_quit(T + 2);
    m.set_desktops_to_cross(Some([1, 2].into()));
}
