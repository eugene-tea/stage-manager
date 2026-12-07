//! An app that quits and opens again within two minutes gets its windows back into the stages
//! they were in (round relaunch-rejoin, `[stages] restore_after_relaunch`). The cases of the
//! owner's logs, 11-24 to 12-07: a chat app that restarts itself for an update (a new process,
//! a new window id, another title, its frame the same or moved by about 50 pt) and an app
//! that crashed and reopened at a quite different frame. Made-up titles.

use super::*;
use crate::engine::geometry::Rect;
use crate::engine::model::{Action, Model, ModelOptions, Observation, StageId, WindowMeta};
use crate::engine::persist::LaunchHints;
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
    // As the restore after a restart makes a part of a saved stage on the Desktop where its
    // window showed, the window gets a stage there, named as its stage was; the group (the
    // editor's window) stays on its own Desktop, without it. Nothing crosses Desktops.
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
}
}
