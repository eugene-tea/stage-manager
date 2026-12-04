//! What the first Tab of ⌘Tab and a press on a Dock item cost in reads of the window server
//! and messages through Accessibility, pinned (round switcher-rework, 12-04).
//!
//! macOS picks the Desktop 3-12 ms after ⌘'s release, and a quick ⌘Tab is lost by tens of ms
//! (PLAN, "The quick ⌘Tab"): what the app reads between the Tab and the window put home, or
//! the Desktop arranged, is time the person may not give it. A Dock press has the click's
//! ~100 ms. So the reads of each path are counted here, on the desk ([`fake::Reads`]: every
//! window list, description, SkyLight read, Accessibility message and read of the Dock's
//! switcher), for the shapes an app selected or pressed comes in, under both engines. A
//! change to either path that adds a read fails here and says which.
//!
//! Each outcome reads what stood after the input (the window put home, whether a Desktop was
//! arranged ahead), then the reads its handler made. The same at every load: a load slows
//! each read, it adds none.

use super::scenarios::{A, B, C, D1, D2, LOADS, both_desktops_known, two_apps};
use super::*;
use crate::platform::fake::Reads;

/// What the app's handler of `input` read: `input` posts one input, which is handled at
/// once, alone (no tick with it).
fn reads_of(b: &mut Bench, input: impl FnOnce(&mut Bench)) -> String {
    let (before, ticks) = (b.desk(|d| d.reads()), b.ticks);
    input(b);
    b.advance(0);
    assert_eq!(b.ticks, ticks, "a tick ran with the input: its reads are not the input's alone:\n{}", b.story());
    let Reads { lists, described, spaces, ax, ax_reads, switcher } = b.desk(|d| d.reads()).since(before);
    format!(
        "lent {:?} arranged {}; lists {lists} described {described} spaces {spaces} ax {ax} (reads {ax_reads}) switcher {switcher}",
        b.c.lent.map(|l| l.window.0),
        b.c.ahead_space().is_some()
    )
}

/// The first Tab of a ⌘Tab whose switcher lists `order` (the app in front first: the Tab
/// selects the second): ⌘ is down already, and the Tab's handler alone is counted.
fn first_tab(mut b: Bench, order: Vec<i32>) -> String {
    b.command(true);
    b.advance(30);
    reads_of(&mut b, |b| {
        b.key(crate::engine::switcher::KEY_TAB, false);
        b.desk(|d| d.switcher_opens(order));
    })
}

/// The press of a click on app `pid`'s Dock item: the press's handler alone.
fn dock_press(mut b: Bench, pid: i32) -> String {
    reads_of(&mut b, |b| b.dock_press(pid))
}

/// Alpha and Bravo with a window each on one Desktop, Bravo in front.
fn one_desktop(engine: EngineKind, load: f64) -> Bench {
    Bench::new(engine, DEFAULTS, load, 1, two_apps)
}

/// [`both_desktops_known`] with Desktop 2 left with Bravo's stage in front, Alpha the app
/// used before it: Alpha's windows wait in a card of each Desktop.
fn alpha_in_cards(engine: EngineKind, load: f64) -> Bench {
    let mut b = both_desktops_known(engine, 1.0, |_| {});
    b.go_to_desktop(D2, true);
    b.advance(4000);
    let bravo_there = b.stage_of(15);
    b.card_click(bravo_there);
    b.advance(4000);
    b.go_to_desktop(D1, true);
    b.advance(6000);
    let there = b.space_of(13).expect("Desktop 2");
    let start = (b.front(), b.desktop_shown(), b.front_app(), b.front_in(there));
    assert_eq!(start, (Some(vec![12]), D1, Some(B), Some(vec![15])), "the start:\n{}", b.story());
    b.desk(|d| d.load = load);
    b
}

/// The shapes (module docs), each with the app the input is for:
///
/// - *a card here, shown there*: Alpha in [`both_desktops_known`] (its window here hidden,
///   one in front on Desktop 2): under the Spaces engine its window here is put home;
/// - *only there*: Charlie in [`ahead::charlie_used_before`] (its one window in a card of
///   Desktop 2): that Desktop is arranged ahead;
/// - *a card here, a card there*: Alpha in [`alpha_in_cards`]: macOS stays;
/// - *only here*: Alpha on [`one_desktop`]: nothing to ask;
/// - *in front, a card there* (a press only): Bravo in [`both_desktops_known`]: a click on
///   the app in front goes to its other Desktop, arranged at the press.
fn counted(engine: EngineKind, load: f64) -> Vec<(&'static str, String)> {
    let known = || both_desktops_known(engine, load, |_| {});
    let charlie = || ahead::charlie_used_before(engine, load, |_| {});
    let cards = || alpha_in_cards(engine, load);
    vec![
        ("Tab: a card here, shown there", first_tab(known(), vec![B, A])),
        ("Tab: only there", first_tab(charlie(), vec![B, C, A])),
        ("Tab: a card here, a card there", first_tab(cards(), vec![B, A])),
        ("Tab: only here", first_tab(one_desktop(engine, load), vec![B, A])),
        ("press: a card here, shown there", dock_press(known(), A)),
        ("press: only there", dock_press(charlie(), C)),
        ("press: a card here, a card there", dock_press(cards(), A)),
        ("press: only here", dock_press(one_desktop(engine, load), A)),
        ("press: in front, a card there", dock_press(known(), B)),
    ]
}

