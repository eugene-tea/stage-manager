//! From what stands to what should stand (round switcher-rework, stage 2, 12-04).
//!
//! While ⌘Tab's switcher is up, or a press is down on a Dock item, the app it selects is the
//! one macOS is about to be asked for, and something may have to stand for it before macOS
//! picks a Desktop: a window put home (the lend) or its Desktop arranged ahead
//! ([`crate::engine::model::Model::stand_for`] says which: the **target**). Something may
//! stand already, put up for the selection before ([`Standing`]). [`step`] names the
//! difference, as acts in the order they go out ([`Act`]); the platform carries them out.
//!
//! Until this round the acts were planned one question at a time from what the selection
//! before left standing: one plan for the window put home, one for the Desktop arranged, an
//! undo moved ahead of both when an app was asked while another app's arrangement stood
//! (12-04), and the answer for a selection kept until the switcher closed. Two kinds of wrong
//! Desktop came from that shape; the second was an answer kept through the arrival of
//! another Desktop, and an arrangement made for a switcher still up taken by that arrival
//! for its own (the sweep's second-input group, `bench/sweep.rs`).
//!
//! **Three triggers** ([`Trigger`]), one step each:
//!
//! - *The selection* (told, or moved; a Dock item pressed): what stands for another app, or
//!   for this app and is not its target, is taken down; what the target names and does not
//!   stand is put up.
//! - *The base changed* (a Desktop arrived while the input is still open): the same step,
//!   on a target asked again of the Desktops as they are now. The answer for the Desktop
//!   left says nothing of this one.
//! - *The end*: on the app selected, what stands for it is kept for macOS's answer (the
//!   window for the app's activation, the Desktop for the Space change) and the rest goes;
//!   on no app (Escape, the keys lost, a press that is no click), everything goes.
//!
//! The step is pure: it reads nothing, and no act depends on another having gone out first
//! (the target is asked of the Desktops with what stands for this input left out).

use super::model::{Pid, Stand, WindowId};

/// The input still open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// ⌘Tab's switcher, up.
    Switcher,
    /// A press on a Dock item, down.
    Press,
}

impl Input {
    /// Why what stands goes when the input selects another app, or none known.
    fn moved_on(self) -> &'static str {
        match self {
            Input::Switcher => "the switcher's selection moved on",
            Input::Press => "the press is on another app",
        }
    }

    /// Why what stands goes when a Desktop arrived and the app selected needs it no more.
    fn arrived(self) -> &'static str {
        match self {
            Input::Switcher => "a Desktop arrived while the switcher shows: the app selected was asked again",
            Input::Press => "a Desktop arrived while the press is down: the app pressed was asked again",
        }
    }

    /// Why what stands for another app goes when the input ended on an app.
    fn another_app(self) -> &'static str {
        match self {
            Input::Switcher => "⌘ was let go on another app",
            Input::Press => "the click was on another app",
        }
    }

    /// Why the Desktop arranged goes when nothing told the input's end from a cancel.
    fn unheard(self) -> &'static str {
        match self {
            Input::Switcher => "the switcher closed with no key heard for its end: it may have been cancelled",
            Input::Press => "the press ended with no release heard: it may have been no click",
        }
    }
}

/// What stands for the input still open: put up for an app it selected, and what its next
/// selection or its end takes down. What an input already ended on (a window waiting for its
/// app's activation, a Desktop waiting to arrive) is not in here: nothing takes that down
/// before macOS answers, and it is read as it stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Standing {
    /// A window put home, with the app it was put home for.
    pub lent: Option<(Pid, WindowId)>,
    /// A Desktop arranged ahead, with the app and the window it was arranged for.
    pub arranged: Option<(Pid, WindowId)>,
}

/// Why the step is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// The input selects an app, or none known (the switcher's selection told or moved, a
    /// Dock item pressed).
    Selected,
    /// A Desktop arrived while the input is open: the target was asked again.
    Arrived,
    /// The input ended on the app selected (⌘ let go on it, a click on the item). `heard`:
    /// by something that cannot be a cancel (a key the monitor or a hearing key tap told, a
    /// click); a release taken from the Dock's list gone, or from the live modifiers, may be
    /// one.
    EndedOn {
        /// The end was told for one.
        heard: bool,
    },
    /// The input ended on no app, with why (Escape, the keys lost it, a press that is no
    /// click).
    EndedOff(&'static str),
}

