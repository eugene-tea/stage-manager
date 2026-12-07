//! The Spaces engine's pure half: how a hidden window looks to the model when the engine
//! hides a stage by moving its windows into a hidden window-server Space of its own
//! (docs/ARCHITECTURE.md, "Window engines"). Not the Desktops the user switches between
//! ([`super::model::spaces`]): a stage Space is never shown.
//!
//! A window in a stage Space is still listed by the window server, off screen, at its own
//! frame (spike S0, 11-14: same bounds, every round). So nothing about a frame says that a
//! window is hidden, and no frame is unfit to bring a window back to: there is no park zone.
//! This module answers the model's questions (`model/hiding.rs`, the model's one door to
//! the engine) that way; the Corner engine's answers are [`super::corner`]'s.
//!
//! - **Is this listed window hidden now?** Never from its frame. Membership in a stage
//!   Space is a fact the platform reads (`SLSCopySpacesForWindows`), not a frame; until the
//!   observation carries it, a known window is hidden when the model hid it
//!   ([`hidden_by_record`]) and a bare frame is never hidden. That is what a restore after
//!   a crash finds: the stage Spaces die with the app and their windows come back shown
//!   where they were.
//! - **May a window be brought back here?** Anywhere within reach: its title bar on screen.
//! - **Where does a hide leave it?** At its own frame.
//!
//! A window the model first sees (a launch, a Desktop shown for the first time since, a
//! window born) is asked the park corner's questions under this engine too
//! (`model/hiding.rs`, "A window first seen"): no window of a Spaces run is ever left at a
//! park frame, so one found there was left by a Corner copy, or reopened there by its app.
//!
//! One thing of this engine does put a window at the park corner: a lend's park
//! ([`super::lend_park`]: a hidden window put on its Desktop for ⌘Tab's switcher or a Dock
//! press, out of sight at the corner until its stage's switch sets its frame). That frame is
//! the engine's, never the window's own: [`lend_parked`] tells it, and the model records no
//! such frame ([`super::model::Model::record_frame`]).

use super::corner;
use super::corner::park::{ParkRequest, reach_in};
use super::geometry::Rect;
use super::model::{Display, WindowState};

/// False: a window the window server lists at a frame is not hidden by that frame. A hidden
/// window is listed at its own frame, off screen.
pub fn is_hidden(_d: &Display, _listed: Rect) -> bool {
    false
}

/// False: no frame is out of sight where hidden windows are; they are in no place on screen.
pub fn out_of_sight(_d: &Display, _listed: Rect) -> bool {
    false
}

/// False: there is no corner a window could show a piece at.
pub fn shows_a_piece(_d: &Display, _frame: Rect) -> bool {
    false
}

/// False: no frame is where hidden windows are, so every frame may be a restore frame.
pub fn no_restore(_d: &Display, _frame: Rect) -> bool {
    false
}

/// `frame` brought within reach on display `d`: moved only as far as its title bar needs to
/// be grabbed, never resized ([`reach_in`] with no zone to keep out of).
pub fn within_reach(d: &Display, frame: Rect) -> Rect {
    reach_in(frame, d.visible, d.frame, |_| false)
}

/// False: a hide never moves a window, so no app saves a hidden frame to reopen at.
pub fn clamped_at_hiding(_d: &Display, _frame: Rect) -> bool {
    false
}

/// False: a hide leaves no frame of its own to tell from the user's.
pub fn lands_hidden(_frame: Rect) -> bool {
    false
}

/// True when window `w` (as the model knows it, `None` when it does not) is hidden now:
/// when the model hid it. A stage Space's window is listed at its own frame, and nothing
/// but the engine brings it back (spike S0: Mission Control, a Desktop switch, Command-Tab,
/// the Dock and an app's activation all leave it hidden), so the model's record stands
/// until the platform reads membership itself (S3). A window the model does not know (a
/// launch, after a crash) is shown: the stage Spaces died with the app.
pub fn hidden_by_record(w: Option<&WindowState>) -> bool {
    w.is_some_and(|w| w.parked)
}

/// False: a window in a stage Space is on no Desktop, so when the app in front quits macOS
/// activates none of the hidden stages' apps (live 11-14: 20 of 20 launches left the emptied
/// stage in front); the model brings the most recent stage in front itself, as Apple's Stage
/// Manager does ([`super::model::Model::front_after_quit`]).
pub fn macos_fronts_after_quit() -> bool {
    false
}

/// False: a window in a stage Space is on no Desktop, so macOS does not count it when it
/// picks a Desktop for an app's activation; an app whose windows on the Desktop shown are all
/// hidden, with one on another Desktop, takes macOS there (the owner's log of 11-15: Mail
/// and VS Code, a Dock click and Command-Tab).
pub fn macos_counts_hidden() -> bool {
    false
}

