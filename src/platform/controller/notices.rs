//! A window's focus and an app's activation: the facts gathered, the verdict, then what it
//! asks ([`crate::engine::attribution`], whose module doc has the gates' one written order).
//!
//! Each arm reads the notice's own facts up front ([`Controller::heard`]), asks the pure
//! verdict, and fills in a later stage of the facts only when the verdict asks for it
//! ([`FocusVerdict::Gather`], [`ActivationVerdict::Gather`]), after doing what the chain
//! does between its gates (a click ends the login's settling, a focus lands the switch in
//! flight). Nothing here decides what a notice is.

use std::time::Instant;

use super::{Controller, DISPLAY_SETTLE, USER_FOCUS, arrival, listed_bounds};
use crate::engine::attribution::{self, ActivationFacts, ActivationStage, ActivationVerdict, AppNow, FocusFacts, FocusStage, FocusVerdict, Heard, Notice, Place, Scene};
use crate::engine::causes::Off;
use crate::engine::desktop_echo::Told;
use crate::engine::focus_elsewhere::{self, FocusOnSwitch, WentElsewhere};
use crate::engine::focus_replay::Wanted;
use crate::engine::mission_control::PickBy;
use crate::engine::model::{Model, WindowId};
use crate::engine::restore::End;
use crate::engine::slide_hold;
use crate::engine::stale_activation::{self, Stale};
use crate::engine::switch_landing::Landing;
use crate::platform::observe::Observer;
use crate::platform::{apps, clock, enhanced_ui, input, windows};

/// The cap on an ask ([`Controller::asked_for`]): how long after ⌘'s release on an app, or a
/// click on its Dock item, that app's activation is still taken for the answer to it, when
/// nothing ended the ask before (its ends are events: `asked_for`'s docs). macOS activates
/// the app 3 to 12 ms after the release, later on a busy Mac; as long as a window put home
/// waits for the same activation ([`crate::engine::switcher::ACTIVATION_WAIT`]).
const ASKED_FOR: std::time::Duration = std::time::Duration::from_secs(3);

impl Controller {
    /// What is known of any notice of app `bundle` (`pid`; `told`: its activation, or a
    /// focus of one of its windows), received at `at`, read now: no read here costs. The
    /// desktop press's echo counts the notice, as the cause ledger does, and so does the echo
    /// of a press that went beneath a switch's picture: that one is a wallpaper echo too (it
    /// switches nothing), and where the keyboard goes back to is kept for the verdict
    /// ([`Controller::keyboard_back`]).
    fn heard(&mut self, bundle: Option<&str>, pid: Option<i32>, told: Told, at: Instant) -> Heard {
        let desktop = self.causes.desktop_heard(bundle, told, at);
        self.keyboard_back = pid.and_then(|pid| self.causes.beneath_heard(bundle, pid, told, at));
        Heard {
            at,
            now: clock::now(),
            since_press: input::since_last_press(),
            button_down: input::left_button_down(),
            display_changed: self.displays_changed_at,
            display_settle: DISPLAY_SETTLE,
            wallpaper_echo: desktop || self.keyboard_back.is_some(),
            settling: self.model.as_ref().is_some_and(Model::settling),
        }
    }

    /// Where window `id` (of app `pid`) stands for a focus that is neither ours nor macOS's
    /// ([`FocusStage::Place`]), and the standard window it stands for (itself, or the one
    /// it is a child of).
    fn focus_place(&self, id: u32, pid: Option<i32>, now: Instant) -> (Place, u32) {
        let unknown = self.model.as_ref().is_some_and(|m| m.window(WindowId(id)).is_none());
        let elsewhere = self.model.as_ref().is_some_and(|m| m.waits_on_another_space(WindowId(id)));
        // Its own screen's answer: a full-screen app on the other screen stops nothing here.
        let frozen = self.frozen_for_window(id);
        // No switch's start known while one is held: any input counts, as before.
        let input_since_switch = self.phase.switching().is_none_or(|s| input::since_last_press() < now.saturating_duration_since(s.since));
        // A window the switch still brings in (or a child of one).
        let standard = self.model.as_ref().and_then(|m| m.resolve_standard(WindowId(id))).map_or(id, |w| w.0);
        let arriving = self.pending.as_ref().is_some_and(|p| p.entries.contains_key(&id) || p.entries.contains_key(&standard));
        // Held off every Desktop (a stage Space): macOS goes nowhere for it by itself.
        let hidden = pid.map(|pid| {
            let since_press = input::since_last_press();
            focus_elsewhere::hidden_focus(focus_elsewhere::FocusFacts {
                elsewhere,
                off_every_desktop: elsewhere && self.engine.off_every_desktop(WindowId(standard)),
                frozen,
                activation_switched: self.activation_switch.as_ref().is_some_and(|a| a.pid == pid && a.holds(since_press, now)),
            })
        });
        // The app's own word of the window it opened last, at a launch that took the window
        // to another Desktop: the launch's judgement decides (`relaunch.rs`), not this notice.
        let hidden = hidden.filter(|h| {
            let launchs = h.arrive && pid.is_some_and(|pid| self.relaunch_own_focus(pid, WindowId(standard), now));
            if launchs {
                tracing::debug!(id, "relaunch: the focus of an app just opened again on its window taken to another Desktop: the launch's judgement decides");
            }
            !launchs
        });
        let place = Place { unknown, elsewhere, frozen, unplaced: self.unplaced.contains(&id), input_since_switch, arriving, hidden: hidden.unwrap_or_default() };
        (place, standard)
    }

