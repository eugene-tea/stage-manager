//! Test runs only (`ctl debug-alert`, `STAGE_MANAGER_TEST=1`): an alert of the app's ordinary
//! kind ([`super::alert`], free-standing, in front of every app as a notice is, the app not
//! activated: a test run has nobody whose click would let it to the front) shown on demand,
//! what it shows and
//! which button answered it, so a live check can type Return and Escape to it and see the
//! answer (`scripts/test-stages.sh alert`). The key itself is posted by the ctl thread, to the
//! app's own pid, only while [`key_window`] says this alert is the key window. With nobody at
//! the Mac an accessory app started by a test is not let to the front by `activate`, so the
//! test makes the alert key as a person does: a press (`ctl debug-click`) at `press_at`, in
//! the alert's top margin, where no button is.

use std::cell::Cell;

use objc2_foundation::MainThreadMarker;
use serde_json::json;

use super::alert::{self, AlertSpec};

/// The key the test alert shows under (it replaces only itself).
const KEY: &str = "debug-alert";

thread_local! {
    /// The button that answered the test alert shown last, if any yet.
    static ANSWER: Cell<Option<usize>> = const { Cell::new(None) };
}

/// The test alert's spec: one button (OK, the cancel one too, as the app's one-button alerts
/// are) or two (OK, and Not Now the cancel one).
fn spec(two: bool) -> AlertSpec {
    let (buttons, cancel) = if two { (vec!["OK".to_string(), "Not Now".to_string()], 1) } else { (vec!["OK".to_string()], 0) };
    AlertSpec {
        key: KEY,
        title: "Test alert".into(),
        text: "A test run shows this alert to check its keys.".into(),
        buttons,
        cancel: Some(cancel),
        warning: false,
        // As an automatic notice: ordered in front of every app's windows, so the live
        // step's press finds it topmost; the press makes it the key window, as a person's does.
        activate: false,
    }
}

/// Shows the test alert (one button, or two), forgetting the last answer.
pub fn show(mtm: MainThreadMarker, two: bool) {
    ANSWER.with(|a| a.set(None));
    tracing::info!(two, "debug-alert: test alert shown");
    alert::show(mtm, spec(two), |i| {
        tracing::info!(button = i, "debug-alert: test alert answered");
        ANSWER.with(|a| a.set(Some(i)));
    });
}

/// Closes the test alert, if it shows (no answer).
pub fn close() {
    alert::close(KEY);
}

/// Whether the test alert shows and its window is the key window (a key posted to the app
/// then goes to it).
pub fn key_window(mtm: MainThreadMarker) -> bool {
    alert::look(mtm, KEY).is_some_and(|l| l.key_window)
}

/// Whether Apple's Stage Manager is on (it keeps the windows of apps outside the stage in
/// front off the screen).
fn apple_stage_manager_on() -> bool {
    use crate::platform::native_settings;
    native_settings::apple_stage_manager_enabled(&native_settings::current())
}

/// What `ctl debug-alert` answers: whether the test alert is open and the key window, the
/// button that answered it last, its window's frame, the point a press makes it key at
/// (`press_at`, clear of every button: [`alert::clear_point`]), and its buttons (title, key,
/// Escape through the monitor, VoiceOver's title and label, frame), what AppKit says of its
/// window and of the app (`facts`: [`alert::Facts`]) and whether Apple's Stage Manager is on.
pub fn look(mtm: MainThreadMarker) -> serde_json::Value {
    let answer = ANSWER.with(Cell::get);
    match alert::look(mtm, KEY) {
        Some(l) => json!({
            "ok": true,
            "open": true,
            "key_window": l.key_window,
            "answer": answer,
            "frame": l.frame,
            "press_at": l.press_at,
            "buttons": l.buttons,
            "facts": l.facts,
            "apple_stage_manager_on": apple_stage_manager_on(),
        }),
        None => json!({ "ok": true, "open": false, "key_window": false, "answer": answer, "frame": null, "press_at": null, "buttons": [] }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_alerts_are_shaped_as_the_apps_own() {
        let one = spec(false);
        assert_eq!((one.buttons.len(), one.cancel), (1, Some(0)), "as the seven one-button alerts");
        let two = spec(true);
        assert_eq!((two.buttons.len(), two.cancel), (2, Some(1)), "as Install and Relaunch, Later");
        assert!(!one.activate && !two.activate, "in front of every app as a notice is; the step's press makes it key");
    }
}
