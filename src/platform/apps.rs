//! Running applications from `NSWorkspace`: a snapshot of regular apps and the launch /
//! terminate / activate / hide / unhide notifications, observed on the main thread and handed
//! on as plain Rust values; the active Space changing (`activeSpaceDidChangeNotification`);
//! the screens changing (`didChangeScreenParametersNotification`);
//! an app's state by its pid (`NSRunningApplication`, public API, any thread); a logout,
//! restart or shutdown coming or cancelled
//! ([`observe_logout`]: `loginwindow`'s distributed notifications and notify(3) names, and
//! `willPowerOffNotification`); when the login session began (`loginwindow`'s start).

use std::cell::RefCell;
use std::ffi::{CString, c_char, c_int};
use std::ptr::NonNull;
use std::time::Instant;

use block2::{Block, RcBlock};
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::{MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplicationActivationPolicy, NSApplicationDidChangeScreenParametersNotification, NSRunningApplication, NSWorkspace, NSWorkspaceActiveSpaceDidChangeNotification,
    NSWorkspaceApplicationKey, NSWorkspaceDidActivateApplicationNotification, NSWorkspaceDidHideApplicationNotification,
    NSWorkspaceDidLaunchApplicationNotification, NSWorkspaceDidTerminateApplicationNotification,
    NSWorkspaceDidUnhideApplicationNotification, NSWorkspaceWillLaunchApplicationNotification, NSWorkspaceWillPowerOffNotification,
};
use objc2_foundation::{
    MainThreadMarker, NSDistributedNotificationCenter, NSNotification, NSNotificationCenter, NSNotificationName,
    NSNotificationSuspensionBehavior, NSObject, NSOperationQueue, NSString,
};
use serde::Serialize;

use crate::engine::stand_down::{Channel, Signal, signals_to_observe};

/// A running application.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AppInfo {
    pub pid: i32,
    pub bundle_id: Option<String>,
    pub name: Option<String>,
}

impl AppInfo {
    /// The bundle id, or `"?"` for logs.
    pub fn bundle_or_unknown(&self) -> &str {
        self.bundle_id.as_deref().unwrap_or("?")
    }
}

/// An `NSWorkspace` application event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppEvent {
    /// An app is about to launch (every activation policy: the Apple mode hides a newly
    /// opened app this early, `platform::apple::launch_hide`, and asks the policy itself).
    WillLaunch(AppInfo),
    Launched(AppInfo),
    Terminated(AppInfo),
    /// The app became frontmost; the instant is when the main thread got the notice (the
    /// switch it causes logs how long after it went out: `since_activation_ms`).
    Activated(AppInfo, Instant),
    /// The app was hidden (⌘H, Hide Others).
    Hidden(AppInfo),
    /// The app was unhidden (an activation of a hidden app, Show All).
    Unhidden(AppInfo),
}

fn info_of(app: &NSRunningApplication) -> AppInfo {
    AppInfo {
        pid: app.processIdentifier(),
        bundle_id: app.bundleIdentifier().map(|s| s.to_string()),
        name: app.localizedName().map(|s| s.to_string()),
    }
}

fn is_regular(app: &NSRunningApplication) -> bool {
    app.activationPolicy() == NSApplicationActivationPolicy::Regular
}

/// Every running app with the regular activation policy (main thread).
pub fn running_regular_apps() -> Vec<AppInfo> {
    NSWorkspace::sharedWorkspace()
        .runningApplications()
        .iter()
        .filter(|a| is_regular(a) && !a.isTerminated())
        .map(|a| info_of(&a))
        .collect()
}

/// Keeps the workspace notification observers alive; dropping it unregisters them.
pub struct WorkspaceObservers {
    center: Retained<NSNotificationCenter>,
    tokens: Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
}

impl Drop for WorkspaceObservers {
    fn drop(&mut self) {
        for token in &self.tokens {
            // SAFETY: each token came from this center's addObserverForName.
            unsafe { self.center.removeObserver(token.as_ref()) };
        }
    }
}