/// The counts as first taken, on dev 945d604 (12-04). A window list is two reads of the
/// window server (the windows on screen, then all); the bounded round with the app is three
/// Accessibility reads (hidden, frontmost, its focused window); the Dock's hit-test at a
/// press is six. Under the Spaces engine the first Tab reads a list for the window to put
/// home and, with none put home, a second one with the app's round for the Desktop to
/// arrange; the Corner engine puts nothing home and reads the second only.
#[test]
fn the_first_tab_and_a_dock_press_read_no_more_than_before() {
    let corner = [
        ("Tab: a card here, shown there", "lent None arranged false; lists 2 described 0 spaces 0 ax 3 (reads 3) switcher 1"),
        ("Tab: only there", "lent None arranged true; lists 3 described 1 spaces 0 ax 7 (reads 3) switcher 1"),
        ("Tab: a card here, a card there", "lent None arranged false; lists 2 described 0 spaces 0 ax 3 (reads 3) switcher 1"),
        ("Tab: only here", "lent None arranged false; lists 0 described 0 spaces 0 ax 0 (reads 0) switcher 1"),
        ("press: a card here, shown there", "lent None arranged false; lists 3 described 0 spaces 0 ax 9 (reads 9) switcher 0"),
        ("press: only there", "lent None arranged true; lists 4 described 1 spaces 0 ax 13 (reads 9) switcher 0"),
        ("press: a card here, a card there", "lent None arranged false; lists 3 described 0 spaces 0 ax 9 (reads 9) switcher 0"),
        ("press: only here", "lent None arranged false; lists 3 described 0 spaces 0 ax 6 (reads 6) switcher 0"),
        ("press: in front, a card there", "lent None arranged true; lists 4 described 1 spaces 0 ax 14 (reads 10) switcher 0"),
    ];
    let spaces = [
        ("Tab: a card here, shown there", "lent Some(11) arranged false; lists 2 described 3 spaces 2 ax 2 (reads 1) switcher 1"),
        ("Tab: only there", "lent None arranged true; lists 4 described 1 spaces 6 ax 3 (reads 3) switcher 1"),
        ("Tab: a card here, a card there", "lent None arranged false; lists 4 described 0 spaces 0 ax 3 (reads 3) switcher 1"),
        ("Tab: only here", "lent None arranged false; lists 0 described 0 spaces 0 ax 0 (reads 0) switcher 1"),
        ("press: a card here, shown there", "lent Some(11) arranged false; lists 2 described 3 spaces 2 ax 11 (reads 10) switcher 0"),
        ("press: only there", "lent None arranged true; lists 2 described 1 spaces 6 ax 9 (reads 9) switcher 0"),
        ("press: a card here, a card there", "lent None arranged false; lists 2 described 0 spaces 0 ax 9 (reads 9) switcher 0"),
        ("press: only here", "lent None arranged false; lists 2 described 0 spaces 0 ax 6 (reads 6) switcher 0"),
        ("press: in front, a card there", "lent None arranged true; lists 2 described 1 spaces 6 ax 9 (reads 9) switcher 0"),
    ];
    for (engine, want) in [(EngineKind::Corner, corner), (EngineKind::Spaces, spaces)] {
        for load in LOADS {
            let got = counted(engine, load);
            let got: Vec<(&str, &str)> = got.iter().map(|(name, out)| (*name, out.as_str())).collect();
            assert_eq!(got, want, "{engine:?} at load {load}");
        }
    }
}

#[test]
fn print_them() {
    if std::env::var("BENCH_PRINT").is_err() {
        return;
    }
    for engine in [EngineKind::Corner, EngineKind::Spaces] {
        for load in LOADS {
            for (name, out) in counted(engine, load) {
                println!("{engine:?} @{load} {name}: {out}");
            }
        }
    }
}