    /// One debug line for each thing the cause ledger's count got wrong since the last call
    /// ([`crate::engine::causes::Note`]), with the app's bundle id (never a title): how
    /// often an expectation ends unanswered, or the echo window answers while something is
    /// still expected of the app, shows in a log.
    pub(super) fn tell_ledger_notes(&mut self, ob: &Observer) {
        for note in self.causes.take_notes() {
            let pid = note.pid.or_else(|| ob.window(note.window).map(|w| w.pid));
            let bundle = pid.and_then(|pid| ob.bundle_id(pid)).unwrap_or("?");
            let age_ms = note.age.as_millis() as u64;
            match note.what {
                Off::FocusNeverTold => tracing::debug!(bundle, pid, window = note.window, age_ms, "cause ledger: a focus we expected was never told (its cap)"),
                Off::FocusPassedOver => tracing::debug!(bundle, pid, window = note.window, age_ms, "cause ledger: a focus we expected was never told (a later request to its app was answered first)"),
                Off::MoveNeverTold => tracing::debug!(bundle, pid, window = note.window, age_ms, "cause ledger: a frame we set was never answered by a move notice (its cap)"),
                Off::FocusByEchoWindow { ours, open } => {
                    tracing::debug!(bundle, pid, window = note.window, age_ms, ours, open, "cause ledger: a focus judged by the echo window while its app still owes an answer")
                }
            }
        }
    }