/// A notification name, the event it becomes, whether only regular apps count, and whether
/// it changes which apps run (a launch or a quit: [`super::dock::apps_changed`]).
type Route = (&'static NSNotificationName, fn(AppInfo) -> AppEvent, bool, bool);

/// Observes will-launch / launch / terminate / activate / hide / unhide on the main queue and
/// calls `sink` with plain values. All but will-launch and terminate report regular apps only;
/// those two report every app (the receiver ignores pids it does not know, and the Apple
/// mode's hide at a launch asks the policy itself).
pub fn observe_workspace(sink: impl Fn(AppEvent) + 'static) -> WorkspaceObservers {
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    let sink = std::rc::Rc::new(sink);
    let main_queue = NSOperationQueue::mainQueue();
    // SAFETY: the notification names are valid framework statics.
    let names: [Route; 6] = unsafe {
        [
            (NSWorkspaceWillLaunchApplicationNotification, AppEvent::WillLaunch, false, true),
            (NSWorkspaceDidLaunchApplicationNotification, AppEvent::Launched, true, true),
            (NSWorkspaceDidTerminateApplicationNotification, AppEvent::Terminated, false, true),
            (NSWorkspaceDidActivateApplicationNotification, |a| AppEvent::Activated(a, Instant::now()), true, false),
            (NSWorkspaceDidHideApplicationNotification, AppEvent::Hidden, true, false),
            (NSWorkspaceDidUnhideApplicationNotification, AppEvent::Unhidden, true, false),
        ]
    };
    let mut tokens = Vec::new();
    for (name, make, regular_only, changes_apps) in names {
        let sink = sink.clone();
        let block = RcBlock::new(move |note: NonNull<NSNotification>| {
            // SAFETY: AppKit passes a live notification for the duration of the block.
            let note = unsafe { note.as_ref() };
            let Some(app) = running_app_of(note) else { return };
            if changes_apps {
                // Any app, regular or not: the running apps' paths are read again.
                super::dock::apps_changed();
            }
            if regular_only && !is_regular(&app) {
                return;
            }
            sink(make(info_of(&app)));
        });
        // SAFETY: the block runs on the main queue only, where `sink` lives.
        let token =
            unsafe { center.addObserverForName_object_queue_usingBlock(Some(name), None, Some(&main_queue), &block) };
        tokens.push(token);
    }
    WorkspaceObservers { center, tokens }
}

/// Observes `NSWorkspaceActiveSpaceDidChangeNotification` on the main queue: the user went
/// to another Space (Desktop or full-screen app), on any display. Calls `sink` each time.
pub fn observe_space_changes(sink: impl Fn() + 'static) -> WorkspaceObservers {
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    let main_queue = NSOperationQueue::mainQueue();
    let block = RcBlock::new(move |_note: NonNull<NSNotification>| sink());
    // SAFETY: the notification name is a valid framework static; the block runs on the
    // main queue only, where `sink` lives.
    let token = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceActiveSpaceDidChangeNotification),
            None,
            Some(&main_queue),
            &block,
        )
    };
    WorkspaceObservers { center, tokens: vec![token] }
}

/// Observes `NSApplicationDidChangeScreenParametersNotification` on the main queue: a
/// display came or went, moved, changed its resolution, or the menu bar or the Dock moved to
/// another screen. Calls `sink` each time, as AppKit has the new screens (the review's
/// two-screens 2: heard only by the once-a-second poll before, a change could be up to a
/// second old when its settle began, and macOS's activation after it switch stages).
pub fn observe_screen_parameters(sink: impl Fn() + 'static) -> WorkspaceObservers {
    let center = NSNotificationCenter::defaultCenter();
    let main_queue = NSOperationQueue::mainQueue();
    let block = RcBlock::new(move |_note: NonNull<NSNotification>| sink());
    // SAFETY: the notification name is a valid framework static; the block runs on the
    // main queue only, where `sink` lives.
    let token = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSApplicationDidChangeScreenParametersNotification),
            None,
            Some(&main_queue),
            &block,
        )
    };
    WorkspaceObservers { center, tokens: vec![token] }
}

/// A logout signal's handler: its name and meaning, on the main thread.
type LogoutSink = std::rc::Rc<dyn Fn(&str, Signal)>;

/// The distributed logout names listened for (with what each says) and their handler.
type LogoutNames = (Vec<(String, Signal)>, LogoutSink);

