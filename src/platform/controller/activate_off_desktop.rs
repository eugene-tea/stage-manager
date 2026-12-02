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

use crate::engine::model::WindowId;
use crate::platform::apps;
use crate::platform::window_engine::WindowEngine;

/// True when a focus on a window also asks macOS to activate its app: the window is on no
/// Desktop (`off_every_desktop`, [`WindowEngine::off_every_desktop`]) and its focus does not
/// wait for its show (`waits_for_show`, [`WindowEngine::focus_waits_for_show`]: its app has a
/// window on another Desktop, where macOS would go).
pub(super) fn asks(off_every_desktop: bool, waits_for_show: bool) -> bool {
    off_every_desktop && !waits_for_show
}

/// After the Accessibility focus of window `id` of app `pid`: macOS asked to activate the app
/// when [`asks`] says so for the engine's view of the window, logged with whether macOS took
/// the ask.
pub(super) fn after_focus(engine: &dyn WindowEngine, id: u32, pid: i32) {
    let window = WindowId(id);
    if !asks(engine.off_every_desktop(window), engine.focus_waits_for_show(window)) {
        return;
    }
    let taken = apps::activate(pid);
    tracing::debug!(id, pid, taken, "focus: the window is on no Desktop yet; macOS asked to activate its app as the Dock does");
}

#[cfg(test)]
mod tests {
    use super::asks;

    #[test]
    fn a_window_on_no_desktop_has_its_app_activated_at_its_focus() {
        // A card click's early focus under the Spaces engine, the app's windows all in stage
        // Spaces: macOS is asked, so the window is key before it shows (12-01).
        assert!(asks(true, false));
    }

    #[test]
    fn an_app_with_a_window_on_another_desktop_is_never_asked() {
        // macOS would follow the app to its window there; its focus waits for the show.
        assert!(!asks(true, true));
    }

    #[test]
    fn a_window_on_a_desktop_is_focused_through_accessibility_alone() {
        // Shown, or hidden by the Corner engine (still on its Desktop): the app's own
        // `AXFrontmost` works, nothing more is asked.
        assert!(!asks(false, false));
        assert!(!asks(false, true));
    }
}