/// True when `frame` is where a lend's park of a window whose restore frame is `restore`
/// lands on `d` ([`super::lend_park`], the Corner engine's park of it:
/// [`corner::lands_hidden`]): in the display's park zone, its side at the corner as far out
/// as the park asks. Never the window's own frame, whoever reports it: a user's drag stops
/// short of it (the pointer stops at the screen's edge). 11-28, the owner's log: a ⌘Tab to an
/// app and away again half a second later took the lent window's listed frame, still the
/// park's (2559,1408 on a 2560 by 1440 screen), as its own at the second switch, and every
/// switch to its stage after brought it back at the corner, pulled just within reach.
pub fn lend_parked(restore: Rect, d: &Display, asked: ParkRequest, frame: Rect) -> bool {
    d.parks(frame) && corner::lands_hidden(restore, d, asked, frame)
}

/// Where a hide leaves window `w`: its own frame, as last seen.
pub fn hidden_frame(w: &WindowState) -> Rect {
    w.meta.frame
}

#[cfg(test)]
mod tests {
    //! The Spaces engine's nuances: what only this engine answers this way. The general
    //! suite runs on both engines (`testkit::both_engines!`).
    use super::*;
    use crate::engine::geometry::Point;
    use crate::engine::model::{Action, ModelOptions, Observation};
    use crate::engine::recovery::EngineKind;
    use crate::engine::rules::{Decision, RuleAction};
    use crate::engine::testkit::{Desk, FRAME, VISIBLE, display, meta, model_with, w};

    fn spaces_model() -> crate::engine::model::Model {
        model_with(ModelOptions { engine: EngineKind::Spaces, ..ModelOptions::default() })
    }

    #[test]
    fn a_hidden_window_keeps_its_frame() {
        let mut m = spaces_model();
        let mut desk = Desk::default();
        let obs = Observation::default();
        let a = meta(1, 10, "com.example.a");
        desk.open(&a);
        let acts = m.add_window(a.clone(), &Decision::default(), &obs);
        desk.apply(&m, &acts);
        let b = meta(2, 20, "com.example.b");
        desk.open(&b);
        let acts = m.add_window(b, &Decision { action: RuleAction::New, ..Decision::default() }, &desk.obs());
        assert!(acts.contains(&Action::Hide { id: w(1) }), "the old stage hides: {acts:?}");
        desk.apply(&m, &acts);
        assert!(desk.parked(w(1)), "in a stage Space");
        assert_eq!(desk.frames[&w(1)], a.frame, "where it was");
        assert_eq!(m.frame_left(w(1)), Some(a.frame), "where the model counts it left");
        assert!(!desk.obs().z_order.contains(&w(1)), "off screen: not in the on-screen order");
        assert!(!desk.obs().frames.contains_key(&w(1)), "off screen: no frame read");
    }

    /// 11-28, the owner's log: ⌘Tab to an app whose stage's window was lent parked, and ⌘Tab
    /// away again before the notice of the frame its show set came. The second switch's
    /// observation still had the window at the park, and took it for the window's own frame.
    #[test]
    fn a_lends_park_is_never_the_windows_own_frame() {
        let mut m = spaces_model();
        let mut desk = Desk::default();
        let a = meta(1, 10, "com.example.a");
        desk.open(&a);
        let acts = m.add_window(a.clone(), &Decision::default(), &Observation::default());
        desk.apply(&m, &acts);
        let b = meta(2, 20, "com.example.b");
        desk.open(&b);
        let acts = m.add_window(b.clone(), &Decision { action: RuleAction::New, ..Decision::default() }, &desk.obs());
        desk.apply(&m, &acts);
        let d = display();
        let park = corner::park_frame_of(b.frame, &d, m.options().park);
        assert!(d.parks(park) && lend_parked(b.frame, &d, m.options().park, park), "the lend's park: {park}");
        // As its app clamps it: the side at the corner kept, a title strip above the bottom.
        let clamped = Rect { y: VISIBLE.max_y() - 32.0, ..park };
        for at in [park, clamped] {
            assert!(!m.record_frame(w(2), at), "not taken: {at}");
            assert_eq!(m.window(w(2)).map(|x| (x.restore, x.meta.frame)), Some((b.frame, at)), "its own frame stands as its restore; counted where it is");
        }
        // The switch away with the window observed at the park, and back.
        let mut obs = desk.obs();
        obs.frames.insert(w(2), park);
        let away = m.app_activated(10, &obs);
        assert!(away.contains(&Action::Hide { id: w(2) }), "its stage leaves: {away:?}");
        desk.apply(&m, &away);
        let back = m.app_activated(20, &desk.obs());
        assert!(back.contains(&Action::SetFrame { id: w(2), frame: b.frame }), "back at its own frame, not at the corner: {back:?}");
        // A frame a person leaves near the corner is theirs.
        let by_hand = Rect::new(FRAME.max_x() - 120.0, VISIBLE.max_y() - 200.0, b.frame.w, b.frame.h);
        assert!(!lend_parked(b.frame, &d, m.options().park, by_hand));
        assert!(m.record_frame(w(2), by_hand), "the user's");
        assert_eq!(m.window(w(2)).map(|x| x.restore), Some(by_hand));
    }

