//! A focus on a window still on no Desktop also asks macOS to activate its app, as the Dock
//! asks (round key-before-landing, 12-01; docs/UX-SPEC.md, the handover).
//!
//! Under the Spaces engine a hidden window is in a stage Space, which is no Desktop. A card
//! click's early focus makes the window main and its app frontmost through Accessibility,
//! but the app's own `AXFrontmost` does nothing until one of its windows is on a Desktop: the
//! app turned active only after its window showed (a log, 12-01: 176 card clicks, none with
//! the app active before the unveil), and the window stood inactive for a few frames, with
//! an inactive window's small shadow. macOS does activate such an app when asked as the Dock
//! asks ([`apps::activate`], `NSRunningApplication.activate`): measured on fixture windows
//! (an animated switch, 6 each), the window key and its app active 579 to 613 ms before the
//! unveil, against 23 to 51 ms after it with Accessibility alone; a Dock click's own
//! activation came 703 to 746 ms before. The activation notice that follows is taken as the
//! focus's own echo, as before.
//!
//! An app with a window on another Desktop is not asked
//! ([`WindowEngine::focus_waits_for_show`]): macOS would follow it to that Desktop. Its focus
//! still waits for its window's show, as before. The Corner engine: never asked, a hidden
//! window stays on its Desktop.
//!
//! The ask follows the Accessibility focus, never stands in for it (a review, 12-02): which
//! window goes through the app's own queue (`AXMain`), which app through macOS, and macOS
//! applies its part at once. So nothing is asked when the focus was not written (a busy app's
//! timeout, a dead handle, a window noted closed: the app would come in front with the key
//! window it had, perhaps one of another stage), when the window's show failed in the same
//! batch (the app would be active with nothing shown until the show is tried again), or when
//! the app is the active one already (the unveil's focus about 0.6 s after the click's, while
//! the window flies its last stretch on no Desktop: nothing left to ask).

use crate::engine::model::WindowId;
use crate::platform::apps;
use crate::platform::window_engine::WindowEngine;

/// What a focus knows when it may ask macOS to activate its window's app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Focused {
    /// The window is on no Desktop ([`WindowEngine::off_every_desktop`]).
    pub off_every_desktop: bool,
    /// Its focus waits for its show ([`WindowEngine::focus_waits_for_show`]: its app has a
    /// window on another Desktop, where macOS would go).
    pub waits_for_show: bool,
    /// The Accessibility focus was written: the app has made the window its main one.
    pub written: bool,
    /// The window's show failed earlier in the same batch.
    pub show_failed: bool,
    /// Its app is the active one already.
    pub active: bool,
}

/// True when a focus on a window also asks macOS to activate its app: the window is on no
/// Desktop, its focus does not wait for its show, the Accessibility focus went through, its
/// show did not fail in the batch, and the app is not the active one already.
pub(super) fn asks(f: Focused) -> bool {
    f.off_every_desktop && !f.waits_for_show && f.written && !f.show_failed && !f.active
}

/// After the Accessibility focus of window `id` of app `pid` (`written`: it went through;
/// `show_failed`: the window's show failed earlier in the batch): macOS asked to activate the
/// app when [`asks`] says so for the engine's view of the window, logged with whether macOS
/// accepted the ask (the activation itself comes with its notice).
pub(super) fn after_focus(engine: &dyn WindowEngine, id: u32, pid: i32, written: bool, show_failed: bool) {
    let window = WindowId(id);
    // The cheap facts first: the engine's and the app's are asked only for a focus that may ask.
    if !written || show_failed || !engine.off_every_desktop(window) {
        return;
    }
    let f = Focused {
        off_every_desktop: true,
        waits_for_show: engine.focus_waits_for_show(window),
        written,
        show_failed,
        active: apps::is_active(pid) == Some(true),
    };
    if !asks(f) {
        return;
    }
    let accepted = apps::activate(pid);
    tracing::debug!(id, pid, accepted, "focus: the window is on no Desktop yet; macOS asked to activate its app as the Dock does");
}

#[cfg(test)]
mod tests {
    use super::{Focused, asks};

    /// A card click's early focus under the Spaces engine, the app's windows all in stage
    /// Spaces, the focus written, the app behind.
    const CLICK: Focused = Focused { off_every_desktop: true, waits_for_show: false, written: true, show_failed: false, active: false };

    #[test]
    fn a_window_on_no_desktop_has_its_app_activated_at_its_focus() {
        // macOS is asked, so the window is key before it shows (12-01).
        assert!(asks(CLICK));
    }

    #[test]
    fn an_app_with_a_window_on_another_desktop_is_never_asked() {
        // macOS would follow the app to its window there; its focus waits for the show.
        assert!(!asks(Focused { waits_for_show: true, ..CLICK }));
    }

    #[test]
    fn a_window_on_a_desktop_is_focused_through_accessibility_alone() {
        // Shown, or hidden by the Corner engine (still on its Desktop): the app's own
        // `AXFrontmost` works, nothing more is asked.
        assert!(!asks(Focused { off_every_desktop: false, ..CLICK }));
        assert!(!asks(Focused { off_every_desktop: false, waits_for_show: true, ..CLICK }));
    }

    #[test]
    fn a_focus_that_was_not_written_never_brings_its_app_in_front() {
        // A busy app's timeout, a dead handle, a window noted closed: the app has not made
        // the window its main one, and would come in front with the key window it had,
        // perhaps another stage's (a review, 12-02).
        assert!(!asks(Focused { written: false, ..CLICK }));
    }

    #[test]
    fn a_window_whose_show_failed_does_not_have_its_app_activated() {
        // The app would be active with nothing shown until the show is tried again.
        assert!(!asks(Focused { show_failed: true, ..CLICK }));
    }

    #[test]
    fn an_app_already_active_is_not_asked_again() {
        // The unveil's focus, while the window flies its last stretch on no Desktop: the
        // click's ask has been taken, or the stage left was the same app's.
        assert!(!asks(Focused { active: true, ..CLICK }));
    }
}
