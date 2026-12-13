//! Apple-style alerts that never block: a standard `NSAlert`, shown either as an ordinary
//! window or as a sheet on the window whose action raised it, its answer going to a Rust
//! closure as the index of the button clicked.
//!
//! `runModal` would stop the main run loop's default mode (the 1 s poll, the strip's timers)
//! for as long as an alert waits, and an automatic update alert may wait for hours. So a
//! free-standing alert's own window is shown instead: the first button is the default
//! (Return), a button titled like "Later" or "Not Now" answers Escape.
//!
//! **Return and Escape** ([`keys`]): an `NSButton` has one key equivalent (its
//! `keyEquivalent`, a single string), and `NSAlert` gives its first button Return ("By
//! default, the first button has a key equivalent of Return", `NSAlert.h`,
//! `addButtonWithTitle:`). An alert window has no close button, so Escape closes it only
//! through a button whose key is Escape ("If a panel is the key window and has a close button,
//! it closes itself when the user presses the Escape key", Apple's Window Programming Guide,
//! "Using Panels"). So an alert with one button keeps Return on it, and Escape answers it
//! from a local key monitor (`NSEvent addLocalMonitorForEventsMatchingMask:handler:`), which
//! clicks that button when Escape is typed in that alert's window. With more buttons the
//! first keeps Return and the cancel button takes Escape as its key, as before.
//!
//! An alert about something started in a window (the Settings window's Check for Updates…, a
//! setting that can't be saved) is a sheet on that window, as Apple's HIG asks (round
//! settings-sheet): `beginSheetModalForWindow:completionHandler:`, which runs no modal loop
//! either; the completion handler carries the answer. [`place`] chooses: a sheet only while
//! that window is on screen and carries no other sheet of ours (two never stack: the second
//! shows free-standing). A sheet whose window closes ends with its cancel answer.

use std::cell::RefCell;
use std::ptr::NonNull;
use std::rc::Rc;

use block2::RcBlock;
use objc2::Message;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject};
use objc2_app_kit::{
    NSAccessibility, NSAlert, NSAlertStyle, NSApplication, NSButton, NSEvent, NSEventMask, NSEventModifierFlags, NSModalResponse,
    NSWindow, NSWindowWillCloseNotification,
};
use objc2_foundation::{MainThreadMarker, NSNotification, NSNotificationCenter, NSOperationQueue, NSRect, NSString};

use super::form::{self, ActionTarget};
use crate::engine::geometry::{Point, Rect};
use crate::platform::desktop;

/// The code a sheet ends with when an alert under the same key replaces it (no answer).
const ENDED_REPLACED: NSModalResponse = -1000; // NSModalResponseStop
/// The code a sheet ends with when its window closes (the cancel answer).
const ENDED_WINDOW_CLOSED: NSModalResponse = -1001; // NSModalResponseAbort
/// `NSAlertFirstButtonReturn`: button `i` ends a sheet with this plus `i`.
const FIRST_BUTTON: NSModalResponse = 1000;
/// The Escape key's virtual key code.
const ESCAPE_KEY: u16 = 53;

/// The keys a button of an alert answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keys {
    /// Neither key: AppKit's own default stays (none, or Escape for a button titled
    /// "Cancel", ⌘D for "Don't Save").
    Neither,
    /// Return: the default button.
    Return,
    /// Escape: the cancel button.
    Escape,
    /// Return and Escape: an alert's only button.
    Both,
}

/// Which keys button `i` of an alert with `count` buttons answers, `cancel` the one Escape
/// answers: an only button both (Return as the default, Escape because there is nothing else
/// to choose); with more, the cancel button Escape, the first (when it is not the cancel one)
/// Return, the others neither.
pub fn keys(count: usize, cancel: Option<usize>, i: usize) -> Keys {
    if i >= count {
        Keys::Neither
    } else if count == 1 {
        Keys::Both
    } else if cancel == Some(i) {
        Keys::Escape
    } else if i == 0 {
        Keys::Return
    } else {
        Keys::Neither
    }
}