    /// A window's focus notice, received at `at` (module docs).
    pub(super) fn on_focused(&mut self, ob: &mut Observer, id: u32, at: Instant, now: Instant) {
        // Mission Control's close not asked for yet: asked first (`controller/desk_moves.rs`).
        self.desk_moves_due(ob);
        if self.unplaced.contains(&id) {
            self.offer_waiting(ob, vec![id]);
        }
        let said = |verdict: &'static str| attribution::judged(Notice::Focus, i64::from(id), verdict);
        let pid = ob.window(id).map(|w| w.pid);
        let bundle = pid.and_then(|pid| ob.bundle_id(pid)).map(str::to_owned);
        // 1: the cause ledger (the answer to a focus or raise of ours), or a window an
        // arrangement made ahead just moved (macOS's own focus at the arrival it arranged
        // for: its rules are the arrival's, by the echo window of its moves as before); and
        // the arrangement that may overrule either.
        let echo = self.causes.focus_heard(id, pid, at) || (self.ahead.is_some() && self.causes.wrote_before(id, at));
        self.tell_ledger_notes(ob);
        let beats_echo = echo && self.focus_beats_echo(ob, id, now);
        let heard = self.heard(bundle.as_deref(), pid, Told::Focus, at);
        let back = self.keyboard_back.take();
        let mut facts = FocusFacts {
            heard,
            echo,
            beats_echo,
            pressed_on: self.causes.pressed_on(id, heard.now.checked_sub(heard.since_press)),
            app: pid.map(|pid| AppNow { hidden: apps::is_hidden(pid), active: apps::is_active(pid) }),
            user_focus: USER_FOCUS,
            place: None,
            scene: None,
            slides: None,
            moved_on: None,
        };
        let button_down = facts.heard.button_down;
        let mut verdict = attribution::focus(&facts);
        // What the gates passed leave behind, in the chain's order: past 1, a focus that
        // follows a press is the user's (the press measured to the focus's receipt).
        let users = verdict != FocusVerdict::Ours && attribution::users_focus(&facts);
        if users {
            // Focused by a click or a key press on it: a late title re-matches it no more
            // (a focus an app makes by itself at login leaves it).
            if let Some(m) = self.model.as_mut() {
                m.touch_window(WindowId(id));
            }
            self.frames_touched(id);
        }
        if !matches!(verdict, FocusVerdict::Ours | FocusVerdict::AppBehind | FocusVerdict::AfterDisplayChange) {
            // Past 3: not our echo, the user's (or an app's own), remembered for the reconciler.
            self.causes.focus_not_ours(id, now);
        }
        if !verdict.passed_causes() {
            match verdict {
                FocusVerdict::Ours => tracing::debug!(id, "focus echo of our own action ignored"),
                FocusVerdict::AppBehind => {
                    let app = facts.app.unwrap_or(AppNow { hidden: None, active: None });
                    tracing::debug!(id, ?pid, hidden = ?app.hidden, active = ?app.active, "a focus in an app not in front (hidden, or not the active app): its own, or a late echo of ours; no switch");
                }
                FocusVerdict::AfterDisplayChange => tracing::debug!(id, "a focus macOS made after a display change (no click or key since): no switch"),
                FocusVerdict::WallpaperEcho => match back {
                    Some(back) => self.keyboard_back(ob, back, "its window's focus"),
                    None => tracing::debug!(id, "Finder window focus after a wallpaper click: ignored (the desktop is Finder's)"),
                },
                // At login a focus is the app's (a click or key press would have ended the
                // settling): no switch, nothing held for later.
                _ => tracing::debug!(id, "a focus while the login settles: no switch"),
            }
            said(verdict.name().unwrap_or("dropped"));
            return;
        }
        // Past 5. A click whose press the input monitor has not told us about yet ends the
        // login's settling; then where the window stands.
        if facts.heard.settling {
            self.end_restore(ob, "a click", End::User);
        }
        // A moment after Mission Control: a window the user dragged onto another Desktop there
        // is followed first, so that its focus is that Desktop's, no pick here
        // (`controller/desk_moves.rs`).
        self.focus_on_moved_desk(ob, WindowId(id), "a focus");
        let (place, standard) = self.focus_place(id, pid, now);
        facts.place = Some(place);
        verdict = attribution::focus(&facts);
        // 6: the switch in flight.
        match attribution::on_switch(&facts).unwrap_or(FocusOnSwitch::Supersede) {
            FocusOnSwitch::LandAsPlanned => {
                // The switch already brings it in front: shown now, the window would sit at
                // its frame under its picture still growing from the card.
                let switch = self.pending.as_ref().map(|p| p.id);
                tracing::debug!(id, ?switch, "a focus on a window the switch brings in: the switch lands as planned, behind its picture");
                said(verdict.name().unwrap_or("on a window the switch brings in"));
                return;
            }
            FocusOnSwitch::Supersede => self.flush_superseded(ob, "a focus", Landing::Superseded),
            FocusOnSwitch::LandWithoutFocus => {
                // The app put its focus on a window of another Desktop (a link opened in its
                // window there, 11-19): macOS goes there, and the switch's focus or a raise
                // of the app's window here would pull it back.
                if let Some(pid) = pid {
                    let space = self.model.as_ref().and_then(|m| m.space_of(WindowId(standard)));
                    self.went_elsewhere = Some(WentElsewhere { pid, window: WindowId(standard), space, at: now });
                    if let Some(p) = self.pending.as_mut() {
                        let pid_of = |w: WindowId| ob.window(w.0).map(|w| w.pid);
                        let (kept, withdrawn) = focus_elsewhere::without_keyboard(std::mem::take(&mut p.actions), pid, pid_of);
                        p.actions = kept;
                        tracing::debug!(id, switch = p.id, dropped = ?withdrawn.focus, raises_dropped = ?withdrawn.raises, "a focus held for its Desktop, no click or key since the switch: the switch lands as planned, without its focus or its raises of the app's windows");
                    }
                }
            }
        }
        self.show_strip_after_desktop("a window was focused");
        match (verdict, pid) {
            (FocusVerdict::Held { hidden, .. }, Some(pid)) => {
                // 7. Its Desktop is not recognized yet (a Dock click or ⌘Tab to a window of
                // another Desktop, often before the Space change notice): replayed once it
                // is, never dropped.
                let predicted = self.predicted_space(id);
                tracing::debug!(id, pid, settling = self.phase.changing(), elsewhere = place.elsewhere, unknown = place.unknown, predicted, "focus held until its Desktop is recognized");
                self.focus_replay.hold(Wanted::Window { id: WindowId(id), pid }, now);
                self.after_hold(ob, now);
                if hidden.arrive {
                    self.arrive_for_hidden_focus(ob, WindowId(standard), pid, hidden.switch_back, now);
                }
                said("held for its Desktop");
                return;
            }
            (FocusVerdict::Frozen, _) => {
                // 8.
                said("nothing while frozen");
                return;
            }
            _ => {}
        }
        // Past 8: what was held is forgotten, then where the window shows.
        self.forget_held(ob);
        if button_down {
            // Clicked or grabbed by the user: a move made ahead for it is no longer sent
            // again under them (R11 3). A focus alone may be macOS's own at an arrival, and
            // keeps it.
            self.user_took(id, "clicked");
        }
        let parked = self.model.as_ref().and_then(|m| m.window(WindowId(id))).is_some_and(|w| w.parked);
        let in_another_stage = self.window_elsewhere(id);
        facts.scene = Some(Scene { parked, in_another_stage });
        verdict = attribution::focus(&facts);
        if verdict == FocusVerdict::Grabbed {
            // 9. Grabbed by its sliver: nothing moves under the user's drag; its stage comes
            // once the button is up (Apple's parked windows cannot be grabbed).
            tracing::debug!(id, "a parked window was grabbed; its stage comes when the button is up");
            self.focus_after_press = Some(id);
            said("a parked window grabbed");
            return;
        }
        // The window list, read once: for a slide (10) and for the switch.
        let list = windows::list_windows();
        if verdict == FocusVerdict::Gather(FocusStage::Slide) {
            let slides = pid.is_some()
                && in_another_stage
                && self.model.as_ref().is_some_and(|m| slide_hold::slide_listed(m, &self.slide_bounds(&listed_bounds(&list))));
            facts.slides = Some(slides);
            verdict = attribution::focus(&facts);
        }
        if let (FocusVerdict::SlideHeld, Some(pid)) = (verdict, pid) {
            // A Desktop slides before its notice: a stage switch here would raise and focus
            // a window of the Desktop being left, and macOS would slide back.
            tracing::info!(id, pid, "focus held: a Desktop slides; decided once the Space is recognized");
            self.hold_for_slide(ob, Wanted::Window { id: WindowId(id), pid }, false, now);
            said("held for a slide");
            return;
        }
        if let (FocusVerdict::Gather(FocusStage::AppFocus), Some(pid)) = (verdict, pid) {
            // 11. A focus that would switch stages, still true? Its notice carries no stamp,
            // so its app is asked (bounded) where its focus is now: a late focus of a window
            // its app has left since never switches (round stale-activations).
            let now_focused = arrival::focused_window_of(pid);
            let stages = self.model.as_ref().map(|m| {
                let stage = |w: WindowId| m.resolve_standard(w).and_then(|s| m.stage_of(s));
                (stage(WindowId(id)), now_focused.and_then(stage))
            });
            facts.moved_on = Some(stages.is_some_and(|(was, is)| stale_activation::focus_moved_on(was, is)));
            verdict = attribution::focus(&facts);
            if verdict == FocusVerdict::Stale {
                tracing::info!(id, pid, now_focused = ?now_focused.map(|w| w.0), reason = "its app's focus is in another stage now", "focus dropped: stale, no switch");
                said("stale");
                return;
            }
        }
        if verdict != FocusVerdict::Acts {
            tracing::error!(id, ?verdict, "a focus's verdict is not decided with every fact gathered; nothing done");
            return;
        }
        // 12. It acts: Shift's bring-here, a pick in Mission Control, its stage.
        let obs = self.observe_with(ob, &list);
        if let Some(pid) = pid
            && in_another_stage
            && self.bring_here_if_shift(ob, pid, &obs, now)
        {
            said("the user's: Shift brings it here");
            return;
        }
        if let Some(pid) = pid
            && self.upkeep_pick(ob, PickBy::Window(WindowId(id), pid), |m| m.window_focused(WindowId(id), &obs), clock::now())
        {
            said("the user's: a pick in Mission Control");
            return;
        }
        if let Some(m) = self.model.as_mut() {
            let actions = m.window_focused(WindowId(id), &obs);
            if !actions.is_empty() {
                tracing::info!(id, "focused window is in another stage; switching");
            }
            said(if actions.is_empty() { "the user's: nothing to switch" } else { "the user's: its stage comes" });
            if let Some(pid) = pid {
                self.activation = self.activation_for(pid, &actions, ob);
            }
            // A switch made by the user's own focus is the user's by its cause.
            let outer = self.users_word;
            self.users_word = outer || users;
            self.execute_animated(ob, actions);
            self.users_word = outer;
        }
    }