thread_local! {
    /// What [`LogoutListener`] hands its notifications to.
    static LOGOUT_SINK: RefCell<Option<LogoutNames>> = const { RefCell::new(None) };
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements; LogoutListener does not implement Drop.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "SMLogoutListener"]
    struct LogoutListener;

    // SAFETY: NSObjectProtocol has no safety requirements.
    unsafe impl NSObjectProtocol for LogoutListener {}

    impl LogoutListener {
        // SAFETY: a notification observer's signature, `- (void)name:(NSNotification *)note`.
        #[unsafe(method(logoutSignal:))]
        fn logout_signal(&self, note: &NSNotification) {
            let name = note.name().to_string();
            let sink = LOGOUT_SINK.with(|s| {
                s.borrow().as_ref().and_then(|(names, sink)| names.iter().find(|(n, _)| *n == name).map(|(_, sig)| (*sig, sink.clone())))
            });
            if let Some((signal, sink)) = sink {
                sink(&name, signal);
            }
        }
    }
);

impl LogoutListener {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        // SAFETY: NSObject's init on a freshly allocated instance.
        unsafe { msg_send![super(this), init] }
    }
}

unsafe extern "C" {
    /// notify(3): calls `handler` on `queue` each time `name` is posted.
    fn notify_register_dispatch(name: *const c_char, out_token: *mut c_int, queue: &DispatchQueue, handler: &Block<dyn Fn(c_int)>) -> u32;
    /// notify(3): stops a registration.
    fn notify_cancel(token: c_int) -> u32;
}

/// Keeps the logout observers alive; dropping it unregisters them.
pub struct LogoutObservers {
    distributed: Option<(Retained<NSDistributedNotificationCenter>, Retained<LogoutListener>)>,
    workspace: Option<WorkspaceObservers>,
    notify: Vec<c_int>,
}

impl Drop for LogoutObservers {
    fn drop(&mut self) {
        if let Some((center, listener)) = &self.distributed {
            // SAFETY: the listener was added to this center; it is removed from every name.
            unsafe { center.removeObserver_name_object(listener, None, None) };
        }
        for token in &self.notify {
            // SAFETY: each token came from notify_register_dispatch and is cancelled once.
            unsafe { notify_cancel(*token) };
        }
        LOGOUT_SINK.with(|s| s.borrow_mut().take());
    }
}

/// The test's own logout note: `STAGE_MANAGER_LOGOUT_NOTE`, honoured only with
/// `STAGE_MANAGER_TEST` set (a logout simulated without touching other apps).
fn logout_note(test: Option<std::ffi::OsString>, note: Option<String>) -> Option<String> {
    test?;
    note.map(|n| n.trim().to_string()).filter(|n| !n.is_empty())
}

/// Observes every logout signal on the main thread ([`signals_to_observe`]: `loginwindow`'s
/// distributed notifications, delivered at once even while the app is not active; its notify(3)
/// names; `NSWorkspaceWillPowerOffNotification`), or only the test's own note
/// (`STAGE_MANAGER_LOGOUT_NOTE` with `STAGE_MANAGER_TEST`). Calls `sink` with the signal's
/// name and meaning each time one arrives. A name that cannot be registered is logged and
/// skipped.
pub fn observe_logout(mtm: MainThreadMarker, sink: impl Fn(&str, Signal) + 'static) -> LogoutObservers {
    let note = logout_note(std::env::var_os("STAGE_MANAGER_TEST"), std::env::var("STAGE_MANAGER_LOGOUT_NOTE").ok());
    if let Some(note) = &note {
        tracing::info!(note = %note, "logout signals: the test's own note only (STAGE_MANAGER_LOGOUT_NOTE)");
    }
    let sink: LogoutSink = std::rc::Rc::new(sink);
    let signals = signals_to_observe(note.as_deref());
    let mut out = LogoutObservers { distributed: None, workspace: None, notify: Vec::new() };

    let distributed: Vec<(String, Signal)> =
        signals.iter().filter(|(c, _, _)| *c == Channel::Distributed).map(|(_, n, s)| (n.clone(), *s)).collect();
    if !distributed.is_empty() {
        let center = NSDistributedNotificationCenter::defaultCenter();
        let listener = LogoutListener::new(mtm);
        for (name, _) in &distributed {
            // SAFETY: the listener answers `logoutSignal:` with a notification observer's
            // signature; it is kept alive (and removed) by the returned value.
            unsafe {
                center.addObserver_selector_name_object_suspensionBehavior(
                    &listener,
                    sel!(logoutSignal:),
                    Some(&NSString::from_str(name)),
                    None,
                    NSNotificationSuspensionBehavior::DeliverImmediately,
                );
            }
        }
        LOGOUT_SINK.with(|s| *s.borrow_mut() = Some((distributed, sink.clone())));
        out.distributed = Some((center, listener));
    }

    for (channel, name, signal) in &signals {
        match channel {
            Channel::Distributed => {}
            Channel::Notify => match register_notify(name, *signal, sink.clone()) {
                Some(token) => out.notify.push(token),
                None => tracing::warn!(name = %name, "cannot listen for this logout signal (notify)"),
            },
            Channel::Workspace => {
                let center = NSWorkspace::sharedWorkspace().notificationCenter();
                let main_queue = NSOperationQueue::mainQueue();
                let (sink, name, signal) = (sink.clone(), name.clone(), *signal);
                let block = RcBlock::new(move |_note: NonNull<NSNotification>| sink(&name, signal));
                // SAFETY: the notification name is a valid framework static; the block runs on
                // the main queue only, where `sink` lives.
                let token = unsafe {
                    center.addObserverForName_object_queue_usingBlock(Some(NSWorkspaceWillPowerOffNotification), None, Some(&main_queue), &block)
                };
                out.workspace = Some(WorkspaceObservers { center, tokens: vec![token] });
            }
        }
    }
    out
}

