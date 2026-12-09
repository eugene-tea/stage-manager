//! The switcher sweep (docs/DEVELOPMENT.md, "The sweep"): generated layouts of apps over two
//! Desktops and generated ⌘Tab and Dock input sequences, each run under both window engines
//! and judged by a few rules that hold for all of them.
//!
//! Where macOS goes at a ⌘Tab or a Dock click was fixed one incident at a time (11-28, 12-02,
//! 12-04), each with a scenario for its exact case (`ahead.rs`, `scenarios.rs`). Under the
//! Spaces engine a window in a card is on no Desktop, and the app corrects macOS's picture
//! just in time by two means, each with its undo: a window put home (the lend) and the other
//! Desktop arranged ahead. The bugs sat where the two meet, in sequences nobody wrote down.
//! The sweep writes them down by the thousand.
//!
//! **A case** ([`Case`]) is a layout, a sequence, an engine and a load, all made from one
//! seed ([`Case::generate`]) by a small generator ([`Rng`]).
//!
//! - *The layout* ([`Layout`]): three to five apps, each placed at random ([`Place`]): a
//!   window in the front stage here, in a card here, in the front stage of the other Desktop,
//!   in a card there, one on each (every pairing), two windows in two stages of one Desktop,
//!   two in one stage. Also: the other Desktop left showing nothing (12-02), Finder in front,
//!   a Dock activation told at its slide's start, apps that say nothing of their key window
//!   or say it before their activation. The setup reaches it by the bench's own verbs (a
//!   visit to each Desktop, a click on every card, so every app was used once and the app
//!   knows the switcher's order), and the start is checked against what was meant.
//! - *The sequence* ([`Step`]): ⌘Tab (the Tab, more Tabs, ⇧Tab, the pointer over an icon,
//!   then ⌘ let go after 3 ms to 4.2 s, or Escape) and Dock presses (a click held 40 to
//!   180 ms, on an app or on the app in front; a press dragged off; a press held past a
//!   click) and clicks on a card of the strip, with gaps from "at once" to past the 3 s
//!   caps, in bursts each followed by 12 s of quiet.
//!
//! **macOS decides on its own clock.** ⌘'s release and a click's release are played by
//! [`Bench::cmd_tab_release_in`] and [`Bench::dock_release_in`]: the desk activates the app at
//! that moment, picking the Desktop by the windows it counts there then, whatever the app's
//! thread is doing. (The scenarios' own verbs queue the activation behind the release's
//! handler, which no macOS waits for.)
//!
//! **The rules** are judged after each burst's quiet, from what the generator knows of the
//! layout ([`Known`]: which window is whose, on which Desktop, in which stage) and what the
//! desk shows (the Desktop shown, the slides, each window's Spaces and frame, the app in
//! front), in the order the inputs came ([`Expect`]). Never from the app's own predictions
//! (`Model::stand_for`, `switcher_home`, `switcher_slides`): those are under test.
//!
//! - **R1.** ⌘ let go, or a click, on an app with a stage on the Desktop shown: no slide, a
//!   stage of that app here in front (the one in front already when it holds its window),
//!   the app active.
//! - **R2.** On an app whose windows are all on the other Desktop: one slide, there, a stage
//!   of it in front there, the app active; and (`R2s`) no other window of that Desktop seen
//!   on the way.
//! - **R3.** A burst that goes to no app (Escape, a press that is no click): every window's
//!   frame and Spaces, each Desktop's cards in their order with their numbers, its stages and
//!   its front stage read exactly as before the burst.
//! - **R4.** Always, once quiet: nothing lent, nothing arranged ahead, no press or switcher
//!   kept; each Desktop shows one of its stages whole or nothing; no card's window is on a
//!   Desktop (Spaces) or out of the park corner (Corner); every window that shows is at its
//!   own frame; the model has every window on its Desktop and in its stage, the same stage
//!   in front as the desk shows, the same Desktop shown, and its shadow counts no open
//!   disagreement.
//! - **R5.** A click on the app in front that has a window on the other Desktop: one slide
//!   there, a stage of it in front there.
//! - **R6.** A click on a card of the Desktop shown: no slide, that stage in front, its
//!   app active.
//! - **R7** (round dock-cycle, `[stages] dock_click_cycles`): a click on the app in front
//!   with no window on the other Desktop, its window in the stage in front of the Desktop
//!   shown and another stage of it there: no slide, that other stage in front, the app
//!   still in front.
//! - **R8** (the same key): a click on the app in front with no window on the other
//!   Desktop, none in the stage in front of the Desktop shown and a stage of it there: no
//!   slide, a stage of it in front (its most recent; the oracle keeps no recency).
//! - **R0** (the rules' own gap filler): ⌘ let go on the app in front, a click on the app in
//!   front with no window elsewhere, its window in front and no other stage here, or on an
//!   app with no window: nothing but the app in front changes.
//! - **`s`** after a rule (`R1s`, `R3s`): where macOS ended is right, but a window showed on
//!   the way that is in no stage the burst had in front.
//!
//! **What the desk cannot judge** is counted, not failed ([`Verdict`]):
//!
//! - *macOS picked the Desktop while the app was behind it* ([`fake::Desk::mid_handler`]):
//!   its thread inside a handler, or a key, a press, the Dock's word of the pointer's
//!   selection or a Desktop change's notice not handed to it yet
//!   ([`fake::Desk::told_late`]). The app had not finished, or not begun, what that Tab or
//!   press asked of it. That is the quick ⌘Tab of 12-04 10:50 (PLAN): the desk plays the
//!   race, but with its own plain costs (0.5 ms an Accessibility answer, 1 ms a window
//!   list), not a Mac's, so how often the app loses is not a number to assert. R1, R2 and R5
//!   are not failed for such a burst; R4 is.
//! - *macOS picked the Desktop while a slide was under way* ([`fake::Desk::mid_slide`]): what
//!   the desk does then was never measured. As above.
//!
//! **Left out** (named, not faked): a third Desktop; a second screen; a pinned window and a
//! window on every Desktop; a stage with windows of two apps; apps slow to answer or to take
//! an activation (the time-decides scenarios of `scenarios.rs`); the key tap refused; a pick
//! with the mouse in the switcher; a Dock press whose release is never heard; Mission
//! Control, full screen, quits and launches during a sequence; Q, H and the arrows in the
//! switcher.
//!
//! **A failure** prints the seed, the engine, the load, and the shortest case found that
//! still breaks the same rule ([`shrink`]: steps, keys, apps and oddities dropped one at a
//! time), as a [`Case`] literal that pastes into a pinned test ([`holds`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::scenarios::{D1, D2, LOADS};
use super::*;
use At::{Card, Front};
use Place::{Both, Here, PairHere, PairThere, There, TwoHere, TwoThere};

/// The two Desktops of every layout, as the desk numbers them: here (shown at the start)
/// and there.
const DESKS: [u64; 2] = [D1, D2];
/// The first app's pid; the others follow.
const FIRST_PID: i32 = 101;
/// The apps' bundle ids and names, in order.
const NAMES: [(&str, &str); 5] = [
    ("com.example.alpha", "Alpha"),
    ("com.example.bravo", "Bravo"),
    ("com.example.charlie", "Charlie"),
    ("com.example.delta", "Delta"),
    ("com.example.echo", "Echo"),
];
/// The app whose window shows on the other Desktop until it quits ([`Layout::empty_there`]).
const HELPER: i32 = 109;
/// Its window.
const HELPER_WINDOW: u32 = 99;
/// The quiet after a burst, in ms: past every cap a lend or an arrangement waits on
/// (`LEND_WAIT` 5 s, `DOCK_SWITCH_CAP` and `ACTIVATION_WAIT` 3 s), at every load.
const SETTLE: u64 = 12_000;

/// A small seeded generator (splitmix64): the same seed, the same case.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len() as u64) as usize]
    }

    /// One of `of`, each as likely as its weight.
    fn weighted<T: Copy>(&mut self, of: &[(u64, T)]) -> T {
        let mut at = self.below(of.iter().map(|(w, _)| w).sum());
        for (w, t) in of {
            if at < *w {
                return *t;
            }
            at -= w;
        }
        of[of.len() - 1].1
    }
}

// ----- the layout ------------------------------------------------------------------------------

/// Where a window stands on its Desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    /// In the front stage (the first app to ask has it; the next ones get a card).
    Front,
    /// In a card.
    Card,
}

/// An app's windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// One window on the Desktop shown at the start.
    Here(At),
    /// One window on the other Desktop.
    There(At),
    /// One on each.
    Both(At, At),
    /// Two windows in two stages here: the first as said, the second in a card.
    TwoHere(At),
    /// Two windows in two stages there.
    TwoThere(At),
    /// Two windows in one stage here.
    PairHere(At),
    /// Two windows in one stage there.
    PairThere(At),
}

/// A layout: the apps in order (pids from [`FIRST_PID`]) and the desk's oddities.
#[derive(Debug, Clone, PartialEq)]
struct Layout {
    apps: Vec<Place>,
    /// The other Desktop is left showing nothing: its shown window's app quit (12-02).
    empty_there: bool,
    /// Finder is the app in front at the start.
    finder: bool,
    /// A Dock activation's notice comes at its slide's start ([`fake::Desk::activation_leads_slide`]).
    leads: bool,
    /// The apps (a bit each) that say nothing of their key window at an activation that
    /// leaves it the same ([`fake::App::quiet_key`]).
    quiet: u8,
    /// The apps whose focus notice comes before their activation's
    /// ([`fake::App::focus_before_activation`]).
    focus_first: u8,
}

/// A window of the layout.
#[derive(Debug, Clone, Copy)]
struct Win {
    id: u32,
    app: usize,
    /// Its Desktop: 0 here, 1 there.
    desk: usize,
    /// Its stage among its Desktop's ([`Known::stages`]).
    stage: usize,
    frame: Rect,
}

