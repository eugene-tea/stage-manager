//! A press on an arriving window's picture during a stage switch (round click-in-switch,
//! `engine/switch_press.rs`; the owner's report of 12-09: "switching between apps but ended
//! up printing the document").
//!
//! ⌘Tab to Alpha, whose window waits in a stage of its own: the switch holds that window off
//! the Desktop behind its flying picture until the unveil. 300 ms in, the person presses
//! inside the window's frame, lets go 80 ms later, and types ⌘P half a second after.
//!
//! - Without the tap (off for secure input, refused): the press reaches the wallpaper
//!   beneath the picture and macOS activates Finder 105 ms on (the desk's
//!   `FINDER_AFTER_QUICK_CLICK`). The net takes that activation, and the focus of Finder's
//!   window, for the press's echo: no switch, and the keyboard goes back to Alpha's window.
//!   With Finder holding a window in a stage of this Desktop (the 12-09 shape) its stage
//!   used to come forward and take the ⌘P.
//! - With the tap: the press is held until the windows land, and goes on to Alpha's window;
//!   no Finder at all.
//!
//! Each outcome reads what a person sees ([`seen`]), where the keyboard is (the app in front
//! and its key window), and what Finder's notices came to.

use super::scenarios::{A, B, D1, Run, Scenario, expect, seen, two_apps};
use super::*;
use crate::engine::switch_press::Went;
use crate::platform::fake::{Desk, FINDER_PID, delays};

/// Finder's window in a stage of its own on the Desktop, beside Alpha's and Bravo's.
const FINDER_WINDOW: u32 = 14;

/// The keyboard: the app in front and its key window.
fn keyboard(b: &mut Bench) -> String {
    let (front, key) = b.desk(|d| {
        let front = d.front;
        (front, front.and_then(|p| d.apps.get(&p)).and_then(|a| a.focused))
    });
    format!("keys to app {} window {}", front.unwrap_or(0), key.map_or("none".into(), |k| k.to_string()))
}

/// What Finder's activation and focus notices came to, in order.
fn finders(b: &Bench) -> String {
    let mine: Vec<String> = b.trail().into_iter().filter(|t| t.starts_with(&format!("activation {FINDER_PID}:")) || t.starts_with(&format!("focus {FINDER_WINDOW}:"))).collect();
    if mine.is_empty() { "finder: nothing".into() } else { format!("finder: {}", mine.join(", ")) }
}

/// Alpha and Bravo in a stage each, Bravo's in front (and Finder's window in a stage of its
/// own with `finder_window`), under `engine`; the launch's moves over, then the load, and
/// Finder's activation after a quick wallpaper click as measured for these presses.
fn bench(engine: EngineKind, load: f64, finder_window: bool) -> Bench {
    let mut b = Bench::new(engine, DEFAULTS, 1.0, 1, |d: &mut Desk| {
        two_apps(d);
        if finder_window {
            d.add_window(FINDER_WINDOW, FINDER_PID, frame(4), D1);
            d.front = Some(B);
        }
    });
    b.advance(3000);
    b.log.clear();
    crate::engine::attribution::trail::clear();
    b.desk(|d| {
        d.strip.transitions = 0;
        d.calls.clear();
        d.load = load;
        d.finder_after_wallpaper = delays::FINDER_AFTER_QUICK_CLICK;
        // The Corner engine's activation grows from its card behind its picture, its window
        // held in the corner (with no cover to draw it would arrive at once).
        d.corner_covers = true;
    });
    b
}

/// ⌘Tab to Alpha, then time on until the switch holds Alpha's window behind its picture
/// (3 s at most: under load the activation comes late), then 200 ms more: a press then is
/// made on the flying picture at every load.
fn cmd_tab_to_alpha_and_into_the_switch(b: &mut Bench) {
    b.cmd_tab(vec![B, A]);
    b.advance(60);
    b.cmd_tab_release();
    for _ in 0..300 {
        if b.c.pending.is_some() {
            break;
        }
        b.advance(10);
    }
    b.advance(200);
}

/// The middle of Alpha's window's frame.
fn in_alphas_frame() -> Point {
    let f = frame(1);
    Point::new(f.x + f.w / 2.0, f.y + f.h / 2.0)
}

/// The incident: ⌘Tab to Alpha, a press inside its frame 200 ms into the switch (`tap`:
/// held by the switch-press tap; else it reaches what lies beneath), let go 80 ms on, ⌘P
/// half a second later. The outcome says whether the window was still held at the press.
fn press_during_switch(engine: EngineKind, load: f64, finder_window: bool, tap: bool) -> Run {
    let mut b = bench(engine, load, finder_window);
    cmd_tab_to_alpha_and_into_the_switch(&mut b);
    let held = b.c.pending.is_some();
    if tap {
        b.tap_press(in_alphas_frame(), Went::Given);
    } else {
        b.press(in_alphas_frame());
    }
    b.advance(80);
    b.release();
    b.advance(500);
    b.command(true);
    b.key(35, false);
    b.command(false);
    b.advance(2000);
    let out = format!("held at the press {held}; {}; {}; {}", seen(&mut b), keyboard(&mut b), finders(&b));
    Run::of(&b, out)
}

/// The press reaches the wallpaper (no tap): Finder's echo switches nothing, the keyboard
/// goes back to Alpha's window. Spaces engine (the 12-09 log's).
fn beneath_spaces(load: f64) -> Run {
    press_during_switch(EngineKind::Spaces, load, false, false)
}

/// The same under the Corner engine (the window waits in the park corner).
fn beneath_corner(load: f64) -> Run {
    press_during_switch(EngineKind::Corner, load, false, false)
}

