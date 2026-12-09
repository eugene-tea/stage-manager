//! The event tap that gives a press made on an arriving window's picture to that window
//! (round click-in-switch; what it decides: [`crate::engine::switch_press`]).
//!
//! While a switch's arriving windows are held off the Desktop behind their flying pictures
//! (the WM thread publishes them, [`publish`]), a button press inside one of their frames
//! would reach whatever lies beneath: the overlay drawing the pictures takes no click. The
//! callback holds such a press back instead: it asks the WM thread to land the windows now
//! ([`WmCommand::SwitchPress`]), waits for its answer ([`answer`], a condvar), reads the
//! window server's on-screen list until an arriving window is listed under the point, and
//! then returns the very same event. The window server routes a press after the session's
//! taps, so the press goes to the window that is there now. Nothing is swallowed and nothing
//! posted: the press keeps its click count, its modifiers and its time stamp, its drags and
//! its release wait behind it in order, and the mouse can never be left down by us.
//!
//! **The bound.** The callback waits [`HOLD_MAX`] at most, the whole session's input waiting
//! with it; past that the press goes on as it is (to what lies beneath; the cause ledger's
//! net then undoes Finder's echo, [`crate::engine::switch_press::PressEcho`]). The WM thread
//! never waits on this thread: it answers through a mutex held for a store.
//!
//! **When it is on.** Only while a switch holds windows and the WM thread arranges
//! ([`admit`]): from the switch's hold to its landing, a fraction of a second; at rest no
//! event goes through it ([`TapSwitch`]). Only button presses are in its mask; a press away
//! from every held frame passes after a few rectangle tests. An active (filtering)
//! `CGEventTap` at the session level, head-inserted, on a thread of its own with its own run
//! loop, as the minimize tap ([`super::minimize_tap`]). A tap switched off by a timeout is
//! switched on again at once; one switched off for user input (secure input) stays off until
//! secure input ends (the press then reaches what lies beneath, and the net covers it).

use std::collections::VecDeque;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Instant;

use objc2_core_foundation::{CFMachPort, CFRunLoop, kCFRunLoopCommonModes};
use objc2_core_graphics::{CGEvent, CGEventField, CGEventMask, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventTapProxy, CGEventType};

use super::clock;
use super::tap_switch::TapSwitch;
use super::wm_thread::{WmCommand, WmHandle};
use crate::engine::geometry::{Point, Rect};
use crate::engine::switch_press::{Answer, Button, Held, Hold, LOOK_EVERY, Next, Outcome, catches, shown};
#[cfg(doc)]
use crate::engine::switch_press::HOLD_MAX;

/// A press the tap holds, for the WM thread ([`WmCommand::SwitchPress`]).
#[derive(Debug, Clone, Copy)]
pub struct Caught {
    /// Its number: the answer names it.
    pub seq: u64,
    /// Where (global top-left coordinates).
    pub at: Point,
    /// Which button.
    pub button: Button,
    /// macOS's click count (2 for a double click's second press).
    pub clicks: i64,
    /// When the callback got it.
    pub heard: Instant,
}

/// The switch's windows held now, published by the WM thread.
static SET: Mutex<Option<Held>> = Mutex::new(None);
/// The WM thread arranges now (not the Apple mode, not standing down, no logout coming).
static ADMITTED: AtomicBool = AtomicBool::new(false);
static WM: OnceLock<WmHandle> = OnceLock::new();
static PORT: AtomicPtr<CFMachPort> = AtomicPtr::new(std::ptr::null_mut());
static STARTED: AtomicBool = AtomicBool::new(false);
/// On only while a switch holds windows and the WM thread arranges ([`sync`]).
static SWITCH: TapSwitch = TapSwitch::new();
/// macOS switched the tap off for user input: it stays off until secure input ends.
static OFF_BY_INPUT: AtomicBool = AtomicBool::new(false);
/// When the WM tick last switched the tap on after user input.
static BACK_ON_AT: Mutex<Option<Instant>> = Mutex::new(None);
/// The callback holds a press now: the tap is not switched off under it.
static HOLDING: AtomicBool = AtomicBool::new(false);
/// The presses held so far (the next one's number).
static SEQ: AtomicU64 = AtomicU64::new(0);
/// The WM thread's latest answer, by press number ([`answer`]).
static ANSWER: Mutex<Option<(u64, Answer)>> = Mutex::new(None);
static ANSWERED: Condvar = Condvar::new();
/// The last presses' ends, by number, for the WM thread's line at the input monitor's press
/// ([`outcome`]).
static OUTCOMES: Mutex<VecDeque<(u64, Outcome)>> = Mutex::new(VecDeque::new());
const OUTCOMES_MAX: usize = 8;
/// What the callback noted, for the WM thread to log ([`refresh`]); bounded.
static NOTES: Mutex<Vec<Note>> = Mutex::new(Vec::new());
const NOTES_MAX: usize = 32;