/// The key equivalent a button answering `keys` gets (`None`: AppKit's own stays). An only
/// button keeps Return as its key; its Escape comes from the key monitor ([`escape_clicks`]).
fn key_equivalent(keys: Keys) -> Option<&'static str> {
    match keys {
        Keys::Return | Keys::Both => Some("\r"),
        Keys::Escape => Some("\u{1b}"),
        Keys::Neither => None,
    }
}

/// Whether the key monitor clicks a button answering `keys` when Escape is typed in its
/// alert's window.
fn escape_clicks(keys: Keys) -> bool {
    keys == Keys::Both
}

/// A key down that is Escape as a person types it to answer an alert: no ⌘, ⌃ or ⌥ (⇧ and
/// Caps Lock do not change it).
fn plain_escape(code: u16, flags: NSEventModifierFlags) -> bool {
    code == ESCAPE_KEY && !flags.intersects(NSEventModifierFlags::Command | NSEventModifierFlags::Control | NSEventModifierFlags::Option)
}

/// Where an alert shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// A sheet on the window the action came from.
    Sheet,
    /// An ordinary alert window, centred on the screen.
    Free,
}

/// Where an alert shows: a sheet when the action came from a window (`from_window`), that
/// window is on screen (`window_up`), and it carries no other sheet of ours (`sheet_up`);
/// free-standing otherwise (an automatic notice, the menu bar, a window closed meanwhile, a
/// second alert while a sheet waits).
pub fn place(from_window: bool, window_up: bool, sheet_up: bool) -> Place {
    if from_window && window_up && !sheet_up { Place::Sheet } else { Place::Free }
}

/// The answer a sheet's end code means: the button clicked (Return and Escape click theirs),
/// the cancel button when the window closed under it, nothing when it was replaced.
fn answer(code: NSModalResponse, cancel: Option<usize>) -> Option<usize> {
    match code {
        ENDED_WINDOW_CLOSED => cancel,
        c if c >= FIRST_BUTTON => usize::try_from(c - FIRST_BUTTON).ok(),
        _ => None,
    }
}

/// A sheet's window and the observer of its closing.
struct Sheet {
    parent: Retained<NSWindow>,
    observer: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}

impl Drop for Sheet {
    fn drop(&mut self) {
        // SAFETY: the token came from the default center's addObserverForName.
        unsafe { NSNotificationCenter::defaultCenter().removeObserver(self.observer.as_ref()) };
    }
}

/// One shown alert.
struct Shown {
    id: u64,
    alert: Retained<NSAlert>,
    /// The free-standing alert's button target (a sheet's buttons keep the alert's own).
    _target: Option<Retained<ActionTarget>>,
    key: &'static str,
    sheet: Option<Sheet>,
    /// The only button, which Escape typed in this alert's window clicks ([`escape_clicks`]).
    escape: Option<Retained<NSButton>>,
}

thread_local! {
    static SHOWN: RefCell<Vec<Shown>> = const { RefCell::new(Vec::new()) };
    static NEXT: std::cell::Cell<u64> = const { std::cell::Cell::new(1) };
    /// Alerts closed, kept until the main queue's next turn: one closed from its own button
    /// (an alert that shows the next under the same key) is still running that button's
    /// action, whose target must outlive it (the review's U11).
    static CLOSED: RefCell<Vec<Shown>> = const { RefCell::new(Vec::new()) };
    /// The local key monitor that answers Escape for an only button, installed with the
    /// first such alert and kept for the app's life.
    static MONITOR: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
}

/// The window numbers of the alerts shown now, for any thread ([`shown_windows`]).
static SHOWN_WINDOWS: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());

/// The window numbers of the app's alerts shown now (any thread): a test's synthetic press
/// inside one that is topmost there lands on it (`input::path_is_safe`), as an ordinary opaque
/// window, never read through as the strip's pane is.
pub fn shown_windows() -> Vec<u32> {
    SHOWN_WINDOWS.lock().map(|w| w.clone()).unwrap_or_default()
}

/// Publishes the shown alerts' window numbers (a window gets its number once on screen).
fn publish() {
    let numbers: Vec<u32> =
        SHOWN.with(|s| s.borrow().iter().filter_map(|a| u32::try_from(a.alert.window().windowNumber()).ok().filter(|n| *n > 0)).collect());
    if let Ok(mut w) = SHOWN_WINDOWS.lock() {
        *w = numbers;
    }
}