/// One act of the platform's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// The Desktop arranged ahead goes back as it was, on a Desktop not shown.
    Undo {
        /// Why, for the log.
        why: &'static str,
    },
    /// The window put home goes back into its stage Space, unshown.
    TakeBack {
        /// The window.
        window: WindowId,
        /// Why, for the log.
        why: &'static str,
    },
    /// App `pid`'s window `window` is put home now
    /// ([`crate::platform::window_engine::WindowEngine::lend_home`]).
    Lend {
        /// The app selected.
        pid: Pid,
        /// Its stage's window to put home.
        window: WindowId,
    },
    /// The Desktop of app `pid`'s window `window` is arranged for it now
    /// ([`crate::engine::model::Model::arrange_ahead`]).
    Arrange {
        /// The app selected.
        pid: Pid,
        /// The window macOS will show.
        window: WindowId,
    },
    /// The input ended on the app the window was put home for: it stays home for that app's
    /// activation and its switch ([`crate::engine::lend_wait::LendWait`]).
    Keep {
        /// The window.
        window: WindowId,
    },
    /// The input ended on the app the Desktop was arranged for: it stands for the Space
    /// change, the window held as its focus would be.
    Stand {
        /// The window.
        window: WindowId,
    },
}

/// The acts that take what stands for `input` (`standing`) to what should stand, in the
/// order they go out. `selected`: the app the input selects now (`None`: not known);
/// `target`: what must stand for that app ([`Stand`]), asked by the caller for
/// [`Trigger::Selected`] and [`Trigger::Arrived`] (`None` with no app selected) and of the
/// Desktops with `standing` left out.
///
/// - **Selected, Arrived.** A window is to be home only for [`Stand::Home`], a Desktop
///   arranged only for [`Stand::Arrange`], each for the app selected and the window named.
///   What stands otherwise goes first (the arrangement, then the window), then what is
///   missing is put up. What stands as the target says stays untouched: nothing is taken
///   back and put home again.
/// - **EndedOn.** What stands for the app selected is kept ([`Act::Keep`], [`Act::Stand`]);
///   an arrangement whose end was not `heard` for one goes, as what stands for another app
///   does. With a `target` handed in (a press: what its click needs was asked while it was
///   down) and nothing arranged, a Desktop the target names is arranged now; ⌘'s release
///   hands in none, macOS having picked by the time it is heard.
/// - **EndedOff.** Everything goes.
pub fn step(input: Input, standing: Standing, selected: Option<Pid>, target: Option<Stand>, trigger: Trigger) -> Vec<Act> {
    let Standing { lent, arranged } = standing;
    let mut acts = Vec::new();
    match trigger {
        Trigger::Selected | Trigger::Arrived => {
            let home = match (selected, target) {
                (Some(pid), Some(Stand::Home(window))) => Some((pid, window)),
                _ => None,
            };
            let ahead = match (selected, target) {
                (Some(pid), Some(Stand::Arrange(window))) => Some((pid, window)),
                _ => None,
            };
            // Another app's: the selection moved on. This app's, and not what it needs now:
            // only a Desktop's arrival moves an app's own target.
            let why = |for_pid: Pid| if trigger == Trigger::Arrived && selected == Some(for_pid) { input.arrived() } else { input.moved_on() };
            if let Some((pid, _)) = arranged.filter(|a| Some(*a) != ahead) {
                acts.push(Act::Undo { why: why(pid) });
            }
            if let Some((pid, window)) = lent.filter(|l| Some(*l) != home) {
                acts.push(Act::TakeBack { window, why: why(pid) });
            }
            if let Some((pid, window)) = home.filter(|h| lent != Some(*h)) {
                acts.push(Act::Lend { pid, window });
            }
            if let Some((pid, window)) = ahead.filter(|a| arranged != Some(*a)) {
                acts.push(Act::Arrange { pid, window });
            }
        }
        Trigger::EndedOn { heard } => {
            match lent {
                Some((pid, window)) if selected == Some(pid) => acts.push(Act::Keep { window }),
                Some((_, window)) => acts.push(Act::TakeBack { window, why: input.another_app() }),
                None => {}
            }
            match (arranged, selected, target) {
                (Some((pid, window)), Some(on), _) if on == pid && heard => acts.push(Act::Stand { window }),
                (Some((pid, _)), Some(on), _) if on == pid => acts.push(Act::Undo { why: input.unheard() }),
                (Some(_), _, _) => acts.push(Act::Undo { why: input.another_app() }),
                (None, Some(pid), Some(Stand::Arrange(window))) if heard => acts.push(Act::Arrange { pid, window }),
                (None, _, _) => {}
            }
        }
        Trigger::EndedOff(why) => {
            if let Some((_, window)) = lent {
                acts.push(Act::TakeBack { window, why });
            }
            if arranged.is_some() {
                acts.push(Act::Undo { why });
            }
        }
    }
    acts
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOVED: &str = "the switcher's selection moved on";
    const ARRIVED: &str = "a Desktop arrived while the switcher shows: the app selected was asked again";
    const OTHER: &str = "⌘ was let go on another app";
    const UNHEARD: &str = "the switcher closed with no key heard for its end: it may have been cancelled";

    fn w(n: u32) -> WindowId {
        WindowId(n)
    }

    fn none() -> Standing {
        Standing::default()
    }

    fn lent(pid: Pid, window: u32) -> Standing {
        Standing { lent: Some((pid, w(window))), arranged: None }
    }

    fn arranged(pid: Pid, window: u32) -> Standing {
        Standing { lent: None, arranged: Some((pid, w(window))) }
    }

    fn sw(standing: Standing, selected: Option<Pid>, target: Option<Stand>, trigger: Trigger) -> Vec<Act> {
        step(Input::Switcher, standing, selected, target, trigger)
    }

    const STAY: Stand = Stand::Stay("macOS stays");

    /// The window put home: put up for the app selected, kept while it stays the target,
    /// taken back when the selection moves on, kept at ⌘'s release on its app.
    #[test]
    fn a_window_is_put_home_taken_back_and_kept() {
        use Trigger::Selected;
        let home = Some(Stand::Home(w(5)));
        assert_eq!(sw(none(), Some(40), home, Selected), vec![Act::Lend { pid: 40, window: w(5) }]);
        assert_eq!(sw(lent(40, 5), Some(40), home, Selected), vec![], "the same app still selected: kept, not taken back and put home again");
        assert_eq!(sw(lent(40, 5), Some(20), Some(STAY), Selected), vec![Act::TakeBack { window: w(5), why: MOVED }], "moved on to an app with nothing to put home");
        assert_eq!(sw(none(), Some(20), Some(STAY), Selected), vec![], "nothing lent, nothing to lend");
        assert_eq!(sw(none(), Some(20), Some(Stand::Unknown("nothing says")), Selected), vec![], "unknown: nothing done");
        assert_eq!(sw(lent(40, 5), None, None, Selected), vec![Act::TakeBack { window: w(5), why: MOVED }], "the selection unknown: back");
        assert_eq!(
            sw(lent(40, 5), Some(41), Some(Stand::Home(w(6))), Selected),
            vec![Act::TakeBack { window: w(5), why: MOVED }, Act::Lend { pid: 41, window: w(6) }],
            "one app's window back, the next one's home: one lend at a time"
        );
        assert_eq!(sw(lent(40, 5), Some(40), None, Trigger::EndedOff("the switcher was cancelled")), vec![Act::TakeBack { window: w(5), why: "the switcher was cancelled" }]);
        assert_eq!(sw(lent(40, 5), Some(40), None, Trigger::EndedOn { heard: true }), vec![Act::Keep { window: w(5) }]);
        assert_eq!(sw(lent(40, 5), Some(40), None, Trigger::EndedOn { heard: false }), vec![Act::Keep { window: w(5) }], "its activation's wait tells a cancel: kept either way");
        assert_eq!(sw(lent(40, 5), Some(20), None, Trigger::EndedOn { heard: true }), vec![Act::TakeBack { window: w(5), why: OTHER }]);
        assert_eq!(sw(lent(40, 5), None, None, Trigger::EndedOn { heard: true }), vec![Act::TakeBack { window: w(5), why: OTHER }], "the selection unknown at the release");
        assert_eq!(sw(none(), Some(40), None, Trigger::EndedOn { heard: true }), vec![], "a quick tap: nothing was lent");
    }

    /// The Desktop arranged ahead: arranged for the app selected, undone when the selection
    /// moves on, at Escape or when the keys lose the switcher, standing at ⌘'s release on
    /// its app.
    #[test]
    fn a_desktop_is_arranged_undone_and_stands() {
        use Trigger::Selected;
        let ahead = Some(Stand::Arrange(w(5)));
        assert_eq!(sw(none(), Some(40), ahead, Selected), vec![Act::Arrange { pid: 40, window: w(5) }], "at the first Tab's guess");
        assert_eq!(sw(arranged(40, 5), Some(40), ahead, Selected), vec![], "the Dock's list agrees: it stands as it is");
        assert_eq!(sw(none(), None, None, Selected), vec![], "no guess: nothing");
        assert_eq!(sw(arranged(40, 5), Some(20), Some(STAY), Selected), vec![Act::Undo { why: MOVED }], "the Dock's list names another app, or another Tab");
        assert_eq!(
            sw(arranged(40, 5), Some(41), Some(Stand::Arrange(w(41))), Selected),
            vec![Act::Undo { why: MOVED }, Act::Arrange { pid: 41, window: w(41) }],
            "two apps on other Desktops in a row: one undone, the next arranged"
        );
        assert_eq!(
            sw(arranged(40, 5), Some(40), Some(Stand::Arrange(w(7))), Selected),
            vec![Act::Undo { why: MOVED }, Act::Arrange { pid: 40, window: w(7) }],
            "the same app, another window of it: arranged for that one"
        );
        for why in ["the switcher was cancelled", "the switcher was acted on in a way the keys do not follow"] {
            assert_eq!(sw(arranged(40, 5), Some(40), None, Trigger::EndedOff(why)), vec![Act::Undo { why }]);
        }
        assert_eq!(sw(none(), Some(40), None, Trigger::EndedOff("the switcher was cancelled")), vec![], "nothing arranged, nothing to undo");
        assert_eq!(sw(arranged(40, 5), Some(40), None, Trigger::EndedOn { heard: true }), vec![Act::Stand { window: w(5) }], "⌘ let go on its app");
        assert_eq!(sw(arranged(40, 5), Some(20), None, Trigger::EndedOn { heard: true }), vec![Act::Undo { why: OTHER }]);
        assert_eq!(sw(arranged(40, 5), None, None, Trigger::EndedOn { heard: true }), vec![Act::Undo { why: OTHER }], "the selection unknown");
        // A release taken from the Dock's list gone, the key tap not hearing: Escape looks
        // the same, so it is undone and the Desktop is arranged on arrival.
        assert_eq!(sw(arranged(40, 5), Some(40), None, Trigger::EndedOn { heard: false }), vec![Act::Undo { why: UNHEARD }]);
        assert_eq!(sw(none(), Some(40), None, Trigger::EndedOn { heard: true }), vec![], "⌘'s release hands in no target: nothing is arranged at the release itself");
    }

    /// The pass-over of 12-04 as acts: the selection moved on from an app a Desktop stands
    /// arranged for to an app with a window to put home. What stands for the app before
    /// goes, then this app's window is put home; nothing in the order is a patch, the target
    /// having been asked with that arrangement left out.
    #[test]
    fn what_stands_for_the_app_before_goes_and_the_target_is_put_up() {
        assert_eq!(
            sw(arranged(41, 6), Some(40), Some(Stand::Home(w(3))), Trigger::Selected),
            vec![Act::Undo { why: MOVED }, Act::Lend { pid: 40, window: w(3) }]
        );
        assert_eq!(
            sw(lent(40, 3), Some(41), Some(Stand::Arrange(w(6))), Trigger::Selected),
            vec![Act::TakeBack { window: w(3), why: MOVED }, Act::Arrange { pid: 41, window: w(6) }]
        );
        // Both standing (a window put home and, its park refused later, a Desktop arranged
        // for the same app) and the selection gone: both go, the arrangement first.
        let both = Standing { lent: Some((40, w(3))), arranged: Some((40, w(5))) };
        assert_eq!(sw(both, Some(20), Some(STAY), Trigger::Selected), vec![Act::Undo { why: MOVED }, Act::TakeBack { window: w(3), why: MOVED }]);
        // A target never names both: with a window home, the Desktop arranged for the same
        // app goes.
        assert_eq!(sw(both, Some(40), Some(Stand::Home(w(3))), Trigger::Selected), vec![Act::Undo { why: MOVED }]);
    }

    /// The second trigger (the sweep's second-input group): the same selection, asked again
    /// once a Desktop arrived. The first pin: nothing stood (the app had a window in front
    /// on the Desktop left), and on the Desktop arrived its window waits in a card: put home
    /// now. A window put home on the Desktop left for an app shown on the one arrived goes
    /// back; one that is still the target stays.
    #[test]
    fn a_desktops_arrival_moves_what_stands_to_the_new_target() {
        use Trigger::Arrived;
        assert_eq!(sw(none(), Some(102), Some(Stand::Home(w(22))), Arrived), vec![Act::Lend { pid: 102, window: w(22) }]);
        assert_eq!(sw(lent(102, 21), Some(102), Some(STAY), Arrived), vec![Act::TakeBack { window: w(21), why: ARRIVED }]);
        assert_eq!(sw(lent(102, 21), Some(102), Some(Stand::Home(w(21))), Arrived), vec![], "asked with its own window left out: still the target, untouched");
        assert_eq!(
            sw(lent(102, 21), Some(102), Some(Stand::Home(w(22))), Arrived),
            vec![Act::TakeBack { window: w(21), why: ARRIVED }, Act::Lend { pid: 102, window: w(22) }],
            "another window of the app is the one to put home on the Desktop arrived"
        );
        assert_eq!(sw(arranged(104, 43), Some(104), Some(STAY), Arrived), vec![Act::Undo { why: ARRIVED }], "the Desktop arranged is the one that came (when its undo did not go out at the notice)");
        assert_eq!(sw(none(), Some(104), Some(Stand::Arrange(w(43))), Arrived), vec![Act::Arrange { pid: 104, window: w(43) }], "another Desktop came than the app's");
        assert_eq!(sw(lent(102, 21), None, None, Arrived), vec![Act::TakeBack { window: w(21), why: MOVED }], "no app selected: nothing stands for none");
    }

    /// A press on a Dock item is one selection, and its release a click or none.
    #[test]
    fn a_press_puts_up_what_its_click_needs_and_its_end_keeps_or_takes_it() {
        let press = |standing, target, trigger| step(Input::Press, standing, Some(40), target, trigger);
        let ahead = Some(Stand::Arrange(w(5)));
        assert_eq!(press(none(), Some(Stand::Home(w(3))), Trigger::Selected), vec![Act::Lend { pid: 40, window: w(3) }]);
        assert_eq!(press(none(), ahead, Trigger::Selected), vec![Act::Arrange { pid: 40, window: w(5) }]);
        assert_eq!(press(none(), Some(STAY), Trigger::Selected), vec![]);
        // The click: what the press arranged stands, its focus held; a window put home
        // waits for its app's activation, as it has since the press.
        assert_eq!(press(arranged(40, 5), ahead, Trigger::EndedOn { heard: true }), vec![Act::Stand { window: w(5) }], "made at the press: kept, nothing sent again");
        assert_eq!(press(lent(40, 3), Some(Stand::Home(w(3))), Trigger::EndedOn { heard: true }), vec![Act::Keep { window: w(3) }]);
        assert_eq!(
            press(none(), ahead, Trigger::EndedOn { heard: true }),
            vec![Act::Arrange { pid: 40, window: w(5) }],
            "nothing could be arranged while the press was down (another arrangement stood then): arranged at the release"
        );
        assert_eq!(press(none(), Some(STAY), Trigger::EndedOn { heard: true }), vec![]);
        // No click: a drag off the item, a held press, a modifier.
        let no_click = Trigger::EndedOff("the Dock press was no click");
        assert_eq!(press(arranged(40, 5), ahead, no_click), vec![Act::Undo { why: "the Dock press was no click" }]);
        assert_eq!(press(lent(40, 3), None, no_click), vec![Act::TakeBack { window: w(3), why: "the Dock press was no click" }]);
        assert_eq!(press(none(), ahead, no_click), vec![]);
        // A Desktop arrived with the button still down.
        assert_eq!(
            press(none(), Some(Stand::Home(w(22))), Trigger::Arrived),
            vec![Act::Lend { pid: 40, window: w(22) }],
            "the third pin: a press made as the Desktop arrives, asked once it is the one shown"
        );
        assert_eq!(
            press(lent(40, 3), Some(STAY), Trigger::Arrived),
            vec![Act::TakeBack { window: w(3), why: "a Desktop arrived while the press is down: the app pressed was asked again" }]
        );
    }

    /// Every step leaves at most what the target names: after its acts, nothing stands for
    /// another app, and on a selection nothing is taken down and put up again as it was.
    #[test]
    fn a_step_never_takes_down_what_it_puts_up_nor_leaves_another_apps() {
        let stands = [none(), lent(40, 3), arranged(40, 5), lent(41, 6), arranged(41, 7), Standing { lent: Some((40, w(3))), arranged: Some((41, w(7))) }];
        let targets = [None, Some(STAY), Some(Stand::Unknown("?")), Some(Stand::Home(w(3))), Some(Stand::Home(w(9))), Some(Stand::Arrange(w(5))), Some(Stand::Arrange(w(8)))];
        for input in [Input::Switcher, Input::Press] {
            for standing in stands {
                for selected in [None, Some(40), Some(41)] {
                    for target in targets {
                        let target = target.filter(|_| selected.is_some());
                        for trigger in [Trigger::Selected, Trigger::Arrived] {
                            let acts = step(input, standing, selected, target, trigger);
                            // Carried out.
                            let mut after = standing;
                            for act in &acts {
                                match *act {
                                    Act::Undo { .. } => assert!(after.arranged.take().is_some(), "an undo of nothing: {standing:?} {target:?}"),
                                    Act::TakeBack { window, .. } => assert_eq!(after.lent.take().map(|l| l.1), Some(window)),
                                    Act::Lend { pid, window } => assert!(after.lent.replace((pid, window)).is_none(), "a second window home: {standing:?} {target:?}"),
                                    Act::Arrange { pid, window } => assert!(after.arranged.replace((pid, window)).is_none(), "a second arrangement: {standing:?} {target:?}"),
                                    Act::Keep { .. } | Act::Stand { .. } => panic!("the input is still open"),
                                }
                            }
                            let home = match target {
                                Some(Stand::Home(window)) => selected.map(|pid| (pid, window)),
                                _ => None,
                            };
                            let ahead = match target {
                                Some(Stand::Arrange(window)) => selected.map(|pid| (pid, window)),
                                _ => None,
                            };
                            assert_eq!(after, Standing { lent: home, arranged: ahead }, "{input:?} {standing:?} {selected:?} {target:?} {trigger:?}");
                            // What stood as the target says was not touched.
                            if standing.lent.is_some() && standing.lent == home {
                                assert!(!acts.iter().any(|a| matches!(a, Act::TakeBack { .. } | Act::Lend { .. })), "{standing:?} {target:?}");
                            }
                            if standing.arranged.is_some() && standing.arranged == ahead {
                                assert!(!acts.iter().any(|a| matches!(a, Act::Undo { .. } | Act::Arrange { .. })), "{standing:?} {target:?}");
                            }
                        }
                        // An end leaves nothing for another app, and nothing at all off an app.
                        let off = step(input, standing, selected, None, Trigger::EndedOff("over"));
                        assert_eq!(off.len(), usize::from(standing.lent.is_some()) + usize::from(standing.arranged.is_some()));
                        for heard in [true, false] {
                            for act in step(input, standing, selected, None, Trigger::EndedOn { heard }) {
                                match act {
                                    Act::Keep { window } => assert_eq!(standing.lent, selected.map(|pid| (pid, window))),
                                    Act::Stand { window } => assert!(heard && standing.arranged == selected.map(|pid| (pid, window))),
                                    Act::Lend { .. } | Act::Arrange { .. } => panic!("nothing is put up at an end with no target"),
                                    Act::TakeBack { .. } | Act::Undo { .. } => {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