/// The 12-09 shape: Finder holds a window in a stage of this Desktop. Its activation and its
/// window's focus are the press's echo: its stage does not come, the ⌘P goes to Alpha.
fn beneath_finder_window_spaces(load: f64) -> Run {
    press_during_switch(EngineKind::Spaces, load, true, false)
}

/// The same under the Corner engine.
fn beneath_finder_window_corner(load: f64) -> Run {
    press_during_switch(EngineKind::Corner, load, true, false)
}

/// The tap holds the press until the windows land: it goes to Alpha's window, Finder is
/// never activated.
fn tap_finder_window_spaces(load: f64) -> Run {
    press_during_switch(EngineKind::Spaces, load, true, true)
}

/// The same under the Corner engine.
fn tap_finder_window_corner(load: f64) -> Run {
    press_during_switch(EngineKind::Corner, load, true, true)
}

/// A ⌘Tab to Finder right after the press that went beneath: the user's, Finder's stage
/// comes (the echo ended at the ⌘ key).
fn beneath_then_cmd_tab_to_finder(load: f64) -> Run {
    let mut b = bench(EngineKind::Spaces, load, true);
    cmd_tab_to_alpha_and_into_the_switch(&mut b);
    b.press(in_alphas_frame());
    b.advance(80);
    b.release();
    // Before Finder's echo comes, ⌘Tab to Finder: the switcher lists Finder after Alpha.
    b.cmd_tab(vec![A, FINDER_PID]);
    b.advance(60);
    b.cmd_tab_release();
    b.advance(3000);
    let out = format!("{}; {}; {}", seen(&mut b), keyboard(&mut b), finders(&b));
    Run::of(&b, out)
}

pub(super) const ALL: &[Scenario] = &[
    ("a press on an arriving picture reaches the wallpaper (Spaces)", "engine/switch_press.rs, 12-09", beneath_spaces),
    ("a press on an arriving picture reaches the wallpaper (Corner)", "engine/switch_press.rs, 12-09", beneath_corner),
    ("the same, Finder with a window in a stage (Spaces)", "engine/switch_press.rs, 12-09 07:25:04", beneath_finder_window_spaces),
    ("the same, Finder with a window in a stage (Corner)", "engine/switch_press.rs, 12-09 07:25:04", beneath_finder_window_corner),
    ("the tap gives the press to the arriving window (Spaces)", "platform/switch_press_tap.rs", tap_finder_window_spaces),
    ("the tap gives the press to the arriving window (Corner)", "platform/switch_press_tap.rs", tap_finder_window_corner),
    ("a press beneath, then Cmd-Tab to Finder", "engine/switch_press.rs, PressEcho", beneath_then_cmd_tab_to_finder),
];

/// `BENCH_PRINT=1 cargo test --lib click_in_switch::print_them -- --nocapture`.
#[test]
fn print_them() {
    if std::env::var_os("BENCH_PRINT").is_none() {
        return;
    }
    for (name, _, script) in ALL {
        for load in super::scenarios::LOADS {
            println!("{name} @{load}: {}", script(load).outcome);
        }
    }
}

/// Alpha's stage in front with the keyboard on its window, whatever came of the press.
const ALPHA_KEPT: &str = "front [11] shows [11] desktop 1 app 101 switches 1 slides 0; keys to app 101 window 11";

/// Load 10: the strip's answer comes past `COVER_TIMEOUT`, so the switch moves its windows at
/// once and holds none: the press lands on Alpha's window itself.
fn not_held() -> String {
    format!("held at the press false; {ALPHA_KEPT}; finder: nothing")
}

#[test]
fn a_press_beneath_a_switchs_picture_switches_nothing_and_the_keyboard_stays() {
    let echo = format!("held at the press true; {ALPHA_KEPT}; finder: activation 91: the wallpaper press's echo");
    // TIME DECIDES: COVER_TIMEOUT (load 10: nothing held, see `not_held`).
    expect(beneath_spaces, [echo.clone(), echo.clone(), not_held()]);
    expect(beneath_corner, [echo.clone(), echo, not_held()]);
}

#[test]
fn finders_window_in_a_stage_does_not_come_for_the_presss_echo() {
    // The 12-09 shape: before the net, Finder's stage came forward and took the ⌘P.
    let echo = format!("held at the press true; {ALPHA_KEPT}; finder: activation 91: the wallpaper press's echo, focus 14: the wallpaper press's echo");
    // TIME DECIDES: COVER_TIMEOUT.
    expect(beneath_finder_window_spaces, [echo.clone(), echo.clone(), not_held()]);
    expect(beneath_finder_window_corner, [echo.clone(), echo, not_held()]);
}

#[test]
fn the_tap_gives_the_press_to_the_arriving_window() {
    let given = format!("held at the press true; {ALPHA_KEPT}; finder: nothing");
    // TIME DECIDES: COVER_TIMEOUT.
    expect(tap_finder_window_spaces, [given.clone(), given.clone(), not_held()]);
    expect(tap_finder_window_corner, [given.clone(), given, not_held()]);
}

#[test]
fn a_cmd_tab_to_finder_after_the_press_is_the_users() {
    // Finder's stage comes for the ⌘Tab, by the order of events: at load 1 Finder's echo came
    // before the ⌘ key (switching nothing), its focus after it was the user's.
    let finder = "front [14] shows [14] desktop 1 app 91 switches 2 slides 0; keys to app 91 window 14";
    expect(
        beneath_then_cmd_tab_to_finder,
        [
            format!("{finder}; finder: activation 91: the wallpaper press's echo, focus 14: the user's: its stage comes, activation 91: ours, focus 14: ours"),
            format!("{finder}; finder: activation 91: the user's: its stage comes, focus 14: ours, activation 91: ours, focus 14: ours"),
            format!("{finder}; finder: activation 91: the user's: its stage comes, focus 14: ours"),
        ],
    );
}