/// What an alert says and offers.
pub struct AlertSpec {
    /// Alerts with the same key replace each other (one update alert at a time).
    pub key: &'static str,
    pub title: String,
    pub text: String,
    /// Button titles, the default first.
    pub buttons: Vec<String>,
    /// The button Escape answers, if any.
    pub cancel: Option<usize>,
    /// A warning (caution icon) instead of an informational alert.
    pub warning: bool,
    /// Activate the app (the user asked); false shows it above other windows without taking
    /// the keyboard focus (an automatic notice).
    pub activate: bool,
}

/// The alert with its texts and buttons (the one under the same key closed), its number,
/// and the button Escape clicks through the key monitor (an only button).
fn make(mtm: MainThreadMarker, spec: &AlertSpec) -> (Retained<NSAlert>, u64, Option<Retained<NSButton>>) {
    close(spec.key);
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&NSString::from_str(&spec.title));
    alert.setInformativeText(&NSString::from_str(&spec.text));
    alert.setAlertStyle(if spec.warning { NSAlertStyle::Warning } else { NSAlertStyle::Informational });
    let mut escape = None;
    for (i, title) in spec.buttons.iter().enumerate() {
        let b = alert.addButtonWithTitle(&NSString::from_str(title));
        let keys = keys(spec.buttons.len(), spec.cancel, i);
        if let Some(key) = key_equivalent(keys) {
            b.setKeyEquivalent(&NSString::from_str(key));
        }
        if escape_clicks(keys) {
            escape = Some(b);
        }
    }
    if escape.is_some() {
        watch_escape(mtm);
    }
    // Never brought back by macOS's reopen at login (round reopen-list).
    alert.window().setRestorable(false);
    let id = NEXT.with(|n| {
        let id = n.get();
        n.set(id + 1);
        id
    });
    (alert, id, escape)
}

/// Installs the local key monitor that answers Escape for an alert's only button, once.
fn watch_escape(mtm: MainThreadMarker) {
    if MONITOR.with(|m| m.borrow().is_some()) {
        return;
    }
    let handler = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY: AppKit hands the handler a live event for the length of the call.
        let e = unsafe { event.as_ref() };
        if escape_answered(mtm, e) { std::ptr::null_mut() } else { event.as_ptr() }
    });
    // SAFETY: the handler returns the event it was given or nil, as the API asks, and runs
    // on the main thread, where the alert list lives; AppKit keeps the monitor alive.
    let monitor = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &handler) };
    if monitor.is_none() {
        tracing::warn!("alert: no key monitor; Escape does not answer an alert's only button");
    }
    MONITOR.with(|m| *m.borrow_mut() = monitor);
}

/// Clicks the only button of the alert whose window `event` (a key down) was typed in, when
/// it is a plain Escape; true when it did (the event is then spent).
fn escape_answered(mtm: MainThreadMarker, event: &NSEvent) -> bool {
    if !plain_escape(event.keyCode(), event.modifierFlags()) {
        return false;
    }
    let Some(window) = event.window(mtm) else { return false };
    // Out of the list's borrow before the click: its action may close or show alerts.
    let Some(button) = SHOWN.with(|s| s.borrow().iter().find(|a| std::ptr::eq(&*a.alert.window(), &*window)).and_then(|a| a.escape.clone()))
    else {
        return false;
    };
    tracing::debug!("alert: Escape answers its only button");
    // SAFETY: a live button of a shown alert; no sender, as a key equivalent's click has.
    unsafe { button.performClick(None) };
    true
}

/// One button of a shown alert, as a test reads it (`ctl debug-alert`).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ButtonLook {
    /// Its title.
    pub title: String,
    /// Its key equivalent (`"\r"` Return, `"\u{1b}"` Escape).
    pub key: String,
    /// Escape typed in the alert's window clicks it through the key monitor.
    pub escape: bool,
    /// Its accessibility title and label, what VoiceOver reads.
    pub ax_title: Option<String>,
    pub ax_label: Option<String>,
    /// Its frame on screen (global, top-left origin).
    pub frame: Rect,
}