/// Registers notify(3) name `name` on the main queue; the handler calls `sink`. The token, or
/// `None` when notify refused it.
fn register_notify(name: &str, signal: Signal, sink: LogoutSink) -> Option<c_int> {
    let c_name = CString::new(name).ok()?;
    let owned = name.to_string();
    // The block runs on the main queue only (the main thread), where `sink` lives; notify
    // copies it, so the Rc inside is only ever touched there.
    let block = RcBlock::new(move |_token: c_int| sink(&owned, signal));
    let mut token: c_int = 0;
    // SAFETY: a valid C string, an out pointer to a live int, the main queue (a static) and a
    // block notify copies for the registration's life.
    let status = unsafe { notify_register_dispatch(c_name.as_ptr(), &mut token, DispatchQueue::main(), &block) };
    (status == 0).then_some(token)
}

/// Observes `AppleInterfaceThemeChangedNotification` (the distributed notification macOS
/// posts when Light, Dark or Auto flips the appearance) on the main queue; calls `sink`
/// each time. The app's effective appearance may still be the old one at the call.
pub fn observe_appearance(sink: impl Fn() + 'static) -> WorkspaceObservers {
    let center = NSDistributedNotificationCenter::defaultCenter();
    let main_queue = NSOperationQueue::mainQueue();
    let block = RcBlock::new(move |_note: NonNull<NSNotification>| sink());
    let name = NSString::from_str("AppleInterfaceThemeChangedNotification");
    // SAFETY: the block runs on the main queue only, where `sink` lives.
    let token = unsafe { center.addObserverForName_object_queue_usingBlock(Some(&name), None, Some(&main_queue), &block) };
    WorkspaceObservers { center: center.into_super(), tokens: vec![token] }
}

fn running_app_of(note: &NSNotification) -> Option<Retained<NSRunningApplication>> {
    let info = note.userInfo()?;
    // SAFETY: NSWorkspaceApplicationKey is a valid framework static.
    let key = unsafe { NSWorkspaceApplicationKey };
    let value = info.objectForKey(key)?;
    value.downcast::<NSRunningApplication>().ok()
}

/// The running app with process id `pid`, if any.
fn running(pid: i32) -> Option<Retained<NSRunningApplication>> {
    NSRunningApplication::runningApplicationWithProcessIdentifier(pid).filter(|a| !a.isTerminated())
}

/// Whether app `pid` is hidden now; `None` when it is not running.
pub fn is_hidden(pid: i32) -> Option<bool> {
    #[cfg(test)]
    if let Some(hidden) = super::fake::with(|d| d.apps.get(&pid).filter(|a| !a.gone).map(|a| a.hidden)) {
        return hidden;
    }
    running(pid).map(|a| a.isHidden())
}

/// Whether app `pid` is the active (frontmost) app now; `None` when it is not running.
pub fn is_active(pid: i32) -> Option<bool> {
    #[cfg(test)]
    if let Some(active) = super::fake::with(|d| d.apps.get(&pid).filter(|a| !a.gone).map(|_| d.front == Some(pid))) {
        return active;
    }
    running(pid).map(|a| a.isActive())
}