/// What the generator knows of a layout: the oracle's ground.
#[derive(Debug, Clone)]
struct Known {
    wins: Vec<Win>,
    /// Each Desktop's stages, each its windows sorted.
    stages: [Vec<Vec<u32>>; 2],
    /// Each Desktop's front stage at the start (`None`: it shows nothing).
    front: [Option<usize>; 2],
    /// The windows the setup moves into a stage of their own (an app's windows on one
    /// Desktop start in one stage).
    split: Vec<u32>,
}

fn pid_of(app: usize) -> i32 {
    FIRST_PID + app as i32
}

/// The frame of app `app`'s window `n`: every window at a place of its own, clear of the
/// strip and the Dock.
fn own_frame(app: usize, n: u32) -> Rect {
    let (a, n) = (app as f64, f64::from(n));
    Rect::new(240.0 + 60.0 * a + 14.0 * n, 60.0 + 40.0 * a + 22.0 * n, 640.0, 400.0)
}

impl Known {
    fn of(l: &Layout) -> Self {
        let mut k = Known { wins: Vec::new(), stages: [Vec::new(), Vec::new()], front: [None, None], split: Vec::new() };
        for (app, place) in l.apps.iter().enumerate() {
            // Each window: its number (1 and 3 here, 2 and 4 there), its Desktop, where it
            // stands, and whether it joins the stage of the one before.
            let wins: Vec<(u32, usize, At, bool)> = match *place {
                Here(at) => vec![(1, 0, at, false)],
                There(at) => vec![(2, 1, at, false)],
                Both(a, b) => vec![(1, 0, a, false), (2, 1, b, false)],
                TwoHere(at) => vec![(1, 0, at, false), (3, 0, Card, false)],
                TwoThere(at) => vec![(2, 1, at, false), (4, 1, Card, false)],
                PairHere(at) => vec![(1, 0, at, false), (3, 0, at, true)],
                PairThere(at) => vec![(2, 1, at, false), (4, 1, at, true)],
            };
            for (n, desk, at, joins) in wins {
                let id = 10 * (app as u32 + 1) + n;
                if !joins {
                    k.stages[desk].push(Vec::new());
                }
                let stage = k.stages[desk].len() - 1;
                k.stages[desk][stage].push(id);
                if at == Front && k.front[desk].is_none() && !(desk == 1 && l.empty_there) {
                    k.front[desk] = Some(stage);
                }
                if n > 2 && !joins {
                    k.split.push(id);
                }
                k.wins.push(Win { id, app, desk, stage, frame: own_frame(app, n) });
            }
        }
        for desk in 0..2 {
            if k.front[desk].is_none() && !k.stages[desk].is_empty() && !(desk == 1 && l.empty_there) {
                k.front[desk] = Some(0);
            }
        }
        k
    }

    fn win(&self, id: u32) -> Option<&Win> {
        self.wins.iter().find(|w| w.id == id)
    }

    /// The stages of app `pid` on Desktop `desk`.
    fn stages_of(&self, desk: usize, pid: i32) -> Vec<usize> {
        let mut out: Vec<usize> = self.wins.iter().filter(|w| w.desk == desk && pid_of(w.app) == pid).map(|w| w.stage).collect();
        out.dedup();
        out
    }

    fn has(&self, desk: usize, pid: i32) -> bool {
        self.wins.iter().any(|w| w.desk == desk && pid_of(w.app) == pid)
    }

    /// The stage of Desktop `desk` whose windows are exactly `ids` (sorted).
    fn stage_with(&self, desk: usize, ids: &[u32]) -> Option<usize> {
        self.stages[desk].iter().position(|s| s == ids)
    }
}

// ----- the sequence ----------------------------------------------------------------------------

/// A key, or the pointer, while ⌘Tab's switcher is up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Key {
    /// Another Tab.
    Tab,
    /// ⇧Tab.
    Back,
    /// The pointer over the icon of the app of this number (nothing until the Dock lists the
    /// switcher).
    Hover(usize),
}

/// How a ⌘Tab ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    /// ⌘ let go: macOS activates the app selected, on its own clock.
    LetGo,
    /// Escape, ⌘ let go this many ms later.
    Escape(u64),
}

/// Which app's Dock item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Who {
    /// The app of this number.
    App(usize),
    /// The app in front at the press.
    Front,
}

/// A press on a Dock item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Press {
    /// Let go on the item this many ms later (under [`crate::platform::dock::CLICK_MAX`]): a
    /// click, the Dock activating the app on macOS's own clock.
    Click(u64),
    /// Let go off the item this many ms later: no click.
    Dragged(u64),
    /// Held this many ms (past a click's length: the item's menu), let go on it: no click.
    Held(u64),
}

/// One thing a person does.
#[derive(Debug, Clone, PartialEq)]
enum Ep {
    /// ⌘Tab: ⌘ down and the Tab, then each key after its gap in ms, then its end `hold` ms
    /// after the last key.
    Tab { keys: Vec<(u64, Key)>, hold: u64, end: End },
    /// A press on a Dock item.
    Dock { who: Who, how: Press },
    /// A click on the card of the stage that holds this window, when the strip of the
    /// Desktop shown has one (else nothing: no card, nothing to click).
    Card(u32),
}

/// What follows an episode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Then {
    /// The next one this many ms later, in the same burst.
    Gap(u64),
    /// [`SETTLE`] of quiet, and the rules judged.
    Settle,
}

/// An episode and what follows it (the last one of a sequence is always followed by quiet).
#[derive(Debug, Clone, PartialEq)]
struct Step {
    ep: Ep,
    then: Then,
}

/// A case: everything a run needs.
#[derive(Debug, Clone, PartialEq)]
struct Case {
    engine: EngineKind,
    load: f64,
    layout: Layout,
    seq: Vec<Step>,
}

impl Case {
    /// The case of `seed`: the layout and the sequence are the seed's alone, so both engines
    /// and every load run the same script.
    fn generate(seed: u64, engine: EngineKind, load: f64) -> Self {
        let mut r = Rng(seed);
        let layout = layout(&mut r);
        let seq = sequence(&mut r, layout.apps.len());
        Case { engine, load, layout, seq }
    }

    /// The case as a literal that pastes into a pinned test.
    fn paste(&self) -> String {
        let at = |a: At| if a == Front { "Front" } else { "Card" };
        let apps: Vec<String> = self
            .layout
            .apps
            .iter()
            .map(|p| match *p {
                Here(a) => format!("Here({})", at(a)),
                There(a) => format!("There({})", at(a)),
                Both(a, b) => format!("Both({}, {})", at(a), at(b)),
                TwoHere(a) => format!("TwoHere({})", at(a)),
                TwoThere(a) => format!("TwoThere({})", at(a)),
                PairHere(a) => format!("PairHere({})", at(a)),
                PairThere(a) => format!("PairThere({})", at(a)),
            })
            .collect();
        let l = &self.layout;
        let mut out = format!(
            "Case {{\n    engine: EngineKind::{:?},\n    load: {:?},\n    layout: Layout {{ apps: vec![{}], empty_there: {}, finder: {}, leads: {}, quiet: {}, focus_first: {} }},\n    seq: vec![\n",
            self.engine,
            self.load,
            apps.join(", "),
            l.empty_there,
            l.finder,
            l.leads,
            l.quiet,
            l.focus_first
        );
        for step in &self.seq {
            let ep = match &step.ep {
                Ep::Tab { keys, hold, end } => {
                    let keys: Vec<String> = keys.iter().map(|(gap, key)| format!("({gap}, Key::{key:?})")).collect();
                    format!("Ep::Tab {{ keys: vec![{}], hold: {hold}, end: End::{end:?} }}", keys.join(", "))
                }
                Ep::Dock { who, how } => format!("Ep::Dock {{ who: Who::{who:?}, how: Press::{how:?} }}"),
                Ep::Card(id) => format!("Ep::Card({id})"),
            };
            let _ = writeln!(out, "        Step {{ ep: {ep}, then: Then::{:?} }},", step.then);
        }
        out.push_str("    ],\n}");
        out
    }
}

/// A layout drawn from `r`.
fn layout(r: &mut Rng) -> Layout {
    let n = 3 + r.below(3) as usize;
    let at = |r: &mut Rng| if r.below(3) == 0 { Front } else { Card };
    let mut apps: Vec<Place> = (0..n)
        .map(|_| {
            let (a, b) = (at(r), at(r));
            r.weighted(&[(3, Here(a)), (4, There(a)), (5, Both(a, b)), (1, TwoHere(a)), (1, TwoThere(a)), (1, PairHere(a)), (1, PairThere(a))])
        })
        .collect();
    // A Desktop shown with no window of the layout has no stage to stand in front.
    if !apps.iter().any(|p| matches!(p, Here(_) | Both(..) | TwoHere(_) | PairHere(_))) {
        apps[0] = Here(Front);
    }
    let bits = |r: &mut Rng| if r.below(4) == 0 { (r.next() & ((1 << n) - 1)) as u8 } else { 0 };
    Layout { apps, empty_there: r.below(6) == 0, finder: r.below(8) == 0, leads: r.below(4) == 0, quiet: bits(r), focus_first: bits(r) }
}

/// A sequence drawn from `r` for a layout of `apps` apps: one to three bursts of one to
/// three episodes.
fn sequence(r: &mut Rng, apps: usize) -> Vec<Step> {
    let mut seq = Vec::new();
    for _ in 0..r.weighted(&[(4, 1), (4, 2), (2, 3)]) {
        let episodes = r.weighted(&[(11, 1), (6, 2), (3, 3)]);
        for i in 0..episodes {
            let ep = match r.weighted(&[(6, 0), (4, 1), (2, 2)]) {
                0 => tab(r, apps),
                1 => dock(r, apps),
                // A window of the layout, if it has it: 1 and 3 here, 2 and 4 there.
                _ => Ep::Card(10 * (r.below(apps as u64) as u32 + 1) + 1 + r.below(4) as u32),
            };
            let then = if i + 1 == episodes { Then::Settle } else { Then::Gap(r.pick(&[0, 40, 350, 1200, 3500])) };
            seq.push(Step { ep, then });
        }
    }
    seq
}