    /// The user asked macOS for app `pid` at `at` (⌘ let go on it in the switcher, a click on
    /// its Dock item): noted for its activation ([`Self::asked_for`]), unless the app is the
    /// one in front already, by the last activation told (macOS tells none for an app
    /// already active, and an ask left standing would take the next activation of the app,
    /// one our own request causes, for the user's).
    pub(super) fn ask_for(&mut self, pid: i32, at: Instant) {
        let front = self.last_activated().or_else(apps::frontmost_pid);
        self.asked_app = (front != Some(pid)).then_some((pid, at));
    }

    /// The user did something else we act on (a card pressed or clicked, a mouse button
    /// pressed, the switcher opened again): what was asked before is no longer waited for.
    pub(super) fn ask_over(&mut self) {
        self.asked_app = None;
    }

    /// True when app `pid`'s activation, fired at `fired`, is the one the user just asked
    /// macOS for: ⌘ let go on the app in the switcher, or a click on its Dock item, heard
    /// before it and no more than [`ASKED_FOR`] ago (a cap: the ask ends by order, at the
    /// app's first activation, at the user's next input we act on, [`Self::ask_over`], or
    /// when we ourselves make the app frontmost or focus a window of it after the ask,
    /// whose activation is then our request's, for the ledger to judge). Once per ask: the
    /// next activation of the app is judged as any other. By order, ahead of the echo window: the app went to
    /// and fro (⌘Tab to an app, back, and to it again, or its Dock item clicked a moment
    /// after another's) has our own request to make it frontmost within the echo window
    /// before the user's second one, and that activation, taken for our echo, was dropped;
    /// the app was in front with another app's stage shown, or the switch still landing took
    /// the app left back (found by the sweep, 12-04; the owner's logs of 11-23 to 12-04: 2
    /// of 1461 ⌘ releases had the selected app's activation taken for an echo 4 and 13 ms
    /// after the release).
    fn asked_for(&mut self, pid: i32, fired: Instant, now: Instant) -> bool {
        match self.asked_app {
            Some((_, at)) if now.saturating_duration_since(at) > ASKED_FOR => {
                self.asked_app = None;
                false
            }
            // Our own request to the app came after the ask: its activation answers that.
            Some((app, at)) if app == pid && self.causes.touched_after(pid, at) => {
                self.asked_app = None;
                false
            }
            Some((app, at)) if app == pid && fired >= at => {
                self.asked_app = None;
                tracing::debug!(pid, since_ask_ms = now.saturating_duration_since(at).as_millis() as u64, "the activation of the app the user let go on in the switcher, or clicked in the Dock: theirs, not an echo of ours");
                true
            }
            _ => false,
        }
    }

