//! Stage Manager's own part of updating itself. The update itself (the check of GitHub's
//! newest release, the download of its disk image, the proof that the app inside is the same
//! developer's, notarized and newer, and the swap by a helper that puts the old app back on
//! any failure) is the crate `mac_app_updater`: Stage Manager's update code, made into a crate
//! that other apps use too. What stays here:
//!
//! - **Who the app is** to that crate ([`APP`]). Every name an update writes or reads is made
//!   of it, and each one crosses a version boundary: an installed release updates itself with
//!   its own updater and helper, which find the working folder beside the app, the release's
//!   disk image and the new version's `ctl ping` answer by these names. The tests below hold
//!   each one to its literal value.
//! - **[`identify`]**, which `main` calls first, before anything else runs: the app, the update
//!   helper, `ctl`, `preview` and every other subcommand reach the crate with the identity
//!   set (the crate panics without it). The unit tests get it before the first test runs.
//! - **When** a ready update installs: never mid-drag or mid-transition, an automatic one only
//!   once the user is away ([`wait_reason`]), and at the user's own Quit ([`quit_installs`]).
//! - The info page's address ([`PAGES_URL`]).
//!
//! The words of the update alerts are `crate::update_words`: the crate gives values only.

#[cfg(target_os = "macos")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::time::Duration;

#[cfg(target_os = "macos")]
use mac_app_updater::{App, Running};

#[cfg(target_os = "macos")]
use crate::platform::{ctl, paths};

/// The app's info page (GitHub Pages).
pub const PAGES_URL: &str = "https://eugene-tea.github.io/stage-manager/";

/// Who the app is to `mac_app_updater`: its bundle `Stage Manager.app`, the working folder
/// `.Stage Manager update` beside it, the repository's URLs, the release's
/// `Stage-Manager.dmg`, the `stage-manager-update.` temporary folders, the user agent
/// `Stage-Manager/<version>` and the `STAGE_MANAGER_*` variables a reopened app keeps.
#[cfg(target_os = "macos")]
pub static APP: App = App {
    name: "Stage Manager",
    repo: "eugene-tea/stage-manager",
    disk_image: "Stage-Manager.dmg",
    executable: "stage-manager",
    version: env!("CARGO_PKG_VERSION"),
    env_prefix: "STAGE_MANAGER_",
    state_dir,
    running,
};

/// Tells `mac_app_updater` which app this process is. `main` calls it first, so nothing in
/// the process reaches the crate before it.
#[cfg(target_os = "macos")]
pub fn identify() {
    #[cfg(feature = "update-test")]
    let app = identity(std::env::var(TEST_CURRENT_ENV).ok().as_deref());
    #[cfg(not(feature = "update-test"))]
    let app = &APP;
    mac_app_updater::set_app(app);
}

/// Test builds only: the version the app takes itself to be for updates, in place of its
/// own (X.Y.Z): the one a release must be newer than, in the check and in the proof of the
/// downloaded app. Set low, the newest release on GitHub is newer than this build
/// (`scripts/test-update-release.sh`); the bundle's version and `ping`'s stay the build's.
#[cfg(all(target_os = "macos", feature = "update-test"))]
pub const TEST_CURRENT_ENV: &str = "STAGE_MANAGER_UPDATE_CURRENT";

/// Test builds only: [`APP`], or with a version in `current` ([`TEST_CURRENT_ENV`]'s value)
/// a copy of it that differs in its version alone, kept for the life of the process. A value
/// that is not a version is ignored.
#[cfg(all(target_os = "macos", feature = "update-test"))]
fn identity(current: Option<&str>) -> &'static App {
    let Some(version) = current.map(str::trim).filter(|v| mac_app_updater::release::Version::parse(v).is_some()) else {
        return &APP;
    };
    let version: &'static str = Box::leak(version.to_owned().into_boxed_str());
    Box::leak(Box::new(App { version, ..APP }))
}

/// The folder the helper leaves its note in when an update did not go in
/// (`update-result.txt`): the one of the app's own memory, `app-state.json`.
#[cfg(target_os = "macos")]
fn state_dir() -> PathBuf {
    paths::app_state_file().parent().map_or_else(PathBuf::new, Path::to_path_buf)
}

/// Test builds only: set and not empty, [`running`] answers nothing, as if the new version
/// never came up: the helper stops it after its wait and puts the old version back
/// (`scripts/test-update-quit.sh`, step 5).
#[cfg(all(target_os = "macos", feature = "update-test"))]
pub const TEST_NO_ANSWER_ENV: &str = "STAGE_MANAGER_UPDATE_NO_ANSWER";

/// The app that answers on the ctl socket now: its pid and version, from `ping`. The helper
/// asks it after it opened the new version.
#[cfg(target_os = "macos")]
fn running(timeout: Duration) -> Option<Running> {
    #[cfg(feature = "update-test")]
    if std::env::var_os(TEST_NO_ANSWER_ENV).is_some_and(|v| !v.is_empty()) {
        return None;
    }
    ping_answer(&ctl::request("ping", timeout).ok()?)
}