fn tab(r: &mut Rng, apps: usize) -> Ep {
    let keys = (0..r.weighted(&[(5, 0), (5, 1), (5, 2), (3, 3), (2, 4)]))
        .map(|_| match r.weighted(&[(9, 0), (4, 1), (7, 2)]) {
            0 => (r.pick(&[0, 40, 120, 300, 700]), Key::Tab),
            1 => (r.pick(&[0, 40, 120, 300, 700]), Key::Back),
            // The pointer moves over a list that shows (180 ms after the Tab, times the load).
            _ => (r.pick(&[200, 300, 700]), Key::Hover(r.below(apps as u64) as usize)),
        })
        .collect();
    let end = if r.below(4) == 0 { End::Escape(r.pick(&[0, 100, 300, 2000])) } else { End::LetGo };
    Ep::Tab { keys, hold: r.pick(&[3, 20, 60, 150, 300, 800, 4200]), end }
}

fn dock(r: &mut Rng, apps: usize) -> Ep {
    let who = if r.below(10) < 3 { Who::Front } else { Who::App(r.below(apps as u64) as usize) };
    let how = match r.weighted(&[(14, 0), (3, 1), (3, 2)]) {
        0 => Press::Click(r.pick(&[40, 90, 180])),
        1 => Press::Dragged(r.pick(&[150, 300, 3500])),
        _ => Press::Held(r.pick(&[700, 900, 3500])),
    };
    Ep::Dock { who, how }
}

// ----- the run ---------------------------------------------------------------------------------

/// A rule broken: its name (what failures are grouped by), the step whose quiet found it
/// (`None`: the start), and what was wrong.
#[derive(Debug, Clone, PartialEq)]
struct Failure {
    rule: String,
    /// Which of the things judged were off (`slid`, `shown`, `app`, `front 1`, …), for
    /// telling one cause from another under the same rule.
    shape: String,
    step: Option<usize>,
    text: String,
}

/// What a case's run came to.
#[derive(Debug, Default)]
struct Verdict {
    fail: Option<Failure>,
    /// The bursts judged.
    bursts: u32,
    /// The bursts whose end was wrong and not failed: macOS picked the Desktop while the
    /// app was behind it (module docs).
    raced: u32,
    /// The same for a Desktop picked while a slide was under way.
    mid_slide: u32,
    /// The story of the run, when asked for.
    story: String,
    /// What each focus and activation notice of the sequence came to, in order
    /// ([`Bench::trail`]), when the story is asked for.
    trail: Vec<String>,
}

/// What the desk shows once quiet: the Desktop shown (0 here, 1 there), each Desktop's stage
/// in front (`None`: nothing shows) and the app in front.
#[derive(Debug, Clone, PartialEq)]
struct Seen {
    shown: usize,
    fronts: [Option<usize>; 2],
    active: Option<i32>,
}

/// The stage expected in front of a Desktop.
#[derive(Debug, Clone, Copy, PartialEq)]
enum FrontIs {
    /// This one (`None`: nothing shows).
    Stage(Option<usize>),
    /// One of this app's stages there (it has two).
    Of(i32),
}

/// Where the inputs so far should leave things, from the state at the burst's start.
#[derive(Debug, Clone)]
struct Expect {
    shown: usize,
    fronts: [FrontIs; 2],
    active: Option<i32>,
    /// The Desktops slid to, in order.
    slides: Vec<usize>,
    /// The rule of the last input that went to an app (`None`: none did, R3).
    rule: Option<&'static str>,
    /// The windows of each Desktop that may show during the burst: those of every stage
    /// expected in front at some point of it.
    may_show: [BTreeSet<u32>; 2],
}

impl Expect {
    fn from(seen: &Seen, k: &Known) -> Self {
        let mut e = Expect { shown: seen.shown, fronts: [FrontIs::Stage(seen.fronts[0]), FrontIs::Stage(seen.fronts[1])], active: seen.active, slides: Vec::new(), rule: None, may_show: Default::default() };
        for desk in 0..2 {
            if let Some(stage) = seen.fronts[desk] {
                e.may_show[desk].extend(&k.stages[desk][stage]);
            }
        }
        e
    }

    fn front_has(&self, k: &Known, desk: usize, pid: i32) -> bool {
        match self.fronts[desk] {
            FrontIs::Stage(Some(stage)) => k.stages_of(desk, pid).contains(&stage),
            FrontIs::Stage(None) => false,
            FrontIs::Of(p) => p == pid,
        }
    }

    /// A stage of app `pid` comes in front on Desktop `desk`, unless one is already.
    fn bring(&mut self, k: &Known, desk: usize, pid: i32) {
        if self.front_has(k, desk, pid) {
            return;
        }
        let stages = k.stages_of(desk, pid);
        self.fronts[desk] = if let [one] = stages[..] { FrontIs::Stage(Some(one)) } else { FrontIs::Of(pid) };
        for stage in stages {
            self.may_show[desk].extend(&k.stages[desk][stage]);
        }
    }

    /// macOS activates app `pid`, not the one in front (R1, R2).
    fn go(&mut self, k: &Known, pid: i32) {
        self.active = Some(pid);
        let (here, there) = (self.shown, 1 - self.shown);
        if k.has(here, pid) {
            self.bring(k, here, pid);
            self.rule = Some("R1");
        } else if k.has(there, pid) {
            self.slides.push(there);
            self.shown = there;
            self.bring(k, there, pid);
            self.rule = Some("R2");
        } else {
            self.rule = Some("R0");
        }
    }

    /// A click on the card of window `w`'s stage (R6).
    fn card(&mut self, k: &Known, w: &Win) {
        self.fronts[w.desk] = FrontIs::Stage(Some(w.stage));
        self.may_show[w.desk].extend(&k.stages[w.desk][w.stage]);
        self.active = Some(pid_of(w.app));
        self.rule = Some("R6");
    }

    /// ⌘ let go on app `pid`.
    fn let_go(&mut self, k: &Known, pid: i32) {
        if self.active == Some(pid) {
            self.rule = Some("R0");
        } else {
            self.go(k, pid);
        }
    }

    /// A click on app `pid`'s Dock item (R5 for the app in front).
    fn click(&mut self, k: &Known, pid: i32) {
        if self.active != Some(pid) {
            return self.go(k, pid);
        }
        let (here, there) = (self.shown, 1 - self.shown);
        if k.has(there, pid) {
            self.slides.push(there);
            self.shown = there;
            self.bring(k, there, pid);
            self.rule = Some("R5");
            return;
        }
        // Its window in the stage in front here and another stage of it here (`[stages]
        // dock_click_cycles`, on): the other one comes in front (two at most in a layout).
        let stages = k.stages_of(here, pid);
        let front = match self.fronts[here] {
            FrontIs::Stage(Some(s)) if stages.contains(&s) => Some(Some(s)),
            FrontIs::Of(p) if p == pid => Some(None),
            _ => None,
        };
        match (front, &stages[..]) {
            (Some(front), [a, b]) => {
                self.fronts[here] = match front {
                    Some(s) => FrontIs::Stage(Some(if s == *a { *b } else { *a })),
                    None => FrontIs::Of(pid),
                };
                for stage in [*a, *b] {
                    self.may_show[here].extend(&k.stages[here][stage]);
                }
                self.rule = Some("R7");
            }
            // None of its windows in front here, a stage of it here: its most recent comes
            // (the oracle keeps no recency: one of them).
            (None, [_, ..]) => {
                self.bring(k, here, pid);
                self.rule = Some("R8");
            }
            _ => self.rule = Some("R0"),
        }
    }
}

/// The windows seen on screen since the burst began, by Desktop.
type Watched = [BTreeSet<u32>; 2];

/// Time moves on by `ms`, 10 ms at a time; every window a person sees meanwhile is noted.
fn pass(b: &mut Bench, k: &Known, seen: &mut Watched, ms: u64) {
    let mut left = ms;
    while left > 0 {
        let step = left.min(10);
        b.advance(step);
        left -= step;
        for id in b.on_screen() {
            if let Some(w) = k.win(id) {
                seen[w.desk].insert(id);
            }
        }
    }
}

