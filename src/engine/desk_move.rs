//! A window moved to another Desktop by the user in Mission Control (round mc-desktop-move):
//! the window server's word on a window's Desktop against the model's, as the controller asks
//! it at Mission Control's close and before a move of its own
//! (`platform/controller/desk_moves.rs`).
//!
//! Mission Control lets a window be dragged onto another Desktop in its bar. The window
//! server has it there at once; the model learnt it only from the Space check
//! (`Controller::desk_membership`), which waits while an overview shows and for
//! [`super::overview::OVERVIEW_SETTLE`] after, and passes over a window written to a moment
//! ago. A switch made inside that gap (a card click, a Dock click 0.5 to 0.9 s after the
//! close, one Mac's log of 12-09) hid the window into its stage's Space of the Desktop the
//! model had it on, or took a window put home for Mission Control back there, and it came
//! back on that Desktop at the next show.
//!
//! Nothing here reads anything: the platform asks the window server
//! (`SLSCopySpacesForWindows`, about 22 µs a window) and these decide.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

/// How long after Mission Control's close the controller asks the window server before a
/// move of its own between Spaces (a hide, a take back, a pick's frames): the finding came
/// within 1.2 s of the close (12-09), and the Space check takes over from 1 s after it
/// ([`super::overview::OVERVIEW_SETTLE`] and its poll). A cap on the asks' cost, not a wait.
pub const MOVE_WATCH: Duration = Duration::from_secs(5);

/// The Desktop the window server has a window on when it is another than `own` (the
/// Desktop the model has it on): `on` is the window's Spaces, `listed` every Desktop the
/// listing names. Only a window on one Desktop alone has moved: on none it is hidden in a
/// stage Space or in full screen, on two or more it is on every Desktop.
pub fn moved_to(on: &[u64], listed: &BTreeSet<u64>, own: u64) -> Option<u64> {
    let mut desks = on.iter().copied().filter(|s| listed.contains(s));
    match (desks.next(), desks.next()) {
        (Some(desk), None) if desk != own => Some(desk),
        _ => None,
    }
}

/// The Desktop a focused window is on when no screen shows it (`shown`: the Desktop each
/// screen shows, by the window server's word): a focus or an activation of it after
/// Mission Control's close is macOS going there, no pick of a stage on the Desktop shown.
/// `None` when it is on a Desktop shown (one on every Desktop is), or on none.
pub fn picked_elsewhere(on: &[u64], listed: &BTreeSet<u64>, shown: &[u64]) -> Option<u64> {
    let desks: Vec<u64> = on.iter().copied().filter(|s| listed.contains(s)).collect();
    if desks.iter().any(|d| shown.contains(d)) {
        return None;
    }
    desks.first().copied()
}

/// True while the controller asks before its moves ([`MOVE_WATCH`]): Mission Control shows
/// (`showing`), or closed at `closed` less than the watch ago.
pub fn watched(showing: bool, closed: Option<Instant>, now: Instant) -> bool {
    showing || closed.is_some_and(|t| now.saturating_duration_since(t) < MOVE_WATCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed() -> BTreeSet<u64> {
        [3, 4, 9].into_iter().collect()
    }

    #[test]
    fn only_a_window_on_one_other_desktop_has_moved() {
        assert_eq!(moved_to(&[4], &listed(), 3), Some(4), "dragged onto Desktop 2");
        assert_eq!(moved_to(&[3], &listed(), 3), None, "on its own");
        assert_eq!(moved_to(&[], &listed(), 3), None, "on no Space (minimized, ordered out)");
        assert_eq!(moved_to(&[77], &listed(), 3), None, "hidden in a stage Space");
        assert_eq!(moved_to(&[3, 4, 9], &listed(), 3), None, "on every Desktop");
        assert_eq!(moved_to(&[77, 4], &listed(), 3), Some(4), "a stage Space beside one Desktop counts the Desktop");
    }

    #[test]
    fn a_focus_on_a_desktop_no_screen_shows_is_no_pick_here() {
        assert_eq!(picked_elsewhere(&[4], &listed(), &[3]), Some(4), "macOS goes to Desktop 2");
        assert_eq!(picked_elsewhere(&[3], &listed(), &[3]), None, "on the Desktop shown: a pick");
        assert_eq!(picked_elsewhere(&[3, 4], &listed(), &[3]), None, "on every Desktop: shown here too");
        assert_eq!(picked_elsewhere(&[77], &listed(), &[3]), None, "hidden in a stage Space: the model's to judge");
        assert_eq!(picked_elsewhere(&[9], &listed(), &[3, 9]), None, "shown on another screen");
    }

    #[test]
    fn the_asks_last_while_it_shows_and_a_while_after_its_close() {
        let t0 = Instant::now();
        assert!(watched(true, None, t0));
        assert!(!watched(false, None, t0));
        assert!(watched(false, Some(t0), t0 + MOVE_WATCH - Duration::from_millis(1)));
        assert!(!watched(false, Some(t0), t0 + MOVE_WATCH));
    }
}
