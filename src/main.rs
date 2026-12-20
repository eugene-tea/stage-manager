//! `stage-manager`: the app, its `ctl` client, its guardian and a window-list probe.
//!
//! - `stage-manager` runs the menu bar app.
//! - `stage-manager ctl <words...>` sends one command to the running app's ctl socket.
//! - `stage-manager mark [NOTE...]` writes a problem mark into the day's log (through the
//!   app, with a state dump; without it when the app is not running).
//! - `stage-manager log summary [DATE]` prints a day's counts, marks, warnings and errors;
//!   `log path [DATE]` prints its file.
//! - `stage-manager --guardian <pid>` is the guardian process the app spawns at launch.
//! - `stage-manager --update-helper <pid> <app> <staged> <version> <requirement>` installs a
//!   verified update once the app at `pid` has quit (the app starts it; the crate
//!   `mac_app_updater` installs it, `self_update` says who the app is to it).
//! - `stage-manager config check [file] | --print-defaults | --explain <section.key> |
//!   --reference` validates a file (errors with line numbers; a note for a bundle ID no app
//!   on this Mac has), prints the commented default config, explains a key, or prints the
//!   configuration table of `docs/CONFIG.md`.
//! - `stage-manager preview settings|settings-apple|welcome|welcome-apple|welcome-done|about|update|uptodate [--dark|--light]
//!   [--pane PANE] [--png FILE]` opens one of the app's windows alone (nothing managed, no event monitor,
//!   no Accessibility, no login item), or renders it to a PNG and exits.
//! - `stage-manager probe-windows <bundle-id>...` prints those apps' windows as the window
//!   server reports them (bounds, layer, onscreen, z), one JSON line, for test scripts;
//!   `probe-windows --every MS --for MS <bundle-id>...` samples them that often for that
//!   long (each sample with its wall-clock time), one JSON line at the end: the Spaces
//!   check's look at a Desktop slide. `--all` in place of the bundle ids: every app's
//!   windows (never a title), the checks that skip where another app's window is.
//! - `stage-manager probe-screen` prints the on-screen windows that cover the main display
//!   (a full-screen app's Space), one JSON line, for test scripts.
//! - `stage-manager probe-desktop` prints what lies at the desktop's level on screen (each
//!   window below layer 0: its owner's process name, layer and frame, never a title), what a
//!   still of each corner would show and whether the corner's timer could rest there, and
//!   `StandardHideWidgets`, one JSON line: a run with a widget in a corner of the desktop
//!   settles how a widget shows (`platform::desktop_shot::probe`).
//! - `stage-manager probe-patch [--out FILE.png] [--rect X,Y,W,H] [--reach PT] [--placement P]` renders what
//!   the wallpaper corner patch would show over the main display's corner right now (the
//!   patch's own code path, from the wallpaper's file; no screen capture) to a PNG (default
//!   `/tmp/stage-manager-patch.png`) and prints what it drew, one JSON line, with which way
//!   its frame settled (`exact`; near a solar frame change `alike`, or `off`: the running
//!   app settles that with one still of the desktop).
//! - `stage-manager probe-glass --rect X,Y,W,H [--rect ...]` prints the wallpaper behind each
//!   rectangle as the cards' glass reads it (from the picture's file) and the under the
//!   default glass makes of it, one JSON line (`ui::card_glass::probe`).
//! - `stage-manager probe-icons [--for S]` prints, every second for S seconds (default 90),
//!   the look the Dock shows app icons in and the mean colour of a few Apple apps' icons as
//!   the strip fetches them, and the appearance notifications heard: the live check that the
//!   cards' icons follow Light/Dark and the icon and widget style (`ui::app_icons::probe`).
//! - `stage-manager probe-shadow [--settle MS] [--size W,H] [--only corner|middle]` opens
//!   windows of its own, inactive, one at a time, and prints how far each one's shadow
//!   reaches past its frame per side, one JSON object (`platform::shadow_probe`);
//!   `--profile [--dump DIR]` prints the falloff of a key window's shadow and an inactive
//!   one's, `--compare` also the largest alpha difference from a snapshot's shadow as the
//!   overlay draws it (`platform::shadow_profile`); `--appearance dark|light|system` draws
//!   the probe's windows in that appearance, `--background GREY` fills them with a grey,
//!   `--corner PT` draws the comparison at that corner radius.
//! - `stage-manager probe-spaces <read|cycle|hide|transform|affine|place-new|watch|key|dock-click|cleanup>
//!   [fixture bundle id] [--route bridged|classic]` runs the Spaces spike on a fixture's
//!   windows (`platform::spaces_probe`): a window-server Space made, the windows hidden in it
//!   and shown, its transform stepped, timed to the window list.
//! - `stage-manager debug-post-space left|right [numpad]` (test only, `STAGE_MANAGER_TEST=1`,
//!   launched through LaunchServices so it has the app's Accessibility) types the Desktop
//!   switch shortcut once and exits: the Spaces check's way to switch while the app is down.

use std::process::ExitCode;

