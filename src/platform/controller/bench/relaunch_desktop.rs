//! An app opened again within two minutes whose windows lived on two Desktops (round
//! relaunch-desktop, the owner's report of 12-09: a browser with a window in a stage on each
//! of two Desktops, quit and opened again two seconds later from Desktop 1; macOS opened both
//! windows there, and the second one's stage was made again on Desktop 1).
//!
//! Alpha (the browser) with window 11 on Desktop 1 and 13 on Desktop 2, Bravo with 12 and 15;
//! both Desktops visited, the person in the browser on Desktop 1. The browser quits and is
//! opened again 2 s later: a new process opening 21 (11's title and frame) and 23 (13's) on
//! the Desktop shown, 200 ms apart. Under the Spaces engine 23 goes back to its stage on
//! Desktop 2: onto that Desktop when its stage is in front there, into its stage's Space
//! when hidden there. The launch's watch (no thread runs it on a fake desk) is played by the
//! script ([`opens_again`], `held`): with it the window waits where new windows wait and is
//! never on Desktop 1; without it (a window the watch missed) it is on screen there from its
//! first frame until it is placed.
//!
//! What each pins ([`placed`]): where the model has the window, where the window server
//! has it, the engine's own record for a hidden one, how long it was on screen on Desktop 1,
//! which window the app has as its key one (it makes the one it opened last its key), what
//! Desktop 1 shows after, and what Desktop 2 shows once the person goes there.

use super::scenarios::{A, B, D1, D2, Run, Scenario, expect, seen};
use super::*;

/// The browser's process after its relaunch.
const AGAIN: i32 = 104;

/// How the browser's window of Desktop 2 stood there when the browser quit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum There {
    /// Its stage in front on Desktop 2.
    Front,
    /// Its stage hidden on Desktop 2, Bravo's in front there.
    Hidden,
}

/// What the script does around the relaunch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shape {
    engine: EngineKind,
    there: There,
    /// The browser has no window on Desktop 1: its only one is on Desktop 2.
    only: bool,
    /// The launch's watch holds each new window before it shows.
    held: bool,
    /// The window of Desktop 2 opens first.
    second_first: bool,
    /// Mission Control was closed a moment before the windows open (the asks of round
    /// mc-desktop-move are on).
    after_mission_control: bool,
    /// macOS's "switch to a Space with open windows for the application".
    switches_spaces: bool,
}

const SHAPE: Shape = Shape { engine: EngineKind::Spaces, there: There::Front, only: false, held: true, second_first: false, after_mission_control: false, switches_spaces: true };

/// The start ([module docs](self)). The history runs on the Mac as measured.
fn browser_on_two_desktops(shape: Shape) -> Bench {
    let mut b = Bench::new(shape.engine, DEFAULTS, 1.0, 2, |d| {
        d.add_app(A, "com.example.alpha", "Alpha");
        d.add_app(B, "com.example.bravo", "Bravo");
        d.add_window(13, A, frame(3), D2);
        d.add_window(15, B, frame(5), D2);
        if !shape.only {
            d.add_window(11, A, frame(1), D1);
        }
        d.add_window(12, B, frame(2), D1);
        d.front = Some(B);
        d.switches_spaces = shape.switches_spaces;
    });
    if !shape.switches_spaces {
        b.c.set_settings(&[(crate::engine::settings::SWITCH_TO_APP_SPACE.to_string(), 0)].into_iter().collect());
    }
    b.go_to_desktop(D2, true);
    b.advance(4000);
    let in_front = if shape.there == There::Front { 13 } else { 15 };
    if b.front() != Some(vec![in_front]) {
        let stage = b.stage_of(in_front);
        b.card_click(stage);
        b.advance(4000);
    }
    b.go_to_desktop(D1, true);
    b.advance(6000);
    if !shape.only {
        // The person is in the browser on Desktop 1 when it quits.
        let stage = b.stage_of(11);
        b.card_click(stage);
        b.advance(4000);
    }
    let front = if shape.only { 12 } else { 11 };
    let start = (b.front(), b.desktop_shown(), b.space_of(13) != b.space_of(12), b.hidden().contains(&13));
    assert_eq!(start, (Some(vec![front]), D1, true, shape.there != There::Front), "the start:\n{}", b.story());
    b.log.clear();
    crate::engine::attribution::trail::clear();
    b.desk(|d| {
        d.strip.transitions = 0;
        d.calls.clear();
    });
    b
}

