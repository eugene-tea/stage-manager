//! The one question (round switcher-rework, 12-04): macOS is about to be asked for an app, by
//! ⌘'s release on it in ⌘Tab's switcher or by a click on its Dock item. Where will it go, and
//! what must stand for the app before it picks?
//!
//! macOS picks the Desktop a few ms after the release, by the windows it counts on each
//! ("When switching to an application, switch to a Space with open windows for the
//! application"). Apple's Stage Manager shows the app's stage on the Desktop shown when it
//! has one there, and otherwise slides to the app's Desktop with its stage already in front.
//! A window this app hides is not always where macOS counts it: under the Spaces engine it
//! waits in a stage Space, on no Desktop ([`Model::macos_counts_hidden`]). So before macOS
//! picks, the platform may have to put a window where macOS will count it, and
//! [`Model::stand_for`] says which, as one [`Stand`]:
//!
//! - **stay**: macOS stays on the Desktop shown, and nothing is to be done;
//! - **home**: this window of the app, hidden in a stage of the Desktop shown, is to be put
//!   on that Desktop (the lend, `WindowEngine::lend_home`), so macOS counts the app here and
//!   stays, where it would slide to another Desktop holding a window of it;
//! - **arrange**: macOS will slide to the Desktop of this window, which is to be arranged
//!   for it first ([`Model::arrange_ahead`]), so it slides in with the window's stage in
//!   front (and, under the Spaces engine, so macOS has that Desktop to go to at all);
//! - **unknown**: nothing says where macOS goes, with why; nothing is done.
//!
//! Until this round the answer came in parts: `Model::dock_home` said the window to put
//! home, `Model::dock_arrival` the window macOS would slide for, and each caller had its own
//! branch for the app in front (⌘'s release on it changes nothing, a Dock click on it goes to
//! its other Desktop). The parts are the arms now, in the one order the two functions had
//! between them.
//!
//! **Asked of the base.** What the platform puts up for one app changes what the model reads
//! for the next: a Desktop arranged ahead has another stage in front, so the windows of the
//! stage left there are hidden (off every Desktop, under the Spaces engine) and those of the
//! stage brought are shown; the stages' recency and the brought stage's key window change
//! with it. An app asked for while another app's arrangement stood was answered for a
//! Desktop the undo then put back (the owner's log of 12-04: ⌘Tab past an app on another
//! Desktop and back to one with a window there; nothing put home, and macOS slid). So the
//! answer is for the Desktops as they stand with **nothing arranged ahead and nothing
//! lent**: the caller hands in the arrangement that stands ([`Ahead`]), and the model reads
//! that Desktop as its undo would leave it ([`Base`]), without undoing. A lend needs no such
//! reading here: the model counts a window put home hidden all along, so its own state is
//! the base's. The one fact a lend moves is the platform's ([`AppFacts::visible_here`], for
//! the lend's own app: the window put home is on screen).
//!
//! What moves the Desktops from what stands to the answer is the caller's.

use super::ahead::Base;
use super::{Ahead, Home, Model, Pid, SpaceId, WindowId, WindowRole, WindowState};

/// What the platform knows of an app macOS is about to be asked for, beyond the model, read
/// when its Dock item is pressed or the switcher selects it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AppFacts {
    /// The app is hidden (⌘H).
    pub hidden: bool,
    /// The app has windows the model does not place that may be on a Desktop not shown
    /// (minimized there, or on a Desktop not visited since launch): where macOS goes then is
    /// not certain. Under an engine that reads the window server's Spaces, one listed on no
    /// Desktop but the one shown does not count (a tab not selected is listed on none).
    pub unplaced: bool,
    /// The app is the active (frontmost) one.
    pub active: bool,
    /// It has a window on screen out of the park zone in the window server's list (on any
    /// display). A window of it put home counts while it is home: it is on screen.
    pub visible_here: bool,
}

