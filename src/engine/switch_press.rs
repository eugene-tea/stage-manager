//! A press made on an arriving window's picture during a stage switch (round
//! click-in-switch, 12-09).
//!
//! A switch's arriving windows wait off the Desktop (the Spaces engine: in a stage Space on no
//! Desktop; the Corner engine: in the park corner) until the strip unveils them, while their
//! pictures fly into place on the motion overlay, which takes no click. A press on such a
//! picture landed the windows at once (`Landing::Click`), but macOS had already given the
//! press to whatever lay beneath: the wallpaper, so Finder became the active app, and when
//! Finder had a window in a stage of that Desktop, its stage came forward and took the
//! keyboard (one Mac's logs, 12-06 to 12-09: five of five such presses were followed by
//! Finder's activation 100 to 170 ms later; once the next ⌘P printed a file).
//!
//! Two parts answer it:
//!
//! - **The catch** (`platform::switch_press_tap`): while a switch's windows are held, an
//!   active event tap holds a button press made inside an arriving window's frame back in
//!   its callback, asks the WM thread to land the windows now, and lets the very same event
//!   go on once the window server lists an arriving window on screen under the point. The
//!   window server routes the press after the tap, so it reaches the window. Nothing is
//!   swallowed or posted: the press keeps its click count, modifiers and time stamp, and
//!   its drags and release follow it in order (the session's events wait behind a tap's
//!   callback). The wait is bounded ([`HOLD_MAX`]); past it the press goes on as it is.
//!   What the tap decides is [`catches`] and [`Hold`] here.
//! - **The net** ([`PressEcho`]): a press taken for an arriving window that did not reach it
//!   (the tap off for secure input, refused, its bound run out) went to what lay beneath:
//!   the desktop (Finder) or another app's window there (one on every Desktop, an app Stage
//!   Manager leaves alone). That app's first activation and first focus after the press are
//!   the press's echo, by order as for a wallpaper click ([`super::desktop_echo`]): they
//!   switch nothing, and the keyboard goes back to the window the switch focused. A press
//!   elsewhere, a ⌘ key (⌘Tab to Finder) or a card picked before the echo ends it: what
//!   that app does next is the user's.

use std::time::{Duration, Instant};

use super::desktop_echo::{Cause, DESKTOP_OWNER, DesktopEcho, Told};
use super::geometry::{Point, Rect};

/// How long the tap holds a press back at most: the WM thread's landing and the window
/// server's listing of the window together. Measured 12-09: the windows were in place 11 ms
/// after the press reached the WM thread. A press held this long starts at most a tenth of a
/// second late, about where a delay starts to be noticed; one that waited longer than this
/// for a busy WM thread goes on as it is (and the net covers it), so the session's input is
/// never held longer. Far under the time after which macOS turns a slow tap off.
pub const HOLD_MAX: Duration = Duration::from_millis(100);

/// How often the tap reads the window list again while it waits for the window to show.
pub const LOOK_EVERY: Duration = Duration::from_millis(2);

/// The input monitor's press is the one the tap caught when it is at most this far from it
/// (points: two readings of one location, rounded differently).
pub const SAME_PRESS: f64 = 2.0;

/// How long a press the tap caught waits for the input monitor's word of it: past this the
/// monitor missed it, and the next press is another.
pub const CAUGHT_MAX: Duration = Duration::from_secs(1);

/// A mouse button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// The left (primary) button.
    Left,
    /// The right (secondary) button.
    Right,
    /// Any other button.
    Other,
}

impl Button {
    /// For the log.
    pub fn name(self) -> &'static str {
        match self {
            Button::Left => "left",
            Button::Right => "right",
            Button::Other => "other",
        }
    }
}

/// An arriving window held off the Desktop, as the WM thread publishes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeldWindow {
    /// Its `CGWindowID`.
    pub id: u32,
    /// Its app.
    pub pid: i32,
    /// The frame it lands at.
    pub frame: Rect,
}

/// A switch's arriving windows while they are held: what the tap catches presses for.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Held {
    /// The switch (its transition's id).
    pub switch: u64,
    /// Its windows held.
    pub windows: Vec<HeldWindow>,
}

impl Held {
    /// The held window whose frame holds `p`, if any.
    pub fn at(&self, p: Point) -> Option<&HeldWindow> {
        self.windows.iter().find(|w| w.frame.contains(p))
    }
}