/// The desk of `case` with its history played: every Desktop visited, every card clicked
/// once (the stage meant in front last), the layout's oddities set; at the case's load from
/// here on.
fn build(case: &Case, k: &Known) -> Bench {
    let l = &case.layout;
    let front_app = k.front[0].and_then(|s| k.win(k.stages[0][s][0])).map(|w| pid_of(w.app));
    let mut b = Bench::new(case.engine, DEFAULTS, 1.0, 2, |d| {
        for (app, (bundle, name)) in NAMES.iter().enumerate().take(l.apps.len()) {
            d.add_app(pid_of(app), bundle, name);
            let a = d.apps.get_mut(&pid_of(app)).expect("the app");
            a.quiet_key = l.quiet & (1 << app) != 0;
            a.focus_before_activation = l.focus_first & (1 << app) != 0;
        }
        // The last window added is in front: each Desktop's front stage last, the Desktop
        // shown after the other.
        for desk in [1, 0] {
            let front = k.front[desk];
            for w in k.wins.iter().filter(|w| w.desk == desk && Some(w.stage) != front) {
                d.add_window(w.id, pid_of(w.app), w.frame, DESKS[desk]);
            }
            if desk == 1 && l.empty_there {
                d.add_app(HELPER, "com.example.zulu", "Zulu");
                d.add_window(HELPER_WINDOW, HELPER, own_frame(5, 1), D2);
            }
            for w in k.wins.iter().filter(|w| w.desk == desk && Some(w.stage) == front) {
                d.add_window(w.id, pid_of(w.app), w.frame, DESKS[desk]);
            }
        }
        d.front = front_app;
        d.activation_leads_slide = l.leads;
    });
    for desk in [1, 0] {
        let helper = desk == 1 && l.empty_there;
        if desk == 1 && k.stages[1].is_empty() && !helper {
            continue;
        }
        if b.desktop_shown() != DESKS[desk] {
            // The app in front on the Desktop gone to has its window there as its key one
            // (its other window, on the Desktop left, would take macOS back at its raise).
            b.desk(|d| {
                let front = d.z.iter().copied().find(|id| d.windows.get(id).is_some_and(|w| w.layer == 0 && w.spaces.contains(&DESKS[desk])));
                if let Some((id, pid)) = front.map(|id| (id, d.windows[&id].pid))
                    && let Some(app) = d.apps.get_mut(&pid)
                {
                    app.focused = Some(id);
                }
            });
            b.go_to_desktop(DESKS[desk], true);
            b.advance(5000);
        }
        for id in k.split.iter().filter(|id| k.win(**id).is_some_and(|w| w.desk == desk)) {
            b.ctl(&format!("new {id}"));
            b.advance(800);
        }
        // Every card once, so every app was used; the stage meant in front last.
        let mut order: Vec<Vec<u32>> = (0..k.stages[desk].len()).filter(|s| Some(*s) != k.front[desk]).map(|s| k.stages[desk][s].clone()).collect();
        order.extend(k.front[desk].map(|s| k.stages[desk][s].clone()));
        if helper {
            order.push(vec![HELPER_WINDOW]);
        }
        for stage in order {
            if b.front() == Some(stage.clone()) {
                continue;
            }
            let card = b.stage_of(stage[0]);
            b.card_click(card);
            b.advance(2500);
        }
    }
    if l.empty_there {
        b.quit(HELPER);
        b.advance(6000);
    }
    if l.finder {
        b.activate(fake::FINDER_PID);
    }
    b.advance(4000);
    b.log.clear();
    crate::engine::attribution::trail::clear();
    b.desk(|d| {
        d.strip.transitions = 0;
        d.calls.clear();
        d.slid.clear();
        d.mid_slide = 0;
        d.mid_handler = 0;
        d.load = case.load;
    });
    b
}

/// The model's Space of each Desktop, by a window of it.
fn spaces_of(b: &Bench, k: &Known) -> [Option<SpaceId>; 2] {
    [0, 1].map(|desk| k.wins.iter().find(|w| w.desk == desk).and_then(|w| b.space_of(w.id)))
}

/// R4, and what the desk shows: each problem with its name.
fn look(b: &mut Bench, k: &Known, spaces: &[Option<SpaceId>; 2]) -> Result<Seen, Vec<(&'static str, String)>> {
    let engine = b.c.engine.kind();
    let mut wrong: Vec<(&'static str, String)> = Vec::new();
    if let Some(l) = b.c.lent {
        wrong.push(("R4 lent", format!("window {} is still lent (put home for app {})", l.window.0, l.pid)));
    }
    if let Some(space) = b.c.ahead_space() {
        wrong.push(("R4 arranged", format!("an arrangement made ahead still stands on the model's Space {}", space.0)));
    }
    if b.c.dock_press.is_some() {
        wrong.push(("R4 press", "a Dock press is still kept".to_string()));
    }
    if b.c.switcher_is_up() {
        wrong.push(("R4 switcher", "the switcher is still taken for up".to_string()));
    }
    let (shown_id, sliding, display) = b.desk(|d| (d.screens[0].shown, d.screens[0].sliding_to, d.screens[0].display));
    let Some(shown) = DESKS.iter().position(|d| *d == shown_id).filter(|_| sliding.is_none()) else {
        wrong.push(("R4 desk", format!("the desk shows Space {shown_id} (sliding to {sliding:?})")));
        return Err(wrong);
    };
    // Each Desktop's windows that show: on their Desktop, and out of the park corner where
    // the engine hides there.
    let facts: Vec<(Rect, Vec<u64>, Option<u64>)> = b.desk(|d| k.wins.iter().map(|w| (d.windows[&w.id].frame, d.windows[&w.id].spaces.clone(), d.desktop_of(w.id))).collect());
    let mut showing: [Vec<u32>; 2] = Default::default();
    for (w, (frame, listed, on)) in k.wins.iter().zip(facts) {
        let own = DESKS[w.desk];
        if on.is_some_and(|d| d != own) || listed.len() != 1 || (engine == EngineKind::Corner && on.is_none()) {
            wrong.push(("R4 desk", format!("window {} of Desktop {own} is listed in Spaces {listed:?}", w.id)));
        }
        let parked = display.parks(frame);
        if on == Some(own) && !(engine == EngineKind::Corner && parked) {
            showing[w.desk].push(w.id);
            if parked {
                wrong.push(("R4 corner", format!("window {} is on its Desktop in the park corner, at {frame}", w.id)));
            } else if frame != w.frame {
                wrong.push(("R4 frame", format!("window {} shows at {frame}, its own frame is {}", w.id, w.frame)));
            }
        } else if engine == EngineKind::Spaces && frame != w.frame {
            wrong.push(("R4 frame", format!("window {} waits hidden at {frame}, its own frame is {}", w.id, w.frame)));
        }
        if b.space_of(w.id) != spaces[w.desk] {
            wrong.push(("R4 model", format!("the model has window {} on Space {:?}, its Desktop's is {:?}", w.id, b.space_of(w.id), spaces[w.desk])));
        }
        if b.model_frame(w.id) != Some(w.frame) {
            wrong.push(("R4 frame", format!("the model keeps {:?} for window {}, its own frame is {}", b.model_frame(w.id), w.id, w.frame)));
        }
    }
    let mut fronts = [None, None];
    for desk in 0..2 {
        showing[desk].sort_unstable();
        fronts[desk] = k.stage_with(desk, &showing[desk]);
        if fronts[desk].is_none() && !showing[desk].is_empty() {
            wrong.push(("R4 home", format!("Desktop {} shows {:?}, which is no stage of it whole (its stages: {:?})", DESKS[desk], showing[desk], k.stages[desk])));
        }
        let Some(space) = spaces[desk] else { continue };
        let model = b.front_in(space).unwrap_or_default();
        if model != showing[desk] {
            wrong.push(("R4 model", format!("the model has {model:?} in front on Desktop {}, the desk shows {:?}", DESKS[desk], showing[desk])));
        }
    }
    // The model's stages: the layout's, window for window.
    let mut meant: Vec<Vec<u32>> = k.stages.iter().flatten().cloned().collect();
    meant.sort();
    if b.all_stages() != meant {
        wrong.push(("R4 stages", format!("the model's stages are {:?}, the layout's {meant:?}", b.all_stages())));
    }
    let hidden: BTreeSet<u32> = k.wins.iter().map(|w| w.id).filter(|id| !showing.iter().any(|s| s.contains(id))).collect();
    if b.hidden() != hidden {
        wrong.push(("R4 model", format!("the model counts {:?} hidden, the desk hides {hidden:?}", b.hidden())));
    }
    if spaces[shown].is_some() && b.space_shown() != spaces[shown] {
        wrong.push(("R4 model", format!("the model shows Space {:?}, the desk Desktop {shown_id}", b.space_shown())));
    }
    let on_screen: Vec<u32> = b.on_screen().into_iter().collect();
    if on_screen != showing[shown] {
        wrong.push(("R4 home", format!("a person sees {on_screen:?} on Desktop {shown_id}, its windows that show are {:?}", showing[shown])));
    }
    let (_, _, open) = b.disagreed();
    if open > 0 {
        wrong.push(("R4 shadow", "the model and the window server's listing disagree on the Desktop shown".to_string()));
    }
    if wrong.is_empty() { Ok(Seen { shown, fronts, active: b.front_app() }) } else { Err(wrong) }
}

/// What R3 compares: each Desktop's cards in slot order with their numbers, its stages with
/// their numbers, its front stage, and every window's frame and Spaces on the desk.
fn arrangement(b: &mut Bench, k: &Known, spaces: &[Option<SpaceId>; 2]) -> String {
    let mut out = String::new();
    if let Some(m) = b.c.model.as_ref() {
        for (desk, space) in spaces.iter().enumerate() {
            let Some(space) = *space else { continue };
            let cards: Vec<String> = super::super::cards_in(m, space).iter().map(|c| format!("{:?}:{:?}", c.number, c.windows.iter().map(|w| w.id).collect::<Vec<_>>())).collect();
            let stages: Vec<String> = m
                .stages_in(space)
                .map(|s| {
                    let mut ids: Vec<u32> = s.windows.iter().map(|w| w.0).collect();
                    ids.sort_unstable();
                    format!("{:?}:{ids:?}", m.stage_number(s.id))
                })
                .collect();
            let front = m.active_stage_in(space).and_then(|s| m.stage(s)).map(|s| s.windows.iter().map(|w| w.0).collect::<BTreeSet<_>>());
            let _ = writeln!(out, "Desktop {}: cards {cards:?} stages {stages:?} front {front:?}", DESKS[desk]);
        }
    }
    let desk: Vec<String> = b.desk(|d| k.wins.iter().map(|w| format!("{} at {} in {:?}", w.id, d.windows[&w.id].frame, d.windows[&w.id].spaces)).collect());
    out + &desk.join("; ")
}

/// Plays one episode; `e` follows where it should lead.
fn play(b: &mut Bench, k: &Known, e: &mut Expect, seen: &mut Watched, ep: &Ep) {
    match ep {
        Ep::Tab { keys, hold, end } => {
            b.cmd_tab_by_use();
            for (gap, key) in keys {
                pass(b, k, seen, *gap);
                match key {
                    Key::Tab => b.cmd_tab_again(),
                    Key::Back => b.cmd_tab_back(),
                    Key::Hover(app) => b.desk(|d| d.switcher_hovers(pid_of(*app))),
                }
            }
            match end {
                End::LetGo => {
                    // What macOS's switcher selects (the desk's own, not the app's reading).
                    let selected = b.desk(|d| d.switcher.pids.get(d.switcher.selected).copied());
                    b.cmd_tab_release_in(*hold);
                    pass(b, k, seen, *hold);
                    if let Some(pid) = selected {
                        e.let_go(k, pid);
                    }
                }
                End::Escape(up) => {
                    pass(b, k, seen, *hold);
                    b.cmd_tab_escape_key();
                    pass(b, k, seen, *up);
                    b.cmd_tab_command_up();
                }
            }
        }
        Ep::Dock { who, how } => {
            let pid = match who {
                Who::App(app) => Some(pid_of(*app)),
                Who::Front => b.front_app(),
            };
            let Some(pid) = pid else { return };
            b.dock_press(pid);
            match how {
                Press::Click(hold) => {
                    b.dock_release_in(pid, *hold);
                    pass(b, k, seen, *hold);
                    e.click(k, pid);
                }
                Press::Dragged(hold) => {
                    pass(b, k, seen, *hold);
                    b.desk(|d| d.pointer = Point::new(700.0, 400.0));
                    b.release();
                }
                Press::Held(hold) => {
                    pass(b, k, seen, *hold);
                    b.release();
                }
            }
        }
        Ep::Card(id) => {
            // Only a card a person could click: of the Desktop the desk shows (and the
            // inputs so far lead to), no slide under way, in the strip and not in front.
            let Some(w) = k.win(*id).copied() else { return };
            let (shown, sliding) = b.desk(|d| (d.screens[0].shown, d.screens[0].sliding_to));
            if sliding.is_some() || shown != DESKS[w.desk] || e.shown != w.desk {
                return;
            }
            let card = b.c.model.as_ref().and_then(|m| {
                let stage = m.stage_of(WindowId(*id))?;
                let space = m.space_of(WindowId(*id))?;
                super::super::cards_in(m, space).iter().any(|c| c.stage == stage.0 && !c.active).then_some(stage.0)
            });
            let Some(card) = card else { return };
            b.card_click(card);
            e.card(k, &w);
        }
    }
}

/// What one problem's text is about, in a word or two ([`Failure::shape`]).
fn shape_of(text: &str) -> &'static str {
    let starts = |s: &str| text.starts_with(s);
    if starts("the Desktop slid") {
        "slid"
    } else if starts("Desktop") && text.contains("is shown") {
        "shown"
    } else if starts("app ") {
        "app"
    } else if starts("Desktop 1 has") {
        "front 1"
    } else if starts("Desktop 2 has") {
        "front 2"
    } else if starts("not as before") {
        "not as before"
    } else if starts("windows ") {
        "seen"
    } else {
        "state"
    }
}