/// The WM thread's handle: held presses are told there.
pub fn set_handle(h: WmHandle) {
    let _ = WM.set(h);
}

/// Whether the WM thread arranges now; the tap is off while not.
pub fn admit(on: bool) {
    ADMITTED.store(on, Ordering::Relaxed);
    sync();
}

/// Hands the tap the switch's windows held now (`None` once they land, the switch goes or
/// nothing is held): the tap is on exactly while some are. Cheap; the WM thread calls it at
/// the hold and at the landing.
pub fn publish(held: Option<Held>) {
    let held = held.filter(|h| !h.windows.is_empty());
    if let Ok(mut s) = SET.lock() {
        *s = held;
    }
    sync();
}

/// The windows held now, as published (`ctl`, tests).
pub fn held() -> Option<Held> {
    SET.lock().ok().and_then(|s| s.clone())
}

fn sync() {
    let wanted = ADMITTED.load(Ordering::Relaxed) && SET.lock().is_ok_and(|s| s.is_some());
    SWITCH.set_wanted(wanted);
    if wanted {
        start();
    } else {
        OFF_BY_INPUT.store(false, Ordering::Relaxed);
    }
    SWITCH.apply(port(), HOLDING.load(Ordering::Relaxed), true);
}

/// Whether the tap is switched on now (`ctl state`'s `costs.taps_on`).
pub fn tap_on() -> bool {
    SWITCH.enabled()
}

fn port() -> Option<&'static CFMachPort> {
    let port = PORT.load(Ordering::SeqCst);
    // SAFETY: the port is kept alive by the tap thread while its run loop runs (stored before
    // it starts, cleared after it ends; it runs for the life of the process).
    unsafe { port.as_ref() }
}

static REFUSED_NOTED: AtomicBool = AtomicBool::new(false);
static TRIED_AT: Mutex<Option<Instant>> = Mutex::new(None);
const RETRY_EVERY: std::time::Duration = std::time::Duration::from_secs(5);

/// Starts the tap thread once; a tap that cannot be made (no Accessibility yet) is tried
/// again at a later switch, at most every [`RETRY_EVERY`].
fn start() {
    // A unit test (the bench publishes held windows) never makes a real tap.
    if cfg!(test) || STARTED.load(Ordering::SeqCst) {
        return;
    }
    let now = Instant::now();
    if let Ok(mut t) = TRIED_AT.lock() {
        if t.is_some_and(|t| now.saturating_duration_since(t) < RETRY_EVERY) {
            return;
        }
        *t = Some(now);
    }
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let spawned = std::thread::Builder::new().name("switch-press-tap".into()).spawn(|| {
        if !run() {
            STARTED.store(false, Ordering::SeqCst);
        }
    });
    if let Err(e) = spawned {
        tracing::warn!("switch press: cannot start the tap thread: {e}");
        STARTED.store(false, Ordering::SeqCst);
    }
}

fn mask(types: &[CGEventType]) -> CGEventMask {
    types.iter().fold(0, |m, t| m | (1u64 << t.0))
}