    #[test]
    fn nothing_is_ever_in_a_park_zone() {
        let m = spaces_model();
        let d = display();
        // The Corner engine's park zone on the test display: the far bottom-right corner.
        let corner = Rect::new(FRAME.max_x() - 1.0, FRAME.max_y() - 1.0, 600.0, 400.0);
        assert!(d.parks(corner), "the Corner engine would call it parked");
        assert!(!m.listed_hidden(d.id, corner), "a listed frame never says hidden");
        assert!(!is_hidden(&d, corner) && !out_of_sight(&d, corner) && !shows_a_piece(&d, corner));
        assert!(!no_restore(&d, corner) && !clamped_at_hiding(&d, corner) && !lands_hidden(corner));
        let shown = Rect::new(200.0, 120.0, 600.0, 400.0);
        assert_eq!(within_reach(&d, shown), shown, "a frame on screen stays");
        let reached = within_reach(&d, corner);
        assert!(VISIBLE.contains(Point::new(reached.x, reached.y)), "only its title bar brought in: {reached}");
        assert_eq!(reached.size(), corner.size(), "never resized");
    }

    #[test]
    fn a_restore_after_a_crash_finds_windows_at_their_frames() {
        // The app died with stage B hidden: the window server ended its stage Spaces and
        // B's window came back shown where it was. Relaunched, the model finds both windows
        // at their own frames, takes neither for hidden, keeps the frames it finds, and
        // hides B's again for its stage.
        let mut m = spaces_model();
        let obs = Observation::default();
        let a = meta(1, 10, "com.example.a");
        let b = meta(2, 20, "com.example.b");
        m.add_window(a.clone(), &Decision::default(), &obs);
        m.add_window(b.clone(), &Decision { action: RuleAction::New, ..Decision::default() }, &obs);
        m.switch_to(m.stage_of(w(1)).expect("staged"), &obs);
        assert!(m.window(w(2)).is_some_and(|x| x.parked), "B hidden at the crash");
        let saved = m.to_state().spaces.remove(0);
        // Relaunched with new ids; B's window is where the user had moved it since.
        let mut b_back = meta(12, 20, "com.example.b");
        b_back.title = b.title.clone();
        b_back.frame = Rect::new(700.0, 300.0, 600.0, 400.0);
        let mut a_back = meta(11, 10, "com.example.a");
        a_back.title = a.title.clone();
        a_back.frame = a.frame;
        let relive = [a_back.clone(), b_back.clone()];
        let found = crate::engine::persist::rematch(&saved, &relive);
        let mut back = spaces_model();
        let acts = back.apply_assignment(&relive, &found, false);
        for x in &relive {
            assert!(!spaces_model().listed_hidden_window(x.id, x.display, x.frame), "not known, listed at its frame: shown");
            assert!(!back.seen_hidden(x), "its frame is its own: a match counts it");
        }
        assert_eq!(back.window(w(11)).map(|x| x.restore), Some(a.frame), "A's frame kept");
        assert_eq!(back.window(w(12)).map(|x| x.restore), Some(b_back.frame), "B's found frame kept");
        assert!(acts.contains(&Action::Hide { id: w(12) }), "B hides again for its stage: {acts:?}");
        assert!(!acts.iter().any(|x| matches!(x, Action::SetFrame { .. })), "nothing moved: {acts:?}");
    }