/// A shown alert, as a test reads it (`ctl debug-alert`).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Look {
    /// Its window is the key window.
    pub key_window: bool,
    /// Its window's frame on screen (global, top-left origin).
    pub frame: Rect,
    /// A point inside its window clear of every button ([`clear_point`]), where a press
    /// only makes the window key and the app active; `None` when none was found.
    pub press_at: Option<Point>,
    /// Its buttons, in order.
    pub buttons: Vec<ButtonLook>,
    /// What AppKit says of its window and of the app ([`Facts`]).
    pub facts: Facts,
}

/// What AppKit says of a shown alert's window and of the app, read on the main thread: the
/// facts that tell why a window ordered front is not on screen (a test's look; no
/// conclusion drawn here).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Facts {
    /// `isVisible`.
    pub visible: bool,
    /// `isOnActiveSpace`.
    pub on_active_space: bool,
    /// `occlusionState` (raw; bit 2, `NSWindowOcclusionStateVisible`, set when any part shows).
    pub occlusion: usize,
    /// `level`.
    pub level: isize,
    /// `hidesOnDeactivate`.
    pub hides_on_deactivate: bool,
    /// `canHide`.
    pub can_hide: bool,
    /// `collectionBehavior` (raw bits).
    pub collection_behavior: usize,
    /// `screen` is not nil.
    pub has_screen: bool,
    /// `alphaValue`.
    pub alpha: f64,
    /// `isMiniaturized`.
    pub miniaturized: bool,
    /// `windowNumber`.
    pub number: isize,
    /// The app's `isActive`.
    pub app_active: bool,
    /// The app's `isHidden`.
    pub app_hidden: bool,
    /// The app's `activationPolicy` (0 regular, 1 accessory, 2 prohibited).
    pub activation_policy: isize,
}

/// The facts of `window` and of the app.
fn facts(mtm: MainThreadMarker, window: &NSWindow) -> Facts {
    let app = NSApplication::sharedApplication(mtm);
    Facts {
        visible: window.isVisible(),
        on_active_space: window.isOnActiveSpace(),
        occlusion: window.occlusionState().0,
        level: window.level(),
        hides_on_deactivate: window.hidesOnDeactivate(),
        can_hide: window.canHide(),
        collection_behavior: window.collectionBehavior().0,
        has_screen: window.screen().is_some(),
        alpha: window.alphaValue(),
        miniaturized: window.isMiniaturized(),
        number: window.windowNumber(),
        app_active: app.isActive(),
        app_hidden: app.isHidden(),
        activation_policy: app.activationPolicy().0,
    }
}

/// How far in from the window's top edge [`clear_point`] presses: the margin above the
/// alert's icon and text.
const PRESS_INSET: f64 = 10.0;

/// A point inside an alert window's `frame` that no button's frame (in `buttons`, grown by
/// [`PRESS_INSET`]) holds: the middle of its top margin, else that margin's left or right
/// part. Only the buttons carry an action in an alert built here (no accessory view, no
/// suppression or help button), so a press there answers nothing.
pub fn clear_point(frame: Rect, buttons: &[Rect]) -> Option<Point> {
    let y = frame.y + PRESS_INSET;
    [frame.x + frame.w / 2.0, frame.x + 2.0 * PRESS_INSET, frame.x + frame.w - 2.0 * PRESS_INSET]
        .into_iter()
        .map(|x| Point::new(x, y))
        .find(|p| {
            frame.contains(*p)
                && !buttons.iter().any(|b| Rect::new(b.x - PRESS_INSET, b.y - PRESS_INSET, b.w + 2.0 * PRESS_INSET, b.h + 2.0 * PRESS_INSET).contains(*p))
        })
}

/// A Cocoa screen rect in global top-left coordinates.
fn on_screen(r: NSRect, primary_height: f64) -> Rect {
    desktop::to_top_left(Rect::new(r.origin.x, r.origin.y, r.size.width, r.size.height), primary_height)
}

