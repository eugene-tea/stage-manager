//! A window dragged to another Desktop in Mission Control (round mc-desktop-move, the owner's
//! report of 12-09: "I move one window to Desktop 2, but it still comes back to Desktop 1").
//!
//! A browser with two windows, each in a stage of its own on Desktop 1, one stage in front,
//! the other hidden; Bravo's windows in a hidden stage there and on Desktop 2. Mission
//! Control opened by its key, one of the browser's windows dragged onto Desktop 2 in its
//! bar, Mission Control closed by its key staying on Desktop 1. Two shapes: the hidden stage's window (put home for Mission Control
//! under the Spaces engine: lent), and the window in front. Each followed 0.5 s after the
//! close by a card click on the stage the window was in (or, for the window in front, on
//! the browser's other stage: the first case of the report), a Dock click on the browser
//! (macOS focuses the window and goes to its Desktop), or nothing for 3 s; then Desktop 2
//! visited when it does not show. Under both engines; the window server tells Mission
//! Control's close (1508) as on the Mac of the report, and two runs without it.
//!
//! What each pins ([`moved`]): where the window server has the window at the end, where the
//! model has it, whether a stage of Desktop 1 still holds it, whether anything of ours moved
//! it off Desktop 2 after the drop, and whether a lend of it is still open.

use super::scenarios::{A, B, D1, D2, Run, Scenario, expect, seen};
use super::*;

/// Alpha (the browser) with two windows, 11 and 17, each in a stage of its own on Desktop 1,
/// 11's in front; Bravo's window 12 in a hidden stage there, its window 15 on Desktop 2. The
/// history runs on the Mac as measured; the load is the incident's.
fn browser_in_two_stages(engine: EngineKind, load: f64, notices: bool) -> Bench {
    let mut b = Bench::new(engine, DEFAULTS, 1.0, 2, |d| {
        d.server_notices = notices;
        d.add_app(A, "com.example.alpha", "Alpha");
        d.add_app(B, "com.example.bravo", "Bravo");
        d.add_window(15, B, frame(5), D2);
        d.add_window(17, A, frame(7), D1);
        d.add_window(11, A, frame(1), D1);
        d.add_window(12, B, frame(2), D1);
        d.front = Some(B);
    });
    let alpha = b.stage_of(11);
    b.desk(|d| d.post(0.0, Notice::Strip(StripEvent::WindowToNewCard { stage: alpha, window: 17, before: None })));
    b.advance(3000);
    let first = b.stage_of(11);
    assert_ne!(first, b.stage_of(17), "the browser's two windows in two stages:\n{}", b.story());
    b.card_click(first);
    b.advance(4000);
    let start = (b.front(), b.front_app(), b.desktop_shown(), b.hidden().contains(&17));
    assert_eq!(start, (Some(vec![11]), Some(A), D1, true), "the start:\n{}", b.story());
    b.log.clear();
    crate::engine::attribution::trail::clear();
    b.desk(|d| {
        d.strip.transitions = 0;
        d.calls.clear();
        d.load = load;
    });
    b
}

/// Which of the browser's windows is dragged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dragged {
    /// 17, the hidden stage's (put home for Mission Control under the Spaces engine).
    Hidden,
    /// 11, the stage in front's.
    Front,
}

/// What the person does 0.5 s after Mission Control's close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Then {
    /// A click on the card of the stage the window was in (gone with it, or not).
    Card,
    /// A click on the card of the browser's other stage.
    OtherCard,
    /// A click on the browser's Dock item.
    Dock,
    /// Nothing for 3 s.
    Nothing,
}

/// The facts pinned: the window server's Desktop for window `id` (its own, or the one of the
/// stage Space it is hidden in), the model's (the Desktop its Space is bound to), whether
/// Desktop 1's Space holds it in the model, whether a move of ours put it on Desktop 1 or
/// into a stage Space of Desktop 1 after the drop (`calls_from`: the calls before it),
/// whether it is still lent (the engine's, or out for Mission Control), and whether it is at
/// its own frame (`own`: the one it had before Mission Control) or elsewhere (a park's).
fn moved(b: &mut Bench, id: u32, own: Rect, calls_from: usize) -> String {
    let server = b.desk(|d| d.windows[&id].spaces.iter().find_map(|s| d.desktop_for_space(*s)));
    let (model, on_d1) = b.c.model.as_ref().map_or((None, false), |m| {
        let space = m.space_of(WindowId(id));
        (space.and_then(|s| m.desk_of_space(s)), space.is_some() && space == m.space_of_desk(D1))
    });
    let calls = b.calls();
    let pulled = b.desk(|d| {
        calls[calls_from.min(calls.len())..].iter().any(|c| match c {
            Call::IntoSpace(sid, ids) => ids.contains(&id) && d.desktop_for_space(*sid) != Some(D2),
            _ => false,
        })
    });
    let lent = b.c.engine.lent(WindowId(id)) || b.c.mission_out(WindowId(id));
    let at = if b.desk(|d| d.windows[&id].frame) == own { "its own" } else { "another" };
    let name = |d: Option<u64>| match d {
        Some(D1) => "Desktop 1",
        Some(D2) => "Desktop 2",
        Some(_) => "another",
        None => "none",
    };
    format!("server {} model {} in Desktop 1's stages {on_d1} pulled back {pulled} lent {lent} frame {at}", name(server), name(model))
}