/// Asks macOS to make app `pid` the active app, as the Dock and ⌘Tab do
/// (`NSRunningApplication.activate`). It works for an app whose windows are all in stage
/// Spaces, on no Desktop, where the app's own `AXFrontmost` does nothing until one of them
/// shows (round key-before-landing, 12-01: under the Spaces engine no card click's app was
/// active before its window showed). False when the app is not running or macOS did not
/// accept the request; true says only that it was accepted, the activation itself comes with
/// its notice.
/// A unit test never asks: its pids are made up and may be a running app's.
pub fn activate(pid: i32) -> bool {
    if cfg!(test) {
        return false;
    }
    running(pid).is_some_and(|a| a.activateWithOptions(objc2_app_kit::NSApplicationActivationOptions::empty()))
}

/// The frontmost app's pid now (`NSWorkspace.frontmostApplication`): the main thread's view,
/// updated before the activation notice is posted, so never older than the latest notice it
/// stamped. `None` when there is none.
pub fn frontmost_pid() -> Option<i32> {
    #[cfg(test)]
    if let Some(front) = super::fake::with(|d| d.front) {
        return front;
    }
    NSWorkspace::sharedWorkspace().frontmostApplication().map(|a| a.processIdentifier())
}

/// Test only: how long activation notices are held before they go to the WM thread
/// (`STAGE_MANAGER_DEBUG_ACTIVATION_DELAY_MS`, honored only with `STAGE_MANAGER_ONLY` set: the
/// fixtures' runs), so a live check sees them as late as under load. Their stamps stay when
/// the main thread got them.
pub fn debug_activation_delay() -> Option<std::time::Duration> {
    activation_delay_from(
        std::env::var("STAGE_MANAGER_ONLY").ok().as_deref(),
        std::env::var("STAGE_MANAGER_DEBUG_ACTIVATION_DELAY_MS").ok().as_deref(),
    )
}

fn activation_delay_from(only: Option<&str>, ms: Option<&str>) -> Option<std::time::Duration> {
    if only.is_none_or(|o| o.trim().is_empty()) {
        return None;
    }
    let ms: u64 = ms?.trim().parse().ok()?;
    (ms > 0).then(|| std::time::Duration::from_millis(ms.min(10_000)))
}

/// Wraps `sink` so that activation notices reach it `delay` after the main thread got them
/// (in order, on a thread of their own); every other event goes at once.
pub fn delayed_activations(
    delay: std::time::Duration,
    sink: impl Fn(AppEvent) + Send + Sync + 'static,
) -> impl Fn(AppEvent) + 'static {
    let sink = std::sync::Arc::new(sink);
    let (tx, rx) = std::sync::mpsc::channel::<AppEvent>();
    let late = sink.clone();
    let spawned = std::thread::Builder::new().name("activation-delay".into()).spawn(move || {
        for event in rx {
            if let AppEvent::Activated(_, at) = &event {
                std::thread::sleep(delay.saturating_sub(at.elapsed()));
            }
            late(event);
        }
    });
    if let Err(e) = &spawned {
        tracing::warn!("activation delay: no thread ({e}); notices go at once");
    }
    let tx = spawned.is_ok().then_some(tx);
    move |event| match (&event, &tx) {
        (AppEvent::Activated(..), Some(tx)) => {
            if let Err(std::sync::mpsc::SendError(event)) = tx.send(event) {
                sink(event);
            }
        }
        _ => sink(event),
    }
}

/// The bundle id of running app `pid`, if any.
pub fn bundle_of(pid: i32) -> Option<String> {
    #[cfg(test)]
    if let Some(bundle) = super::fake::with(|d| d.apps.get(&pid).filter(|a| !a.gone).map(|a| a.bundle.clone())) {
        return bundle;
    }
    running(pid).and_then(|a| a.bundleIdentifier()).map(|s| s.to_string())
}

/// True when an app with bundle id `bundle_id` is on this Mac, running or not: Launch
/// Services' answer (`NSWorkspace.URLForApplicationWithBundleIdentifier:`, public API, any
/// thread). It ignores the case of the id's letters, as bundle ids do (seen 12-15:
/// `COM.APPLE.FINDER` finds the Finder). Only `stage-manager config check` asks, for its notes
/// ([`crate::config::command`]); the running app never does.
pub fn app_exists(bundle_id: &str) -> bool {
    NSWorkspace::sharedWorkspace().URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id)).is_some()
}