/// `ping`'s answer as the helper reads it: a pid and a version, or nothing.
#[cfg(target_os = "macos")]
fn ping_answer(reply: &str) -> Option<Running> {
    let v: serde_json::Value = serde_json::from_str(reply).ok()?;
    let pid = v["pid"].as_u64().map(|p| p as u32)?;
    let version = v["version"].as_str()?.to_string();
    Some(Running { pid, version })
}

/// The unit tests' identity, set before the first test runs (a constructor of the test
/// binary), as `main` sets the app's first: a test that reaches the crate (an alert's text, a
/// release's parsing) never runs without it.
#[cfg(all(test, target_os = "macos"))]
#[used]
// SAFETY: the section holds pointers to functions dyld calls before `main`, with no
// arguments; this one only sets a `OnceLock` and cannot panic.
#[unsafe(link_section = "__DATA,__mod_init_func")]
static IDENTIFY_FOR_TESTS: extern "C" fn() = {
    extern "C" fn identify_for_tests() {
        identify();
    }
    identify_for_tests
};

// ---------------------------------------------------------------------------------------
// When


/// An automatic install waits until nothing came from the keyboard, mouse or trackpad for
/// this long (the user is away; the windows coming back and the relaunch are not in their way).
pub const AUTO_IDLE_SECS: f64 = 120.0;

/// What the moment looks like when an install is ready.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    /// A mouse button is down (a window or card drag may be under way).
    pub buttons_down: bool,
    /// The strip is mid-transition or a card is dragged.
    pub strip_busy: bool,
    /// The screen is locked (or the login session is not on the console): Accessibility
    /// cannot move a window then (`-25202`), so the quit could not bring parked ones back.
    pub locked: bool,
    /// The main display sleeps.
    pub asleep: bool,
    /// Some process keeps the display awake ([`keeps_display_awake`]): a film plays or a
    /// call is on, and nobody touches the keyboard.
    pub kept_awake: bool,
    /// Seconds since the last input event, counted from the last lock, display sleep or
    /// moment the display was kept awake at most ([`idle_after_rest`]).
    pub idle_secs: f64,
}

/// The power assertions that keep the display from sleeping while nobody types: what a video
/// player, a call or a presentation holds (the current name and the older one some apps
/// still ask by).
pub const DISPLAY_AWAKE_ASSERTIONS: [&str; 2] = ["PreventUserIdleDisplaySleep", "NoDisplaySleepAssertion"];

/// Whether the power assertion `name`, held `count` times across all processes, keeps the
/// display awake: someone is watching the screen, however long since the last input.
pub fn keeps_display_awake(name: &str, count: i64) -> bool {
    count > 0 && DISPLAY_AWAKE_ASSERTIONS.contains(&name)
}

/// Why a ready install does not go now ([`wait_reason`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// A mouse button is down, or the strip is mid-transition.
    Busy,
    /// The screen is locked (an automatic install only).
    Locked,
    /// The display sleeps (an automatic install only).
    Asleep,
    /// Something keeps the display awake: a film or a call (an automatic install only).
    Watching,
    /// The user has not been away [`AUTO_IDLE_SECS`] (an automatic install only).
    NotAway,
}

impl Wait {
    /// Its words for the log.
    pub fn name(self) -> &'static str {
        match self {
            Wait::Busy => "a drag or a transition is under way",
            Wait::Locked => "the screen is locked",
            Wait::Asleep => "the display sleeps",
            Wait::Watching => "something keeps the display awake (a film or a call)",
            Wait::NotAway => "the user is not away",
        }
    }

    /// The screen is locked, the display sleeps or is kept awake: logged once per ready
    /// update, and the idle time counts from the end of it.
    pub fn is_rest(self) -> bool {
        matches!(self, Wait::Locked | Wait::Asleep | Wait::Watching)
    }
}

/// Why a ready install may not quit the app now, if it may not: never mid-drag or
/// mid-transition; an automatic one (not asked for by a click) never while the screen is
/// locked or the display sleeps (a quit then cannot bring the parked windows back), never
/// while something keeps the display awake (a film or a call: no input, and yet someone is
/// there), and only once the user has been away [`AUTO_IDLE_SECS`].
pub fn wait_reason(asked: bool, m: Moment) -> Option<Wait> {
    if m.buttons_down || m.strip_busy {
        Some(Wait::Busy)
    } else if asked {
        None
    } else if m.locked {
        Some(Wait::Locked)
    } else if m.asleep {
        Some(Wait::Asleep)
    } else if m.kept_awake {
        Some(Wait::Watching)
    } else if m.idle_secs < AUTO_IDLE_SECS {
        Some(Wait::NotAway)
    } else {
        None
    }
}

#[cfg(test)]
/// Whether a ready install may quit the app now ([`wait_reason`] gives none).
pub fn may_install_now(asked: bool, m: Moment) -> bool {
    wait_reason(asked, m).is_none()
}