    /// An app's activation notice, fired at `fired` and received at `at` (module docs).
    pub(super) fn on_activated(&mut self, ob: &mut Observer, pid: i32, fired: Instant, at: Instant, now: Instant) {
        crate::platform::switcher_notes::note("activated", || format!("pid={pid} notice_age_ms={}", fired.elapsed().as_millis()));
        // A window put home for this app (a Dock press, ⌘Tab's switcher) has its activation:
        // kept for its switch.
        self.switcher_activated(pid, fired);
        self.slide_watch_activated(ob, pid);
        // Its enhanced UI is read again at its next move (round enhanced-ui).
        enhanced_ui::forget(pid);
        // Its menu bar is looked at once the activation settles: is ⌘M its Minimize (round
        // cmd-m)?
        if ob.observes(pid) && self.store.config().windows.minimize_to_strip {
            crate::platform::menu_read::activated(pid);
        }
        // Before the echo check: a window of the app that shows now is placed whoever
        // activated it. One still away is left alone ([`super::offered_at_notice`]).
        let waiting: Vec<u32> = self.unplaced.iter().copied().filter(|id| ob.window(*id).is_some_and(|w| w.pid == pid)).collect();
        self.offer_waiting(ob, waiting);
        let said = |verdict: &'static str| attribution::judged(Notice::Activation, i64::from(pid), verdict);
        let bundle = ob.bundle_id(pid).map(str::to_owned);
        // The first activation of the app the user just let go on in the switcher, or
        // clicked in the Dock, is theirs ([`Self::asked_for`]); the ledger is told either way.
        let asked = self.asked_for(pid, fired, now);
        let mut facts = ActivationFacts {
            heard: self.heard(bundle.as_deref(), Some(pid), Told::Activation, at),
            pid,
            // 1: the cause ledger (`at` is the notice's `fired`: when the main thread got it).
            echo: self.causes.is_app_echo(pid, at) && !asked,
            fired,
            our_switch: self.our_switch,
            front: apps::frontmost_pid(),
            still_settling: None,
            frozen: None,
        };
        let back = self.keyboard_back.take();
        let mut verdict = attribution::activation(&facts);
        if verdict.passed_staleness() {
            // Past 3. Another app's: a lend for another app is refuted (round r2-lends).
            self.lent_activation_elsewhere(pid, fired);
        }
        if verdict == ActivationVerdict::Gather(ActivationStage::Restore) {
            // 5. A Dock click whose press the input monitor has not told us about yet.
            self.end_restore(ob, "a click (or a Dock click)", End::User);
            facts.still_settling = Some(self.model.as_ref().is_some_and(Model::settling));
            verdict = attribution::activation(&facts);
        }
        if verdict == ActivationVerdict::Gather(ActivationStage::Frozen) {
            // Past 5. The user switched apps: a late echo of an earlier focus of ours is no
            // longer one, and the switch in flight is superseded.
            self.user_switched();
            self.flush_superseded(ob, "an activation", Landing::Superseded);
            self.show_strip_after_desktop("an app was activated");
            facts.frozen = Some(self.activation_frozen(pid));
            verdict = attribution::activation(&facts);
        }
        match verdict {
            ActivationVerdict::Ours => tracing::debug!(pid, "activation echo of our own action ignored"),
            ActivationVerdict::WallpaperEcho => match back {
                Some(back) => self.keyboard_back(ob, back, "its activation"),
                None => tracing::debug!(pid, "Finder activation after a wallpaper click: ignored (the desktop is Finder's)"),
            },
            ActivationVerdict::Stale(why) => {
                // Late under load: no longer true, or older than a switch we began since
                // (round stale-activations). Not the owner's: nothing below runs for it.
                let age_ms = fired.elapsed().as_millis() as u64;
                let before_switch_ms = match why {
                    Stale::BeforeOurSwitch { by } => Some(by.as_millis() as u64),
                    Stale::NotFrontmost { .. } => None,
                };
                tracing::info!(pid, age_ms, reason = why.reason(), front = ?facts.front, before_switch_ms, "activation dropped: stale, no switch");
            }
            // The lid closed or opened: macOS activates an app of its choosing (11-05
            // 20:25:46.8, Mail, whose switch sent the laptop's front to a card and slid the
            // 5K back to the Desktop it had left).
            ActivationVerdict::AfterDisplayChange => tracing::info!(pid, "an activation macOS made after a display change (no click or key since): no switch"),
            // A launch-time activation at login is the app's, not the user's (or a click the
            // restore window outlives while Accessibility lists no window): no switch,
            // nothing held for later.
            ActivationVerdict::Settling => tracing::debug!(pid, "an activation while the login settles: no switch"),
            ActivationVerdict::Frozen => {
                tracing::debug!(pid, "activation held until the Desktop is recognized");
                self.focus_replay.hold(Wanted::App(pid), now);
                self.after_hold(ob, now);
            }
            ActivationVerdict::Acts => {
                self.decide_activation(ob, pid, now, true);
                // Its switch decided: a window put home for it is the switch's at once.
                self.lent_decided(pid);
                return;
            }
            ActivationVerdict::Gather(stage) => {
                tracing::error!(pid, ?stage, "an activation's verdict is not decided with every fact gathered; nothing done");
                return;
            }
        }
        if let Some(name) = verdict.name() {
            said(name);
        }
    }
}
