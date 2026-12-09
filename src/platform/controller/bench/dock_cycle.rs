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

// ----- none of the app's windows in front: its last stage comes --------------------------------

/// Finder with window 16 in a card and Alpha's and Bravo's windows each in a stage, Bravo's in
/// front; then a click on the wallpaper, and Finder is the app in front with none of its
/// windows in front.
fn finder_after_a_wallpaper_click(engine: EngineKind, config: &str) -> Bench {
    let mut b = Bench::new(engine, &format!("{DEFAULTS}{config}"), 1.0, 1, |d| {
        d.add_window(16, fake::FINDER_PID, frame(6), D1);
        super::scenarios::two_apps(d);
    });
    b.advance(3000);
    b.click(Point::new(1400.0, 300.0));
    b.advance(2500);
    assert_eq!((b.front(), b.front_app()), (Some(vec![12]), Some(fake::FINDER_PID)), "the start:\n{}", b.story());
    crate::engine::attribution::trail::clear();
    b.desk(|d| d.strip.transitions = 0);
    b
}

/// A click on Finder's Dock item and the quiet after it: the stage in front, Finder's key
/// window, the switches since the start.
fn click_finder(b: &mut Bench) -> (Option<Vec<u32>>, Option<u32>, usize) {
    b.dock_click(fake::FINDER_PID, 90);
    b.advance(2500);
    let key = b.desk(|d| d.apps[&fake::FINDER_PID].focused);
    (b.front(), key, b.transitions())
}

#[test]
fn finder_in_front_after_a_wallpaper_click_gets_its_stage() {
    for engine in BOTH {
        let mut b = finder_after_a_wallpaper_click(engine, "");
        assert_eq!(click_finder(&mut b), (Some(vec![16]), Some(16), 1), "{engine:?}: Finder's stage, its window with the keyboard:\n{}", b.story());
        assert_eq!(b.front_app(), Some(fake::FINDER_PID));
        // Its window in front now: a second click goes round (one stage: nothing more).
        assert_eq!(click_finder(&mut b), (Some(vec![16]), Some(16), 1), "{engine:?}:\n{}", b.story());
    }
}

#[test]
fn finder_after_a_wallpaper_click_gets_nothing_with_the_key_off() {
    for engine in BOTH {
        let mut b = finder_after_a_wallpaper_click(engine, "[stages]\ndock_click_cycles = false\n");
        assert_eq!(click_finder(&mut b), (Some(vec![12]), Some(16), 0), "{engine:?}: Apple's: nothing:\n{}", b.story());
    }
}

#[test]
fn with_none_of_its_windows_in_front_a_window_on_another_desktop_still_wins() {
    // Alpha in front with the desktop revealed, window 11 in a card here and 13 on Desktop 2:
    // macOS goes to Desktop 2, nothing of ours comes here.
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 1, "", true);
        let space = b.space_of(11).expect("Desktop 1's Space");
        b.ctl("reveal");
        b.advance(2500);
        assert_eq!((b.front(), b.front_app()), (Some(vec![]), Some(A)), "{engine:?}: the desktop revealed, Alpha in front:\n{}", b.story());
        b.dock_click(A, 90);
        b.advance(4000);
        assert_eq!(b.desktop_shown(), D2, "{engine:?}: macOS went to Alpha's other Desktop:\n{}", b.story());
        assert_eq!(b.front_in(space), Some(vec![]), "{engine:?}: Desktop 1 still shows the desktop");
    }
}

#[test]
fn with_the_desktop_revealed_the_apps_last_stage_comes_back() {
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 2, "", false);
        b.ctl("reveal");
        b.advance(2500);
        assert_eq!((b.front(), b.front_app()), (Some(vec![]), Some(A)), "{engine:?}: the desktop revealed, Alpha in front:\n{}", b.story());
        b.desk(|d| d.strip.transitions = 0);
        assert_eq!(click(&mut b), (Some(vec![11]), Some(11), 1), "{engine:?}: Alpha's most recent stage, the reveal over:\n{}", b.story());
    }
}

#[test]
fn a_focus_macos_makes_at_the_click_finds_its_window_in_front() {
    // Under the Corner engine macOS may raise and focus the app's parked window at the click
    // (not on the desk: `fake::Desk::dock_click_when`), after the release: its key window. The
    // release brings the stage of the app's focused window first (as its activation would),
    // so that notice, played here by hand 20 ms after the release, finds its window in front.
    // With the desktop revealed and Alpha's key window 17 (in a card; 11's stage is the more
    // recent): 17's stage comes, one switch, nothing fought over.
    for engine in BOTH {
        let mut b = alpha_in_stages(engine, 2, "", false);
        b.ctl("reveal");
        b.advance(2500);
        b.desk(|d| {
            d.strip.transitions = 0;
            d.apps.get_mut(&A).expect("Alpha").focused = Some(17);
        });
        b.dock_click(A, 90);
        b.desk(|d| d.post(20.0, Notice::Ax { pid: A, el: fake::El::Window(17), name: crate::platform::ax::notifications::FOCUSED_WINDOW_CHANGED }));
        b.advance(2500);
        let key = b.desk(|d| d.apps[&A].focused);
        assert_eq!((b.front(), key, b.transitions()), (Some(vec![17]), Some(17), 1), "{engine:?}: one switch, to the focused window's stage:\n{}", b.story());
        assert!(b.trail().iter().all(|t| !t.contains("its stage comes")), "{engine:?}: the notice switched nothing: {:?}", b.trail());
    }
}