/// Time moves on by `ms`; how long of it window `id` was on screen on Desktop 1 (the window
/// server has it on that Desktop, listed on screen; looked at every 2 ms).
fn watching(b: &mut Bench, ms: u64, id: u32) -> u64 {
    let mut seen = 0;
    for _ in 0..ms / 2 {
        b.advance(2);
        if b.desktop_of(id) == Some(D1) && b.on_screen().contains(&id) {
            seen += 2;
        }
    }
    seen
}

/// The browser's new process launches and opens `windows` (id, frame, title) on the Desktop
/// shown, the first 400 ms after the launch, 200 ms apart. `held`: the launch's watch puts
/// each where new windows wait before it shows (`spaces/launch_watch.rs`; the Spaces engine).
/// How long window `watch` was on screen on Desktop 1 in the 3 s after.
fn opens_again(b: &mut Bench, held: bool, windows: &[(u32, Rect, &'static str)], watch: u32) -> u64 {
    b.desk(|d| d.launch(AGAIN, "com.example.alpha", "Alpha", 400.0, &[]));
    b.advance(400);
    let mut seen = 0;
    for (id, frame, title) in windows {
        b.desk(|d| {
            d.open_window(*id, AGAIN, *frame);
            if let Some(w) = d.windows.get_mut(id) {
                w.title = (*title).into();
            }
        });
        if held {
            assert!(crate::platform::spaces::engine::shared().hold_new(*id), "the launch's watch holds window {id}:\n{}", b.story());
        }
        seen += watching(b, 200, watch);
    }
    seen + watching(b, 3000, watch)
}

/// Where window `id` is: the model's Desktop for it and whether it counts it hidden, the
/// window server's Desktop (none for one in a stage Space), and for a hidden one the Desktop
/// the engine hid it from.
fn placed(b: &mut Bench, id: u32) -> String {
    let name = |d: Option<u64>| match d {
        Some(D1) => "Desktop 1",
        Some(D2) => "Desktop 2",
        Some(_) => "another",
        None => "none",
    };
    let model = b.c.model.as_ref().and_then(|m| m.space_of(WindowId(id)).and_then(|s| m.desk_of_space(s)));
    let hidden = b.hidden().contains(&id);
    let server = b.desktop_of(id);
    let home = b.c.engine.home_of(WindowId(id));
    let held = if hidden { format!(" hidden from {}", name(home)) } else { String::new() };
    format!("model {}{} server {}{held}", name(model), if hidden { " hidden" } else { "" }, name(server))
}

/// The scenario ([module docs](self)).
fn relaunched(shape: Shape, load: f64) -> Run {
    let mut b = browser_on_two_desktops(shape);
    b.desk(|d| d.load = load);
    b.quit(A);
    b.advance(if shape.after_mission_control { 500 } else { 2000 });
    if shape.after_mission_control {
        b.mission_open();
        b.advance(700);
        b.mission_close_by_key(None);
        b.advance(800);
        assert_eq!(b.c.desks_json()["moves"]["watched"].as_bool(), Some(true), "the asks before a move of ours are on:\n{}", b.story());
    }
    let (first, second) = ((21, frame(1), "Doc 11"), (23, frame(3), "Doc 13"));
    let windows: Vec<(u32, Rect, &'static str)> = match (shape.only, shape.second_first) {
        (true, _) => vec![second],
        (_, false) => vec![first, second],
        (_, true) => vec![second, first],
    };
    let seen_ms = opens_again(&mut b, shape.held, &windows, 23);
    // How long a person saw it on Desktop 1: never, a moment (the hold missed it: from its
    // first frame to its placement), or for good.
    let seen_here = match seen_ms {
        _ if b.desktop_of(23) == Some(D1) => "it stays there",
        0 => "never",
        1..=100 => "under 0.1 s",
        _ => "longer",
    };
    let key = b.desk(|d| d.apps[&AGAIN].focused.unwrap_or(0));
    let after = format!("23: {}; on screen on Desktop 1: {seen_here}; the app's key window {key}; {}; {}", placed(&mut b, 23), stages_here(&b), seen(&mut b));
    let judged = b.c.relaunch_json();
    if b.desktop_shown() != D2 {
        b.go_to_desktop(D2, true);
    }
    b.advance(5000);
    let mut there = format!("23: {}; {}", placed(&mut b, 23), seen(&mut b));
    if b.hidden().contains(&23) && b.space_of(23) == b.space_shown() {
        // Hidden in its stage there: its card brings it, on Desktop 2.
        let stage = b.stage_of(23);
        b.card_click(stage);
        b.advance(4000);
        there = format!("{there}; its card clicked: 23: {}; front {:?} desktop {}", placed(&mut b, 23), b.front().unwrap_or_default(), b.desktop_shown());
    }
    let moves = format!("moved {} missed {} went {}", judged["crossed"], judged["missed"], judged["went"]);
    Run::of(&b, format!("after: {after}; {moves}; on Desktop 2: {there}"))
}

/// The stages of the Desktop shown.
fn stages_here(b: &Bench) -> String {
    format!("stages {:?}", b.stages())
}

fn front_there(load: f64) -> Run {
    relaunched(SHAPE, load)
}

fn hidden_there(load: f64) -> Run {
    relaunched(Shape { there: There::Hidden, ..SHAPE }, load)
}

fn front_there_missed(load: f64) -> Run {
    relaunched(Shape { held: false, ..SHAPE }, load)
}

fn hidden_there_missed(load: f64) -> Run {
    relaunched(Shape { there: There::Hidden, held: false, ..SHAPE }, load)
}

fn hidden_there_second_first(load: f64) -> Run {
    relaunched(Shape { there: There::Hidden, second_first: true, ..SHAPE }, load)
}

fn hidden_there_missed_after_mission_control(load: f64) -> Run {
    relaunched(Shape { there: There::Hidden, held: false, after_mission_control: true, ..SHAPE }, load)
}

fn front_there_missed_after_mission_control(load: f64) -> Run {
    relaunched(Shape { held: false, after_mission_control: true, ..SHAPE }, load)
}

fn only_window_there(load: f64) -> Run {
    relaunched(Shape { there: There::Hidden, only: true, ..SHAPE }, load)
}

fn only_window_in_front_there(load: f64) -> Run {
    relaunched(Shape { only: true, ..SHAPE }, load)
}

fn only_window_there_missed(load: f64) -> Run {
    relaunched(Shape { there: There::Hidden, only: true, held: false, ..SHAPE }, load)
}

fn only_window_there_setting_off(load: f64) -> Run {
    relaunched(Shape { there: There::Hidden, only: true, switches_spaces: false, ..SHAPE }, load)
}

fn only_window_in_front_there_setting_off(load: f64) -> Run {
    relaunched(Shape { only: true, switches_spaces: false, ..SHAPE }, load)
}

fn front_there_corner(load: f64) -> Run {
    relaunched(Shape { engine: EngineKind::Corner, held: false, ..SHAPE }, load)
}

fn only_window_there_corner(load: f64) -> Run {
    relaunched(Shape { engine: EngineKind::Corner, there: There::Hidden, only: true, held: false, ..SHAPE }, load)
}

/// Every scenario here, for the load table.
pub(super) const ALL: &[Scenario] = &[
    ("an app opened again, a window of it in front on Desktop 2 (Spaces)", "round relaunch-desktop, 12-09", front_there),
    ("the same, its window hidden in a stage of Desktop 2 (Spaces)", "round relaunch-desktop, 12-09", hidden_there),
    ("an app opened again, a window of it in front on Desktop 2, the launch's watch missing it (Spaces)", "round relaunch-desktop, 12-09", front_there_missed),
    ("the same, its window hidden in a stage of Desktop 2 (Spaces)", "round relaunch-desktop, 12-09", hidden_there_missed),
    ("an app opened again, its window of Desktop 2 opening first (Spaces)", "engine/relaunch.rs, SETTLE", hidden_there_second_first),
    ("an app opened again right after Mission Control closed, its window hidden on Desktop 2 (Spaces)", "controller/desk_moves.rs, relaunch_moving", hidden_there_missed_after_mission_control),
    ("the same, its window in front on Desktop 2 (Spaces)", "controller/desk_moves.rs, relaunch_moving", front_there_missed_after_mission_control),
    ("an app opened again whose only window is hidden on Desktop 2 (Spaces)", "engine/relaunch.rs, judge", only_window_there),
    ("the same, the launch's watch missing it (Spaces)", "engine/relaunch.rs, judge", only_window_there_missed),
    ("the same, \"switch to a Space with open windows\" off (Spaces)", "engine/relaunch.rs, judge", only_window_there_setting_off),
    ("an app opened again whose only window is in front on Desktop 2 (Spaces)", "engine/relaunch.rs, judge", only_window_in_front_there),
    ("the same, \"switch to a Space with open windows\" off (Spaces)", "engine/relaunch.rs, judge", only_window_in_front_there_setting_off),
    ("an app opened again, a window of it on Desktop 2 (Corner)", "WindowEngine::crosses_desktops", front_there_corner),
    ("an app opened again whose only window is on Desktop 2 (Corner)", "WindowEngine::crosses_desktops", only_window_there_corner),
];

/// The 12-09 shape as it ends: 21 in its stage on Desktop 1, in front, and the app's key
/// window (the app made 23, opened last, its key one: the keyboard was given to 21); 23 back
/// on Desktop 2 (`at`: where the model and the window server have it), on screen on
/// Desktop 1 for `seen`; one move across Desktops, none missed, macOS taken nowhere; on
/// Desktop 2, `there`.
fn back(at: &str, seen: &str, there: &str) -> String {
    format!(
        "after: 23: {at}; on screen on Desktop 1: {seen}; the app's key window 21; stages [[12], [21]]; front [21] shows [21] desktop 1 app 104 switches 2 slides 0; moved 1 missed 0 went 0; on Desktop 2: 23: {at}; {there}"
    )
}

/// 23's stage in front on Desktop 2: the window on that Desktop, and shown there.
const ON_IT: &str = "model Desktop 2 server Desktop 2";
const SHOWN_THERE: &str = "front [23] shows [23] desktop 2 app 104 switches 2 slides 1";
/// 23's stage hidden on Desktop 2: the window in that stage's Space, hidden from Desktop 2;
/// its card there brings it onto Desktop 2.
const IN_ITS_STAGE: &str = "model Desktop 2 hidden server none hidden from Desktop 2";
const CARD_THERE: &str =
    "front [15] shows [15] desktop 2 app 102 switches 2 slides 1; its card clicked: 23: model Desktop 2 server Desktop 2; front [23] desktop 2";

#[test]
fn each_window_of_an_app_opened_again_goes_back_to_its_stage_on_its_own_desktop() {
    // Before the round (and still under the Corner engine): 23's stage made again on
    // Desktop 1, in front there; Desktop 2 kept nothing of it.
    let front = back(ON_IT, "never", SHOWN_THERE);
    expect(front_there, [&front, &front, &front]);
    let hidden = back(IN_ITS_STAGE, "never", CARD_THERE);
    expect(hidden_there, [&hidden, &hidden, &hidden]);
    // Its window of Desktop 2 opening first: the launch waits for the one expected here, and
    // the person stays.
    expect(hidden_there_second_first, [&hidden, &hidden, &hidden]);
}

#[test]
fn a_window_the_launchs_watch_missed_is_on_desktop_1_for_a_moment_only() {
    // TIME DECIDES (the fast tick's look, and after Mission Control its settle): on screen
    // on Desktop 1 from its first frame to its placement, 0 to 94 ms across these runs.
    let front = |seen| back(ON_IT, seen, SHOWN_THERE);
    let hidden = |seen| back(IN_ITS_STAGE, seen, CARD_THERE);
    expect(front_there_missed, [front("under 0.1 s"), front("under 0.1 s"), front("never")]);
    expect(hidden_there_missed, [hidden("under 0.1 s"), hidden("under 0.1 s"), hidden("never")]);
}

#[test]
fn a_move_of_ours_is_not_taken_for_the_users_right_after_mission_control() {
    // The asks of round mc-desktop-move are on (Mission Control closed 1.2 s before the
    // windows open) and the window is on Desktop 1 by the window server's word when its hide
    // is due. Without `Controller::relaunch_moving` the hide was refused as a move of the
    // user's and the model followed the window to Desktop 1: stages [[12], [21, 23]] at
    // every load.
    let hidden = |seen| back(IN_ITS_STAGE, seen, CARD_THERE);
    expect(hidden_there_missed_after_mission_control, [hidden("under 0.1 s"), hidden("never"), hidden("never")]);
    let front = |seen| back(ON_IT, seen, SHOWN_THERE);
    expect(front_there_missed_after_mission_control, [front("under 0.1 s"), front("under 0.1 s"), front("never")]);
}

#[test]
fn an_app_with_no_window_here_takes_macos_to_its_desktop_under_macoss_own_setting() {
    // The setting on: macOS goes to Desktop 2, the app's stage in front there.
    let went = |seen: &str| {
        let there = "23: model Desktop 2 server Desktop 2; front [23] shows [23] desktop 2 app 104 switches 0 slides 1";
        format!("after: 23: model Desktop 2 server Desktop 2; on screen on Desktop 1: {seen}; the app's key window 23; stages [[15], [23]]; front [23] shows [23] desktop 2 app 104 switches 0 slides 1; moved 1 missed 0 went 1; on Desktop 2: {there}")
    };
    expect(only_window_there, [went("never"), went("never"), went("never")]);
    expect(only_window_in_front_there, [went("never"), went("never"), went("never")]);
    expect(only_window_there_missed, [went("under 0.1 s"), went("under 0.1 s"), went("under 0.1 s")]);
    // Off: the person stays, the app in front with no window here; the window is on Desktop 2.
    let stayed = |at: &str, there: &str| {
        format!("after: 23: {at}; on screen on Desktop 1: never; the app's key window 23; stages [[12]]; front [12] shows [12] desktop 1 app 104 switches 0 slides 0; moved 1 missed 0 went 0; on Desktop 2: 23: {at}; {there}")
    };
    let hidden = stayed(IN_ITS_STAGE, "front [15] shows [15] desktop 2 app 102 switches 0 slides 1; its card clicked: 23: model Desktop 2 server Desktop 2; front [23] desktop 2");
    expect(only_window_there_setting_off, [&hidden, &hidden, &hidden]);
    let front = stayed(ON_IT, "front [23] shows [23] desktop 2 app 104 switches 0 slides 1");
    expect(only_window_in_front_there_setting_off, [&front, &front, &front]);
}

#[test]
fn the_corner_engine_keeps_the_window_where_it_opened() {
    // No public call moves a window to another Desktop: as before the round.
    let two = "after: 23: model Desktop 1 server Desktop 1; on screen on Desktop 1: it stays there; the app's key window 23; stages [[12], [21], [23]]; front [23] shows [23] desktop 1 app 104 switches 2 slides 0; moved 0 missed 0 went 0; on Desktop 2: 23: model Desktop 1 server Desktop 1; front [15] shows [15] desktop 2 app 102 switches 2 slides 1";
    expect(front_there_corner, [two, two, two]);
    let only = "after: 23: model Desktop 1 server Desktop 1; on screen on Desktop 1: it stays there; the app's key window 23; stages [[12], [23]]; front [23] shows [23] desktop 1 app 104 switches 1 slides 0; moved 0 missed 0 went 0; on Desktop 2: 23: model Desktop 1 server Desktop 1; front [15] shows [15] desktop 2 app 102 switches 1 slides 1";
    expect(only_window_there_corner, [only, only, only]);
}