/// True when no process `pid` exists any more (`kill(pid, 0)` answers `ESRCH`: nothing is
/// sent). A process of another user counts as there.
pub fn process_gone(pid: i32) -> bool {
    if pid <= 0 {
        return false;
    }
    // SAFETY: signal 0 only checks that the process exists; nothing is sent.
    let r = unsafe { libc::kill(pid, 0) };
    r == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

/// Process `pid`'s executable (`proc_pidpath`), as the kernel reports it; `None` when it
/// cannot be read (the process is gone).
pub fn exe_path(pid: i32) -> Option<String> {
    let mut buf = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: `buf` is writable for the length passed.
    let n = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    (n > 0).then(|| String::from_utf8_lossy(&buf[..n as usize]).into_owned())
}

/// When this login session began: the start of this user's `loginwindow` (it is relaunched
/// at each login), as an instant on our clock. `None` when it cannot be read. The restore's
/// settling waits at least a minute after it ([`crate::engine::restore::SETTLE_AFTER_LOGIN`]).
pub fn login_started() -> Option<Instant> {
    #[cfg(test)]
    if let Some(login) = super::fake::with(|d| d.login_started) {
        return login;
    }
    let uid = my_uid();
    let list = NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str("com.apple.loginwindow"));
    let start = list
        .iter()
        .filter_map(|a| process_info(a.processIdentifier()))
        .filter(|i| i.pbi_uid == uid)
        .map(|i| std::time::UNIX_EPOCH + std::time::Duration::new(i.pbi_start_tvsec, (i.pbi_start_tvusec.min(999_999) * 1000) as u32))
        .max()?;
    let ago = std::time::SystemTime::now().duration_since(start).ok()?;
    Instant::now().checked_sub(ago)
}

/// This process's user id.
fn my_uid() -> libc::uid_t {
    // SAFETY: getuid has no preconditions and cannot fail.
    unsafe { libc::getuid() }
}

/// `proc_pidinfo(PROC_PIDTBSDINFO)` of process `pid` (its user, start time); `None` when it
/// cannot be read (gone, or another user's).
fn process_info(pid: i32) -> Option<libc::proc_bsdinfo> {
    if pid <= 0 {
        return None;
    }
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::zeroed();
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;
    // SAFETY: the buffer is a proc_bsdinfo of exactly `size` bytes, ours for the call.
    let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, info.as_mut_ptr().cast(), size) };
    // SAFETY: the kernel filled the whole struct when it returned its size; it was zeroed
    // before, and every field is plain data.
    (n == size).then(|| unsafe { info.assume_init() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_activation_delay_is_for_the_fixtures_runs_only() {
        let ms = std::time::Duration::from_millis;
        assert_eq!(activation_delay_from(Some("dev.fixture"), Some("2000")), Some(ms(2000)));
        assert_eq!(activation_delay_from(None, Some("2000")), None);
        assert_eq!(activation_delay_from(Some(" "), Some("2000")), None);
        assert_eq!(activation_delay_from(Some("dev.fixture"), None), None);
        assert_eq!(activation_delay_from(Some("dev.fixture"), Some("0")), None);
        assert_eq!(activation_delay_from(Some("dev.fixture"), Some("soon")), None);
        assert_eq!(activation_delay_from(Some("dev.fixture"), Some("99999")), Some(ms(10_000)));
    }

    #[test]
    fn the_tests_logout_note_needs_test_mode() {
        let test = Some(std::ffi::OsString::from("1"));
        assert_eq!(logout_note(test.clone(), Some(" dev.example.logout ".into())), Some("dev.example.logout".into()));
        assert_eq!(logout_note(None, Some("dev.example.logout".into())), None, "never outside a test");
        assert_eq!(logout_note(test, Some("  ".into())), None);
    }

    /// The real lookup, for an app every Mac has: found whatever the case of its letters (the
    /// notes of `config check` rely on it), and a made-up id is not.
    #[test]
    fn launch_services_finds_the_finder_in_any_case() {
        assert!(app_exists("com.apple.finder"));
        assert!(app_exists("COM.Apple.Finder"), "Launch Services ignores the case of a bundle id");
        assert!(!app_exists("com.example.no-such-app-1215"));
    }

    #[test]
    fn our_own_start_time_reads_back_in_the_past() {
        let me = process_info(std::process::id() as i32).expect("our own process");
        assert_eq!(me.pbi_uid, my_uid());
        let started = std::time::UNIX_EPOCH + std::time::Duration::from_secs(me.pbi_start_tvsec);
        assert!(started <= std::time::SystemTime::now());
        assert!(process_info(-1).is_none() && process_info(0).is_none());
    }
}