/// The scenario ([module docs](self)).
fn dragged_in_mission_control(engine: EngineKind, load: f64, dragged: Dragged, then: Then) -> Run {
    dragged_told(engine, load, dragged, then, true)
}

/// [`dragged_in_mission_control`]; `notices`: the window server tells Mission Control's open
/// and close (1508, as on the Mac of the report); without, its close is seen at a look.
fn dragged_told(engine: EngineKind, load: f64, dragged: Dragged, then: Then, notices: bool) -> Run {
    let mut b = browser_in_two_stages(engine, load, notices);
    let id = match dragged {
        Dragged::Hidden => 17,
        Dragged::Front => 11,
    };
    let stage = b.stage_of(id);
    let own = b.model_frame(id).expect("the window's frame");
    let other = b.stage_of(if id == 17 { 11 } else { 17 });
    b.mission_open();
    b.advance(1500);
    let calls_from = b.calls().len();
    b.mission_drag_to_desktop(id, D2);
    b.advance(500);
    b.mission_close_by_key(None);
    b.advance(500);
    match then {
        Then::Card => b.card_click(stage),
        Then::OtherCard => b.card_click(other),
        Then::Dock => b.dock_click(A, 80),
        Then::Nothing => {}
    }
    b.advance(3000);
    let after = format!("{}; {}", moved(&mut b, id, own, calls_from), seen(&mut b));
    if b.desktop_shown() != D2 {
        b.go_to_desktop(D2, true);
    }
    b.advance(4000);
    let shown = b.on_screen().contains(&id);
    let out = format!("after: {after}; on Desktop 2: {} shows it {shown}", moved(&mut b, id, own, calls_from));
    Run::of(&b, out)
}

fn hidden_then_card(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Spaces, load, Dragged::Hidden, Then::Card)
}

fn hidden_then_dock(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Spaces, load, Dragged::Hidden, Then::Dock)
}

fn hidden_then_nothing(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Spaces, load, Dragged::Hidden, Then::Nothing)
}

fn front_then_card(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Spaces, load, Dragged::Front, Then::Card)
}

fn front_then_other_card(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Spaces, load, Dragged::Front, Then::OtherCard)
}

fn hidden_then_card_no_notices(load: f64) -> Run {
    dragged_told(EngineKind::Spaces, load, Dragged::Hidden, Then::Card, false)
}

fn front_then_other_card_no_notices(load: f64) -> Run {
    dragged_told(EngineKind::Spaces, load, Dragged::Front, Then::OtherCard, false)
}

fn front_then_other_card_corner(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Corner, load, Dragged::Front, Then::OtherCard)
}

fn front_then_dock(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Spaces, load, Dragged::Front, Then::Dock)
}

fn front_then_nothing(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Spaces, load, Dragged::Front, Then::Nothing)
}

fn hidden_then_card_corner(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Corner, load, Dragged::Hidden, Then::Card)
}

fn hidden_then_dock_corner(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Corner, load, Dragged::Hidden, Then::Dock)
}

fn hidden_then_nothing_corner(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Corner, load, Dragged::Hidden, Then::Nothing)
}

fn front_then_card_corner(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Corner, load, Dragged::Front, Then::Card)
}

fn front_then_dock_corner(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Corner, load, Dragged::Front, Then::Dock)
}

fn front_then_nothing_corner(load: f64) -> Run {
    dragged_in_mission_control(EngineKind::Corner, load, Dragged::Front, Then::Nothing)
}

/// What a person sees after: the window on Desktop 2 at its own frame, followed by the
/// model, out of Desktop 1's stages, never moved back by us, its lend over; on Desktop 2 it
/// shows. `then` is what Desktop 1 shows after the person's action.
fn kept(then: &str) -> String {
    let fine = "pulled back false lent false frame its own";
    format!("after: server Desktop 2 model none in Desktop 1's stages false {fine}; {then}; on Desktop 2: server Desktop 2 model Desktop 2 in Desktop 1's stages false {fine} shows it true")
}

/// The same when the person's action went to Desktop 2 (a Dock click on the app): the window
/// there, in front.
fn went(then: &str) -> String {
    let fine = "pulled back false lent false frame its own";
    format!("after: server Desktop 2 model Desktop 2 in Desktop 1's stages false {fine}; {then}; on Desktop 2: server Desktop 2 model Desktop 2 in Desktop 1's stages false {fine} shows it true")
}

