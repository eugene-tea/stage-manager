//! A click on the Dock item of the app in front (round dock-cycle, `[stages]
//! dock_click_cycles`; `controller/dock_cycle.rs`): its next stage on the same Desktop comes
//! in front, under both engines, and nothing comes where a gate says no.
//!
//! The desk's macOS tells no activation of an app already active at such a click
//! ([`fake::Desk::dock_click_when`]; it told one until this round), so what comes is ours.

use super::scenarios::{A, B, D1, D2, seen};
use super::*;

/// Alpha with one window in each of `stages` stages of Desktop 1 (11, then 17, then 19) and
/// Bravo with one (12) in a stage of its own, under `engine` with `config` (after the
/// bench's [`DEFAULTS`]); `elsewhere`: Alpha also has window 13 on Desktop 2. The stages were
/// in front in the order 19, 17, 11 (the last in front now, Alpha active); the trail and the
/// switch count start here.
fn alpha_in_stages(engine: EngineKind, stages: usize, config: &str, elsewhere: bool) -> Bench {
    let extra: &[u32] = &[19, 17][3 - stages..];
    let mut b = Bench::new(engine, &format!("{DEFAULTS}{config}"), 1.0, if elsewhere { 2 } else { 1 }, |d| {
        d.add_app(A, "com.example.alpha", "Alpha");
        d.add_app(B, "com.example.bravo", "Bravo");
        if elsewhere {
            d.add_window(13, A, frame(3), D2);
        }
        for &id in extra {
            d.add_window(id, A, frame(id - 10), D1);
        }
        d.add_window(11, A, frame(1), D1);
        d.add_window(12, B, frame(2), D1);
        d.front = Some(B);
    });
    if elsewhere {
        // Both Desktops visited: the model knows window 13's.
        b.desk(|d| d.apps.get_mut(&A).expect("Alpha").focused = Some(13));
        b.go_to_desktop(D2, true);
        b.advance(5000);
        b.desk(|d| d.apps.get_mut(&A).expect("Alpha").focused = Some(11));
        b.go_to_desktop(D1, true);
        b.advance(5000);
    }
    for &id in extra {
        b.ctl(&format!("new {id}"));
        b.advance(800);
    }
    for &id in &[19, 17, 11][3 - stages..] {
        if b.front() != Some(vec![id]) {
            let card = b.stage_of(id);
            b.card_click(card);
            b.advance(2500);
        }
    }
    b.advance(3000);
    assert_eq!((b.front(), b.front_app()), (Some(vec![11]), Some(A)), "the start:\n{}", b.story());
    crate::engine::attribution::trail::clear();
    b.desk(|d| d.strip.transitions = 0);
    b
}

/// A click on Alpha's Dock item, then the quiet after it: the stage in front, the window
/// with the keyboard (Alpha's own word), the switches played since the start.
fn click(b: &mut Bench) -> (Option<Vec<u32>>, Option<u32>, usize) {
    b.dock_click(A, 90);
    b.advance(2500);
    let key = b.desk(|d| d.apps[&A].focused);
    (b.front(), key, b.transitions())
}

const BOTH: [EngineKind; 2] = [EngineKind::Corner, EngineKind::Spaces];

#[test]
fn two_stages_of_the_app_in_front_flip_at_each_click() {
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 2, "", false);
        assert_eq!(click(&mut b), (Some(vec![17]), Some(17), 1), "{engine:?}: the other stage, the keyboard on its window:\n{}", b.story());
        assert_eq!(b.front_app(), Some(A), "{engine:?}: Alpha still in front");
        assert!(b.on_screen().contains(&17) && !b.on_screen().contains(&11), "{engine:?}: {}", seen(&mut b));
        assert_eq!(click(&mut b), (Some(vec![11]), Some(11), 2), "{engine:?}: back:\n{}", b.story());
        // No activation was told, and the focus our switch made is ours: nothing switched
        // again or back.
        assert!(b.trail().iter().all(|t| !t.contains("activation")), "{engine:?}: {:?}", b.trail());
        assert!(b.trail().iter().all(|t| !t.contains("the user's: its stage comes")), "{engine:?}: {:?}", b.trail());
    }
}

#[test]
fn three_stages_go_round_in_three_clicks() {
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 3, "", false);
        let fronts: Vec<Option<Vec<u32>>> = (0..3).map(|_| click(&mut b).0).collect();
        // In front longest ago first: 19, then 17, then back to 11.
        assert_eq!(fronts, vec![Some(vec![19]), Some(vec![17]), Some(vec![11])], "{engine:?}:\n{}", b.story());
        assert_eq!(b.transitions(), 3);
    }
}

#[test]
fn a_second_click_while_the_switch_plays_lands_it_and_goes_on() {
    // As a second card click during a switch: the press lands the switch playing, the
    // release goes on to the next stage (two stages: back).
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 2, "", false);
        b.dock_click(A, 90);
        b.advance(120);
        assert!(b.c.phase.switching().is_some() || b.c.pending.is_some(), "{engine:?}: the first switch still plays");
        let (front, key, switches) = click(&mut b);
        assert_eq!((front, key, switches), (Some(vec![11]), Some(11), 2), "{engine:?}:\n{}", b.story());
        assert!(b.on_screen().contains(&11) && !b.on_screen().contains(&17), "{engine:?}: {}", seen(&mut b));
    }
}

#[test]
fn an_activation_told_after_the_click_switches_nothing_back() {
    // macOS tells none for an app already active; one told anyway (a late one, say) finds
    // Alpha's window in the stage now in front.
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 2, "", false);
        b.dock_click(A, 90);
        b.advance(300);
        b.desk(|d| d.post(0.0, Notice::Activated(A)));
        b.advance(2500);
        assert_eq!(b.front(), Some(vec![17]), "{engine:?}:\n{}", b.story());
        assert_eq!(b.transitions(), 1, "{engine:?}");
    }
}

#[test]
fn nothing_comes_with_the_key_off() {
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 2, "[stages]\ndock_click_cycles = false\n", false);
        assert_eq!(click(&mut b), (Some(vec![11]), Some(11), 0), "{engine:?}: Apple's: nothing changes:\n{}", b.story());
    }
}

#[test]
fn a_window_of_the_app_on_another_desktop_wins_macos_goes_there() {
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 2, "", true);
        let space = b.space_of(11).expect("Desktop 1's Space");
        b.dock_click(A, 90);
        b.advance(4000);
        assert_eq!(b.desktop_shown(), D2, "{engine:?}: macOS went to the other Desktop:\n{}", b.story());
        assert_eq!(b.front_in(space), Some(vec![11]), "{engine:?}: Desktop 1's stage in front unchanged");
    }
}

#[test]
fn nothing_comes_with_one_stage_only() {
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 1, "", false);
        assert_eq!(click(&mut b), (Some(vec![11]), Some(11), 0), "{engine:?}:\n{}", b.story());
    }
}

#[test]
fn nothing_comes_with_a_modifier_held() {
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 2, "", false);
        b.desk(|d| d.cmd = true);
        let after = click(&mut b);
        b.desk(|d| d.cmd = false);
        assert_eq!(after, (Some(vec![11]), Some(11), 0), "{engine:?}: ⌘ reveals in Finder; no stage comes:\n{}", b.story());
    }
}

#[test]
fn nothing_comes_while_mission_control_shows() {
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 2, "", false);
        b.mission_open();
        b.advance(800);
        b.dock_click(A, 90);
        b.advance(600);
        assert_eq!((b.front(), b.transitions()), (Some(vec![11]), 0), "{engine:?}:\n{}", b.story());
    }
}