/// The alert shown under `key`, as a test reads it. `None` when no alert shows under `key`.
pub fn look(mtm: MainThreadMarker, key: &str) -> Option<Look> {
    let primary = desktop::primary_height(mtm);
    SHOWN.with(|s| {
        let list = s.borrow();
        let a = list.iter().find(|a| a.key == key)?;
        let window = a.alert.window();
        let key_window = NSApplication::sharedApplication(mtm).keyWindow().is_some_and(|w| std::ptr::eq(&*w, &*window));
        let frame = on_screen(window.frame(), primary);
        let buttons: Vec<ButtonLook> = a
            .alert
            .buttons()
            .iter()
            .map(|b| ButtonLook {
                title: b.title().to_string(),
                key: b.keyEquivalent().to_string(),
                escape: a.escape.as_ref().is_some_and(|e| std::ptr::eq(&**e, &*b)),
                ax_title: b.accessibilityTitle().map(|t| t.to_string()),
                ax_label: b.accessibilityLabel().map(|t| t.to_string()),
                frame: on_screen(window.convertRectToScreen(b.convertRect_toView(b.bounds(), None)), primary),
            })
            .collect();
        let press_at = clear_point(frame, &buttons.iter().map(|b| b.frame).collect::<Vec<_>>());
        Some(Look { key_window, frame, press_at, buttons, facts: facts(mtm, &window) })
    })
}

/// Builds the free-standing alert and its laid-out window, without showing it.
pub fn build(mtm: MainThreadMarker, spec: AlertSpec, on_button: impl Fn(usize) + 'static) -> Retained<NSWindow> {
    let (alert, id, escape) = make(mtm, &spec);
    let target = ActionTarget::new(mtm, move |tag| {
        // The window goes now; the alert and this target after the click is handled.
        if let Some(w) = SHOWN.with(|s| s.borrow().iter().find(|a| a.id == id).map(|a| a.alert.window())) {
            w.orderOut(None);
        }
        dispatch2::DispatchQueue::main().exec_async(move || drop_where(|a| a.id == id));
        on_button(tag as usize);
    });
    for (i, b) in alert.buttons().iter().enumerate() {
        form::wire(&b, &target, i as isize);
    }
    alert.layout();
    let window = alert.window();
    // An alert's window is an NSPanel, and a panel's `hidesOnDeactivate` is true by default
    // (it is removed from the screen when the app becomes inactive: NSWindow's
    // documentation); the app's other panels set it false, and so does this one. It did not
    // by itself put a free-standing alert shown while the app was in the background on
    // screen (the test alert, a run with nobody at the Mac, 12-13: listed at layer 0 with
    // its frame, not on screen; cause not known, PLAN).
    window.setHidesOnDeactivate(false);
    SHOWN.with(|s| s.borrow_mut().push(Shown { id, alert, _target: Some(target), key: spec.key, sheet: None, escape }));
    window
}

/// Shows an alert in front of every app; `on_button` gets the index of the button clicked.
pub fn show(mtm: MainThreadMarker, spec: AlertSpec, on_button: impl Fn(usize) + 'static) {
    let activate = spec.activate;
    let window = build(mtm, spec, on_button);
    window.center();
    if activate {
        form::bring_to_front(mtm, &window);
    } else {
        window.orderFrontRegardless();
    }
    publish();
}

/// Whether `window` carries a sheet of ours.
pub fn has_sheet(window: &NSWindow) -> bool {
    SHOWN.with(|s| s.borrow().iter().any(|a| a.sheet.as_ref().is_some_and(|sh| std::ptr::eq(&*sh.parent, window))))
}