fn main() -> ExitCode {
    #[cfg(target_os = "macos")]
    stage_manager::self_update::identify();
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        #[cfg(target_os = "macos")]
        Some("ctl") => stage_manager::platform::ctl::run_client(&args[2..]),
        #[cfg(target_os = "macos")]
        Some("mark") => stage_manager::platform::ctl::run_mark(&args[2..]),
        #[cfg(target_os = "macos")]
        Some("log") => stage_manager::platform::logging::command(&args[2..]),
        #[cfg(all(target_os = "macos", feature = "probes"))]
        Some("strip-demo") => stage_manager::ui::strip_demo::run(),
        #[cfg(all(target_os = "macos", feature = "probes"))]
        Some("preview") => stage_manager::ui::preview::run(&args[2..]),
        Some("config") => {
            let (code, out) = stage_manager::config::command(&args[2..]);
            if code == 0 { print!("{out}") } else { eprint!("{out}") }
            ExitCode::from(code as u8)
        }
        #[cfg(target_os = "macos")]
        Some("--guardian") => stage_manager::platform::guardian::run(&args[2..]),
        #[cfg(target_os = "macos")]
        Some(mac_app_updater::HELPER_FLAG) => {
            stage_manager::platform::logging::init(stage_manager::platform::logging::Process::Tool { name: "updater", echo: false });
            mac_app_updater::updater::run_helper(&args[2..])
        }
        #[cfg(target_os = "macos")]
        Some("probe-windows") => app::probe_windows(&args[2..]),
        #[cfg(target_os = "macos")]
        Some("probe-screen") => app::probe_screen(),
        #[cfg(target_os = "macos")]
        Some("probe-desktop") => {
            println!("{}", stage_manager::platform::desktop_shot::probe());
            ExitCode::SUCCESS
        }
        #[cfg(all(target_os = "macos", feature = "probes"))]
        Some("probe-patch") => stage_manager::ui::patch_probe::run(&args[2..]),
        #[cfg(all(target_os = "macos", feature = "probes"))]
        Some("probe-glass") => stage_manager::ui::card_glass::probe(&args[2..]),
        #[cfg(all(target_os = "macos", feature = "probes"))]
        Some("probe-park") => stage_manager::platform::park_probe::run(&args[2..]),
        #[cfg(all(target_os = "macos", feature = "probes"))]
        Some("probe-shadow") => stage_manager::platform::shadow_probe::run(&args[2..]),
        #[cfg(all(target_os = "macos", feature = "probes"))]
        Some("probe-spaces") => stage_manager::platform::spaces_probe::run(&args[2..]),
        #[cfg(all(target_os = "macos", feature = "probes"))]
        Some("probe-icons") => stage_manager::ui::app_icons::probe(&args[2..]),
        // A build without the `probes` feature (`make install`, `make release`) has none of them.
        #[cfg(not(feature = "probes"))]
        Some(sub @ ("strip-demo" | "preview" | "probe-patch" | "probe-glass" | "probe-park" | "probe-shadow" | "probe-spaces" | "probe-icons")) => {
            eprintln!("stage-manager: {sub} is not in this build (built without the probes feature; make dev builds with it)");
            ExitCode::FAILURE
        }
        #[cfg(target_os = "macos")]
        Some("debug-post-space") => app::post_space(&args[2..]),
        Some("--version") => {
            println!("stage-manager {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        #[cfg(target_os = "macos")]
        None => app::run(),
        _ => {
            eprintln!(
                "usage: stage-manager [ctl <command...> | mark [NOTE...] | log <summary|path> [DATE] | config <check [FILE] | --print-defaults | --explain KEY | --reference> | preview <settings|settings-apple|welcome|welcome-apple|welcome-done|about|update|uptodate> [--dark|--light] [--pane PANE] [--png FILE] | strip-demo | probe-windows [--every MS --for MS [--focus]] <bundle-id>...|--all | probe-screen | probe-desktop | probe-patch [--out FILE.png] [--rect X,Y,W,H] | probe-glass --rect X,Y,W,H... | probe-park <fixture-bundle-id> | probe-shadow [--settle MS] [--size W,H] [--only corner|middle] [--profile [--dump DIR] | --compare] [--appearance dark|light|system] [--background GREY] [--corner PT] | probe-icons [--for S] | probe-spaces <read|cycle|hide|transform|affine|place-new|watch|key|dock-click|cleanup> [fixture-bundle-id] [--route bridged|classic] | --version]"
            );
            ExitCode::from(2)
        }
    }
}

#[cfg(target_os = "macos")]
mod app {
    //! App bootstrap: NSApplication (accessory), status item, permission, settings and
    //! display polling, WM thread, workspace observers, hotkeys, the wallpaper-click monitor,
    //! safety layers and the ctl socket.

    use std::cell::RefCell;
    use std::process::ExitCode;
    use std::ptr::NonNull;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, OnceLock};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use block2::RcBlock;
    use dispatch2::DispatchQueue;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSRunningApplication};
    use objc2_foundation::{MainThreadMarker, NSString, NSTimer};
    use serde_json::json;

    use stage_manager::config::{Config, HotkeyConfig};
    use stage_manager::engine::model::Display;
    use stage_manager::platform::apps::{self, WorkspaceObservers};
    use stage_manager::platform::controller::{self, UiUpdate};
    use stage_manager::platform::ctl::{self, AlertAct, Command};
    use stage_manager::platform::desktop;
    use stage_manager::platform::input::{self, InputKind, InputMonitor};
    use stage_manager::platform::instance::{self, Launch};
    use stage_manager::platform::native_settings::{self, RawSettings};
    use stage_manager::platform::permissions::{self, PermissionState};
    use stage_manager::platform::wm_thread::{self, WmCommand, WmHandle};
    use stage_manager::engine::{fullscreen, leftovers, logout_watch};
    use stage_manager::platform::space_keys::{self, Direction, Expose, SpaceKey, SpaceView};
    use stage_manager::platform::{capture, guardian, handoff, hotkeys, logging, login_item, paths, safety, session, switch_likely, window_engine, windows};
    use stage_manager::ui::{alert_check, shell};
    use stage_manager::ui::status_menu::{self, MenuAction, MenuState, StatusMenu};
    use stage_manager::ui::{strip, strip_model};

    /// Permission, settings (Apple's Stage Manager coming on included) and display poll
    /// period.
    const POLL_SECONDS: f64 = 1.0;

    /// How long Quit waits for the WM thread to put `windows` windows back: the action in
    /// flight when Quit came (a batch stops between actions), then a frame per window, each
    /// up to three AX calls (size, position, size) that a slow or hung app may let run to
    /// the 0.25 s messaging timeout, tried again quickly while the app is busy, or a stale
    /// element looked up afresh (at most [`leftovers::window_restore_max`]). At least 4 s, at
    /// most 30 s; plus the leftovers check after the unpark (at most
    /// [`leftovers::LEFTOVERS_MAX`]).
    pub(crate) fn shutdown_timeout(windows: usize) -> Duration {
        let one_try = 3.0 * f64::from(wm_thread::AX_TIMEOUT_SECONDS);
        let per_window = one_try.max(leftovers::window_restore_max().as_secs_f64()) + 0.05;
        let secs = 2.0 + per_window * windows as f64;
        Duration::from_secs_f64(secs.clamp(4.0, 30.0)) + leftovers::LEFTOVERS_MAX
    }

    /// How long exit waits for window captures in flight (see [`capture::quiesce`]).
    const CAPTURE_QUIESCE: Duration = Duration::from_secs(2);

    /// After a signal, the main thread gets the shutdown timeout plus this before the
    /// watcher thread unparks on its own.
    const SIGNAL_GRACE_EXTRA: Duration = Duration::from_secs(2);

    /// The WM thread's handle, for Quit: reachable even while the app state is borrowed
    /// (a menu action runs inside that borrow).
    static WM: OnceLock<WmHandle> = OnceLock::new();

    /// `STAGE_MANAGER_TEST=1` enables test-only ctl commands (`debug-panic`).
    const TEST_ENV: &str = "STAGE_MANAGER_TEST";

    static QUITTING: AtomicBool = AtomicBool::new(false);

    /// When this run started: `ping` says how long ago, so a launch handing off at login does
    /// not open the Settings ([`instance::shows_settings`]).
    static STARTED: OnceLock<Instant> = OnceLock::new();

    struct App {
        menu: StatusMenu,
        wm: WmHandle,
        permissions: PermissionState,
        settings: RawSettings,
        strip_visible: bool,
        config_error: Option<String>,
        /// `[windows] apple_stage_manager_on = "integrate"` in the config in force.
        follows_apple: bool,
        last_mark: Option<String>,
        hotkeys: Option<HotkeyConfig>,
        thumbnail_interval_ms: Option<u64>,
        /// Window captures were refused when the menu was last drawn.
        capture_refused: bool,
        /// Accessibility listed no window when the menu was last drawn (round ax-blind).
        ax_blind: bool,
        /// Every display as last sent to the WM thread, the main one first.
        displays: Vec<Display>,
        _workspace: WorkspaceObservers,
        _spaces: WorkspaceObservers,
        _screens: WorkspaceObservers,
        _appearance: WorkspaceObservers,
        _power_off: apps::LogoutObservers,
        input: Option<InputMonitor>,
        _timer: Retained<NSTimer>,
    }

    thread_local! {
        static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    }

    /// The global input monitor: clicks, keys and mouse moves in other apps, to the WM thread
    /// and the strip. Main thread.
    fn monitor_input(mtm: MainThreadMarker, wm: &WmHandle) -> Option<InputMonitor> {
        let wm_input = wm.clone();
        let on_input = move |event: input::InputEvent| {
            if event.is_switcher_key() {
                // ⌘Tab or ⌘` may switch stages: fresh snapshots for the animation (never on
                // other ⌘ shortcuts, which would capture every shown window on each ⌘C).
                strip::prefetch();
            }
            let drop = if event.kind == InputKind::MouseUp { strip::drop_slot(event.at) } else { None };
            wm_input.send(WmCommand::Input(event, drop));
        };
        // Mouse moves have a monitor of the strip's own, made while a strip may show
        // ([`strip::pointer_moved`]).
        let monitor = input::monitor(mtm, on_input);
        if monitor.is_none() {
            tracing::warn!("cannot monitor input; wallpaper clicks, window drops on the strip and Shift sugar are off");
        }
        monitor
    }

    fn with_app(f: impl FnOnce(&mut App)) {
        APP.with(|a| {
            if let Ok(mut guard) = a.try_borrow_mut()
                && let Some(app) = guard.as_mut()
            {
                f(app);
            }
        });
    }

    impl App {
        fn menu_state(&self) -> MenuState {
            MenuState {
                permissions: self.permissions,
                capture_on: shell::capture_on(),
                capture_refused: self.capture_refused,
                accessibility_blind: self.ax_blind,
                apple_stage_manager_on: native_settings::apple_stage_manager_enabled(&self.settings),
                follows_apple: self.follows_apple,
                config_error: self.config_error.clone(),
                mark_shown: logging::verbose_now(),
                last_mark: self.last_mark.clone(),
            }
        }

        fn refresh_menu(&self) {
            self.menu.update(&self.menu_state());
        }

        /// Runs every second: permissions, `com.apple.WindowManager`, the main display.
        fn poll(&mut self) {
            let now = PermissionState::current();
            if now != self.permissions {
                tracing::info!(
                    accessibility = now.accessibility,
                    screen_recording = now.screen_recording,
                    "permissions changed"
                );
                if now.accessibility != self.permissions.accessibility {
                    self.wm.send(WmCommand::Accessibility(now.accessibility));
                }
                if input::monitor_again(self.permissions.accessibility, now.accessibility)
                    && let Some(mtm) = MainThreadMarker::new()
                {
                    // A monitor made before the grant may never hear a key (the review's K9).
                    self.input = None;
                    self.input = monitor_input(mtm, &self.wm);
                    tracing::info!(on = self.input.is_some(), "input monitor made again after the Accessibility grant");
                }
                self.permissions = now;
                self.refresh_menu();
            }
            let refused = capture::refused();
            if refused != self.capture_refused {
                self.capture_refused = refused;
                self.refresh_menu();
            }
            let blind = session::accessibility_blind();
            if blind != self.ax_blind {
                self.ax_blind = blind;
                self.refresh_menu();
            }
            if let Some(settings) = native_settings::refresh() {
                warn_if_apple_stage_manager(&settings);
                self.settings = settings.clone();
                self.wm.send(WmCommand::NativeSettings(settings));
                self.refresh_menu();
            }
            self.send_display_if_changed();
            shell::poll(self.permissions, &self.settings, self.capture_refused);
            if let Some(mtm) = MainThreadMarker::new() {
                stage_manager::ui::corner_patch::poll(mtm);
                stage_manager::ui::card_glass::poll(mtm);
            }
        }

        /// Every display (the main one first), sent when any changes: added, removed, moved,
        /// resized, or its park corner moved (round displays). Read at every poll and at once
        /// on AppKit's screen-parameters notice ([`apps::observe_screen_parameters`]).
        fn send_display_if_changed(&mut self) {
            let Some(mtm) = MainThreadMarker::new() else { return };
            let displays = desktop::displays(mtm);
            if displays.is_empty() || self.displays == displays {
                return;
            }
            for (i, d) in displays.iter().enumerate() {
                tracing::info!(id = d.id.0, key = %d.key.text(), frame = %d.frame, visible = %d.visible, corner = ?d.corner, main = i == 0, "display");
                let others: Vec<_> = displays.iter().filter(|o| o.id != d.id).map(|o| o.frame).collect();
                let choice = stage_manager::engine::corner::park::choose_corner(d.frame, d.visible, &others);
                if choice.overlap > 0.0 {
                    tracing::warn!(
                        id = d.id.0,
                        corner = ?choice.corner,
                        overlap = choice.overlap.round(),
                        "every corner of this display has another display beyond it: parked windows may show there; this corner overlaps the least"
                    );
                }
            }
            self.displays = displays.clone();
            let ids: Vec<u32> = displays.iter().map(|d| d.id.0).collect();
            strip::displays_changed(&ids);
            self.wm.send(WmCommand::Displays(displays, Instant::now()));
            stage_manager::ui::corner_patch::display_changed(mtm, &ids);
        }

        fn on_ui(&mut self, update: UiUpdate) {
            match update {
                UiUpdate::Config { error, config, hotkeys, thumbnail_interval_ms, capture: on } => {
                    let follows = config.windows.with_apple == stage_manager::engine::stand_down::WithApple::Augment;
                    shell::config_changed(error.clone(), *config);
                    self.config_error = error;
                    self.follows_apple = follows;
                    capture::set_enabled(on);
                    if self.thumbnail_interval_ms != Some(thumbnail_interval_ms) {
                        strip::set_thumbnail_interval(thumbnail_interval_ms);
                        self.thumbnail_interval_ms = Some(thumbnail_interval_ms);
                    }
                    if self.hotkeys.as_ref() != Some(&hotkeys) {
                        let r = hotkeys::register(&hotkeys.bindings());
                        switch_likely::set_hotkey_mods(hotkeys::moving_mods(&hotkeys.bindings()));
                        tracing::info!(active = r.active, failed = ?r.failed, "hotkeys registered");
                        self.hotkeys = Some(hotkeys);
                    }
                }
                UiUpdate::StripVisible(v) => self.strip_visible = v,
                UiUpdate::CornerPatch(plan) => {
                    if let Some(mtm) = MainThreadMarker::new() {
                        stage_manager::ui::corner_patch::apply(mtm, plan);
                    }
                    return;
                }
            }
            self.refresh_menu();
        }

        fn on_menu(&mut self, action: MenuAction) {
            match action {
                MenuAction::Allow(_)
                | MenuAction::About
                | MenuAction::CheckForUpdates
                | MenuAction::Settings
                | MenuAction::TurnOffAppleStageManager => shell::menu(action),
                MenuAction::MarkProblem => {
                    // Off the main thread: the dumps come from the WM thread.
                    let wm = self.wm.clone();
                    let spawned = std::thread::Builder::new().name("mark".into()).spawn(move || {
                        // A panic writing the mark must not take the app down (review M2).
                        let Some(reply) = safety::guarded("a problem mark", || mark_problem(&wm, "")) else { return };
                        let at = reply["at"].as_str().map(str::to_string);
                        DispatchQueue::main().exec_async(move || {
                            with_app(|app| {
                                if at.is_some() {
                                    app.last_mark = at;
                                }
                                app.refresh_menu();
                            })
                        });
                    });
                    if let Err(e) = spawned {
                        tracing::warn!("cannot mark a problem: {e}");
                    }
                }
                MenuAction::Quit => quit(),
            }
        }
    }

    fn warn_if_apple_stage_manager(settings: &RawSettings) {
        if native_settings::apple_stage_manager_enabled(settings) {
            tracing::warn!("Apple's Stage Manager is on (GloballyEnabled = 1): standing down until it is off");
        }
    }

    /// Quits cleanly (main thread): every parked window back onscreen through the WM thread
    /// (the registry and a recovery scan as fallbacks when it does not answer,
    /// [`leftovers::quit_falls_back`]), the clean-exit marker for the guardian, the socket
    /// removed, then exit.
    ///
    /// The WM thread is told first ([`safety::request_quit`]) so a long batch of window moves
    /// stops between two actions and Quit is answered next.
    fn quit() {
        if QUITTING.swap(true, Ordering::SeqCst) {
            return;
        }
        safety::request_quit();
        // No new window capture from here on; those in flight are waited for at exit.
        capture::begin_shutdown();
        let timeout = shutdown_timeout(safety::registry_len().max(wm_thread::logout_windows()));
        tracing::info!(timeout_ms = timeout.as_millis() as u64, "quitting: unparking every window");
        let answer = WM.get().map(|wm| wm.shutdown(timeout));
        // The WM thread's answer is final, clean or not; only without one does this thread
        // unpark from the registry.
        let ok = match answer.flatten() {
            Some(ok) if !leftovers::quit_falls_back(Some(ok)) => ok,
            _ => {
                tracing::warn!(wm_thread = answer.is_some(), "no answer from the WM thread; unparking from the registry");
                registry_then_leftovers("quit")
            }
        };
        finish_exit(ok, 0);
    }

    /// The registry's unpark, then the window server's word on it (6X): a registry move that
    /// "succeeded" is not proof, so every window of an allowed app still in the park zone is
    /// brought back or leaves the exit unclean (the guardian waits for it). Bounded: the
    /// registry's quick retries share one budget ([`leftovers::REGISTRY_RETRY_BUDGET`], then
    /// one try a window), the leftovers check at most [`leftovers::LEFTOVERS_MAX`].
    fn registry_then_leftovers(reason: &str) -> bool {
        let engine = window_engine::current();
        let registry = engine.bring_all_back(reason);
        let leftovers = engine.bring_back_rest(reason, safety::Ours::now(Default::default()), true).is_none();
        // Windows taken from an old guardian (round 8N) not seen to yet: the guardian waits;
        // when they are all that is left, passed on with a warning (no error).
        let rest_back = registry && (leftovers || safety::left_not_taken() == 0) && safety::registry_len() == 0;
        safety::set_passed_on(rest_back && safety::taken_len() > 0);
        rest_back && safety::taken_len() == 0
    }

    fn finish_exit(ok: bool, code: i32) -> ! {
        let reason = stage_manager::ui::app_menu::system_quit_reason();
        let (head_start, logout_reason) = (wm_thread::quit_after_head_start(), reason.is_some_and(logout_watch::logout_reason));
        let user_quit = stage_manager::ui::app_menu::user_quit();
        let relaunch = stage_manager::ui::app_menu::relaunch_asked();
        // A quit at a logout: the guardian waits for its cancel, which opens the app again
        // (round logout-cancel-relaunch); never after the user's own Quit. The user's
        // Relaunch: the guardian opens it again at once after a clean exit.
        let marker = logout_watch::quit_marker(head_start, logout_reason, user_quit, relaunch);
        let for_logout = marker == logout_watch::LOGOUT_MARK;
        if for_logout {
            tracing::info!(reason = %logout_watch::four_cc(reason.unwrap_or(0)), clean = ok, "quit for a logout, restart or shutdown: the guardian opens the app again if it is cancelled");
        } else if relaunch {
            tracing::info!(clean = ok, "quit to relaunch: the guardian opens the app again after a clean exit");
        }
        if ok {
            safety::mark_clean_exit(marker);
        } else {
            // Unclean at a logout too (round logout-cancel): the parked file says so, and the
            // guardian listens for the cancel through its recovery watch.
            if for_logout {
                safety::mark_logout_quit();
            }
            if safety::passed_on() {
                // Only handed-over windows still away (round 8N): this app's guardian takes them over.
                tracing::info!("handed-over windows still away: this app's guardian takes them over");
            } else if safety::only_ordered_out() {
                // Only children their apps closed while parked: nothing can bring one back.
                // No clean-exit marker (the guardian waits for each), and no error.
                tracing::info!("only windows their apps closed while parked are left in the corner: the guardian keeps waiting for them; the quit counts as clean");
            } else {
                tracing::error!("not every window could be restored; the guardian will scan after exit");
            }
        }
        ctl::remove_socket();
        // No app is left with its enhanced UI off by us (round enhanced-ui).
        stage_manager::platform::enhanced_ui::restore_all("quit");
        // A ready update installs at the user's own Quit, not reopened (the owner's go 11-09); main
        // thread only (the signal watcher's exit installs nothing).
        stage_manager::ui::shell::install_on_quit(user_quit, ok || safety::only_ordered_out(), head_start || logout_reason);
        // An update ready to install: its helper waits for this process to exit (8C).
        mac_app_updater::updater::launch_pending_helper();
        // A capture still in flight at exit makes macOS alert about screen access. Before the
        // counts, so the captures it waits for are in them.
        capture::quiesce(CAPTURE_QUIESCE);
        logging::write_counts("quit");
        tracing::info!("bye");
        // The launchd agent's unregistering left for the quit while this copy is its job (launch
        // at login turned off, or moved to the login item): last, since it ends the job.
        login_item::at_exit();
        std::process::exit(code);
    }

    /// How long a problem mark waits for each of the WM thread's dumps.
    const MARK_DUMP_WAIT: Duration = Duration::from_secs(3);

    /// Writes a problem mark: the note, `ctl state` and `ctl dump` (each, or that the WM
    /// thread did not answer: a hung WM thread is worth marking too) and the recent detailed
    /// lines, window titles hashed unless `[log] titles` is on. Runs off the main thread.
    fn mark_problem(wm: &WmHandle, note: &str) -> serde_json::Value {
        let ask = |cmd: Command| {
            wm.ctl(cmd, MARK_DUMP_WAIT)
                .map(logging::mark_section)
                .unwrap_or_else(|| "the WM thread did not answer".to_string())
        };
        let sections = [("state", ask(Command::State)), ("dump", ask(Command::Dump))];
        match logging::write_mark(note, &sections) {
            Ok(m) => json!({ "ok": true, "at": m.at, "file": m.file }),
            Err(e) => ctl::error_reply(&e),
        }
    }

    /// The version `ping` answers with: the one this binary was built as. A test build
    /// (`update-test`) answers with its bundle's version instead, so that a copy relabelled as
    /// a later release (`scripts/test-update-quit.sh`) answers as that release would; the
    /// installer helper takes the new version as running only once `ping` says its version.
    fn ping_version() -> String {
        #[cfg(feature = "update-test")]
        if let Some(version) = stage_manager::ui::about::bundle_info("CFBundleShortVersionString") {
            return version;
        }
        env!("CARGO_PKG_VERSION").to_string()
    }

    fn ctl_handler(wm: WmHandle) -> ctl::Handler {
        Arc::new(move |cmd, peer| match cmd {
            Command::Ping => json!({
                "ok": true,
                "pong": true,
                "pid": std::process::id(),
                "version": ping_version(),
                // The bundle's build number and the commit it was built from (bundle.sh);
                // null outside a bundle.
                "build": stage_manager::ui::about::bundle_info("CFBundleVersion"),
                "commit": stage_manager::ui::about::bundle_info(stage_manager::ui::about::COMMIT_KEY),
                // A launch during a quit waits for it instead of handing off (the review of 8A, M1).
                "quitting": QUITTING.load(Ordering::SeqCst),
                "uptime_ms": STARTED.get().map(|t| t.elapsed().as_millis() as u64),
                "apple_stage_manager_on": native_settings::apple_stage_manager_enabled(&native_settings::current()),
            }),
            // On this thread, never the WM thread's: a busy WM thread never keeps an old
            // guardian waiting (round 8N).
            Command::TakeWatch(offer) => handoff::take(&offer, QUITTING.load(Ordering::SeqCst), peer.trust()),
            Command::Settings => {
                DispatchQueue::main().exec_async(shell::show_settings);
                json!({ "ok": true })
            }
            Command::Quit => {
                DispatchQueue::main().exec_async(quit);
                json!({ "ok": true, "quitting": true })
            }
            Command::Mark(note) => {
                let reply = mark_problem(&wm, &note);
                let at = reply["at"].as_str().map(str::to_string);
                if at.is_some() {
                    DispatchQueue::main().exec_async(move || {
                        with_app(|app| {
                            app.last_mark = at;
                            app.refresh_menu();
                        })
                    });
                }
                reply
            }
            Command::DebugMenuQuit => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-menu-quit needs STAGE_MANAGER_TEST=1");
                }
                // The menu's path: the user's Quit, run while the app state is borrowed.
                DispatchQueue::main().exec_async(|| {
                    stage_manager::ui::app_menu::note_user_quit();
                    with_app(|app| app.on_menu(MenuAction::Quit))
                });
                json!({ "ok": true, "quitting": true })
            }
            Command::DebugUpdate => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-update needs STAGE_MANAGER_TEST=1");
                }
                #[cfg(feature = "update-test")]
                {
                    DispatchQueue::main().exec_async(stage_manager::ui::shell::debug_install);
                    json!({ "ok": true, "checking": true })
                }
                #[cfg(not(feature = "update-test"))]
                ctl::error_reply("debug-update needs a build with the update-test feature")
            }
            Command::DebugPanic => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-panic needs STAGE_MANAGER_TEST=1");
                }
                tracing::warn!("debug-panic: panicking on the main thread");
                DispatchQueue::main().exec_async(|| panic!("debug-panic requested over ctl"));
                json!({ "ok": true, "panicking": true })
            }
            Command::DebugEngineFail(word) => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-engine-fail needs STAGE_MANAGER_TEST=1");
                }
                use stage_manager::platform::spaces::engine::{self as spaces_engine, FailMode};
                let Some(mode) = FailMode::parse(&word) else { return ctl::error_reply("debug-engine-fail takes next, hide, show, park, all or off") };
                spaces_engine::shared().fail_calls(mode);
                json!({ "ok": true, "engine": window_engine::current().kind().name(), "mode": word })
            }
            Command::DebugMissionPick { id, hover } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-mission-pick needs STAGE_MANAGER_TEST=1");
                }
                stage_manager::platform::test_press::mission_pick(id, hover)
            }
            Command::DebugClick { x, y, shift, hold_ms } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-click needs STAGE_MANAGER_TEST=1");
                }
                match input::click(stage_manager::engine::geometry::Point::new(x, y), shift, hold_ms.map(Duration::from_millis)) {
                    Ok(()) => json!({ "ok": true }),
                    Err(e) => ctl::error_reply(&e),
                }
            }
            Command::DebugArrivingClick { x, y, hold_ms } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-arriving-click needs STAGE_MANAGER_TEST=1");
                }
                // Posted from this thread, never the WM thread's: the press waits in its tap
                // for the WM thread to land the switch's windows.
                match input::arriving_click(stage_manager::engine::geometry::Point::new(x, y), hold_ms.map(Duration::from_millis)) {
                    Ok(()) => json!({ "ok": true }),
                    Err(e) => ctl::error_reply(&e),
                }
            }
            Command::DebugDesktop { at, double, to, hold } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-desktop needs STAGE_MANAGER_TEST=1");
                }
                let posted = match to {
                    Some(to) => input::desktop_drag(at, to),
                    None => input::desktop_click(at, double, hold.map(Duration::from_millis)),
                };
                match posted {
                    Ok(()) => json!({ "ok": true }),
                    Err(e) => ctl::error_reply(&e),
                }
            }
            Command::DebugHover { x, y, ms } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-hover needs STAGE_MANAGER_TEST=1");
                }
                match input::hover(stage_manager::engine::geometry::Point::new(x, y), Duration::from_millis(ms.min(5000))) {
                    Ok(()) => json!({ "ok": true }),
                    Err(e) => ctl::error_reply(&e),
                }
            }
            Command::DebugPointerBack => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-pointer-back needs STAGE_MANAGER_TEST=1");
                }
                input::pointer_back();
                json!({ "ok": true })
            }
            Command::DebugSpace { direction, numpad } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-space needs STAGE_MANAGER_TEST=1");
                }
                debug_space(&wm, direction, numpad)
            }
            Command::DebugToggleStrip => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-toggle-strip needs STAGE_MANAGER_TEST=1");
                }
                json!({ "ok": wm.send(WmCommand::ToggleStrip) })
            }
            Command::DebugStrip => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-strip needs STAGE_MANAGER_TEST=1");
                }
                let mut probe = serde_json::Value::Null;
                DispatchQueue::main().exec_sync(|| probe = strip::probe());
                json!({ "ok": true, "strip": probe })
            }
            Command::DebugOverlay { region } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-overlay needs STAGE_MANAGER_TEST=1");
                }
                let mut overlay = None;
                DispatchQueue::main().exec_sync(|| overlay = strip::overlay_window());
                let Some((number, origin)) = overlay else {
                    return json!({ "ok": true, "shown": false });
                };
                // The pictures a switch's cover in the park corner stands for, within the
                // region (8L4): the patch's picture of the wallpaper and the desktop's still.
                let mut pictures = (None, None);
                if let Some(r) = region {
                    let mean = |p: Option<(objc2_core_foundation::CFRetained<objc2_core_graphics::CGImage>, f64)>| p.and_then(|(i, _)| stage_manager::platform::pixels::mean_rgba(&i));
                    // The main display's (the test tool's screen).
                    let screen = objc2_core_graphics::CGMainDisplayID();
                    DispatchQueue::main().exec_sync(|| {
                        pictures = (
                            mean(stage_manager::ui::corner_patch::cover_image(screen, r)),
                            mean(stage_manager::platform::desktop_shot::image(screen, r)),
                        );
                    });
                }
                match stage_manager::platform::self_capture::read_back(number as u32, origin, region, Duration::from_secs(3)) {
                    Ok(b) => json!({
                        "ok": true,
                        "shown": true,
                        "bounds": b.bounds,
                        "mean": b.mean,
                        "wallpaper": pictures.0,
                        "still": pictures.1,
                    }),
                    Err(e) => ctl::error_reply(&e),
                }
            }
            Command::DebugGlass { region } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-glass needs STAGE_MANAGER_TEST=1");
                }
                let mut pane = None;
                DispatchQueue::main().exec_sync(|| pane = strip::strip_window());
                let Some((number, origin)) = pane else {
                    return json!({ "ok": true, "shown": false });
                };
                match stage_manager::platform::self_capture::read_back(number as u32, origin, Some(region), Duration::from_secs(3)) {
                    Ok(b) => json!({ "ok": true, "shown": true, "bounds": b.bounds, "mean": b.mean }),
                    Err(e) => ctl::error_reply(&e),
                }
            }
            Command::DebugStripHover { at } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-strip-hover needs STAGE_MANAGER_TEST=1");
                }
                let mut shown = false;
                DispatchQueue::main().exec_sync(|| shown = strip::debug_hover(at));
                json!({ "ok": true, "shown": shown })
            }
            Command::DebugCmdM => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-cmd-m needs STAGE_MANAGER_TEST=1");
                }
                let own = std::process::id() as i32;
                let front = apps::frontmost_pid();
                if !front.is_some_and(|p| p != own && input::test_pids().contains(&p)) {
                    return ctl::error_reply(&format!("debug-cmd-m: the frontmost app (pid {front:?}) is not a STAGE_MANAGER_ONLY app; refused"));
                }
                match space_keys::post_with_command(stage_manager::engine::minimize_press::KEY_M) {
                    Ok(()) => {
                        tracing::info!(front = ?front, "debug-cmd-m: Cmd-M typed");
                        json!({ "ok": true })
                    }
                    Err(e) => ctl::error_reply(&e),
                }
            }
            Command::DebugExpose { which } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-expose needs STAGE_MANAGER_TEST=1");
                }
                debug_expose(which)
            }
            Command::DebugAlert(act) => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-alert needs STAGE_MANAGER_TEST=1");
                }
                debug_alert(act)
            }
            Command::DebugDrag { points, shift, hold_ms } => {
                if std::env::var_os(TEST_ENV).is_none() {
                    return ctl::error_reply("debug-drag needs STAGE_MANAGER_TEST=1");
                }
                match input::drag(&points, shift, Duration::from_millis(hold_ms.min(5000))) {
                    Ok(()) => json!({ "ok": true }),
                    Err(e) => ctl::error_reply(&e),
                }
            }
            other => wm
                .ctl(other, Duration::from_secs(4))
                .unwrap_or_else(|| ctl::error_reply("WM thread did not answer")),
        })
    }

    /// `ctl debug-alert`: the test alert of [`alert_check`] shown, closed or looked at on the
    /// main thread; Return or Escape typed from this (ctl) thread, to this process alone and
    /// only while the test alert is the key window, so the main thread is free to take it.
    fn debug_alert(act: AlertAct) -> serde_json::Value {
        let keycode = match act {
            AlertAct::Look => return on_main(alert_check::look),
            AlertAct::Show { two } => {
                return on_main(move |mtm| {
                    alert_check::show(mtm, two);
                    alert_check::look(mtm)
                });
            }
            AlertAct::Close => {
                return on_main(|mtm| {
                    alert_check::close();
                    alert_check::look(mtm)
                });
            }
            AlertAct::Return => space_keys::RETURN_KEY,
            AlertAct::Escape => space_keys::ESCAPE_KEY,
        };
        if on_main(|mtm| json!(alert_check::key_window(mtm))) != json!(true) {
            return ctl::error_reply("debug-alert: the test alert is not open as the key window; no key typed");
        }
        match space_keys::post_plain_to(std::process::id() as i32, keycode) {
            Ok(()) => {
                tracing::info!(keycode, "debug-alert: key typed to the test alert");
                json!({ "ok": true, "key": if keycode == space_keys::RETURN_KEY { "return" } else { "escape" } })
            }
            Err(e) => ctl::error_reply(&e),
        }
    }

    /// Runs `f` on the main thread and waits for its reply (from a ctl connection thread).
    fn on_main(f: impl FnOnce(MainThreadMarker) -> serde_json::Value + Send) -> serde_json::Value {
        let mut reply = ctl::error_reply("the main thread did not answer");
        DispatchQueue::main().exec_sync(|| {
            if let Some(mtm) = MainThreadMarker::new() {
                reply = f(mtm);
            }
        });
        reply
    }

    /// `ctl debug-expose`: types Mission Control's own shortcut as the user's settings have
    /// it (or Escape) at the HID tap. The test watches the window server for the outcome.
    fn debug_expose(which: Option<Expose>) -> serde_json::Value {
        let Some(which) = which else {
            return match space_keys::post_plain(space_keys::ESCAPE_KEY) {
                Ok(()) => {
                    tracing::info!("debug-expose: Escape typed");
                    json!({ "ok": true, "key": "escape" })
                }
                Err(e) => ctl::error_reply(&e),
            };
        };
        let key = SpaceKey::read_expose(which);
        if let Err(e) = space_keys::post(&key, false) {
            return ctl::error_reply(&e);
        }
        tracing::info!(which = which.name(), key = key.describe(), "debug-expose: shortcut typed");
        json!({ "ok": true, "which": which.name(), "key": key.describe(), "key_from_settings": key.from_settings })
    }

    /// The Space shown as the engine sees it.
    fn space_view(wm: &WmHandle) -> Option<SpaceView> {
        wm.ctl(Command::Space, Duration::from_secs(2)).and_then(|v| SpaceView::from_json(&v))
    }

    /// `ctl debug-space`: types the Desktop switch shortcut at the HID tap, then waits up to
    /// [`ctl::SPACE_WAIT`] for the engine to handle the Space change. Runs on a ctl
    /// connection thread (never the main thread: the change notification comes there).
    fn debug_space(wm: &WmHandle, direction: Direction, numpad: bool) -> serde_json::Value {
        let Some(before) = space_view(wm) else {
            return ctl::error_reply("the engine did not say which Space shows");
        };
        if before.settling {
            return ctl::error_reply("a Space change is still settling");
        }
        let key = SpaceKey::read(direction);
        if let Err(e) = space_keys::post(&key, numpad) {
            return ctl::error_reply(&e);
        }
        tracing::info!(direction = direction.name(), key = key.describe(), numpad, "debug-space: shortcut typed");
        let start = Instant::now();
        let mut last = before;
        loop {
            std::thread::sleep(Duration::from_millis(150));
            if let Some(now) = space_view(wm) {
                last = now;
                if now.moved_from(&before) {
                    break;
                }
            }
            if start.elapsed() >= ctl::SPACE_WAIT {
                break;
            }
        }
        let changed = last.moved_from(&before);
        tracing::info!(changed, from = before.space, to = last.space, fullscreen = last.fullscreen, "debug-space");
        json!({
            "ok": true,
            "changed": changed,
            "before": before,
            "after": last,
            "ms": start.elapsed().as_millis() as u64,
            "key": key.describe(),
            "key_from_settings": key.from_settings,
            "numpad": numpad,
        })
    }

    fn on_signal(_sig: i32) {
        let grace = shutdown_timeout(safety::registry_len()) + SIGNAL_GRACE_EXTRA;
        DispatchQueue::main().exec_async(quit);
        std::thread::sleep(grace);
        tracing::error!("main thread did not quit after a signal; unparking from the signal watcher");
        QUITTING.store(true, Ordering::SeqCst);
        let ok = registry_then_leftovers("signal");
        finish_exit(ok, 1);
    }

    /// Runs the menu bar app until Quit.
    pub fn run() -> ExitCode {
        let _ = STARTED.set(Instant::now());
        logging::init(logging::Process::App);
        safety::install_panic_hook();
        tracing::info!(
            version = env!("CARGO_PKG_VERSION"),
            build = stage_manager::ui::about::bundle_info("CFBundleVersion").as_deref().unwrap_or(""),
            commit = stage_manager::ui::about::bundle_info(stage_manager::ui::about::COMMIT_KEY).as_deref().unwrap_or(""),
            pid = std::process::id(),
            "Stage Manager starting"
        );
        // How it was started, and how long after the login (rounds early-start, reopen-list:
        // the open event, once AppKit has it, tells a login item from macOS's reopen).
        tracing::info!(
            started = login_item::started().name(),
            login_ago_s = login_item::since_login().map(|d| d.as_secs()),
            "launched"
        );
        if let Some(home) = paths::custom_home() {
            tracing::info!("STAGE_MANAGER_HOME={}", home.display());
        }
        let Some(mtm) = MainThreadMarker::new() else {
            tracing::error!("not on the main thread");
            return ExitCode::FAILURE;
        };

        // One copy at a time, claimed before the WM thread, the guardian or any observer
        // starts (review M1 and High 1): the lock, a copy answering, then the socket bound.
        match instance::claim() {
            Launch::Manage => {}
            Launch::HandOff | Launch::Wait => return ExitCode::SUCCESS,
            Launch::Leave => return ExitCode::FAILURE,
        }
        let listener = match ctl::bind() {
            Ok(l) => l,
            Err(e) => {
                tracing::error!("cannot own the ctl socket ({e}); not managing windows beside another copy");
                return ExitCode::FAILURE;
            }
        };

        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

        // Which window engine runs (1.9): the launch probe (a trial Space with a panel of
        // our own) and `[windows] engine`, decided here at every launch, before any window
        // is managed; logged with the reason, in `ctl state`.
        let engine_config = stage_manager::config::last_good::read_in_force(&paths::config_file()).windows.engine;
        window_engine::choose_at_launch(mtm, engine_config);

        controller::set_ui_sink(|update| {
            DispatchQueue::main().exec_async(move || with_app(|app| app.on_ui(update)));
        });
        let wm = match WmHandle::spawn() {
            Ok(wm) => wm,
            Err(e) => {
                tracing::error!("cannot start the WM thread: {e}");
                return ExitCode::FAILURE;
            }
        };
        let _ = WM.set(wm.clone());
        // The window server's notices (every engine of ours; registered at the choice above).
        let wm_notices = wm.clone();
        stage_manager::platform::server_notices::set_sink(move |burst| {
            wm_notices.send(WmCommand::ServerNotice(burst));
        });
        guardian::spawn();
        let wm_signals = wm.clone();
        if let Err(e) = safety::watch_signals(move |sig| {
            let _ = &wm_signals;
            on_signal(sig);
        }) {
            tracing::error!("cannot watch signals: {e}");
        }

        let wm_strip = wm.clone();
        strip_model::set_event_sink(move |event| {
            wm_strip.send(WmCommand::Strip(event));
        });
        let wm_keys = wm.clone();
        hotkeys::install(move |command| {
            wm_keys.send(WmCommand::Hotkey(command));
        });
        // The pointer in the Dock, a hotkey's modifiers down: a switch's pictures taken ahead.
        let wm_likely = wm.clone();
        switch_likely::install(move |sign| {
            wm_likely.send(WmCommand::SwitchLikely(sign));
        });

        let wm_events = wm.clone();
        let to_wm = move |event| {
            // A logout slowed by apps saving stays under way while apps still quit (the 1.7
            // review): the reopen list's clock here, the head start's on the WM thread.
            if matches!(event, apps::AppEvent::Terminated(_)) {
                shell::app_quit(Instant::now());
            }
            wm_events.send(WmCommand::App(event, Instant::now()));
        };
        // A live check's late notices (round stale-activations; the fixtures' runs only).
        let workspace = match apps::debug_activation_delay() {
            Some(delay) => {
                tracing::info!(delay_ms = delay.as_millis() as u64, "test: activation notices held before they go to the WM thread");
                apps::observe_workspace(apps::delayed_activations(delay, to_wm))
            }
            None => apps::observe_workspace(to_wm),
        };
        // The running apps once their launches and quits are observed (the review's K10): an
        // app that finished launching before the observers were in was in neither. One seen
        // in both is observed once.
        wm.send(WmCommand::Apps(apps::running_regular_apps()));
        let wm_spaces = wm.clone();
        let spaces = apps::observe_space_changes(move || {
            strip::space_changed();
            stage_manager::ui::card_glass::space_changed();
            if let Some(mtm) = MainThreadMarker::new() {
                stage_manager::ui::corner_patch::space_changed(mtm);
            }
            wm_spaces.send(WmCommand::SpaceChanged(Instant::now()));
        });
        // A display change heard as AppKit has it, not up to a second later at the poll: its
        // settle starts before macOS's activation that follows it (Mail, 0.4 s after the lid).
        let screens = apps::observe_screen_parameters(|| {
            tracing::debug!("screen parameters changed: the displays are read now");
            with_app(App::send_display_if_changed);
        });
        let appearance = apps::observe_appearance(|| {
            // Windows that follow the system's appearance change with it: read again.
            stage_manager::platform::window_look::appearance_changed();
            // The cards' app icons follow it, as the Dock's do.
            stage_manager::ui::strip::icons_changed();
            // And their pictures: the windows redraw in the new look.
            stage_manager::ui::strip::pictures_changed();
            if let Some(mtm) = MainThreadMarker::new() {
                stage_manager::ui::corner_patch::appearance_changed(mtm);
            }
        });

        // The logout's head start (8F, the review's M3; 8H: at the first of its signals): at a
        // logout, restart or shutdown the WM thread brings every window back, checks for
        // leftovers and saves the stages at once, so windows are at their real frames as early
        // as possible before apps save theirs for "Reopen windows when logging back in", and
        // nothing is arranged until the quit (the freeze). The app does not quit then: an app
        // that quits before macOS asks may not be reopened at the next login. macOS's quit
        // (`applicationShouldTerminate:`, as in 1.2.0) finds the work done and only exits; a
        // cancel signal resumes at once, and a logout cancelled without one ends the hold two
        // minutes after its latest signal (a fresh start). Each signal is timed here, as it
        // arrives.
        // The same signal then turns the app regular, on this thread, so macOS lists it with
        // the apps it reopens at login (round reopen-list, `[app] reopen_with_apps`).
        let wm_power = wm.clone();
        let power_off = apps::observe_logout(mtm, move |name, signal| {
            let at = Instant::now();
            wm_power.logout_signal(name, signal, at);
            shell::logout_signal(signal, at);
        });

        // No system prompts at launch: the welcome window (or the menu) asks, on a click.
        let permissions = PermissionState::current();
        tracing::info!(
            accessibility = permissions.accessibility,
            screen_recording = permissions.screen_recording,
            prompts = permissions::prompts_allowed(),
            "permissions at launch"
        );
        let settings = native_settings::refresh().unwrap_or_else(native_settings::current);
        warn_if_apple_stage_manager(&settings);
        wm.send(WmCommand::NativeSettings(settings.clone()));

        let input_monitor = monitor_input(mtm, &wm);

        if let Err(e) = ctl::serve(listener, ctl_handler(wm.clone())) {
            tracing::error!("ctl socket unavailable: {e}");
        }

        let tick = RcBlock::new(|_timer: NonNull<NSTimer>| with_app(App::poll));
        // SAFETY: the block runs on the main run loop only.
        let timer = unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(POLL_SECONDS, true, &tick) };

        let menu = StatusMenu::new(mtm);
        let mut state = App {
            menu,
            wm: wm.clone(),
            permissions,
            settings,
            strip_visible: true,
            config_error: None,
            follows_apple: false,
            last_mark: None,
            hotkeys: None,
            thumbnail_interval_ms: None,
            capture_refused: false,
            ax_blind: false,
            displays: Vec::new(),
            _workspace: workspace,
            _spaces: spaces,
            _screens: screens,
            _appearance: appearance,
            _power_off: power_off,
            input: input_monitor,
            _timer: timer,
        };
        state.send_display_if_changed();
        state.refresh_menu();
        APP.with(|a| *a.borrow_mut() = Some(state));
        // The loaded config's interval follows in the first UiUpdate::Config.
        strip::install(mtm, Config::default().strip.thumbnail_interval_ms);
        status_menu::set_action_handler(|action| with_app(|app| app.on_menu(action)));
        let hooks = shell::Hooks {
            set_menu_icon: |visible| with_app(|app| app.menu.set_visible(visible)),
            refresh_menu: || with_app(|app| app.refresh_menu()),
            poll_now: || with_app(App::poll),
            quit,
        };
        let raw = native_settings::current();
        shell::install(mtm, wm.clone(), hooks, permissions, raw);

        if permissions.accessibility {
            wm.send(WmCommand::Accessibility(true));
        } else {
            tracing::warn!("Accessibility not granted; observation starts once it is");
        }

        app.run();
        ExitCode::SUCCESS
    }

    /// `probe-windows <bundle-id>...`: the window server's view of those apps' windows
    /// (`--all`: every app's). Sampling (`--every MS --for MS`), `--focus` adds to each
    /// sample the window the keyboard goes to (the frontmost app's focused window, through
    /// Accessibility) and when it was read.
    pub fn probe_windows(args: &[String]) -> ExitCode {
        let usage = || {
            eprintln!("usage: stage-manager probe-windows [--every MS --for MS [--focus]] <bundle-id>... | --all");
            ExitCode::from(2)
        };
        let (sampling, args) = match args {
            [every, e, r#for, f, rest @ ..] if every == "--every" && r#for == "--for" => {
                match (e.parse::<u64>(), f.parse::<u64>()) {
                    (Ok(e), Ok(f)) if e > 0 => (Some((Duration::from_millis(e), Duration::from_millis(f))), rest),
                    _ => return usage(),
                }
            }
            _ => (None, args),
        };
        let (focus, args) = match args {
            [flag, rest @ ..] if flag == "--focus" && sampling.is_some() => (true, rest),
            _ => (false, args),
        };
        if args.is_empty() {
            return usage();
        }
        let all = args.len() == 1 && args[0] == "--all";
        let pids: Vec<i32> = args
            .iter()
            .flat_map(|bundle| NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(bundle)))
            .map(|a| a.processIdentifier())
            .collect();
        // Under the Spaces engine's test switch each window also says whether the window
        // server lists it in a stage Space (`staged`); the Corner engine's output is as ever.
        let spaces = stage_manager::platform::spaces::engine::from_env() == Some(stage_manager::platform::window_engine::EngineKind::Spaces);
        let look = || {
            let list = windows::list_windows();
            let z = windows::z_order(&list);
            let wanted: Vec<&windows::CgWindow> = list.iter().filter(|w| all || pids.contains(&w.pid)).collect();
            let staged = if spaces { stage_manager::platform::spaces::engine::staged(&wanted.iter().map(|w| w.id).collect::<Vec<_>>()) } else { Default::default() };
            wanted
                .iter()
                .map(|w| {
                    let mut out = json!({
                        "id": w.id,
                        "pid": w.pid,
                        "layer": w.layer,
                        "onscreen": w.onscreen,
                        "alpha": w.alpha,
                        "bounds": w.bounds,
                        "z": z.get(&w.id),
                    });
                    if spaces {
                        out["staged"] = json!(staged.contains(&w.id));
                    }
                    out
                })
                .collect::<Vec<_>>()
        };
        let mut samples = Vec::new();
        if let Some((every, span)) = sampling {
            let start = Instant::now();
            let mut due = start;
            while start.elapsed() <= span {
                let clock = || SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
                let t = clock();
                let mut sample = json!({ "t": t, "windows": look() });
                if focus && let Some(obj) = sample.as_object_mut() {
                    obj.insert("focused".into(), json!(controller::focused_window()));
                    obj.insert("tf".into(), json!(clock()));
                }
                samples.push(sample);
                due += every;
                std::thread::sleep(due.saturating_duration_since(Instant::now()));
            }
        }
        let out = look();
        // The main display, with its visible frame (the park zone sits above a bottom Dock).
        let mut display = json!(desktop::cg_display_bounds().first().copied());
        if let (Some(mtm), Some(obj)) = (MainThreadMarker::new(), display.as_object_mut())
            && let Some(main) = desktop::main_display(mtm)
        {
            obj.insert("visible".into(), json!(main.visible));
        }
        let mut reply = json!({ "ok": true, "pids": pids, "display": display, "windows": out });
        if sampling.is_some()
            && let Some(obj) = reply.as_object_mut()
        {
            obj.insert("samples".into(), json!(samples));
        }
        println!("{reply}");
        ExitCode::SUCCESS
    }

    /// `probe-screen`: the on-screen windows covering the whole main display (menu bar
    /// included), as a full-screen app's Space shows one (`covering`: layer 0; pids and
    /// bounds only), and those above or below the windows' layer (`overlays`: the owner's
    /// process name, never a window title; Mission Control and App Exposé show one of the
    /// Dock's, the Mission Control check's sign that they are up).
    pub fn probe_screen() -> ExitCode {
        let display = desktop::cg_display_bounds().first().copied();
        let list = windows::list_windows();
        let over = |layer0: bool| -> Vec<serde_json::Value> {
            display
                .map(|d| {
                    list.iter()
                        .filter(|w| w.onscreen && (w.layer == 0) == layer0 && fullscreen::covers_display(w.bounds, d))
                        .map(|w| {
                            if layer0 {
                                json!({ "id": w.id, "pid": w.pid, "bounds": w.bounds })
                            } else {
                                json!({ "id": w.id, "pid": w.pid, "owner": w.owner, "layer": w.layer, "alpha": w.alpha })
                            }
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        let out = json!({ "ok": display.is_some(), "display": display, "covering": over(true), "overlays": over(false) });
        println!("{out}");
        ExitCode::SUCCESS
    }

    /// `debug-post-space left|right [numpad]` (test only): types the Desktop switch shortcut
    /// once and exits. Launched through LaunchServices (`open -n`) it has the app's
    /// Accessibility, so a test can switch Desktops while the app itself is down (the
    /// guardian drill). It never serves the ctl socket, so a guardian does not take it for
    /// Stage Manager running again. The outcome is appended to `post-space.log` in the log
    /// directory.
    pub fn post_space(args: &[String]) -> ExitCode {
        if std::env::var_os(TEST_ENV).is_none() {
            eprintln!("debug-post-space needs STAGE_MANAGER_TEST=1");
            return ExitCode::from(2);
        }
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        let (direction, numpad) = match words.as_slice() {
            [d] => (Direction::parse(d), false),
            [d, "numpad"] => (Direction::parse(d), true),
            _ => (None, false),
        };
        let Some(direction) = direction else {
            eprintln!("usage: stage-manager debug-post-space left|right [numpad]");
            return ExitCode::from(2);
        };
        let key = SpaceKey::read(direction);
        let result = space_keys::post(&key, numpad);
        let line = json!({
            "pid": std::process::id(),
            "direction": direction.name(),
            "key": key.describe(),
            "numpad": numpad,
            "accessibility": permissions::accessibility_trusted(),
            "ok": result.is_ok(),
            "error": result.as_ref().err(),
        });
        println!("{line}");
        let log = paths::log_dir().join("post-space.log");
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
            use std::io::Write as _;
            let _ = writeln!(f, "{line}");
        }
        if result.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
    }
}