/// Whether the tap holds a button press at `p` back: inside the frame of a window the switch
/// `held` holds now, not on one of our own cards (`cards`: a press there is the strip's).
/// Nothing at all while no switch holds windows. Only presses reach the tap (its mask): a
/// drag or a release is never held, it follows its press.
pub fn catches(held: Option<&Held>, p: Point, cards: &[Rect]) -> bool {
    held.is_some_and(|h| h.at(p).is_some()) && !cards.iter().any(|c| c.contains(p))
}

/// Whether an arriving window shows under `p`: in the window server's on-screen list
/// (`listed`: id, bounds, on screen), one of `held`'s windows, its bounds holding `p`.
pub fn shown(listed: &[(u32, Rect, bool)], held: &Held, p: Point) -> bool {
    listed.iter().any(|(id, bounds, on)| *on && bounds.contains(p) && held.windows.iter().any(|w| w.id == *id))
}

/// The WM thread's answer to a press the tap holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The switch's windows were landed for it.
    Landed,
    /// No switch holds windows there any more (it landed or went just before).
    NothingHeld,
    /// The press is not the switch's: let it go now (why: Mission Control shows, the
    /// screen pressed is frozen).
    Pass(&'static str),
}

/// What became of a press the tap held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Went {
    /// An arriving window was listed under it: it went on to that window.
    Given,
    /// The switch had landed already: it went on at once, to the window there.
    NothingHeld,
    /// The WM thread let it go as it was (why).
    Passed(&'static str),
    /// [`HOLD_MAX`] ran out: it went on as it was, to whatever lay there (`landed`: the WM
    /// thread had landed the windows, none was listed under the press yet).
    BoundRanOut {
        /// The landing was done.
        landed: bool,
    },
    /// No WM thread to ask: it went on at once.
    NoWmThread,
}

impl Went {
    /// For the log: where the press went.
    pub fn name(self) -> &'static str {
        match self {
            Went::Given => "given to the window",
            Went::NothingHeld => "given to the window (it had landed already)",
            Went::Passed(_) => "let go as it was",
            Went::BoundRanOut { landed: true } => "went beneath (the window was not listed in time)",
            Went::BoundRanOut { landed: false } => "went beneath (the landing took too long)",
            Went::NoWmThread => "went beneath (no WM thread)",
        }
    }

    /// True when the press reached an arriving window (no echo of anything beneath).
    pub fn reached_window(self) -> bool {
        matches!(self, Went::Given | Went::NothingHeld)
    }
}

/// A held press's end, with its times.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// Where it went.
    pub went: Went,
    /// From the press to the WM thread's landing (`None`: not landed for it).
    pub to_landing: Option<Duration>,
    /// From the press to its delivery (the callback letting it go).
    pub to_delivery: Duration,
}

/// What the tap does next for a held press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// Wait for the WM thread's answer, this long at most.
    Answer(Duration),
    /// Read the window list again after [`LOOK_EVERY`], this long left at most.
    Look(Duration),
    /// Let the press go on.
    Deliver(Outcome),
}

/// One held press, from the tap's callback (pure: the callback feeds it what it reads).
#[derive(Debug, Clone, Copy)]
pub struct Hold {
    since: Instant,
    landed: Option<Instant>,
}

impl Hold {
    /// A press held from `now`: the WM thread is asked.
    pub fn new(now: Instant) -> Self {
        Self { since: now, landed: None }
    }

    /// What is left of [`HOLD_MAX`] at `now`.
    pub fn left(&self, now: Instant) -> Duration {
        HOLD_MAX.saturating_sub(now.saturating_duration_since(self.since))
    }

    fn end(&self, went: Went, now: Instant) -> Next {
        Next::Deliver(Outcome { went, to_landing: self.landed.map(|t| t.saturating_duration_since(self.since)), to_delivery: now.saturating_duration_since(self.since) })
    }

    /// The first step: wait for the answer.
    pub fn first(&self, now: Instant) -> Next {
        Next::Answer(self.left(now))
    }

    /// No WM thread took the question: the press goes on at once.
    pub fn unasked(&self, now: Instant) -> Next {
        self.end(Went::NoWmThread, now)
    }