/// How macOS is asked for an app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// ⌘ let go on it in ⌘Tab's switcher. On the app in front that changes nothing.
    Switcher,
    /// A click on its Dock item. On the app in front macOS goes to another Desktop holding
    /// its windows (the owner's log of 10-13: two apps, each active with windows on two
    /// Desktops, every click went to the other one).
    Dock,
}

/// What the app said of its own window when asked (its focused, else main window: one
/// bounded round through Accessibility, 100 ms at most).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// It was not asked: the answer is made without its word, as far as that goes (the
    /// window to put home never needs it).
    NotAsked,
    /// It was asked: the window it named, when it named one.
    Window(Option<WindowId>),
}

/// An app macOS is about to be asked for, and what was read for it ([`Model::stand_for`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ask {
    /// How macOS is asked.
    pub how: How,
    /// What the platform read of the app.
    pub facts: AppFacts,
    /// What the app said of its own window.
    pub said: Said,
    /// A window of it may be put home. False: none can be (the window server refused the
    /// one tried, or the lend is off), and the answer is where macOS goes with none.
    pub lend: bool,
}

/// What must stand for an app before macOS is asked for it ([`Model::stand_for`]; module
/// docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stand {
    /// Nothing: macOS stays on the Desktop shown, for this reason.
    Stay(&'static str),
    /// This window of the app put home (the lend): macOS then counts the app on the Desktop
    /// shown and stays.
    Home(WindowId),
    /// The Desktop of this window arranged for it: macOS slides there.
    Arrange(WindowId),
    /// Nothing: where macOS goes is not known, for this reason.
    Unknown(&'static str),
}

impl Model {
    /// What must stand for app `pid` before macOS is asked for it as `ask` says (module
    /// docs), answered as if `standing`, the arrangement made ahead that stands now, were
    /// undone ([`Base`]; `None`: the Desktops as the model has them). With "When switching to
    /// an application, switch to a Space with open windows for the application" on and a
    /// window of the app on a Desktop not shown ([`Model::dock_gates`]; else macOS stays),
    /// the app not hidden (else unknown), in this order:
    ///
    /// - **The app is the active one** (`facts.active`). ⌘ let go on it in the switcher
    ///   changes nothing: stay. A click on its Dock item takes macOS to another Desktop
    ///   holding its windows ([`How::Dock`]): arrange for the key window of its most recent
    ///   stage there, only when exactly one other Desktop holds them, none unplaced; else
    ///   unknown.
    /// - **An inactive app with a window on the Desktop shown** that macOS counts there (in
    ///   the model shown, or hidden by an engine whose hidden windows stay on their Desktop:
    ///   the Corner engine's park corner, [`Model::macos_counts_hidden`]; or on screen in the
    ///   window server's list), or with one on every Desktop: macOS activates it here, no
    ///   switch (the owner's log of 10-13 09:55:50, an inactive app with a window on each
    ///   Desktop, and the hands-free run go10: the fixture app's focused window on the other
    ///   Desktop did not take macOS there): stay.
    /// - **Its windows here all hidden off every Desktop** (the Spaces engine: a window in a
    ///   stage Space is on no Desktop). When macOS counts none of its windows on another
    ///   Desktop either, and none is unplaced, macOS goes nowhere and its activation
    ///   switches here ([`Model::activation_stays_here`]): stay. Otherwise macOS would go to
    ///   the Desktop of the window it counts (the owner's log of 11-15: an app with a window
    ///   in a stage here and one shown on Desktop 4; macOS slid to 4 and back): put home the
    ///   key window of the app's most recent stage on a Desktop shown, the one its
    ///   activation switches to ([`Model::app_activated`]), when `ask.lend` allows. Windows
    ///   not placed may be counted on a Desktop not visited: put home all the same.
    /// - **The app's own answer** (`ask.said`): macOS shows that window. A known window on
    ///   another Desktop: arrange for it. One on the Desktop shown (hidden there, and none
    ///   put home): unknown, macOS goes where it counts one. Not asked: unknown.
    /// - **No answer**: unknown when the app has windows the model does not place; else
    ///   arrange for the key window of its most recent stage elsewhere.
    pub fn stand_for(&self, pid: Pid, ask: Ask, standing: Option<&Ahead>) -> Stand {
        use Stand::{Arrange, Home, Stay, Unknown};
        let Ask { how, facts, said, lend } = ask;
        if let Err(why) = self.dock_gates(pid) {
            return Stay(why);
        }
        if facts.hidden {
            return Unknown("the app is hidden");
        }
        let base = self.base(standing);
        let elsewhere = |id: WindowId| {
            self.resolve_standard(id)
                .and_then(|s| self.windows.get(&s))
                .filter(|w| w.meta.pid == pid && w.meta.role == WindowRole::Standard && !w.sticky && !self.is_shown_space(w.space))
                .map(|w| w.meta.id)
        };
        let mine = |id: &WindowId| self.windows.get(id).is_some_and(|w| w.meta.pid == pid);
        let key_of_recent = |space: Option<SpaceId>| {
            self.stages
                .iter()
                .filter(|s| !self.is_shown_space(s.space) && space.is_none_or(|sp| s.space == sp) && s.windows.iter().any(mine))
                .max_by_key(|s| base.last_active(s))
                .and_then(|s| base.key(s).filter(mine).or_else(|| s.windows.iter().copied().find(mine)))
                .and_then(elsewhere)
        };
        if facts.active {
            if how == How::Switcher {
                return Stay("the app is the one in front: ⌘ let go on it changes nothing");
            }
            if facts.unplaced {
                return Unknown("the active app has windows not placed: which Desktop is next is not known");
            }
            let spaces = self.dock_spaces_elsewhere(pid);
            let [space] = spaces[..] else {
                return Unknown("the active app's windows are on several other Desktops");
            };
            return key_of_recent(Some(space)).map_or(Unknown("the active app has no stage on the other Desktop"), Arrange);
        }
        if self.windows.values().any(|w| w.meta.pid == pid && w.sticky) {
            return Stay("the inactive app has a window on every Desktop: macOS activates it here");
        }
        let here = |w: &&WindowState| w.meta.pid == pid && self.is_shown_space(w.space);
        if facts.visible_here || self.windows.values().filter(here).any(|w| self.macos_counts(w.parked)) {
            return Stay("the inactive app has a window on the Desktop shown: macOS activates it here");
        }
        // From here on macOS counts no window of the app on a Desktop shown: every one it
        // has there is hidden off every Desktop.
        let counted = self.counted_elsewhere_in(pid, &base);
        if self.windows.values().any(|w| here(&w)) && !counted && !facts.unplaced {
            return Stay("the inactive app's windows are all hidden off every Desktop: macOS stays, its activation switches here");
        }
        if lend
            && (counted || facts.unplaced)
            && let Some(window) = self.home_window(pid)
        {
            return Home(window);
        }
        let answer = match said {
            Said::NotAsked => return Unknown("the app was not asked which window it shows"),
            Said::Window(answer) => answer,
        };
        if let Some(answer) = answer.and_then(|id| self.resolve_standard(id)).filter(|id| mine(id)) {
            return elsewhere(answer).map_or(Unknown("the app's focused window is on the Desktop shown"), Arrange);
        }
        if facts.unplaced {
            return Unknown("the app did not answer, and has windows not placed (minimized, or on a Desktop not visited)");
        }
        key_of_recent(None).map_or(Unknown("the app did not say which window, and no stage of it is known elsewhere"), Arrange)
    }

    /// The window of app `pid` to put home ([`Stand::Home`]): the key window of its most
    /// recent stage on a Desktop shown that is not in front, the one its activation
    /// switches to ([`Model::app_activated`]). Only under an engine whose hidden windows
    /// macOS counts on no Desktop ([`Model::macos_counts_hidden`]: Spaces); `None` with no
    /// such stage.
    fn home_window(&self, pid: Pid) -> Option<WindowId> {
        if self.macos_counts_hidden() {
            return None;
        }
        let has = |ids: &[WindowId]| ids.iter().any(|id| self.windows.get(id).is_some_and(|w| w.meta.pid == pid && w.meta.role == WindowRole::Standard));
        let stage = self
            .stages
            .iter()
            .filter(|s| self.is_shown_space(s.space) && !self.is_active(s.id) && has(&s.windows))
            .max_by_key(|s| s.last_active)?;
        self.activated_key(stage.id, pid, None)
    }

    /// True when macOS counts a window on its Desktop, hidden by this model (`parked`) or
    /// not: shown, or hidden by an engine that leaves hidden windows there
    /// ([`Model::macos_counts_hidden`]).
    fn macos_counts(&self, parked: bool) -> bool {
        !parked || self.macos_counts_hidden()
    }

    /// True when macOS counts a standard window of app `pid` on a Desktop not shown (on every
    /// Desktop windows left out), as the Desktops stand: where an activation of the app may
    /// take it.
    fn counted_elsewhere(&self, pid: Pid) -> bool {
        self.counted_elsewhere_in(pid, &self.base(None))
    }

    /// [`Model::counted_elsewhere`] with a Desktop arranged ahead read as its undo would
    /// leave it (`base`).
    fn counted_elsewhere_in(&self, pid: Pid, base: &Base) -> bool {
        self.windows.values().any(|w| {
            w.meta.pid == pid && w.meta.role == WindowRole::Standard && !w.sticky && !self.is_shown_space(w.space) && self.macos_counts(base.parked(w))
        })
    }

    /// True when an activation of app `pid` leaves macOS on the Desktop shown although the
    /// app's focused window is on another Desktop, hidden there off every Desktop: the app
    /// has a window in a stage of a Desktop shown, and macOS counts one of its windows here
    /// (`lent_here`: one put home for it, [`Stand::Home`]) or none on a Desktop not shown.
    /// Asked only for a focused window the engine keeps off every Desktop (Spaces): macOS
    /// then goes nowhere, and the activation switches to the app's stage here, where the
    /// Corner engine (its parked windows counted on their Desktop) and Apple's end too. The
    /// owner's log of 11-15 06:31:28: an app with a window in a stage here, its focused
    /// window hidden on Desktop 4: the app went to Desktop 4 for it. Asked at the activation,
    /// of the Desktops as they stand then.
    pub fn activation_stays_here(&self, pid: Pid, lent_here: bool) -> bool {
        let stage_here = self.windows.values().any(|w| {
            w.meta.pid == pid
                && w.meta.role == WindowRole::Standard
                && !w.sticky
                && matches!(w.home, Home::Stage(_))
                && self.is_shown_space(w.space)
        });
        stage_here && (lent_here || !self.counted_elsewhere(pid))
    }

    /// The Desktops not shown that hold a standard window of app `pid` (on every Desktop
    /// windows left out).
    fn dock_spaces_elsewhere(&self, pid: Pid) -> Vec<SpaceId> {
        let mut spaces: Vec<SpaceId> = self
            .windows
            .values()
            .filter(|w| w.meta.pid == pid && w.meta.role == WindowRole::Standard && !w.sticky && !self.is_shown_space(w.space))
            .map(|w| w.space)
            .collect();
        spaces.sort();
        spaces.dedup();
        spaces
    }

    /// The part of [`Model::stand_for`] the model alone decides, asked before anything costs
    /// a query (an app with windows on the Desktop shown only is the common case): the
    /// setting on, a standard window of app `pid` on a Desktop not shown. `Err`: macOS stays
    /// on the Desktop shown, with why. An arrangement made ahead moves no window to another
    /// Desktop, so this reads the same whatever stands.
    pub fn dock_gates(&self, pid: Pid) -> Result<(), &'static str> {
        if !self.options.settings.switch_to_app_space {
            return Err("\"switch to a Space with open windows for the application\" is off");
        }
        if self.dock_spaces_elsewhere(pid).is_empty() {
            return Err("the app has no window on another Desktop");
        }
        Ok(())
    }
}