/// The idle time an automatic install reads: the seconds since the last input event
/// (`input_idle`), but never more than the seconds since the screen was last seen locked, the
/// display asleep or kept awake (`since_rest`). The input clock may still count from before
/// the lock, and the user who just unlocked is back at the desk; one whose film or call just
/// ended is still there.
pub fn idle_after_rest(input_idle: f64, since_rest: Option<f64>) -> f64 {
    since_rest.map_or(input_idle, |r| input_idle.min(r.max(0.0)))
}

/// What a quit looks like when it may install a ready update ([`quit_installs`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuitFacts {
    /// The user chose Quit: the menu bar menu's item, or ⌘Q in Settings and About.
    pub user_quit: bool,
    /// Every window came back (the clean-exit marker is written; the guardian has no work).
    pub clean: bool,
    /// A logout, restart or shutdown: the system's quit said so, or the quit came during the
    /// logout's head start.
    pub for_logout: bool,
    /// Apple's Stage Manager is on (the app stands down).
    pub apple_on: bool,
    /// An installer helper is armed already: the quit was made for an install.
    pub helper_armed: bool,
}

/// Whether a quit installs the ready update (the owner's go 11-09): only the user's own, clean Quit;
/// never at a logout, restart or shutdown, while Apple's Stage Manager is on, after windows
/// were left for the guardian, or on a quit already made for an install (whose helper
/// reopens the app). Such an install does not reopen the app
/// ([`HelperArgs::relaunch`](mac_app_updater::install::HelperArgs::relaunch)).
pub fn quit_installs(f: QuitFacts) -> bool {
    f.user_quit && f.clean && !f.for_logout && !f.apple_on && !f.helper_armed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_mid_drag_or_mid_transition_and_automatic_only_when_away() {
        let calm = Moment { buttons_down: false, strip_busy: false, locked: false, asleep: false, kept_awake: false, idle_secs: 0.5 };
        assert!(may_install_now(true, calm), "a click on Install and Relaunch goes at once");
        assert!(!may_install_now(false, calm), "an automatic install waits for the user to be away");
        assert_eq!(wait_reason(false, calm), Some(Wait::NotAway));
        let away = Moment { idle_secs: AUTO_IDLE_SECS, ..calm };
        assert!(may_install_now(false, away));
        for asked in [true, false] {
            assert!(!may_install_now(asked, Moment { buttons_down: true, ..away }), "never mid-drag");
            assert!(!may_install_now(asked, Moment { strip_busy: true, ..away }), "never mid-transition");
        }
    }

    #[test]
    fn an_automatic_install_never_goes_while_the_screen_is_locked_or_the_display_sleeps() {
        // The owner's log, 10-30: locked at 08:31, 38 min idle at 08:59, the install quit and every
        // parked window failed to come back (AX -25202) until the unlock.
        let away = Moment { buttons_down: false, strip_busy: false, locked: false, asleep: false, kept_awake: false, idle_secs: 2294.0 };
        assert_eq!(wait_reason(false, Moment { locked: true, ..away }), Some(Wait::Locked));
        assert_eq!(wait_reason(false, Moment { asleep: true, ..away }), Some(Wait::Asleep));
        assert_eq!(wait_reason(false, Moment { locked: true, asleep: true, ..away }), Some(Wait::Locked));
        assert!(Wait::Locked.is_rest() && Wait::Asleep.is_rest() && !Wait::NotAway.is_rest() && !Wait::Busy.is_rest());
        // A click-asked install is unchanged.
        assert!(may_install_now(true, Moment { locked: true, asleep: true, idle_secs: 0.0, ..away }));
        assert!(may_install_now(false, away));
    }

    #[test]
    fn an_automatic_install_waits_while_something_keeps_the_display_awake() {
        // A film or a call: no input for half an hour, the screen unlocked and awake.
        let watching = Moment { buttons_down: false, strip_busy: false, locked: false, asleep: false, kept_awake: true, idle_secs: 1800.0 };
        assert_eq!(wait_reason(false, watching), Some(Wait::Watching));
        assert!(Wait::Watching.is_rest(), "logged once, and the idle time counts from its end");
        assert!(may_install_now(true, watching), "a click-asked install is unchanged");
        // It ended 5 s ago: still at the desk; two minutes later, away.
        let ended = Moment { kept_awake: false, idle_secs: idle_after_rest(1805.0, Some(5.0)), ..watching };
        assert_eq!(wait_reason(false, ended), Some(Wait::NotAway));
        assert!(may_install_now(false, Moment { idle_secs: idle_after_rest(1800.0 + AUTO_IDLE_SECS, Some(AUTO_IDLE_SECS)), ..ended }));
        // Which assertions count: the display's, held at least once; never the system's
        // (music playing, a backup running).
        assert!(keeps_display_awake("PreventUserIdleDisplaySleep", 1));
        assert!(keeps_display_awake("NoDisplaySleepAssertion", 2));
        assert!(!keeps_display_awake("PreventUserIdleDisplaySleep", 0));
        assert!(!keeps_display_awake("PreventUserIdleSystemSleep", 3));
    }

    #[test]
    fn after_an_unlock_the_idle_time_counts_from_the_unlock() {
        assert_eq!(idle_after_rest(2294.0, None), 2294.0, "never locked: the input clock");
        assert_eq!(idle_after_rest(2294.0, Some(3.0)), 3.0, "unlocked 3 s ago: back at the desk");
        assert_eq!(idle_after_rest(10.0, Some(600.0)), 10.0, "input since the unlock counts");
        assert_eq!(idle_after_rest(2294.0, Some(-1.0)), 0.0);
        let back = Moment { buttons_down: false, strip_busy: false, locked: false, asleep: false, kept_awake: false, idle_secs: idle_after_rest(2294.0, Some(5.0)) };
        assert_eq!(wait_reason(false, back), Some(Wait::NotAway));
        let later = Moment { idle_secs: idle_after_rest(2294.0 + AUTO_IDLE_SECS, Some(AUTO_IDLE_SECS)), ..back };
        assert!(may_install_now(false, later), "away {AUTO_IDLE_SECS} s after the unlock: it goes");
    }

    /// The owner's go 11-09: only the user's own clean Quit installs a ready update.
    #[test]
    fn only_the_users_own_quit_installs() {
        let user = QuitFacts { user_quit: true, clean: true, for_logout: false, apple_on: false, helper_armed: false };
        assert!(quit_installs(user), "Quit in the menu, or ⌘Q in Settings and About");
        assert!(!quit_installs(QuitFacts { user_quit: false, ..user }), "the system's quit, ctl quit, a signal");
        assert!(!quit_installs(QuitFacts { for_logout: true, ..user }), "a logout, restart or shutdown");
        assert!(!quit_installs(QuitFacts { for_logout: true, user_quit: false, ..user }));
        assert!(!quit_installs(QuitFacts { apple_on: true, ..user }), "the stand-down");
        assert!(!quit_installs(QuitFacts { helper_armed: true, ..user }), "a quit already made for an install");
        assert!(!quit_installs(QuitFacts { clean: false, ..user }), "windows left for the guardian");
    }
}