    /// The WM thread answered `answer` at `now`.
    pub fn answered(&mut self, answer: Answer, now: Instant) -> Next {
        match answer {
            Answer::Landed => {
                self.landed = Some(now);
                if self.left(now).is_zero() { self.end(Went::BoundRanOut { landed: true }, now) } else { Next::Look(self.left(now)) }
            }
            Answer::NothingHeld => self.end(Went::NothingHeld, now),
            Answer::Pass(why) => self.end(Went::Passed(why), now),
        }
    }

    /// No answer came within the bound.
    pub fn unanswered(&self, now: Instant) -> Next {
        self.end(Went::BoundRanOut { landed: false }, now)
    }

    /// The window list was read at `now`: an arriving window shows under the press, or not.
    pub fn looked(&self, shows: bool, now: Instant) -> Next {
        if shows {
            self.end(Went::Given, now)
        } else if self.left(now).is_zero() {
            self.end(Went::BoundRanOut { landed: true }, now)
        } else {
            Next::Look(self.left(now))
        }
    }
}

// ----- the net ------------------------------------------------------------------------------

/// What lay beneath a press made on an arriving window's picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beneath {
    /// The desktop (the wallpaper, a desktop icon): Finder's.
    Desktop,
    /// A window of app `pid` (one on every Desktop, an app left alone).
    App(i32),
}

/// What lay beneath the press, from the window the click lands on with the arriving windows
/// looked through (`clicked`: its app and layer; `None`: the wallpaper), the switch's app
/// being `back_pid`. `None` when nothing is to undo: the switch's own app, or something above
/// the app windows (the Dock, the menu bar, Mission Control), where the press is the user's.
pub fn beneath(clicked: Option<(i32, i64)>, back_pid: i32) -> Option<Beneath> {
    match clicked {
        None => Some(Beneath::Desktop),
        Some((pid, 0)) if pid != back_pid => Some(Beneath::App(pid)),
        Some(_) => None,
    }
}

/// Where the keyboard goes back to: the window the switch focused, and its app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyBack {
    /// The app.
    pub pid: i32,
    /// Its window (`CGWindowID`).
    pub window: u32,
}

/// The pending echo of a press that went beneath a switch's picture (module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PressEcho {
    echo: DesktopEcho,
    beneath: Beneath,
    back: KeyBack,
}

impl PressEcho {
    /// The press at `now` went to `beneath`; the switch's keyboard was `back`'s.
    pub fn pressed(beneath: Beneath, back: KeyBack, now: Instant) -> Self {
        let mut echo = DesktopEcho::default();
        echo.desktop_pressed(now);
        Self { echo, beneath, back }
    }

    /// A left mouse-up at `now`: the press, still down, is released.
    pub fn released(&mut self, now: Instant) {
        self.echo.released(now);
    }

    /// The user did something else (a press elsewhere, a ⌘ key, a card picked): what the app
    /// beneath does next is no echo. True when one was pending.
    pub fn user_acted(&mut self) -> bool {
        self.echo.user_acted()
    }

    /// True while the echo may still come.
    pub fn pending(&self, now: Instant) -> bool {
        self.echo.pending(now)
    }