/// Shows an alert as a sheet on `parent` (brought to the front first when the spec
/// activates); `on_button` gets the index of the button clicked, or the cancel button's
/// when `parent` closes under it. Callers choose with [`place`]: never on a window that
/// carries another sheet of ours.
pub fn show_sheet(mtm: MainThreadMarker, spec: AlertSpec, parent: &NSWindow, on_button: impl Fn(usize) + 'static) {
    let (alert, id, escape) = make(mtm, &spec);
    let cancel = spec.cancel;
    let on_button = Rc::new(on_button);
    // The alert stays alive as long as AppKit keeps the handler (until the sheet is gone).
    let kept = alert.clone();
    let handler = RcBlock::new(move |code: NSModalResponse| {
        let _alert = &kept;
        let answer = answer(code, cancel);
        tracing::debug!(id, code, ?answer, "alert: sheet ended");
        // Off the list (a replaced one is already); released on the next turn.
        let ended: Vec<Shown> = SHOWN.with(|s| {
            let mut list = s.borrow_mut();
            let (ended, kept): (Vec<Shown>, Vec<Shown>) = list.drain(..).partition(|a| a.id == id);
            *list = kept;
            ended
        });
        publish();
        release_next_turn(ended);
        if let Some(i) = answer {
            on_button(i);
        }
    });
    let closing = RcBlock::new(move |_note: NonNull<NSNotification>| {
        let Some((parent, sheet)) = SHOWN.with(|s| {
            s.borrow().iter().find(|a| a.id == id).and_then(|a| Some((a.sheet.as_ref()?.parent.clone(), a.alert.window())))
        }) else {
            return;
        };
        tracing::info!(id, "alert: its window closed; the sheet ends with its cancel answer");
        parent.endSheet_returnCode(&sheet, ENDED_WINDOW_CLOSED);
    });
    // SAFETY: a framework name static; the block runs on the main queue only, where the
    // alert list lives; the object is the live parent window.
    let observer = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(NSWindowWillCloseNotification),
            Some(parent.as_ref()),
            Some(&NSOperationQueue::mainQueue()),
            &closing,
        )
    };
    SHOWN.with(|s| {
        s.borrow_mut().push(Shown { id, alert: alert.clone(), _target: None, key: spec.key, sheet: Some(Sheet { parent: parent.retain(), observer }), escape })
    });
    if spec.activate {
        form::bring_to_front(mtm, parent);
    }
    alert.beginSheetModalForWindow_completionHandler(parent, Some(&handler));
    publish();
}

/// Closes the alert shown under `key`, if any (a sheet ends with no answer).
pub fn close(key: &str) {
    drop_where(|a| a.key == key);
}

fn drop_where(pred: impl Fn(&Shown) -> bool) {
    let gone: Vec<Shown> = SHOWN.with(|s| {
        let mut list = s.borrow_mut();
        let (gone, kept): (Vec<Shown>, Vec<Shown>) = list.drain(..).partition(|a| pred(a));
        *list = kept;
        gone
    });
    if gone.is_empty() {
        return;
    }
    publish();
    for a in &gone {
        match &a.sheet {
            // Outside the list's borrow: the completion handler may run inside the call.
            Some(sheet) => sheet.parent.endSheet_returnCode(&a.alert.window(), ENDED_REPLACED),
            None => a.alert.window().orderOut(None),
        }
    }
    release_next_turn(gone);
}

