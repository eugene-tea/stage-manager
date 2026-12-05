//! The reconciler at its own level (round switcher-rework, stage 2, 12-04;
//! `controller/reconcile.rs`): the second trigger, a Desktop arrived while ⌘Tab's switcher is
//! up, asked directly, and what it does to a window put home.
//!
//! Alpha has a window in a card here (11) and one in front on Desktop 2 (13); Bravo is in
//! front. Under the Spaces engine one Tab selects Alpha and puts window 11 home. Asked again
//! for Alpha, the model must still say "put window 11 home": the facts read for the app
//! leave that window out. Put home it is on screen for the window list (a sliver at the park
//! corner, or at its own frame when its park did not take), and the Spaces engine reads no
//! window as hidden by its frame: counted as a window of Alpha here, the answer was "macOS
//! stays", the window was taken back for it, and put home again at the next asking.
//!
//! And the notice's half of that trigger: a Desktop arranged for the switcher still up is
//! not confirmed by a Desktop's arrival.

use super::scenarios::{A, B, C, D1, D2, both_desktops_known};
use super::*;
use crate::engine::model::Stand;
use crate::engine::reconcile::{Act, Input, Standing, Trigger, step};
use crate::platform::dock;
use crate::platform::fake::Reads;

/// ⌘Tab from Bravo, the Tab handled: Alpha selected, the switcher up.
fn alpha_selected(edit: impl FnOnce(&mut fake::Desk)) -> Bench {
    let mut b = both_desktops_known(EngineKind::Spaces, 1.0, edit);
    b.cmd_tab(vec![B, A]);
    b.advance(40);
    assert!(b.c.switcher_is_up(), "the switcher is up:\n{}", b.story());
    b
}

/// True when the window list shows a window of Alpha on screen where the engine keeps no
/// hidden window, as the facts read for an app count it (`lent` left out).
fn alpha_shows_here(b: &mut Bench, lent: Option<u32>) -> bool {
    let display = b.desk(|d| d.screens[0].display);
    dock::visible_window_of(&windows::list_windows(), A, lent, |r| b.c.engine.is_hidden(&display, r))
}

/// Where the window list has window `id`.
fn listed_at(id: u32) -> Option<Rect> {
    windows::list_windows().iter().find(|w| w.id == id).map(|w| w.bounds)
}

/// The second trigger for the switcher, as [`Controller::desktop_settled`] gives it; what
/// stands after it, the calls it made of the platform and what it read.
fn asked_again(b: &mut Bench) -> (Option<u32>, Vec<Call>, Reads) {
    let (calls, reads) = (b.calls().len(), b.desk(|d| d.reads()));
    b.c.reconcile_switcher(&b.ob, Trigger::Arrived, false, false, clock::now());
    let made = b.calls().split_off(calls);
    (b.c.lent.map(|l| l.window.0), made, b.desk(|d| d.reads()).since(reads))
}

#[test]
fn a_window_put_home_stays_home_when_its_app_is_asked_again() {
    let mut b = alpha_selected(|_| {});
    assert_eq!(b.c.lent.map(|l| (l.window.0, l.pid, l.switcher)), Some((11, A, true)), "window 11 put home at the Tab:\n{}", b.story());
    assert_eq!(b.desktop_of(11), Some(D1), "on its Desktop for macOS");
    assert_ne!(listed_at(11), Some(frame(1)), "parked first: listed away from its own frame");
    assert!(alpha_shows_here(&mut b, None), "on screen for the window list all the same: the Spaces engine reads no window as hidden by its frame");
    assert!(!alpha_shows_here(&mut b, Some(11)), "left out, no window of Alpha shows here");
    let (lent, calls, reads) = asked_again(&mut b);
    assert_eq!(lent, Some(11), "still the window to put home:\n{}", b.story());
    assert_eq!(calls, vec![], "nothing taken back, nothing put home again");
    // One window list (two reads of the window server), and the app not asked: the first
    // question's reads, no more.
    assert_eq!((reads.lists, reads.described, reads.spaces, reads.ax), (2, 0, 0, 0), "{reads:?}");
    // And it does its work: ⌘ let go, macOS stays here and Alpha's stage comes.
    b.cmd_tab_release();
    b.advance(6000);
    assert_eq!((b.front(), b.desktop_shown(), b.front_app()), (Some(vec![11]), D1, Some(A)), "{}", b.story());
    assert_eq!(b.c.lent, None);
}