fn run() -> bool {
    let events = mask(&[CGEventType::LeftMouseDown, CGEventType::RightMouseDown, CGEventType::OtherMouseDown]);
    // SAFETY: valid enum values; the callback has the documented signature and uses no user
    // info.
    let port = unsafe {
        CGEvent::tap_create(
            CGEventTapLocation::SessionEventTap,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::Default,
            events,
            Some(callback),
            std::ptr::null_mut(),
        )
    };
    let Some(port) = port else {
        if !REFUSED_NOTED.swap(true, Ordering::Relaxed) {
            tracing::warn!("switch press: macOS refused the event tap (Accessibility?); a press on a switch's picture reaches what lies beneath (tried again at a later switch)");
        }
        return false;
    };
    let Some(source) = CFMachPort::new_run_loop_source(None, Some(&port), 0) else {
        tracing::warn!("switch press: no run loop source for the tap");
        return false;
    };
    let Some(rl) = CFRunLoop::current() else { return false };
    // SAFETY: the common-modes constant is a valid static.
    rl.add_source(Some(&source), unsafe { kCFRunLoopCommonModes });
    PORT.store((&*port as *const CFMachPort).cast_mut(), Ordering::SeqCst);
    SWITCH.made(&port);
    tracing::info!(on = SWITCH.enabled(), "switch press: the event tap runs (a press on a switch's picture goes to its window)");
    CFRunLoop::run();
    PORT.store(std::ptr::null_mut(), Ordering::SeqCst);
    drop(port);
    true
}

/// The WM thread's answer to press `seq` (from [`WmCommand::SwitchPress`]'s handler): wakes
/// the callback waiting for it. Never waits beyond the mutex's store.
pub fn answer(seq: u64, answer: Answer) {
    if let Ok(mut a) = ANSWER.lock() {
        *a = Some((seq, answer));
    }
    ANSWERED.notify_all();
}

/// A number for the next held press.
pub(crate) fn next_seq() -> u64 {
    SEQ.fetch_add(1, Ordering::Relaxed) + 1
}

/// Keeps how press `seq` ended, for [`outcome`] (the callback; the bench plays it).
pub(crate) fn record(seq: u64, outcome: Outcome) {
    if let Ok(mut o) = OUTCOMES.lock() {
        if o.len() >= OUTCOMES_MAX {
            o.pop_front();
        }
        o.push_back((seq, outcome));
    }
}

/// How press `seq` ended, once the callback let it go (the WM thread reads it at the input
/// monitor's word of the press, which comes only after that).
pub fn outcome(seq: u64) -> Option<Outcome> {
    OUTCOMES.lock().ok()?.iter().rev().find(|(s, _)| *s == seq).map(|(_, o)| *o)
}

/// What the callback noted, logged later by the WM thread.
#[derive(Debug, Clone, Copy)]
enum Note {
    /// A held press went on: to the window, or as it was.
    Held(Caught, Outcome),
    /// macOS switched the tap off for a timeout; it is on again.
    OnAgain,
    /// macOS switched the tap off for user input; it stays off while secure input is on.
    OffByInput,
}

fn note(n: Note) {
    if let Ok(mut notes) = NOTES.try_lock()
        && notes.len() < NOTES_MAX
    {
        notes.push(n);
    }
}

/// True while macOS keeps the tap off for user input (secure input) and the tap is wanted.
pub fn off_for_secure_input() -> bool {
    OFF_BY_INPUT.load(Ordering::Relaxed) && SWITCH.wanted()
}

/// From the WM thread (its tick, and the input monitor's press): switches a tap that macOS
/// switched off for user input on again once secure input is over, then logs what the
/// callback noted.
pub fn refresh() {
    let now = Instant::now();
    let last = BACK_ON_AT.lock().map(|t| *t).unwrap_or(None);
    if SWITCH.wanted()
        && super::corner::sliver_tap::back_on(OFF_BY_INPUT.load(Ordering::Relaxed), last, now, super::corner::sliver_tap::secure_input_on)
        && let Some(port) = port()
    {
        CGEvent::tap_enable(port, true);
        OFF_BY_INPUT.store(false, Ordering::Relaxed);
        if let Ok(mut t) = BACK_ON_AT.lock() {
            *t = Some(now);
        }
        tracing::info!("switch press: secure input is over; the event tap is on again");
    }
    let notes = NOTES.lock().map(|mut n| std::mem::take(&mut *n)).unwrap_or_default();
    for n in notes {
        match n {
            Note::Held(c, o) => tracing::debug!(
                seq = c.seq,
                x = c.at.x,
                y = c.at.y,
                button = c.button.name(),
                clicks = c.clicks,
                went = o.went.name(),
                to_landing_ms = o.to_landing.map(|d| d.as_millis() as u64),
                to_delivery_ms = o.to_delivery.as_millis() as u64,
                "switch press: the tap let a held press go"
            ),
            Note::OnAgain => tracing::debug!("switch press: the tap was switched off by macOS (a timeout); on again"),
            Note::OffByInput => tracing::info!("switch press: macOS switched the tap off for user input (secure input); a press on a switch's picture reaches what lies beneath until it is over"),
        }
    }
}