    /// The review of 1.9, C-2: a Corner copy (an earlier version, or a run that fell back to
    /// the Corner engine) died with both stages' windows in the park corner; this run is a
    /// Spaces one. No window of a Spaces run is ever at a park frame, so a window first seen
    /// there is the Corner copy's: the front's comes out to its saved frame, the card's keeps
    /// its saved frame to show at. Counted shown at the park frame, they stayed slivers.
    #[test]
    fn a_corner_copys_windows_found_in_the_corner_take_their_saved_frames() {
        let mut m = spaces_model();
        let obs = Observation::default();
        let a = meta(1, 10, "com.example.a");
        let b = meta(2, 20, "com.example.b");
        m.add_window(a.clone(), &Decision::default(), &obs);
        m.add_window(b.clone(), &Decision { action: RuleAction::New, ..Decision::default() }, &obs);
        m.switch_to(m.stage_of(w(1)).expect("staged"), &obs);
        let saved = m.to_state().spaces.remove(0);
        let d = display();
        let park = |x: &crate::engine::model::WindowMeta| crate::engine::corner::park_frame_of(x.frame, &d, m.options().park);
        let (mut a_back, mut b_back) = (meta(11, 10, "com.example.a"), meta(12, 20, "com.example.b"));
        (a_back.title, a_back.frame) = (a.title.clone(), park(&a));
        (b_back.title, b_back.frame) = (b.title.clone(), park(&b));
        assert!(d.parks(a_back.frame) && d.parks(b_back.frame), "both in the Corner engine's park zone");
        let relive = [a_back, b_back];
        let found = crate::engine::persist::rematch(&saved, &relive);
        let mut back = spaces_model();
        let acts = back.apply_assignment(&relive, &found, false);
        assert_eq!(back.window(w(11)).map(|x| x.restore), Some(a.frame), "A's saved frame, not the park frame");
        assert!(acts.contains(&Action::SetFrame { id: w(11), frame: a.frame }), "A, in front, comes out of the corner: {acts:?}");
        assert_eq!(back.window(w(12)).map(|x| x.restore), Some(b.frame), "B's saved frame to show at");
        assert!(acts.contains(&Action::Hide { id: w(12) }), "B hides for its stage: {acts:?}");
        // A window born in the corner (its app saved the park frame under a Corner run) is
        // brought out of it, as under the Corner engine.
        let mut m = spaces_model();
        let mut c = meta(3, 30, "com.example.c");
        c.frame = park(&c);
        let acts = m.add_window(c, &Decision::default(), &obs);
        let restore = m.window(w(3)).expect("managed").restore;
        assert!(!d.parks(restore), "a restore frame out of the zone: {restore}");
        assert!(acts.contains(&Action::SetFrame { id: w(3), frame: restore }), "shown out of the corner: {acts:?}");
    }

    /// The safety drill "handoff to Spaces" (12-04): a Corner copy died with B's window
    /// parked on a Desktop not shown; a Spaces run took the guardian's watch, and the
    /// window's Desktop shows a second later. Which comes first is timing: the taken watch's
    /// once-a-second look brings it to its own frame, or the model meets it still in the
    /// corner. Either way it goes to its card with its own frame kept (its saved entry, the
    /// same window in the same session), and its stage brings it there; only the frame it
    /// waits at in its stage Space differs, which no one sees.
    #[test]
    fn a_handed_over_window_ends_in_its_card_at_its_own_frame_in_either_order() {
        let obs = Observation::default();
        let a = meta(1, 10, "com.example.a");
        let b = meta(2, 20, "com.example.b");
        let mut m = spaces_model();
        m.add_window(a.clone(), &Decision::default(), &obs);
        m.add_window(b.clone(), &Decision { action: RuleAction::New, ..Decision::default() }, &obs);
        m.switch_to(m.stage_of(w(1)).expect("staged"), &obs);
        let mut file = m.to_state();
        file.session = Some("A".into());
        let d = display();
        let park = corner::park_frame_of(b.frame, &d, m.options().park);
        assert!(d.parks(park), "the Corner copy's park: {park}");
        // The watch first (B listed at its own frame), or the model first (in the corner).
        for found_at in [b.frame, park] {
            let (saved, _) = file.clone().for_session(Some("A"));
            let mut back = spaces_model();
            back.set_restore(crate::engine::restore::Restore::same_session("A"));
            back.restore_spaces(saved.spaces);
            // The Desktop shown at the launch: A's window only.
            back.arrive(d.id, std::slice::from_ref(&a), &[],&crate::engine::persist::LaunchHints::default());
            // B's Desktop shows: the window server orders B's window in where it is.
            let acts = back.add_window(crate::engine::model::WindowMeta { frame: found_at, ..b.clone() }, &Decision::default(), &obs);
            assert!(back.restored_grade(w(2)).is_some_and(|g| g.confident()), "found at {found_at}: back in its saved stage");
            let x = back.window(w(2)).expect("in the model");
            assert_eq!(x.restore, b.frame, "found at {found_at}: its own frame kept");
            assert!(x.parked && acts.contains(&Action::Hide { id: w(2) }), "found at {found_at}: into its card: {acts:?}");
            assert_eq!(back.frame_left(w(2)), Some(found_at), "found at {found_at}: it waits where it was found");
            // A click on its card.
            let shown = back.switch_to(back.stage_of(w(2)).expect("staged"), &obs);
            assert!(shown.contains(&Action::SetFrame { id: w(2), frame: b.frame }), "found at {found_at}: shown at its own frame: {shown:?}");
        }
    }
}