/// Stage Manager's side of the update crate: the identity is set before anything reaches the
/// crate, the names that cross a version boundary are this app's (the crate's own tests use
/// an example app, so nothing there holds them), the words on screen are unchanged, and the
/// files the release and the exit path are made of keep their order.
#[cfg(all(test, target_os = "macos"))]
mod crate_tests {
    use super::*;
    use mac_app_updater::install::{self, HelperArgs, Refusal, Rejection};
    use mac_app_updater::release::{self, Version};
    use mac_app_updater::updater::{self, Cause, Failure, Left, Note, Refused};
    use objc2_foundation::{NSString, NSURL};

    use crate::update_words;

    /// A release of this repository as GitHub's `releases/latest` lists it.
    const JSON: &str = r###"{
        "tag_name": "v1.2.0",
        "html_url": "https://github.com/eugene-tea/stage-manager/releases/tag/v1.2.0",
        "draft": false,
        "prerelease": false,
        "body": "## What's new\n\n- **Faster** strip\n- See [the guide](https://example.com/guide)\n",
        "assets": [
            {"name": "Other.dmg", "browser_download_url": "https://github.com/eugene-tea/stage-manager/releases/download/v1.2.0/Other.dmg"},
            {"name": "Stage-Manager.dmg", "size": 7340032, "browser_download_url": "https://github.com/eugene-tea/stage-manager/releases/download/v1.2.0/Stage-Manager.dmg"}
        ]
    }"###;

    fn v(s: &str) -> Version {
        Version::parse(s).expect("version")
    }

    /// `main` says who the app is before anything else it does: every subcommand, the app
    /// and the update helper come after it.
    #[test]
    fn main_says_who_the_app_is_before_anything_else() {
        let main = include_str!("main.rs");
        let body = main.find("fn main() -> ExitCode {").map(|at| &main[at..]).expect("fn main");
        let first: Vec<&str> = body.lines().skip(1).map(str::trim).filter(|l| !l.is_empty()).take(2).collect();
        assert_eq!(first, ["#[cfg(target_os = \"macos\")]", "stage_manager::self_update::identify();"]);
    }

    /// Nothing in the tests calls [`identify`]: the test binary's constructor set the
    /// identity before the first test. Without it this test, and every test that reaches the
    /// crate, panics.
    #[test]
    fn the_unit_tests_have_the_identity_before_the_first_one_runs() {
        assert!(std::ptr::eq(mac_app_updater::app(), &APP));
        assert_eq!(release::current().to_string(), env!("CARGO_PKG_VERSION"), "the app's version, not the crate's");
    }

    /// Every name an older or a newer version reads, as it was before the crate (the
    /// literals of 1.10.2): the bundle an update replaces, its working folder and what is in
    /// it, the URLs, the release's disk image, the helper's flag, its words and their order,
    /// the environment a reopened app keeps, the request's user agent and the note's file.
    /// What is new in the note (JSON now, and a 1.10.2 helper's sentence still read) is
    /// [`the_helpers_note_is_json_now_and_a_sentence_still_reads`].
    #[test]
    fn every_name_an_update_shares_across_versions_is_unchanged() {
        assert_eq!(mac_app_updater::bundle_name(), "Stage Manager.app");
        assert_eq!(mac_app_updater::work_dir(), ".Stage Manager update");
        assert_eq!(mac_app_updater::repo_url(), "https://github.com/eugene-tea/stage-manager");
        assert_eq!(mac_app_updater::latest_url(), "https://api.github.com/repos/eugene-tea/stage-manager/releases/latest");
        assert_eq!(mac_app_updater::releases_url(), "https://github.com/eugene-tea/stage-manager/releases");
        assert_eq!(mac_app_updater::asset_prefix(), "https://github.com/eugene-tea/stage-manager/releases/download/");
        assert_eq!(mac_app_updater::app().disk_image, "Stage-Manager.dmg");
        assert_eq!(mac_app_updater::HELPER_FLAG, "--update-helper");
        assert_eq!((install::ASIDE_NAME, install::KEEP_MARK), ("old.app", "kept.txt"));
        assert_eq!((install::RELAUNCH_WORD, install::NO_RELAUNCH_WORD), ("relaunch", "no-relaunch"));

        // The release's own disk image is the one chosen.
        let r = release::parse_release(JSON).expect("parses");
        assert_eq!(r.dmg.as_deref(), Some("https://github.com/eugene-tea/stage-manager/releases/download/v1.2.0/Stage-Manager.dmg"));
        assert_eq!(r.page, "https://github.com/eugene-tea/stage-manager/releases/tag/v1.2.0");

        // Where the copy is staged, and the helper's words in their order.
        let target = Path::new("/Applications/Stage Manager.app");
        assert_eq!(install::install_target(target, true), Ok(target.to_path_buf()));
        assert_eq!(install::install_target(Path::new("/Applications/Stage Manager 2.app"), true), Err(Refusal::NotABundle));
        let (work, staged) = install::staging_paths(target).expect("paths");
        assert_eq!(work, Path::new("/Applications/.Stage Manager update"));
        assert_eq!(staged, Path::new("/Applications/.Stage Manager update/Stage Manager.app"));
        let words = ["4242", "/Applications/Stage Manager.app", "/Applications/.Stage Manager update/Stage Manager.app", "1.11.0", "identifier \"x\"", "relaunch"];
        let args = HelperArgs::parse(&words.map(String::from)).expect("the helper reads them");
        assert_eq!((args.pid, args.target.as_path(), args.staged.as_path(), args.version.as_str()), (4242, target, staged.as_path(), "1.11.0"));
        assert_eq!((args.requirement.as_str(), args.relaunch), ("identifier \"x\"", true));
        assert_eq!(args.to_args(), words);
        assert_eq!(HelperArgs { relaunch: false, ..args }.to_args()[5], "no-relaunch");

        // A reopened app keeps the app's own variables and RUST_LOG, nothing else.
        let vars = [("STAGE_MANAGER_ONLY", "dev.fixture"), ("HOME", "/Users/me"), ("RUST_LOG", "debug"), ("STAGE_MANAGER_HOME", "/tmp/h"), ("PATH", "/bin")]
            .map(|(k, v)| (k.to_string(), v.to_string()));
        assert_eq!(install::relaunch_env(vars), ["RUST_LOG=debug", "STAGE_MANAGER_HOME=/tmp/h", "STAGE_MANAGER_ONLY=dev.fixture"]);

        // What the check and the download call themselves.
        let url = NSURL::URLWithString(&NSString::from_str(mac_app_updater::latest_url())).expect("url");
        let request = mac_app_updater::check::request(&url, "application/vnd.github+json", 20.0);
        let agent = request.valueForHTTPHeaderField(&NSString::from_str("User-Agent")).map(|s| s.to_string());
        assert_eq!(agent.as_deref(), Some(concat!("Stage-Manager/", env!("CARGO_PKG_VERSION"))));

        // The helper's note stays beside the app's memory.
        assert_eq!((APP.state_dir)().join("update-result.txt"), paths::app_state_file().with_file_name("update-result.txt"));
    }

    /// The variables a test build reads (`scripts/test-update-quit.sh` and
    /// `scripts/test-update-release.sh` set them).
    #[cfg(feature = "update-test")]
    #[test]
    fn a_test_build_reads_the_same_variables() {
        assert_eq!(mac_app_updater::check::test_version_env(), "STAGE_MANAGER_UPDATE_VERSION");
        assert_eq!(mac_app_updater::updater::test_dmg_env(), "STAGE_MANAGER_UPDATE_DMG");
        assert_eq!(TEST_NO_ANSWER_ENV, "STAGE_MANAGER_UPDATE_NO_ANSWER");
        assert_eq!(TEST_CURRENT_ENV, "STAGE_MANAGER_UPDATE_CURRENT");
        assert_eq!(crate::ui::shell::TEST_AUTO_ENV, "STAGE_MANAGER_UPDATE_AUTO");
    }

    /// A test build with [`TEST_CURRENT_ENV`] set to a version takes itself to be that
    /// version for updates and is the same app in every other name; unset, or set to
    /// anything else, it is [`APP`] itself.
    #[cfg(feature = "update-test")]
    #[test]
    fn a_test_build_takes_the_version_it_is_given_for_updates_and_nothing_else() {
        let low = identity(Some("0.0.1"));
        assert_eq!(low.version, "0.0.1");
        assert_eq!(identity(Some(" 1.2.3\n")).version, "1.2.3");
        let same = |a: &App| (a.name, a.repo, a.disk_image, a.executable, a.env_prefix, a.state_dir as usize, a.running as usize);
        assert_eq!(same(low), same(&APP), "only the version differs");
        for value in [None, Some(""), Some("soon"), Some("v")] {
            assert!(std::ptr::eq(identity(value), &APP), "{value:?}");
        }
        assert_eq!(APP.version, env!("CARGO_PKG_VERSION"), "the build's own version is untouched");
    }

    /// Set, the run of this test binary is the child of
    /// [`the_helpers_note_is_json_now_and_a_sentence_still_reads`], in a scratch home.
    const NOTE_CHILD_ENV: &str = "STAGE_MANAGER_TEST_NOTE_CHILD";

    /// The helper's note keeps its file, `update-result.txt` beside the app's memory; a 0.2
    /// helper writes it as JSON, and a released helper's sentence (1.10.2 and earlier: an
    /// older version's helper may still leave one for this version) is still read and shown
    /// whole. The crate reads the file where the app's memory is, so the test runs itself
    /// again as a child process in a scratch home (`STAGE_MANAGER_HOME`): never the real one.
    #[test]
    fn the_helpers_note_is_json_now_and_a_sentence_still_reads() {
        if std::env::var_os(NOTE_CHILD_ENV).is_some() {
            return note_child();
        }
        let home = tempfile::tempdir().expect("a scratch home");
        let out = std::process::Command::new(std::env::current_exe().expect("the test binary"))
            .args(["--exact", "self_update::crate_tests::the_helpers_note_is_json_now_and_a_sentence_still_reads", "--test-threads=1"])
            .env(NOTE_CHILD_ENV, "1")
            .env(crate::config::HOME_ENV, home.path())
            .output()
            .expect("the child runs");
        let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success(), "{said}");
        assert!(said.contains("1 passed"), "the child ran the test: {said}");
        assert!(!home.path().join("update-result.txt").exists(), "each note was taken");
    }

    /// The child of the test above: each note as a helper wrote it into the file, taken and
    /// said as the alert says it.
    fn note_child() {
        let home = paths::custom_home().expect("the child runs in a scratch home");
        assert!(home.starts_with(std::env::temp_dir()), "never the real home: {}", home.display());
        let file = (APP.state_dir)().join("update-result.txt");
        assert_eq!(file, home.join("update-result.txt"));
        let notes = [
            // A 0.2 helper's notes: JSON with these keys.
            (
                r#"{"current":"1.1.0","detail":"the app did not quit in time","left":"did-not-quit","old":null,"target":null,"version":"1.2.0"}"#,
                "Stage Manager 1.2.0 could not be installed (the app did not quit in time), so you still have 1.1.0.",
            ),
            (
                r#"{"current":"1.1.0","detail":"the new version did not answer within 45 s","left":"put-back","old":null,"target":null,"version":"1.2.0"}"#,
                "Stage Manager 1.2.0 could not be installed (the new version did not answer within 45 s), so you still have 1.1.0.",
            ),
            (
                r#"{"current":null,"detail":"the new version did not answer within 45 s","left":"not-answering","old":"/Applications/.Stage Manager update/Stage Manager.app","target":null,"version":"1.2.0"}"#,
                "Stage Manager 1.2.0 did not answer after it was installed (the new version did not answer within 45 s) and would not quit, so it was left in place. The previous version is kept at /Applications/.Stage Manager update/Stage Manager.app. If something is wrong, quit it and download it again from GitHub.",
            ),
            (
                r#"{"current":null,"detail":"cannot remove the working folder","left":"unsure","old":"/Applications/.Stage Manager update/Stage Manager.app","target":null,"version":"1.2.0"}"#,
                "Stage Manager 1.2.0 may not have installed cleanly (cannot remove the working folder). The previous version is kept at /Applications/.Stage Manager update/Stage Manager.app. If something is wrong, download it again from GitHub.",
            ),
            (
                r#"{"current":null,"detail":"the exchange failed","left":"stranded","old":"/Applications/.Stage Manager update/Stage Manager.app","target":"/Applications/Stage Manager.app","version":"1.2.0"}"#,
                "Stage Manager 1.2.0 could not be installed (the exchange failed), and the previous version could not be put back: it is at /Applications/.Stage Manager update/Stage Manager.app. Move it to /Applications/Stage Manager.app, or download Stage Manager again from GitHub.",
            ),
            // 1.10.2's helper wrote its sentence: shown whole, whatever it says.
            (
                "Stage Manager 1.2.0 could not be installed (the new version did not answer within 45 s), so you still have 1.1.0.\n",
                "Stage Manager 1.2.0 could not be installed (the new version did not answer within 45 s), so you still have 1.1.0.",
            ),
            (
                "Stage Manager 1.2.0 could not be installed (rename failed), and the previous version could not be put back: it is at /Applications/.Stage Manager update/Stage Manager.app. Move it to /Applications/Stage Manager.app, or download Stage Manager again from GitHub.",
                "Stage Manager 1.2.0 could not be installed (rename failed), and the previous version could not be put back: it is at /Applications/.Stage Manager update/Stage Manager.app. Move it to /Applications/Stage Manager.app, or download Stage Manager again from GitHub.",
            ),
        ];
        for (written, shown) in notes {
            std::fs::write(&file, written).expect("the note is written");
            let note = updater::take_note().expect("a note");
            assert_eq!(update_words::note_text(&note), shown, "{written}");
            assert!(!file.exists(), "taken once");
        }
        assert_eq!(updater::take_note(), None, "no file, no note");
    }

    /// The helper takes the update as installed when a process other than the old one
    /// answers `ping` with the new version: both are read from the answer as before.
    #[test]
    fn the_helper_reads_the_ping_answer_as_before() {
        let pong = r#"{"ok":true,"pong":true,"pid":4243,"version":"1.11.0","build":"12","commit":null,"quitting":false}"#;
        assert_eq!(ping_answer(pong), Some(Running { pid: 4243, version: "1.11.0".into() }));
        assert_eq!(ping_answer(r#"{"ok":true,"version":"1.11.0"}"#), None, "no pid");
        assert_eq!(ping_answer(r#"{"ok":true,"pid":4243}"#), None, "no version");
        assert_eq!(ping_answer("not json"), None);
    }

    /// The update alerts' words, whole, as 1.10.2 showed them (literals): the offer with
    /// Install and Relaunch and with Download, the reasons a copy cannot replace itself, "up
    /// to date", the failed preparations, and the helper's note for each way it left things.
    #[test]
    fn the_words_on_screen_are_unchanged() {
        let r = release::parse_release(JSON).expect("parses");
        let (title, text) = update_words::offer(&r, &v("1.1.0"), None);
        assert_eq!(title, "A new version of Stage Manager is available");
        assert_eq!(
            text,
            "Stage Manager 1.2.0 is available — you have 1.1.0. Your windows come back first; then the new version opens in their place.\n\nWhat's new\n• Faster strip\n• See the guide"
        );
        let why = update_words::refusal_sentence(&Refusal::Translocated);
        assert_eq!(why, "Move Stage Manager to your Applications folder so it can update itself; for now, download the new version.");
        let (title, text) = update_words::offer(&r, &v("1.1.0"), Some(&Refusal::Translocated));
        assert_eq!(title, "A new version of Stage Manager is available");
        assert_eq!(
            text,
            "Stage Manager 1.2.0 is available — you have 1.1.0. Move Stage Manager to your Applications folder so it can update itself; for now, download the new version.\n\nWhat's new\n• Faster strip\n• See the guide"
        );
        assert_eq!(update_words::refusal_sentence(&Refusal::OnDiskImage), why);
        for r in [Refusal::NotABundle, Refusal::NotDeveloperId, Refusal::NoOwnSignature("x".into())] {
            assert_eq!(update_words::refusal_sentence(&r), "This copy can't install updates itself; download the new version instead.", "{r:?}");
        }
        assert_eq!(
            update_words::refusal_sentence(&Refusal::NotWritable(PathBuf::from("/Applications"))),
            "Stage Manager can't replace itself in /Applications (no permission there), so the new version's disk image opens instead: drag Stage Manager to Applications."
        );
        assert_eq!(update_words::manual_title(&v("1.2.0")), "Install Stage Manager 1.2.0 from the disk image");
        assert_eq!(update_words::up_to_date(&v("1.1.0")), ("You\u{2019}re up to date".to_string(), "Stage Manager 1.1.0 is the newest version available.".to_string()));

        // A failed download or proof: every place the crate makes a failure, with what 1.10.2
        // made of the same step.
        assert_eq!(update_words::failure_title(&v("1.2.0")), "Stage Manager 1.2.0 couldn't be installed");
        let failed = |cause: Cause, detail: &str| update_words::failure_text(&Failure { cause, detail: detail.into() }, &v("1.1.0"));
        let tail = " Nothing was changed: you still have Stage Manager 1.1.0. You can download the new version from GitHub instead.";
        let cases = [
            (failed(Cause::Download, "GitHub answered HTTP 404"), "GitHub answered HTTP 404."),
            (failed(Cause::DiskImage, "the disk image has no Stage Manager.app"), "The disk image has no Stage Manager.app."),
            (failed(Cause::DiskImage, "hdiutil attach failed: corrupt image."), "Hdiutil attach failed: corrupt image."),
            (failed(Cause::Local, "no folder for the copy"), "No folder for the copy."),
            (failed(Cause::Local, "NoOwnSignature(\"codesign failed\")"), "NoOwnSignature(\"codesign failed\")."),
        ];
        for (text, why) in cases {
            assert_eq!(text, format!("{why}{tail}"));
        }
        // A refused update: no word of downloading it from GitHub, which has the same file.
        let refused_tail = " Nothing was changed: you still have Stage Manager 1.1.0.";
        let refused = [
            (failed(Cause::Rejected { what: Refused::DiskImage, why: Rejection::Signature("not signed at all".into()) }, ""), "The disk image is not signed by us: not signed at all."),
            (failed(Cause::Rejected { what: Refused::App, why: Rejection::Team(Some("XYZ".into())) }, ""), "It is signed by another developer team (Some(\"XYZ\"))."),
            (failed(Cause::Rejected { what: Refused::App, why: Rejection::NotNewer("1.1.0".into()) }, ""), "Its version 1.1.0 is not newer than this one."),
            (failed(Cause::Rejected { what: Refused::StagedCopy, why: Rejection::NotDeveloperId }, ""), "The copy did not verify: it is not signed with a Developer ID."),
        ];
        for (text, why) in refused {
            assert_eq!(text, format!("{why}{refused_tail}"));
        }

        // The helper's note, each way it left things.
        let note = |left: Left, detail: &str| update_words::note_text(&Note { version: "1.2.0".into(), left, detail: detail.into() });
        let kept = PathBuf::from("/Applications/.Stage Manager update/Stage Manager.app");
        assert_eq!(note(Left::DidNotQuit { current: "1.1.0".into() }, "the app did not quit in time"), "Stage Manager 1.2.0 could not be installed (the app did not quit in time), so you still have 1.1.0.");
        assert_eq!(
            note(Left::PutBack { current: "1.1.0".into() }, "the new version did not answer within 45 s"),
            "Stage Manager 1.2.0 could not be installed (the new version did not answer within 45 s), so you still have 1.1.0."
        );
        assert_eq!(
            note(Left::NotAnswering { old: kept.clone() }, "the new version did not answer within 45 s"),
            "Stage Manager 1.2.0 did not answer after it was installed (the new version did not answer within 45 s) and would not quit, so it was left in place. The previous version is kept at /Applications/.Stage Manager update/Stage Manager.app. If something is wrong, quit it and download it again from GitHub."
        );
        assert_eq!(
            note(Left::Unsure { old: kept.clone() }, "cannot remove the working folder"),
            "Stage Manager 1.2.0 may not have installed cleanly (cannot remove the working folder). The previous version is kept at /Applications/.Stage Manager update/Stage Manager.app. If something is wrong, download it again from GitHub."
        );
        assert_eq!(
            note(Left::Stranded { old: kept, target: PathBuf::from("/Applications/Stage Manager.app") }, "the exchange failed"),
            "Stage Manager 1.2.0 could not be installed (the exchange failed), and the previous version could not be put back: it is at /Applications/.Stage Manager update/Stage Manager.app. Move it to /Applications/Stage Manager.app, or download Stage Manager again from GitHub."
        );
        let earlier = "Stage Manager 1.10.1 could not be installed (the app did not quit in time), so you still have 1.10.0.";
        assert_eq!(note(Left::Earlier(earlier.into()), ""), earlier);
        assert_eq!(update_words::NOTE_TITLE, "The update wasn't installed");
    }

    /// The helper starts last on the way out: after every window came back and the ctl
    /// socket is gone (so the new app does not take the old one for a running copy). Started
    /// with its flag, it opens its log before the crate's helper runs.
    #[test]
    fn the_helper_starts_on_the_apps_exit_path_after_the_socket_is_gone() {
        let main = include_str!("main.rs");
        let exit = main.find("fn finish_exit").expect("finish_exit");
        let socket = main[exit..].find("ctl::remove_socket()").expect("socket removed") + exit;
        let helper = main[exit..].find("mac_app_updater::updater::launch_pending_helper()").expect("helper launched") + exit;
        assert!(socket < helper, "the socket goes first");
        let arm = main.find("Some(mac_app_updater::HELPER_FLAG) => {").expect("the helper's flag");
        let log = main[arm..].find("logging::Process::Tool { name: \"updater\", echo: false }").expect("its log") + arm;
        let run = main[arm..].find("mac_app_updater::updater::run_helper(&args[2..])").expect("the helper") + arm;
        assert!(log < run, "the log first");
    }

    /// Release builds never have the test hooks.
    #[test]
    fn the_release_is_never_built_with_the_test_hooks() {
        let release_flags = include_str!("../scripts/release.sh");
        assert!(!release_flags.contains("update-test"), "the release is never built with the test hooks");
    }

    /// Review 8C #1: the app itself is notarized and stapled before the DMG is built around
    /// it, so `spctl` accepts an update offline.
    #[test]
    fn the_release_staples_the_app_before_the_disk_image() {
        let script = include_str!("../scripts/release.sh");
        let at = |needle: &str| script.find(needle).unwrap_or_else(|| panic!("release.sh: {needle}"));
        let app_notarized = at("notarize \"$APP_ZIP\"");
        let app_stapled = at("stapler staple \"$APP\"");
        let dmg_built = at("scripts/dmg.sh \"$APP\"");
        let dmg_notarized = at("notarize \"$DMG\"");
        let dmg_stapled = at("stapler staple \"$DMG\"");
        assert!(app_notarized < app_stapled && app_stapled < dmg_built && dmg_built < dmg_notarized && dmg_notarized < dmg_stapled);
    }
}