    /// App `pid` (bundle `bundle`) told `told` at `now`: when it is the app beneath and the
    /// notice is the press's echo ([`DesktopEcho::counts`]: anything while the press is down,
    /// else the first of its kind since the release), where the keyboard goes back to.
    /// Counts the notice.
    pub fn heard(&mut self, bundle: Option<&str>, pid: i32, told: Told, now: Instant) -> Option<KeyBack> {
        let theirs = match self.beneath {
            Beneath::Desktop => bundle == Some(DESKTOP_OWNER),
            Beneath::App(p) => p == pid,
        };
        (theirs && pid != self.back.pid && self.echo.counts(told, now) == Cause::WallpaperEcho).then_some(self.back)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: fn(u64) -> Duration = Duration::from_millis;
    const FRAME: Rect = Rect { x: 330.0, y: 60.0, w: 1000.0, h: 640.0 };
    const FINDER: i32 = 50;
    const EDITOR: i32 = 10;

    fn held() -> Held {
        Held { switch: 335, windows: vec![HeldWindow { id: 7, pid: EDITOR, frame: FRAME }] }
    }

    // ----- the catch --------------------------------------------------------------------------

    /// Only a press inside an arriving frame is held: not one outside the frames (the strip,
    /// the Dock, the menu bar, the wallpaper, an outgoing window's picture), not one on our
    /// own card over the frame, and nothing while no switch holds windows (no cost in the
    /// steady state). Any button (the tap's mask: left, right, other), any modifiers: the
    /// event goes on unchanged.
    #[test]
    fn only_a_press_inside_an_arriving_frame_is_held() {
        let h = held();
        let inside = Point::new(600.0, 300.0);
        assert!(catches(Some(&h), inside, &[]));
        assert_eq!(h.at(inside).map(|w| w.id), Some(7));
        assert!(!catches(Some(&h), Point::new(100.0, 300.0), &[]), "outside the frame (the strip)");
        assert!(!catches(Some(&h), Point::new(600.0, 10.0), &[]), "the menu bar");
        assert!(!catches(Some(&h), inside, &[Rect::new(550.0, 250.0, 100.0, 100.0)]), "a card of ours over it");
        assert!(!catches(None, inside, &[]), "no switch held: nothing");
        assert!(!catches(Some(&Held::default()), inside, &[]), "a switch with nothing held");
        assert_eq!([Button::Left, Button::Right, Button::Other].map(Button::name), ["left", "right", "other"]);
    }

    /// The 12-09 press: held, the WM thread lands the windows 11 ms on, the window is listed
    /// 3 ms later: given to it, 14 ms after the press.
    #[test]
    fn a_press_is_given_once_the_window_is_listed() {
        let t0 = Instant::now();
        let mut hold = Hold::new(t0);
        assert_eq!(hold.first(t0), Next::Answer(HOLD_MAX));
        assert_eq!(hold.answered(Answer::Landed, t0 + MS(11)), Next::Look(HOLD_MAX - MS(11)));
        let h = held();
        let p = Point::new(600.0, 300.0);
        let before = [(7, Rect::new(2550.0, 1430.0, 1000.0, 640.0), true)];
        assert!(!shown(&before, &h, p), "still in the corner (or on no Desktop: not listed at all)");
        assert_eq!(hold.looked(false, t0 + MS(12)), Next::Look(HOLD_MAX - MS(12)));
        let after = [(9, FRAME, true), (7, FRAME, true)];
        assert!(shown(&after, &h, p));
        assert!(!shown(&[(7, FRAME, false)], &h, p), "listed off screen");
        assert!(!shown(&[(9, FRAME, true)], &h, p), "another window there is not the arriving one");
        assert_eq!(hold.looked(true, t0 + MS(14)), Next::Deliver(Outcome { went: Went::Given, to_landing: Some(MS(11)), to_delivery: MS(14) }));
        assert!(Went::Given.reached_window());
    }

    /// The bound: a WM thread that does not answer, or a window never listed, lets the press
    /// go on as it is after [`HOLD_MAX`], never later; the outcome says which.
    #[test]
    fn the_bound_lets_the_press_go_as_it_is() {
        let t0 = Instant::now();
        let hold = Hold::new(t0);
        let out = hold.unanswered(t0 + HOLD_MAX);
        assert_eq!(out, Next::Deliver(Outcome { went: Went::BoundRanOut { landed: false }, to_landing: None, to_delivery: HOLD_MAX }));
        let mut hold = Hold::new(t0);
        hold.answered(Answer::Landed, t0 + MS(40));
        assert_eq!(hold.looked(false, t0 + MS(99)), Next::Look(MS(1)));
        let Next::Deliver(o) = hold.looked(false, t0 + HOLD_MAX) else { panic!("delivered at the bound") };
        assert_eq!((o.went, o.to_landing, o.to_delivery), (Went::BoundRanOut { landed: true }, Some(MS(40)), HOLD_MAX));
        assert!(!o.went.reached_window());
        // Landed just at the bound: no look left.
        let mut hold = Hold::new(t0);
        assert!(matches!(hold.answered(Answer::Landed, t0 + MS(120)), Next::Deliver(Outcome { went: Went::BoundRanOut { landed: true }, .. })));
    }

    /// No switch held any more when the WM thread got to it (the unveil came first), the WM
    /// thread says pass (Mission Control up, a full-screen Space), or no WM thread: the press
    /// goes on at once.
    #[test]
    fn nothing_held_or_a_pass_lets_it_go_at_once() {
        let t0 = Instant::now();
        let mut hold = Hold::new(t0);
        assert_eq!(hold.answered(Answer::NothingHeld, t0 + MS(2)), Next::Deliver(Outcome { went: Went::NothingHeld, to_landing: None, to_delivery: MS(2) }));
        let mut hold = Hold::new(t0);
        let Next::Deliver(o) = hold.answered(Answer::Pass("Mission Control shows"), t0 + MS(1)) else { panic!() };
        assert_eq!(o.went, Went::Passed("Mission Control shows"));
        let hold = Hold::new(t0);
        assert!(matches!(hold.unasked(t0), Next::Deliver(Outcome { went: Went::NoWmThread, .. })));
    }

    // ----- the net ----------------------------------------------------------------------------

    #[test]
    fn what_lay_beneath() {
        assert_eq!(beneath(None, EDITOR), Some(Beneath::Desktop), "the wallpaper or a desktop icon");
        assert_eq!(beneath(Some((33, 0)), EDITOR), Some(Beneath::App(33)), "a window of another app");
        assert_eq!(beneath(Some((EDITOR, 0)), EDITOR), None, "the switch's own app: nothing to undo");
        assert_eq!(beneath(Some((44, 20)), EDITOR), None, "the Dock, the menu bar: the user's");
    }

    /// The 12-09 shape: the press went to the desktop, released 60 ms on; Finder's activation
    /// 105 ms after the press and its window's focus after: both the press's echo, each
    /// giving the keyboard back. A second activation is not.
    #[test]
    fn finders_first_activation_and_focus_after_the_press_are_its_echo() {
        let t0 = Instant::now();
        let back = KeyBack { pid: EDITOR, window: 7 };
        let mut e = PressEcho::pressed(Beneath::Desktop, back, t0);
        e.released(t0 + MS(60));
        assert_eq!(e.heard(Some("com.example.editor"), EDITOR, Told::Activation, t0 + MS(80)), None, "the switch's own app");
        assert_eq!(e.heard(Some(DESKTOP_OWNER), FINDER, Told::Activation, t0 + MS(105)), Some(back));
        assert_eq!(e.heard(Some(DESKTOP_OWNER), FINDER, Told::Focus, t0 + MS(150)), Some(back));
        assert_eq!(e.heard(Some(DESKTOP_OWNER), FINDER, Told::Activation, t0 + MS(900)), None, "a second one is the user's");
    }

    /// The release before the landing, or after: either way the order counts. While the
    /// press is down, whatever the app beneath tells is the press's.
    #[test]
    fn while_the_press_is_down_the_app_beneath_is_the_presss() {
        let t0 = Instant::now();
        let back = KeyBack { pid: EDITOR, window: 7 };
        let mut e = PressEcho::pressed(Beneath::App(33), back, t0);
        assert_eq!(e.heard(Some("com.example.other"), 33, Told::Activation, t0 + MS(40)), Some(back));
        assert_eq!(e.heard(Some("com.example.other"), 33, Told::Activation, t0 + MS(50)), Some(back), "a drag on it: still the press's");
        assert_eq!(e.heard(Some(DESKTOP_OWNER), FINDER, Told::Activation, t0 + MS(60)), None, "not the app beneath");
        e.released(t0 + MS(300));
        assert_eq!(e.heard(Some("com.example.other"), 33, Told::Focus, t0 + MS(310)), Some(back));
        assert!(e.pending(t0 + MS(400)));
    }

    /// A ⌘Tab to Finder, a Dock click on it or another press after the press ends the echo
    /// (the controller calls `user_acted`): Finder's activation then is the user's.
    #[test]
    fn a_cmd_tab_to_finder_after_it_is_the_users() {
        let t0 = Instant::now();
        let back = KeyBack { pid: EDITOR, window: 7 };
        let mut e = PressEcho::pressed(Beneath::Desktop, back, t0);
        e.released(t0 + MS(60));
        assert!(e.user_acted());
        assert_eq!(e.heard(Some(DESKTOP_OWNER), FINDER, Told::Activation, t0 + MS(700)), None);
        assert!(!e.pending(t0 + MS(700)));
    }
}