/// The switch's windows held, when a press may be in one's frame (cloned out of the lock:
/// nothing waits holding it).
fn held_now() -> Option<Held> {
    if !ADMITTED.load(Ordering::Relaxed) {
        return None;
    }
    SET.try_lock().ok()?.clone()
}

fn button_of(kind: CGEventType) -> Button {
    match kind {
        CGEventType::LeftMouseDown => Button::Left,
        CGEventType::RightMouseDown => Button::Right,
        _ => Button::Other,
    }
}

/// Waits up to `left` for the WM thread's answer to press `seq`.
fn wait_answer(seq: u64, left: std::time::Duration) -> Option<Answer> {
    let guard = ANSWER.lock().ok()?;
    let (guard, _) = ANSWERED.wait_timeout_while(guard, left, |a| a.is_none_or(|(s, _)| s != seq)).ok()?;
    guard.filter(|(s, _)| *s == seq).map(|(_, a)| a)
}

/// The arriving windows as the window server lists them now: id, bounds, on screen.
fn listed() -> Vec<(u32, Rect, bool)> {
    super::windows::on_screen().into_iter().map(|w| (w.id, w.bounds, w.onscreen)).collect()
}

/// A press: held while the switch lands its windows, then let go ([`Hold`]). Returns when the
/// press may go on.
fn on_press(kind: CGEventType, ev: &CGEvent) {
    let loc = CGEvent::location(Some(ev));
    let p = Point::new(loc.x, loc.y);
    let Some(held) = held_now() else { return };
    let cards: Vec<Rect> = crate::ui::strip_model::every_published_card().into_iter().map(|(_, r)| r).collect();
    let button = button_of(kind);
    if !catches(Some(&held), p, &cards) {
        return;
    }
    HOLDING.store(true, Ordering::Relaxed);
    let seq = next_seq();
    let clicks = CGEvent::integer_value_field(Some(ev), CGEventField::MouseEventClickState);
    let now = clock::now();
    let caught = Caught { seq, at: p, button, clicks, heard: now };
    let mut hold = Hold::new(now);
    let asked = WM.get().is_some_and(|wm| wm.send(WmCommand::SwitchPress(caught)));
    let mut next = if asked { hold.first(now) } else { hold.unasked(now) };
    let outcome = loop {
        next = match next {
            Next::Answer(left) => match wait_answer(seq, left) {
                Some(a) => hold.answered(a, clock::now()),
                None => hold.unanswered(clock::now()),
            },
            Next::Look(left) => {
                if shown(&listed(), &held, p) {
                    hold.looked(true, clock::now())
                } else {
                    std::thread::sleep(LOOK_EVERY.min(left));
                    hold.looked(false, clock::now())
                }
            }
            Next::Deliver(o) => break o,
        };
    };
    record(seq, outcome);
    note(Note::Held(caught, outcome));
    HOLDING.store(false, Ordering::Relaxed);
}

unsafe extern "C-unwind" fn callback(_proxy: CGEventTapProxy, kind: CGEventType, event: NonNull<CGEvent>, _info: *mut c_void) -> *mut CGEvent {
    if kind == CGEventType::TapDisabledByTimeout || kind == CGEventType::TapDisabledByUserInput {
        if kind == CGEventType::TapDisabledByUserInput {
            if !OFF_BY_INPUT.swap(true, Ordering::Relaxed) {
                note(Note::OffByInput);
            }
            return event.as_ptr();
        }
        if let Some(port) = port()
            && SWITCH.on_again(port)
        {
            note(Note::OnAgain);
        }
        return event.as_ptr();
    }
    super::costs::bump(super::costs::Cost::TapEvent);
    // SAFETY: the event is live for the callback's duration.
    let ev = unsafe { event.as_ref() };
    // A panic leaves the press to go on as it is, never held.
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| on_press(kind, ev)));
    HOLDING.store(false, Ordering::Relaxed);
    if !SWITCH.wanted() {
        // Kept on for the press it held: off now that the switch has landed.
        SWITCH.apply(port(), false, false);
    }
    // Never swallowed: the press goes on, to what is under it now.
    event.as_ptr()
}
