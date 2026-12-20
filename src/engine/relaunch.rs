//! An app opened again within two minutes of its quit whose windows lived on two Desktops
//! (round relaunch-desktop; the finding, 12-09: a browser with a window in a stage on each of
//! two Desktops, quit and opened again from the first, had both windows opened there by
//! macOS, and the second one's stage was made again where the app opened).
//!
//! **The rule: as if the app had not quit.** Each window goes back into the stage it was in,
//! on the Desktop that stage is on ([`crate::engine::model::Model::rejoin`]); the window
//! engine takes it there (`platform/controller/relaunch.rs`), under an engine that can
//! (`WindowEngine::crosses_desktops`). What is here is what follows from it, and reads
//! nothing:
//!
//! - **The launch's activation** ([`judge`]): an activation like any other, judged once the
//!   app's windows are back where they were ([`Pending`]). It answers as the one question of
//!   an activation does for a running app (`Model::stand_for`): a window of it in a stage of a
//!   Desktop shown, and that stage is in front, nothing more; none here, and macOS is taken to
//!   the Desktop of the window the app made key (else the key window of its most recent stage
//!   elsewhere, the entries' own recency and key), under macOS's own setting "When switching
//!   to an application, switch to a Space with open windows for the application"; that
//!   setting off, the user stays and nothing here changes.
//! - **The app's own focus at its launch** ([`Judged::own_focus`]): an app makes the window
//!   it opened last its key one and says so. For a window just taken to a hidden stage of
//!   another Desktop that notice is the launch's, no wish to go there: for a moment after
//!   the judgement it arranges nothing by itself (an app's own focus on its window of another
//!   Desktop otherwise takes macOS there, [`crate::engine::focus_elsewhere::hidden_focus`]).

use std::time::{Duration, Instant};

use super::model::{Pid, WindowId};

/// How long the launch's activation waits for a window of the app still expected on a Desktop
/// shown (an entry of the app's quit not taken yet) before it is judged without it: an app
/// reopening two windows opens them a moment apart, and going to the other Desktop for the
/// first would leave the second to open there. With no window here it also waits so for
/// the app to be the one in front (its first window may be placed before macOS tells its
/// activation). A cap: the judgement comes with the window, or with the activation.
pub const SETTLE: Duration = Duration::from_secs(1);

/// How long after the launch was judged a focus notice of the app for a window taken to
/// another Desktop still counts as the launch's own ([`Judged::own_focus`]): an app says its
/// key window within a frame or two of opening it, later on a busy Mac. A click or key press
/// ends it at once.
pub const OWN_FOCUS: Duration = Duration::from_secs(3);

/// What is known of an app opened again when its launch's activation is judged ([`judge`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Launch {
    /// macOS's "When switching to an application, switch to a Space with open windows for the
    /// application" (`NativeSettings::switch_to_app_space`).
    pub switches_spaces: bool,
    /// A window of the app is in a stage of a Desktop shown (or on every Desktop).
    pub here: bool,
    /// The window the app made key (its own word, asked now), when that window is on a
    /// Desktop not shown.
    pub key: Option<WindowId>,
    /// The key window of the app's most recent stage on a Desktop not shown, by the stages'
    /// own recency and key (what the entries of its quit kept): where the app does not say.
    pub recent: Option<WindowId>,
}

/// What the launch's activation does ([`judge`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// A window of the app is in a stage of the Desktop shown: that stage is in front (its
    /// window's placement brought it), nothing more.
    Here,
    /// None is here: macOS is taken to this window's Desktop, its stage in front there.
    Goes(WindowId),
    /// The user stays and nothing here changes, for this reason.
    Stays(&'static str),
}

/// The launch's activation, judged (module docs). The one place that decides whether an app
/// opened again takes the user to another Desktop: to make the user always stay, answer
/// [`Verdict::Stays`] for every launch with no window here.
pub fn judge(l: Launch) -> Verdict {
    if l.here {
        return Verdict::Here;
    }
    let Some(window) = l.key.or(l.recent) else {
        return Verdict::Stays("no window of it is known on another Desktop");
    };
    if !l.switches_spaces {
        return Verdict::Stays("\"switch to a Space with open windows for the application\" is off");
    }
    Verdict::Goes(window)
}

/// An app opened again with a window taken to another Desktop, its launch's activation not
/// judged yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pending {
    /// The app's new process.
    pub pid: Pid,
    /// When its first window was taken to another Desktop.
    pub since: Instant,
}