/// The case where the window list would show it: the park did not take (the window server
/// lists the park's move seconds late, past its read back), and at the first Tab the window
/// is put home all the same, at its frame.
#[test]
fn a_window_put_home_at_its_frame_stays_home_when_its_app_is_asked_again() {
    let mut b = alpha_selected(|d| d.lists_moves_ms = Some(60_000.0));
    assert_eq!(b.c.lent.map(|l| (l.window.0, l.pid, l.switcher)), Some((11, A, true)), "put home although its park did not take:\n{}", b.story());
    assert_eq!(listed_at(11), Some(frame(1)), "listed at its own frame");
    assert!(alpha_shows_here(&mut b, None), "the window list shows it on screen at its frame");
    assert!(!alpha_shows_here(&mut b, Some(11)), "left out, no window of Alpha shows here");
    let (lent, calls, _) = asked_again(&mut b);
    assert_eq!(lent, Some(11), "still the window to put home:\n{}", b.story());
    assert_eq!(calls, vec![], "nothing taken back, nothing put home again");
    // Counted, the answer was "macOS stays", and the step took the window back for it.
    let stays = Stand::Stay("the inactive app has a window on the Desktop shown: macOS activates it here");
    let standing = Standing { lent: Some((A, WindowId(11))), arranged: None };
    assert!(matches!(step(Input::Switcher, standing, Some(A), Some(stays), Trigger::Arrived)[..], [Act::TakeBack { window: WindowId(11), .. }]));
}

/// The other way: the Desktop that arrived shows a window of the app selected. The window
/// put home on the Desktop left is needed no more, and goes back.
#[test]
fn a_window_put_home_goes_back_when_the_desktop_arrived_shows_the_app() {
    let mut b = alpha_selected(|_| {});
    assert_eq!(b.c.lent.map(|l| l.window.0), Some(11));
    // The person goes to Desktop 2 with ⌘ still held (a swipe): Alpha's window 13 is in
    // front there.
    b.go_to_desktop(D2, false);
    b.advance(1500);
    assert_eq!(b.desktop_shown(), D2);
    assert!(b.c.switcher_is_up(), "⌘ still held");
    assert_eq!(b.c.lent, None, "taken back once Desktop 2 was recognized:\n{}", b.story());
    assert_eq!(b.desktop_of(11), None, "window 11 waits in its stage's Space again");
    b.cmd_tab_release();
    b.advance(6000);
    assert_eq!((b.front(), b.desktop_shown(), b.front_app()), (Some(vec![13]), D2, Some(A)), "{}", b.story());
}

/// The Space change's notice with the switcher up ([`Controller::open_ahead_goes`]):
/// Charlie's only window (14) waits in a card of Desktop 2; one Tab selects Charlie, and
/// Desktop 2 is arranged for it while the switcher shows. With ⌘ still held the person goes
/// to Desktop 2 themselves. That arrival is not ⌘'s release on Charlie: Desktop 2 comes as
/// they left it, Bravo's stage in front, Charlie's window neither shown nor focused, and
/// Escape then changes nothing. (Confirmed by the arrival, as any arrangement was until this
/// round, Charlie's stage was in front and Charlie active with ⌘ still held; the sweep's
/// second pin had the same from a ⌘Tab let go just before.)
///
/// Under the Corner engine. Under the Spaces engine the arrangement leaves Charlie's window
/// the only one macOS counts on Desktop 2, and macOS itself activates Charlie as it slides
/// there (the arriving Desktop's front app): the arrangement is undone at the notice all the
/// same, and that activation then brings Charlie's stage, as any activation would.
#[test]
fn a_desktop_arranged_for_the_switcher_still_up_is_not_confirmed_by_an_arrival() {
    let mut b = ahead::charlie_used_before(EngineKind::Corner, 1.0, |_| {});
    let there = b.space_of(14).expect("Desktop 2");
    b.cmd_tab(vec![B, C, A]);
    b.advance(40);
    assert_eq!(b.front_in(there), Some(vec![14]), "Desktop 2 arranged for Charlie while the switcher shows:\n{}", b.story());
    b.go_to_desktop(D2, false);
    b.advance(1500);
    assert!(b.c.switcher_is_up(), "⌘ still held");
    let seen = (b.desktop_shown(), b.front(), b.on_screen().into_iter().collect::<Vec<_>>(), b.c.ahead_space());
    assert_eq!(seen, (D2, Some(vec![15]), vec![15], None), "Desktop 2 as it was left, nothing arranged for the switcher on the Desktop shown:\n{}", b.story());
    assert_ne!(b.front_app(), Some(C), "Charlie is not made the app in front by an arrival");
    b.cmd_tab_escape(300);
    b.advance(6000);
    let after = (b.desktop_shown(), b.front(), b.on_screen().into_iter().collect::<Vec<_>>());
    assert_eq!(after, (D2, Some(vec![15]), vec![15]), "Escape changes nothing:\n{}", b.story());
    assert_eq!((b.c.ahead_space(), b.c.lent, b.c.switcher_is_up()), (None, None, false), "nothing left standing");
}