/// Releases `gone` on the main queue's next turn, never inside a button's own action.
fn release_next_turn(gone: Vec<Shown>) {
    if gone.is_empty() {
        return;
    }
    CLOSED.with(|c| c.borrow_mut().extend(gone));
    dispatch2::DispatchQueue::main().exec_async(|| {
        let _released = CLOSED.with(|c| std::mem::take(&mut *c.borrow_mut()));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_alert_from_a_window_on_screen_is_a_sheet_on_it() {
        assert_eq!(place(true, true, false), Place::Sheet);
    }

    #[test]
    fn everything_else_stands_free() {
        assert_eq!(place(false, true, false), Place::Free, "an automatic notice or the menu bar, Settings open");
        assert_eq!(place(false, false, false), Place::Free);
        assert_eq!(place(true, false, false), Place::Free, "Settings closed before the answer came");
        assert_eq!(place(true, true, true), Place::Free, "a sheet of ours waits there: never two stacked");
        assert_eq!(place(false, true, true), Place::Free);
    }

    #[test]
    fn a_sheet_answers_with_its_button_or_its_cancel_when_the_window_closes() {
        assert_eq!(answer(1000, Some(1)), Some(0), "the first button (Return)");
        assert_eq!(answer(1002, Some(1)), Some(2), "the third");
        assert_eq!(answer(1003, None), Some(3), "a fourth counts on from the third");
        assert_eq!(answer(ENDED_WINDOW_CLOSED, Some(1)), Some(1), "Later, when Settings closes");
        assert_eq!(answer(ENDED_WINDOW_CLOSED, None), None, "no cancel button: no answer, never the default");
        assert_eq!(answer(ENDED_REPLACED, Some(0)), None, "replaced under its key: no answer");
        assert_eq!(answer(0, Some(0)), None);
    }

    /// Each button's keys, in order.
    fn row(count: usize, cancel: Option<usize>) -> Vec<Keys> {
        (0..count).map(|i| keys(count, cancel, i)).collect()
    }

    #[test]
    fn an_only_button_answers_return_and_escape() {
        assert_eq!(row(1, Some(0)), [Keys::Both], "OK, the cancel button too: the seven one-button alerts");
        assert_eq!(row(1, None), [Keys::Both], "an only button with no cancel named: nothing else to choose");
        assert_eq!(keys(1, Some(0), 1), Keys::Neither, "no second button");
    }

    #[test]
    fn with_more_buttons_the_first_keeps_return_and_the_cancel_one_takes_escape() {
        assert_eq!(row(2, Some(1)), [Keys::Return, Keys::Escape], "Install and Relaunch, Later");
        assert_eq!(row(3, Some(2)), [Keys::Return, Keys::Neither, Keys::Escape], "Download, Skip This Version, Later");
        assert_eq!(row(3, Some(1)), [Keys::Return, Keys::Escape, Keys::Neither]);
        assert_eq!(row(2, None), [Keys::Return, Keys::Neither], "no cancel: Escape answers nothing");
        assert_eq!(row(2, Some(0)), [Keys::Escape, Keys::Neither], "a first button named cancel takes Escape, as before");
    }

    #[test]
    fn an_only_button_keeps_return_as_its_key_and_escape_comes_from_the_monitor() {
        assert_eq!(key_equivalent(Keys::Both), Some("\r"));
        assert!(escape_clicks(Keys::Both));
        assert_eq!(key_equivalent(Keys::Return), Some("\r"));
        assert_eq!(key_equivalent(Keys::Escape), Some("\u{1b}"));
        assert_eq!(key_equivalent(Keys::Neither), None, "AppKit's own stays");
        for k in [Keys::Return, Keys::Escape, Keys::Neither] {
            assert!(!escape_clicks(k), "{k:?}: Escape is its key or not its to answer");
        }
    }

    #[test]
    fn the_monitor_answers_a_plain_escape_only() {
        let none = NSEventModifierFlags::empty();
        assert!(plain_escape(ESCAPE_KEY, none));
        assert!(plain_escape(ESCAPE_KEY, NSEventModifierFlags::Shift), "Shift-Escape");
        assert!(plain_escape(ESCAPE_KEY, NSEventModifierFlags::CapsLock));
        assert!(!plain_escape(ESCAPE_KEY, NSEventModifierFlags::Command), "⌘Escape");
        assert!(!plain_escape(ESCAPE_KEY, NSEventModifierFlags::Control));
        assert!(!plain_escape(ESCAPE_KEY, NSEventModifierFlags::Option));
        assert!(!plain_escape(36, none), "Return is the button's own key");
    }

    #[test]
    fn the_press_that_makes_an_alert_key_lands_clear_of_every_button() {
        // An alert of 260 x 150 pt at 100,100 (top-left), OK across its bottom.
        let frame = Rect::new(100.0, 100.0, 260.0, 150.0);
        let ok = Rect::new(116.0, 210.0, 228.0, 28.0);
        assert_eq!(clear_point(frame, &[ok]), Some(Point::new(230.0, 110.0)), "the middle of the top margin");
        // A button up there (never in an alert of ours): the margin's left part, else its right.
        let middle = Rect::new(200.0, 100.0, 60.0, 20.0);
        assert_eq!(clear_point(frame, &[ok, middle]), Some(Point::new(120.0, 110.0)));
        let left = Rect::new(100.0, 100.0, 40.0, 20.0);
        assert_eq!(clear_point(frame, &[ok, middle, left]), Some(Point::new(340.0, 110.0)));
        let right = Rect::new(320.0, 100.0, 40.0, 20.0);
        assert_eq!(clear_point(frame, &[ok, middle, left, right]), None, "nowhere clear: no press");
        assert_eq!(clear_point(Rect::new(0.0, 0.0, 0.0, 0.0), &[]), None, "no window");
    }
}