#[test]
fn a_hidden_stages_window_dragged_to_another_desktop_stays_there() {
    // Before the round (Spaces): left there by a card click and a Dock click on the bench,
    // taken back to Desktop 1 with nothing done at load 10 (the take back after PICK_WAIT
    // came before the Space check's look).
    let stays = kept("front [11] shows [11] desktop 1 app 101 switches 0 slides 0");
    let there = went("front [17] shows [17] desktop 2 app 101 switches 0 slides 1");
    for engine_runs in [[hidden_then_card, hidden_then_nothing], [hidden_then_card_corner, hidden_then_nothing_corner]] {
        for run in engine_runs {
            expect(run, [&stays, &stays, &stays]);
        }
    }
    expect(hidden_then_dock, [&there, &there, &there]);
    expect(hidden_then_dock_corner, [&there, &there, &there]);
}

#[test]
fn the_window_in_front_dragged_to_another_desktop_stays_there() {
    // Before the round (Spaces): a click on the card of its app's other stage hid it into its
    // stage's Space of Desktop 1, where it showed again (the owner's first case, 12-09).
    let empty = kept("front [] shows [] desktop 1 app 101 switches 0 slides 0");
    let other = kept("front [17] shows [17] desktop 1 app 101 switches 1 slides 0");
    let there = went("front [11] shows [11] desktop 2 app 101 switches 0 slides 1");
    for run in [front_then_card, front_then_nothing, front_then_card_corner, front_then_nothing_corner] {
        expect(run, [&empty, &empty, &empty]);
    }
    for run in [front_then_other_card, front_then_other_card_corner, front_then_other_card_no_notices] {
        expect(run, [&other, &other, &other]);
    }
    expect(front_then_dock, [&there, &there, &there]);
    expect(front_then_dock_corner, [&there, &there, &there]);
}

#[test]
fn with_no_notice_of_its_close_a_card_click_before_it_is_seen_follows_the_window() {
    // Mission Control's close seen at a look only: at load 1 and 3 the card click 0.5 s
    // after it comes first, and its switch shows the window where it is, on Desktop 2,
    // which macOS then shows. TIME DECIDES: the tick that sees the close.
    let followed = "after: server Desktop 2 model Desktop 2 in Desktop 1's stages false pulled back false lent false frame its own; front [17] shows [17] desktop 2 app 101 switches 1 slides 1; on Desktop 2: server Desktop 2 model Desktop 2 in Desktop 1's stages false pulled back false lent false frame its own shows it true";
    let stays = kept("front [11] shows [11] desktop 1 app 101 switches 0 slides 0");
    expect(hidden_then_card_no_notices, [followed, followed, &stays]);
}

/// Every scenario here, for the load table.
pub(super) const ALL: &[Scenario] = &[
    ("a hidden stage's window dragged to Desktop 2 in Mission Control, then its card (Spaces)", "round mc-desktop-move, 12-09", hidden_then_card),
    ("the same, then a Dock click on its app (Spaces)", "round mc-desktop-move, 12-09", hidden_then_dock),
    ("the same, then nothing (Spaces)", "round mc-desktop-move, 12-09", hidden_then_nothing),
    ("the window in front dragged to Desktop 2 in Mission Control, then its card (Spaces)", "round mc-desktop-move, 12-09", front_then_card),
    ("the same, then the card of its app's other stage (Spaces)", "round mc-desktop-move, 12-09", front_then_other_card),
    ("the same, then a Dock click on its app (Spaces)", "round mc-desktop-move, 12-09", front_then_dock),
    ("the same, then nothing (Spaces)", "round mc-desktop-move, 12-09", front_then_nothing),
    ("a hidden stage's window dragged to Desktop 2 in Mission Control, then its card, no notices (Spaces)", "round mc-desktop-move, 12-09", hidden_then_card_no_notices),
    ("the window in front dragged to Desktop 2 in Mission Control, then its app's other card, no notices (Spaces)", "round mc-desktop-move, 12-09", front_then_other_card_no_notices),
    ("a hidden stage's window dragged to Desktop 2 in Mission Control, then its card (Corner)", "round mc-desktop-move, 12-09", hidden_then_card_corner),
    ("the same, then a Dock click on its app (Corner)", "round mc-desktop-move, 12-09", hidden_then_dock_corner),
    ("the same, then nothing (Corner)", "round mc-desktop-move, 12-09", hidden_then_nothing_corner),
    ("the window in front dragged to Desktop 2 in Mission Control, then its card (Corner)", "round mc-desktop-move, 12-09", front_then_card_corner),
    ("the same, then the card of its app's other stage (Corner)", "round mc-desktop-move, 12-09", front_then_other_card_corner),
    ("the same, then a Dock click on its app (Corner)", "round mc-desktop-move, 12-09", front_then_dock_corner),
    ("the same, then nothing (Corner)", "round mc-desktop-move, 12-09", front_then_nothing_corner),
];