/// Runs `case` and judges it (`story`: keep the run's story for a report).
fn run(case: &Case, story: bool) -> Verdict {
    run_on(case, story, |_| {})
}

/// [`run`] on a desk `edit` changes once the layout stands (an app that says its key window
/// late, say): for a pinned case the layout's own oddities do not cover.
fn run_on(case: &Case, story: bool, edit: impl FnOnce(&mut fake::Desk)) -> Verdict {
    let k = Known::of(&case.layout);
    let mut b = build(case, &k);
    b.desk(edit);
    let spaces = spaces_of(&b, &k);
    let mut v = Verdict::default();
    let fail = |v: &mut Verdict, b: &Bench, rule: &str, step: Option<usize>, text: String| {
        let shape = text.split("; ").map(|t| shape_of(t)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("+");
        v.fail = Some(Failure { rule: rule.to_string(), shape, step, text });
        if story {
            v.story = b.story();
        }
    };
    // The start, against what the layout means.
    let mut seen_now = match look(&mut b, &k, &spaces) {
        Ok(seen) => seen,
        Err(wrong) => {
            let text = wrong.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("; ");
            fail(&mut v, &b, "SETUP", None, text);
            return v;
        }
    };
    let active = if case.layout.finder { Some(fake::FINDER_PID) } else { seen_now.active };
    let meant = Seen { shown: 0, fronts: k.front, active };
    if seen_now != meant {
        fail(&mut v, &b, "SETUP", None, format!("the start is {seen_now:?}, the layout means {meant:?}"));
        return v;
    }
    let mut e = Expect::from(&seen_now, &k);
    let mut watched: Watched = Default::default();
    let mut before = arrangement(&mut b, &k, &spaces);
    let mut marks = b.desk(|d| (d.slid.len(), d.mid_slide, d.mid_handler));
    for (i, step) in case.seq.iter().enumerate() {
        play(&mut b, &k, &mut e, &mut watched, &step.ep);
        match step.then {
            Then::Gap(ms) if i + 1 < case.seq.len() => {
                pass(&mut b, &k, &mut watched, ms);
                continue;
            }
            _ => pass(&mut b, &k, &mut watched, SETTLE),
        }
        v.bursts += 1;
        seen_now = match look(&mut b, &k, &spaces) {
            Ok(seen) => seen,
            Err(wrong) => {
                let text = wrong.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("; ");
                fail(&mut v, &b, wrong[0].0, Some(i), text);
                return v;
            }
        };
        let (slid, mid_slide, mid_handler) = b.desk(|d| (d.slid[marks.0..].to_vec(), d.mid_slide - marks.1, d.mid_handler - marks.2));
        let slid: Vec<usize> = slid.iter().map(|to| DESKS.iter().position(|d| d == to).unwrap_or(9)).collect();
        // Where macOS ended.
        let mut wrong: Vec<String> = Vec::new();
        if slid != e.slides {
            wrong.push(format!("the Desktop slid to {:?}, expected {:?}", slid.iter().map(|d| d + 1).collect::<Vec<_>>(), e.slides.iter().map(|d| d + 1).collect::<Vec<_>>()));
        }
        if seen_now.shown != e.shown {
            wrong.push(format!("Desktop {} is shown, expected {}", seen_now.shown + 1, e.shown + 1));
        }
        if seen_now.active != e.active {
            wrong.push(format!("app {:?} is in front, expected {:?}", seen_now.active, e.active));
        }
        for desk in 0..2 {
            let ok = match e.fronts[desk] {
                FrontIs::Stage(stage) => seen_now.fronts[desk] == stage,
                FrontIs::Of(pid) => seen_now.fronts[desk].is_some_and(|s| k.stages_of(desk, pid).contains(&s)),
            };
            if !ok {
                let names = |s: Option<usize>| s.map_or("nothing".to_string(), |s| format!("{:?}", k.stages[desk][s]));
                let expected = match e.fronts[desk] {
                    FrontIs::Stage(stage) => names(stage),
                    FrontIs::Of(pid) => format!("a stage of app {pid}"),
                };
                wrong.push(format!("Desktop {} has {} in front, expected {expected}", desk + 1, names(seen_now.fronts[desk])));
            }
        }
        if e.rule.is_none() {
            let after = arrangement(&mut b, &k, &spaces);
            if after != before {
                wrong.push(format!("not as before the burst:\n  before: {}\n  after:  {}", before.replace('\n', "\n          "), after.replace('\n', "\n          ")));
            }
        }
        let rule = e.rule.unwrap_or("R3");
        if !wrong.is_empty() {
            // Not judged where the desk cannot (module docs): counted.
            if mid_handler > 0 {
                v.raced += 1;
            } else if mid_slide > 0 {
                v.mid_slide += 1;
            } else {
                fail(&mut v, &b, rule, Some(i), wrong.join("; "));
                return v;
            }
        } else {
            // On the way: no window that is in no stage the burst had in front.
            let strays: Vec<u32> = (0..2).flat_map(|desk| watched[desk].difference(&e.may_show[desk]).copied().collect::<Vec<_>>()).collect();
            if !strays.is_empty() && mid_handler == 0 && mid_slide == 0 {
                fail(&mut v, &b, &format!("{rule}s"), Some(i), format!("windows {strays:?} showed on the way, in no stage the burst had in front"));
                return v;
            }
        }
        e = Expect::from(&seen_now, &k);
        watched = Default::default();
        before = arrangement(&mut b, &k, &spaces);
        marks = b.desk(|d| (d.slid.len(), d.mid_slide, d.mid_handler));
    }
    // The shadow and the reads over the whole run, as every scenario asserts (`expect`).
    let last = case.seq.len().checked_sub(1);
    let rests = b.c.desks_json()["reads"]["checks"]["rests"].as_u64().unwrap_or(0);
    let homes = b.c.desks_json()["disagree"]["homes"].as_u64().unwrap_or(0);
    if b.disagreed().0 > 0 {
        fail(&mut v, &b, "R4 shadow", last, "the model and the window server's listing disagreed on the Desktop shown during the run".to_string());
    } else if rests > 0 {
        fail(&mut v, &b, "R4 reads", last, "the window server's Desktop reads rested".to_string());
    } else if homes > 0 {
        fail(&mut v, &b, "R4 shadow", last, "the engine and the model disagree on a hidden window's Desktop at the end".to_string());
    }
    if story && v.story.is_empty() {
        v.story = b.story();
    }
    if story {
        v.trail = b.trail();
    }
    v
}

/// One simplification of a case ([`shrink`]).
type Edit = fn(&mut Case);

/// A group of the long sweep's failures: how many, the first seeds with their loads, and
/// the first few shrunk, each with its rule.
type Group = (u64, Vec<(u64, f64)>, Vec<(Case, String)>);

/// The shortest case found that still breaks rule `rule`: steps dropped one at a time, then
/// keys, then the layout's oddities, the load, and apps nothing names, while it still fails.
fn shrink(case: &Case, rule: &str) -> Case {
    let fails = |c: &Case| !c.seq.is_empty() && run(c, false).fail.is_some_and(|f| f.rule == rule);
    let mut best = case.clone();
    loop {
        let mut smaller: Vec<Case> = Vec::new();
        for i in (0..best.seq.len()).rev() {
            let mut c = best.clone();
            let gone = c.seq.remove(i);
            // The quiet after the step dropped stays where it was.
            if gone.then == Then::Settle && i > 0 {
                c.seq[i - 1].then = Then::Settle;
            }
            smaller.push(c);
        }
        for i in 0..best.seq.len() {
            if let Ep::Tab { keys, .. } = &best.seq[i].ep {
                for at in 0..keys.len() {
                    let mut c = best.clone();
                    if let Ep::Tab { keys, .. } = &mut c.seq[i].ep {
                        keys.remove(at);
                    }
                    smaller.push(c);
                }
            }
            if let Then::Gap(ms) = best.seq[i].then
                && ms != 0
                && i + 1 < best.seq.len()
            {
                let mut c = best.clone();
                c.seq[i].then = Then::Settle;
                smaller.push(c);
            }
        }
        let l = &best.layout;
        let edits: [(bool, Edit); 6] = [
            (l.empty_there, |c| c.layout.empty_there = false),
            (l.finder, |c| c.layout.finder = false),
            (l.leads, |c| c.layout.leads = false),
            (l.quiet != 0, |c| c.layout.quiet = 0),
            (l.focus_first != 0, |c| c.layout.focus_first = 0),
            (best.load != 1.0, |c| c.load = 1.0),
        ];
        for (on, edit) in edits {
            if on {
                let mut c = best.clone();
                edit(&mut c);
                smaller.push(c);
            }
        }
        // The last app, when no step names it.
        let last = best.layout.apps.len() - 1;
        let named = best.seq.iter().any(|s| match &s.ep {
            Ep::Tab { keys, .. } => keys.iter().any(|(_, key)| *key == Key::Hover(last)),
            Ep::Dock { who, .. } => *who == Who::App(last),
            Ep::Card(id) => (*id / 10) as usize == last + 1,
        });
        if last >= 2 && !named {
            let mut c = best.clone();
            c.layout.apps.pop();
            smaller.push(c);
        }
        match smaller.into_iter().find(fails) {
            Some(c) => best = c,
            None => return best,
        }
    }
}

/// A failure's report: where it came from, what broke, and the shortest case that still
/// breaks the same rule.
fn report(seed: Option<u64>, case: &Case, failure: &Failure) -> String {
    let short = shrink(case, &failure.rule);
    let again = run(&short, std::env::var("SWEEP_STORY").is_ok());
    let text = again.fail.as_ref().map_or(failure.text.clone(), |f| f.text.clone());
    let mut out = format!(
        "sweep: rule {} broken (seed {}, {:?}, load {}):\n  {}\nthe shortest case found ({} of {} steps):\n{}\n",
        failure.rule,
        seed.map_or("none".to_string(), |s| s.to_string()),
        case.engine,
        case.load,
        text,
        short.seq.len(),
        case.seq.len(),
        short.paste()
    );
    if !again.story.is_empty() {
        let _ = write!(out, "its story:\n{}\n", again.story);
    }
    out
}

/// Asserts that a pinned case holds every rule (a [`Case`] literal from a failure's report).
fn holds(case: Case) {
    let v = run(&case, true);
    if let Some(f) = v.fail {
        panic!("rule {} broken at step {:?}: {}\n{}\n{}", f.rule, f.step, f.text, case.paste(), v.story);
    }
    assert_eq!((v.raced, v.mid_slide), (0, 0), "the pinned case is one the desk cannot judge:\n{}", case.paste());
}

/// Asserts that a pinned case still breaks rule `rule`: a cause known and open (PLAN). The
/// day it is fixed this fails, and the case moves to [`holds`].
fn still_breaks(case: Case, rule: &str) {
    let v = run(&case, false);
    let broke = v.fail.map(|f| f.rule);
    assert_eq!(broke.as_deref(), Some(rule), "an open cause reads otherwise now (fixed: pin it with `holds`, and take it out of PLAN):\n{}", case.paste());
}

/// The engines a sweep runs: both, or `SWEEP_ENGINE`'s.
fn engines() -> Vec<EngineKind> {
    match std::env::var("SWEEP_ENGINE").as_deref() {
        Ok("corner") => vec![EngineKind::Corner],
        Ok("spaces") => vec![EngineKind::Spaces],
        _ => vec![EngineKind::Corner, EngineKind::Spaces],
    }
}

fn env_u64(name: &str) -> Option<u64> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

/// The seeds `make check` runs, each under both engines at one load (the three in turn).
const FIXED: std::ops::Range<u64> = 1..41;

/// The fixed seeds hold every rule under both engines.
#[test]
fn the_fixed_seeds_hold() {
    let started = std::time::Instant::now();
    let (mut cases, mut bursts, mut raced, mut mid_slide) = (0, 0, 0, 0);
    for seed in FIXED {
        for engine in [EngineKind::Corner, EngineKind::Spaces] {
            let case = Case::generate(seed, engine, LOADS[(seed % 3) as usize]);
            let v = run(&case, false);
            if let Some(f) = &v.fail {
                panic!("{}", report(Some(seed), &case, f));
            }
            cases += 1;
            bursts += v.bursts;
            raced += v.raced;
            mid_slide += v.mid_slide;
        }
    }
    println!("sweep: {cases} cases, {bursts} bursts judged ({raced} not failed for a race the app lost, {mid_slide} for a Desktop picked mid-slide), {:.1} s", started.elapsed().as_secs_f64());
}

/// The long sweep (`SWEEP=<seeds>`, from `SWEEP_FROM` or 1000; `SWEEP_ENGINE=corner|spaces`,
/// `SWEEP_LOAD=1|3|10` for one of them): every failure grouped by rule and engine, each
/// group with its count, its first seeds and its shortest case.
#[test]
fn long() {
    let Some(count) = env_u64("SWEEP") else { return };
    let from = env_u64("SWEEP_FROM").unwrap_or(1000);
    let loads: Vec<f64> = env_u64("SWEEP_LOAD").map_or(LOADS.to_vec(), |l| vec![l as f64]);
    let started = std::time::Instant::now();
    let (mut cases, mut bursts) = (0u64, 0u64);
    // Per load: bursts, raced, mid-slide.
    let mut by_load: BTreeMap<u64, (u64, u64, u64)> = BTreeMap::new();
    let mut groups: BTreeMap<(String, String), Group> = BTreeMap::new();
    for seed in from..from + count {
        for engine in engines() {
            for load in &loads {
                let case = Case::generate(seed, engine, *load);
                let v = run(&case, false);
                cases += 1;
                bursts += u64::from(v.bursts);
                let l = by_load.entry(*load as u64).or_default();
                *l = (l.0 + u64::from(v.bursts), l.1 + u64::from(v.raced), l.2 + u64::from(v.mid_slide));
                if let Some(f) = v.fail {
                    println!("failed: seed {seed} {engine:?} load {load} rule {}", f.rule);
                    let g = groups.entry((format!("{} [{}]", f.rule, f.shape), format!("{engine:?}"))).or_default();
                    g.0 += 1;
                    if g.1.len() < 8 {
                        g.1.push((seed, *load));
                    }
                    if g.2.len() < 3 {
                        g.2.push((shrink(&case, &f.rule), f.rule.clone()));
                    }
                }
            }
        }
    }
    println!("sweep: seeds {from}..{}, {cases} cases, {bursts} bursts judged, {:.0} s", from + count, started.elapsed().as_secs_f64());
    for (load, (bursts, raced, mid_slide)) in &by_load {
        println!("  load {load}: {bursts} bursts; {raced} wrong and not failed, the app behind when macOS picked; {mid_slide} wrong and not failed, picked mid-slide");
    }
    let failed: u64 = groups.values().map(|g| g.0).sum();
    for ((rule, engine), (n, seeds, shorts)) in &groups {
        let (short, _) = shorts.iter().min_by_key(|(c, _)| (c.seq.len(), c.layout.apps.len(), c.paste().len())).expect("a case");
        let text = run(short, false).fail.map_or(String::new(), |f| f.text);
        println!("\n== {rule} ({engine}): {n} cases; first seeds (seed, load) {seeds:?}\n  {text}\n{}", short.paste());
    }
    assert_eq!(failed, 0, "the long sweep found {failed} failing cases in {} groups (above)", groups.len());
}

/// One seed (`SWEEP_SEED`, with `SWEEP_ENGINE` and `SWEEP_LOAD`): its case, its verdict and
/// its story (`BENCH_LOG=debug` for the app's own lines).
#[test]
fn one() {
    let Some(seed) = env_u64("SWEEP_SEED") else { return };
    for engine in engines() {
        let case = Case::generate(seed, engine, env_u64("SWEEP_LOAD").unwrap_or(1) as f64);
        let v = run(&case, true);
        println!("{}\n{}\n{:?}", case.paste(), v.story, v.fail);
        if let Some(f) = &v.fail {
            println!("{}", report(Some(seed), &case, f));
        }
    }
}

/// [`holds`] under both engines.
fn holds_under_both(case: Case) {
    for engine in [EngineKind::Corner, EngineKind::Spaces] {
        holds(Case { engine, ..case.clone() });
    }
}

// ----- pinned: what the sweep found, each as its shortest case ---------------------------------

/// The pass-over of 12-04 (`ahead.rs`) as the sweep found it with the fix of that day (an
/// undo moved ahead of the questions asked of the app selected) taken out; since round
/// switcher-rework the app is answered as if the arrangement for the app before were undone
/// (`Model::stand_for`), whenever its undo goes out. Delta has a window in a card here
/// and one in front on the other Desktop; the Tabs pass over Alpha, whose only window waits
/// in a card there, and the pointer comes to Delta. R1 broke under the Spaces engine: "the
/// Desktop slid to [2], expected []".
#[test]
fn a_selection_past_an_app_of_the_other_desktop_then_onto_one_with_a_card_here() {
    holds_under_both(Case {
        engine: EngineKind::Spaces,
        load: 1.0,
        layout: Layout { apps: vec![There(Card), TwoHere(Card), Here(Card), Both(Card, Front)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
        seq: vec![Step { ep: Ep::Tab { keys: vec![(120, Key::Tab), (40, Key::Tab), (300, Key::Hover(3))], hold: 4200, end: End::LetGo }, then: Then::Settle }],
    });
}

/// The Desktop that shows nothing of 12-02 (`ahead.rs`, `Model::arrange_ahead`) as the sweep
/// found it with the arrangement from an empty front refused again: ⌘Tab to an app whose
/// windows are in cards there. R2 broke under the Spaces engine: "the Desktop slid to [],
/// expected [2]".
#[test]
fn to_an_app_in_a_card_of_the_other_desktop_while_it_shows_nothing() {
    holds_under_both(Case {
        engine: EngineKind::Spaces,
        load: 1.0,
        layout: Layout { apps: vec![Both(Card, Card), Both(Card, Front), There(Card)], empty_there: true, finder: false, leads: false, quiet: 0, focus_first: 0 },
        seq: vec![
            Step { ep: Ep::Tab { keys: vec![(120, Key::Tab)], hold: 20, end: End::LetGo }, then: Then::Gap(1200) },
            Step { ep: Ep::Tab { keys: vec![], hold: 800, end: End::LetGo }, then: Then::Settle },
        ],
    });
}

/// The other Desktop's cards after a press that was no click (found by the sweep, 12-04;
/// `Model::restore_slots`): its strip is full, and Bravo's stage there has no card. A press
/// on Bravo's Dock item arranges that Desktop (the stage left takes the place of the least
/// recently used card); held past a click, it is undone. R3 broke under both engines: the
/// cards read "5:[24, 22]", "2:[52]", "3:[42]" where they had read "4:[32]", "2:[52]",
/// "3:[42]": Bravo's card in place of Charlie's, for a press that did nothing.
#[test]
fn a_press_that_is_no_click_leaves_the_other_desktops_full_strip_as_it_was() {
    holds_under_both(Case {
        engine: EngineKind::Corner,
        load: 1.0,
        layout: Layout { apps: vec![Both(Front, Card), PairThere(Card), Both(Card, Card), Both(Card, Card), There(Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
        seq: vec![Step { ep: Ep::Dock { who: Who::App(1), how: Press::Held(900) }, then: Then::Settle }],
    });
    // The same from a Desktop that shows nothing (PLAN had it since 12-02): the undo's fresh
    // empty stage stands where the one left stood, and the cards are the ones of before
    // ("5:[12]", "2:[42]", "3:[32]" where they had read "4:[22]", "2:[42]", "3:[32]").
    holds_under_both(Case {
        engine: EngineKind::Corner,
        load: 1.0,
        layout: Layout { apps: vec![Both(Card, Front), Both(Card, Card), Both(Card, Card), Both(Card, Card)], empty_there: true, finder: false, leads: false, quiet: 0, focus_first: 0 },
        seq: vec![Step { ep: Ep::Dock { who: Who::App(0), how: Press::Dragged(300) }, then: Then::Settle }],
    });
}

/// To an app, back, and to it again, quickly (found by the sweep, 12-04;
/// `Controller::asked_for`): the app's second activation came within the echo window of our
/// own request to make it frontmost at the first, was taken for our echo and dropped. R1
/// broke under both engines: "app Some(101) is in front, expected Some(103); Desktop 1 has
/// [11] in front, expected [31]" (the switch to the app left, still landing, took it back).
/// At a person's pace too: ⌘ let go 60 ms after each Tab, 0.5 s and 0.3 s between them.
#[test]
fn to_an_app_back_and_to_it_again_within_the_echo_window() {
    let to_and_fro = |hold: u64, first: u64, second: u64| Case {
        engine: EngineKind::Corner,
        load: 1.0,
        layout: Layout { apps: vec![Here(Card), Both(Card, Card), Here(Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
        seq: vec![
            Step { ep: Ep::Tab { keys: vec![], hold, end: End::LetGo }, then: Then::Gap(first) },
            Step { ep: Ep::Tab { keys: vec![], hold, end: End::LetGo }, then: Then::Gap(second) },
            Step { ep: Ep::Tab { keys: vec![], hold, end: End::LetGo }, then: Then::Settle },
        ],
    };
    holds_under_both(to_and_fro(60, 500, 300));
    holds_under_both(to_and_fro(60, 150, 150));
    holds_under_both(to_and_fro(150, 0, 0));
    // By the Dock: ⌘Tab to Charlie, a click on Alpha at once, a click on Charlie 350 ms on
    // ("Desktop 1 has [11] in front, expected a stage of app 103": Charlie active, Alpha's
    // stage shown).
    holds_under_both(Case {
        engine: EngineKind::Corner,
        load: 1.0,
        layout: Layout { apps: vec![Both(Card, Card), There(Card), TwoHere(Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
        seq: vec![
            Step { ep: Ep::Tab { keys: vec![], hold: 150, end: End::LetGo }, then: Then::Gap(0) },
            Step { ep: Ep::Dock { who: Who::App(0), how: Press::Click(40) }, then: Then::Gap(350) },
            Step { ep: Ep::Dock { who: Who::App(2), how: Press::Click(180) }, then: Then::Settle },
        ],
    });
}

// ----- pinned: a second input begun while a Desktop slides, or as it arrives --------------------
//
// Found by the sweep, 12-04, and open until round switcher-rework's reconciler
// (`controller/reconcile.rs`): the app selected or pressed is asked again once the Desktop
// arrived, and what the input still open put up is no arrival's to confirm.

/// ⌘Tab to Alpha, whose only window is on the other Desktop, and a second ⌘Tab begun at
/// once, while that Desktop slides in, held 4.2 s and let go on Bravo, which has a window in
/// a card there. At its Tab the app still showed the Desktop left, where Bravo's window is in
/// front: nothing to put home. That answer was kept for the selection and nothing asked
/// again once the Desktop arrived, so at ⌘'s release Bravo's window there waited on no
/// Desktop and macOS slid back to the Desktop left ("the Desktop slid to [2, 1], expected
/// [2]"; R1, the Spaces engine). Now the arrival asks again: Bravo's window in the card is
/// put home then, and ⌘'s release finds it.
#[test]
fn a_second_cmd_tab_begun_while_the_desktop_slides_is_asked_again_once_it_arrived() {
    holds_under_both(Case {
        engine: EngineKind::Spaces,
        load: 1.0,
        layout: Layout { apps: vec![There(Card), Both(Card, Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
        seq: vec![
            Step { ep: Ep::Tab { keys: vec![], hold: 150, end: End::LetGo }, then: Then::Gap(0) },
            Step { ep: Ep::Tab { keys: vec![], hold: 4200, end: End::LetGo }, then: Then::Settle },
        ],
    });
}

/// The same family, both engines: from the other Desktop, ⌘Tab let go on Charlie, whose
/// window is here, and a second ⌘Tab begun at once whose selection moves to Delta, of this
/// Desktop too. Delta's stage was arranged ahead here for the switcher still up; the first
/// ⌘Tab's slide arrived, the arrival took that arrangement for its own and focused Delta's
/// window: Delta in front with ⌘ still held, and Escape 4.2 s later undid nothing ("app
/// Some(104) is in front, expected Some(103)"; R2). Now nothing is arranged on the Desktop
/// macOS is on its way to for the ⌘Tab before (Charlie's stage was in front there already:
/// no arrangement stood for it to be seen by); Delta is asked again once that Desktop
/// shows, where its windows are here and nothing is needed. Charlie stays in front, and no
/// window of Delta's shows on the way.
#[test]
fn a_second_cmd_tab_begun_while_the_desktop_slides_arranges_nothing_on_the_desktop_arriving() {
    holds_under_both(Case {
        engine: EngineKind::Corner,
        load: 1.0,
        layout: Layout { apps: vec![PairThere(Front), Both(Card, Card), Here(Card), TwoHere(Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
        seq: vec![
            Step { ep: Ep::Tab { keys: vec![], hold: 300, end: End::LetGo }, then: Then::Settle },
            Step { ep: Ep::Tab { keys: vec![(40, Key::Tab)], hold: 20, end: End::LetGo }, then: Then::Settle },
            Step { ep: Ep::Dock { who: Who::App(0), how: Press::Click(40) }, then: Then::Settle },
            Step { ep: Ep::Tab { keys: vec![], hold: 60, end: End::LetGo }, then: Then::Gap(0) },
            Step { ep: Ep::Tab { keys: vec![(40, Key::Tab)], hold: 4200, end: End::Escape(300) }, then: Then::Settle },
        ],
    });
}

/// The same family, the Spaces engine; the most frequent in the long sweep: a Dock click on
/// Alpha, whose window is on the other Desktop, and 350 ms later, as that slide ends, a
/// press on Bravo's item, let go 90 ms on. The app was still settling the Desktop's change
/// at the press and kept nothing of it; Bravo's window in a card there was not put home, and
/// macOS slid back to the Desktop left for Bravo's window there ("the Desktop slid to
/// [2, 1], expected [2]"; R1). Now where and when the press was made is kept, and it is read
/// once the Desktop is recognized, the button still down: Bravo's window is put home before
/// the release.
#[test]
fn a_dock_press_made_as_the_desktop_arrives_is_read_once_it_arrived() {
    holds_under_both(Case {
        engine: EngineKind::Spaces,
        load: 1.0,
        layout: Layout { apps: vec![There(Front), Both(Card, Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
        seq: vec![
            Step { ep: Ep::Dock { who: Who::App(0), how: Press::Click(90) }, then: Then::Gap(350) },
            Step { ep: Ep::Dock { who: Who::App(1), how: Press::Click(90) }, then: Then::Settle },
        ],
    });
}

// ----- pinned: known and open (PLAN, "Under the hood") -------------------------------------------

/// Open (found by the sweep's last run, 12-04; the Spaces engine at three times the measured
/// delays; PLAN, "A switch still landing"): on the other Desktop, ⌘ let go on Delta, which
/// has a card there (its stage comes in front), and 130 ms later ⌘ let go on Alpha, whose
/// window is on this Desktop. macOS slides here for Alpha; then Delta is activated again
/// (by the log's order the first switch, still landing) and macOS slides back ("the Desktop
/// slid to [1, 2], expected [1]").
#[test]
fn open_a_switch_still_landing_takes_macos_back_from_the_next_apps_desktop() {
    still_breaks(
        Case {
            engine: EngineKind::Spaces,
            load: 3.0,
            layout: Layout { apps: vec![Here(Card), TwoThere(Front), There(Card), Both(Card, Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
            seq: vec![
                Step { ep: Ep::Tab { keys: vec![(0, Key::Tab)], hold: 150, end: End::LetGo }, then: Then::Settle },
                Step { ep: Ep::Tab { keys: vec![(700, Key::Tab)], hold: 4200, end: End::LetGo }, then: Then::Gap(40) },
                Step { ep: Ep::Tab { keys: vec![(0, Key::Tab)], hold: 60, end: End::LetGo }, then: Then::Settle },
            ],
        },
        "R2",
    );
}

/// Open (found once a card click was among the inputs, 12-04; the Spaces engine; PLAN): a
/// click on the card of Bravo's stage, Bravo having a window on the other Desktop too, and
/// at once ⌘Tab let go on Bravo 150 ms after its Tab, while the card's switch still flies.
/// Bravo is not active yet (its focus waits for its window's show) and its window here is
/// on no Desktop until it lands: macOS slides to Bravo's other Desktop, and the switch
/// brings it back ("the Desktop slid to [2, 1], expected []").
#[test]
fn open_an_app_asked_for_while_its_cards_switch_still_flies_takes_macos_to_its_other_desktop() {
    still_breaks(
        Case {
            engine: EngineKind::Spaces,
            load: 1.0,
            layout: Layout { apps: vec![Both(Card, Card), Both(Front, Front)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
            seq: vec![
                Step { ep: Ep::Dock { who: Who::App(0), how: Press::Click(90) }, then: Then::Settle },
                Step { ep: Ep::Card(21), then: Then::Gap(0) },
                Step { ep: Ep::Tab { keys: vec![], hold: 150, end: End::LetGo }, then: Then::Settle },
            ],
        },
        "R0",
    );
}

/// Open (the long sweep's seed 21055, traced in round switcher-rework, 12-04; both engines;
/// PLAN, "A switch still landing"): a click on the card of Bravo's second stage, and at once
/// ⌘Tab, let go 300 ms later on Alpha, whose window is on the other Desktop. macOS slides
/// there for Alpha, whose activation is told only at the slide's end; 235 ms after the
/// release the card's switch lands (`strip Unveil`) and its held batch goes out with its
/// focus: Bravo's window raised, made main, and Bravo frontmost again, on the way to
/// Alpha's Desktop ("app Some(102) is in front, expected Some(101)"). The same cause as the
/// case above, at the measured delays and with a card click before the ⌘Tab.
#[test]
fn open_a_card_switch_still_landing_puts_its_app_in_front_of_the_app_gone_to() {
    for engine in [EngineKind::Corner, EngineKind::Spaces] {
        still_breaks(
            Case {
                engine,
                load: 1.0,
                layout: Layout { apps: vec![There(Card), TwoHere(Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
                seq: vec![
                    Step { ep: Ep::Card(23), then: Then::Gap(0) },
                    Step { ep: Ep::Tab { keys: vec![], hold: 300, end: End::LetGo }, then: Then::Settle },
                ],
            },
            "R2",
        );
    }
}

/// Open (the long sweep's seed 21106, traced in round switcher-rework, 12-04; the Spaces
/// engine; PLAN, "A press that activates nothing"): with Bravo in front, a click on the card
/// of Alpha's stage, and at once a press on the Dock item of the app in front (Bravo still),
/// held 3.5 s: no click. The press ends the card's switch in flight as any press does
/// (`flush_superseded`: its windows come, its focus is dropped, the click deciding where the
/// keyboard goes), but a press on a Dock item that is no click activates nothing: Alpha's
/// stage is in front and Bravo, its windows in the strip, is still the app in front ("app
/// Some(102) is in front, expected Some(101)").
#[test]
fn open_a_press_that_activates_nothing_ends_a_card_switch_without_its_app() {
    still_breaks(
        Case {
            engine: EngineKind::Spaces,
            load: 1.0,
            layout: Layout { apps: vec![Both(Card, Card), PairHere(Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
            seq: vec![
                Step { ep: Ep::Tab { keys: vec![], hold: 800, end: End::LetGo }, then: Then::Settle },
                Step { ep: Ep::Card(11), then: Then::Gap(0) },
                Step { ep: Ep::Dock { who: Who::Front, how: Press::Held(3500) }, then: Then::Settle },
            ],
        },
        "R6",
    );
}

/// Open (the long sweep's seed 20805, traced in round switcher-rework, 12-04; the Spaces
/// engine; PLAN, "An app asked for while its card's switch still flies"): with Delta in
/// front, which has a window on the other Desktop too, a click on the card of Echo's stage,
/// and at once a click on Delta's Dock item. Echo is active only once its window lands, so
/// for macOS, and for the app, Delta is still the app in front: a click on the app in front
/// goes to its other Desktop. A person asked for the app whose stage just left, to have it
/// back here ("the Desktop slid to [2], expected []").
#[test]
fn open_a_dock_click_on_the_app_left_while_a_cards_switch_flies_goes_to_its_other_desktop() {
    still_breaks(
        Case {
            engine: EngineKind::Spaces,
            load: 1.0,
            layout: Layout { apps: vec![There(Card), PairThere(Front), PairThere(Front), Both(Card, Front), Here(Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
            seq: vec![
                Step { ep: Ep::Card(51), then: Then::Gap(0) },
                Step { ep: Ep::Dock { who: Who::Front, how: Press::Click(180) }, then: Then::Settle },
            ],
        },
        "R1",
    );
}

/// Open (the long sweep's seed 22350, traced in round switcher-rework, 12-04; the Spaces
/// engine at ten times the measured delays; PLAN, the same item): a click on the card of
/// Echo's stage, and ⌘Tab begun while that click is still being handled (0.4 s at this
/// load), let go 60 ms after its Tab. macOS's switcher counts from Delta, the app left and
/// still in front, and selects Charlie; the app handles the Tab after Echo's activation,
/// counts from Echo and guesses Delta. ⌘ is let go long before the Dock's list could
/// correct the guess (1.8 s at this load): nothing is put home for Charlie, whose window
/// here waits in a card, and macOS slides to its other Desktop ("the Desktop slid to [1],
/// expected []").
#[test]
fn open_a_cmd_tab_begun_while_a_cards_switch_flies_is_counted_from_the_app_left() {
    still_breaks(
        Case {
            engine: EngineKind::Spaces,
            load: 10.0,
            layout: Layout { apps: vec![TwoThere(Card), Both(Card, Card), Both(Front, Front), TwoThere(Card), TwoThere(Front)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
            seq: vec![
                Step { ep: Ep::Tab { keys: vec![(0, Key::Tab), (120, Key::Tab)], hold: 300, end: End::LetGo }, then: Then::Settle },
                Step { ep: Ep::Card(52), then: Then::Gap(0) },
                Step { ep: Ep::Card(24), then: Then::Gap(40) },
                Step { ep: Ep::Tab { keys: vec![], hold: 60, end: End::LetGo }, then: Then::Settle },
            ],
        },
        "R1",
    );
}

/// An ask macOS never answers is not kept for our own request (a follow-up on
/// `Controller::asked_for`, 12-04). Alpha has windows in two stages here, 11 in front and 13
/// in a card; Bravo's 21 is in a card. ⌘ let go on Alpha while it is in front (Tab, ⇧Tab), or
/// a click on its Dock item: macOS tells no activation of an app already active. Within 3 s
/// a click on Bravo's card, then one on the card of Alpha's 13: that activation of Alpha is
/// our own request's. With the ask timed (b4be0b7) it stood for the 3 s and the activation
/// read "the user's" in every variant here, though the stage clicked stayed in front in all
/// of them; no ask is noted now for the app in front, and one noted is void after our own
/// request to the app or the user's next input. The stage clicked in front, Alpha active,
/// and no activation taken for the user's.
#[test]
fn an_ask_macos_never_answers_is_not_kept_for_our_own_request() {
    let asks = [Ep::Tab { keys: vec![(40, Key::Back)], hold: 150, end: End::LetGo }, Ep::Dock { who: Who::Front, how: Press::Click(90) }];
    for engine in [EngineKind::Corner, EngineKind::Spaces] {
        for ask in &asks {
            // Alpha as measured; its focus told 400 ms late; saying nothing of an unchanged
            // key window; answering nothing for 70 ms after an activation.
            for app in 0..4 {
                let case = Case {
                    engine,
                    load: 1.0,
                    layout: Layout { apps: vec![TwoHere(Front), Here(Card)], empty_there: false, finder: false, leads: false, quiet: 0, focus_first: 0 },
                    seq: vec![
                        Step { ep: ask.clone(), then: Then::Gap(500) },
                        Step { ep: Ep::Card(21), then: Then::Gap(1200) },
                        Step { ep: Ep::Card(13), then: Then::Settle },
                    ],
                };
                let v = run_on(&case, true, |d| {
                    let alpha = d.apps.get_mut(&FIRST_PID).expect("Alpha");
                    match app {
                        1 => alpha.reports_focus_ms = Some(400.0),
                        2 => alpha.quiet_key = true,
                        3 => alpha.wakes_ms = Some(70.0),
                        _ => {}
                    }
                });
                assert_eq!(v.fail, None, "{engine:?}, Alpha's kind {app}:\n{}\n{}", case.paste(), v.story);
                let theirs: Vec<&String> = v.trail.iter().filter(|t| t.starts_with("activation") && !t.ends_with(": ours")).collect();
                assert!(theirs.is_empty(), "{engine:?}, Alpha's kind {app}: an activation our own request caused was not taken for ours: {:?}", v.trail);
            }
        }
    }
}