impl Pending {
    /// True when the launch is judged at `now`: nothing of it is awaited any more
    /// (`awaited`: a window of the app expected on a Desktop shown, an entry of its quit
    /// there not taken yet; or, with no window of it here, its activation not told yet), or
    /// [`SETTLE`] is over.
    pub fn due(&self, awaited: bool, now: Instant) -> bool {
        use super::margin::{End, wait};
        let waited = now.saturating_duration_since(self.since);
        if !awaited {
            wait("relaunch::SETTLE", waited, SETTLE, End::Met);
            return true;
        }
        if waited >= SETTLE {
            wait("relaunch::SETTLE", waited, SETTLE, End::Cap);
            return true;
        }
        false
    }
}

/// A launch judged: the app, when, and the windows taken to another Desktop for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    /// The app's new process.
    pub pid: Pid,
    /// When it was judged.
    pub at: Instant,
    /// The windows taken to another Desktop.
    pub windows: Vec<WindowId>,
}

impl Judged {
    /// True when a focus notice of app `pid` for `window` at `now` is the launch's own (the
    /// app saying which window it opened last): one of the windows taken to another Desktop,
    /// within [`OWN_FOCUS`] of the judgement, no click or key press since (`since_press`:
    /// since the last one).
    pub fn own_focus(&self, pid: Pid, window: WindowId, since_press: Duration, now: Instant) -> bool {
        let age = now.saturating_duration_since(self.at);
        pid == self.pid && self.windows.contains(&window) && age < OWN_FOCUS && since_press >= age
    }

    /// True when an activation of app `pid` at `now` is still the launch's, judged already
    /// (as [`Self::own_focus`], for any of its windows).
    pub fn own_activation(&self, pid: Pid, since_press: Duration, now: Instant) -> bool {
        let age = now.saturating_duration_since(self.at);
        pid == self.pid && age < OWN_FOCUS && since_press >= age
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: WindowId = WindowId(22);
    const V: WindowId = WindowId(24);

    fn launch() -> Launch {
        Launch { switches_spaces: true, here: false, key: None, recent: None }
    }

    #[test]
    fn a_window_here_keeps_the_user_here_whatever_the_key_window() {
        // As an activation of a running app with a window on the Desktop shown: macOS
        // activates it here, also when its key window is on another Desktop.
        assert_eq!(judge(Launch { here: true, ..launch() }), Verdict::Here);
        assert_eq!(judge(Launch { here: true, key: Some(W), recent: Some(W), ..launch() }), Verdict::Here);
        assert_eq!(judge(Launch { here: true, key: Some(W), switches_spaces: false, ..launch() }), Verdict::Here);
    }

    #[test]
    fn with_none_here_macos_goes_to_the_key_windows_desktop_under_its_own_setting() {
        assert_eq!(judge(Launch { key: Some(W), recent: Some(V), ..launch() }), Verdict::Goes(W), "the app's own word first");
        assert_eq!(judge(Launch { recent: Some(V), ..launch() }), Verdict::Goes(V), "the app did not say: its most recent stage's key");
        assert!(matches!(judge(Launch { key: Some(W), switches_spaces: false, ..launch() }), Verdict::Stays(_)), "the setting off: the user stays");
        assert!(matches!(judge(launch()), Verdict::Stays(_)), "nothing known elsewhere");
    }

    #[test]
    fn the_judgement_waits_for_a_window_expected_here_up_to_its_cap() {
        let t0 = Instant::now();
        let p = Pending { pid: 7, since: t0 };
        assert!(p.due(false, t0), "none expected here: judged with the window");
        assert!(!p.due(true, t0 + Duration::from_millis(400)), "one expected here: waited for");
        assert!(p.due(false, t0 + Duration::from_millis(400)), "it came (or its entry went)");
        assert!(p.due(true, t0 + SETTLE), "never past the cap");
    }

    #[test]
    fn the_apps_focus_on_a_window_taken_away_is_the_launchs_for_a_moment() {
        let t0 = Instant::now();
        let j = Judged { pid: 7, at: t0, windows: vec![W] };
        let quiet = Duration::from_secs(60);
        assert!(j.own_focus(7, W, quiet, t0 + Duration::from_millis(80)));
        assert!(!j.own_focus(7, V, quiet, t0 + Duration::from_millis(80)), "another window of the app");
        assert!(!j.own_focus(8, W, quiet, t0 + Duration::from_millis(80)), "another app");
        assert!(!j.own_focus(7, W, quiet, t0 + OWN_FOCUS), "later: the app's own wish");
        assert!(!j.own_focus(7, W, Duration::from_millis(50), t0 + Duration::from_millis(500)), "a click or key since: the user's");
        assert!(j.own_activation(7, quiet, t0 + Duration::from_millis(80)));
        assert!(!j.own_activation(7, Duration::from_millis(50), t0 + Duration::from_millis(500)));
    }
}
