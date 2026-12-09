//! Windows of apps that quit, kept for `state.json` (round 8H): the fallback when a logout's
//! early signal never comes; and for the app itself if it opens again within two minutes
//! (round relaunch-rejoin).
//!
//! The owner's restart of 10-16 had every app quit before any logout signal: each quit took
//! the app's windows out of the model, its stage went with them, and the save that followed
//! wrote the loss, so the next login had almost nothing to restore. Now an app's quit still
//! takes its windows out of the model (Apple's behaviour: no card, nothing waits in this
//! session), but their saved entries are kept apart ([`QuitWindow`]) and written with
//! `quit_at` in their stages, a stage gone with them written too, in its old place among the
//! stages and in the strip. At a load in a new session those that quit within
//! [`crate::engine::restore::QUIT_KEEP`] before the save wait in their stages as any saved
//! window not on screen does ([`crate::engine::persist::StateFile::settle_quit`]).
//!
//! - **Taken before the window goes** ([`Model::closing`]): the platform reads a window's
//!   entry when it is destroyed, before the model forgets it, and hands those of an app that
//!   quits a moment later to [`Model::keep_quit`] (a window the user closed on its own stays
//!   closed). Its frame is its last real one (the restore frame), never a park frame.
//! - **Kept for a while** ([`Model::prune_quit`]): an entry older than `QUIT_KEEP` at a save,
//!   or when a window shows, is dropped.
//! - **Back in its stage after a relaunch** ([`Model::rejoin`], `[stages]
//!   restore_after_relaunch`, on by default): an app that quits (or crashes) and opens again
//!   within `QUIT_KEEP` gets its windows back into the stages they were in, before Apple's rule
//!   for a newly opened app gives it a stage of its own (the owner's logs, 11-24 to 12-07: a
//!   chat app that restarts itself for an update, and an app that crashed, each left the group
//!   it was in, seven times in two weeks). A standard window of the app's new process is
//!   matched to the app's kept entries: the app's only entry for its first window whatever
//!   its title and frame say (neither held in those cases), else by the restore's scored
//!   matcher (a confident match takes its entry; a low one, into the stage shown only, leaves
//!   it; nothing else is guessed). The stage still there takes it; a stage that went with the
//!   app's last window is made again (its name, its recency, its place among the stages and,
//!   when not in front, in the strip). The window keeps the frame its app gives it, and its
//!   stage comes in front as an app's stage does. Off, or after `QUIT_KEEP`, an app's entries
//!   go as soon as it shows a window ([`Model::forget_quit_of`]), and it gets a stage of its
//!   own (Apple's).
//! - **On the Desktop its stage is on** (round relaunch-desktop, [`Model::rejoin_home`]; the
//!   finding, 12-09: a browser with a window in a stage on each of two Desktops, opened again
//!   from the first, had both windows opened there by macOS, and the second one's stage was
//!   made again where the app opened). macOS opens a relaunched app's windows where the user
//!   is. An entry of another Desktop than the one its window opened on gives the window back
//!   to its stage there (the stage still there, else the one of its name there, else made
//!   again there), when that Desktop is still a Space of the model, bound to a Desktop the
//!   window server lists, on the same screen, and the window engine can put a window on a
//!   Desktop that does not show ([`Model::set_desktops_to_cross`]: the platform's word; the
//!   model asks nothing of the engine's kind). There nothing comes in front: the window takes
//!   its place among its stage's windows, hidden with a hidden stage, and the platform has the
//!   engine take it there ([`Model::take_rejoined`]). Else, as before: its stage is made again
//!   on the Desktop where the window opened (the restore's part after a restart).
//! - **Frames kept a day** ([`QuitFrame`], W2 of the review of 10-29): an app that saves
//!   its own window frames (Chrome, Terminal, an Electron app) writes the park frame for a
//!   window parked at its quit and reopens it in the corner. The window's real frame is kept
//!   by app and title for [`QUIT_FRAMES_KEEP`], whatever the app does meanwhile, and a window
//!   the app opens in the park zone takes it ([`Model::take_quit_frame`]: the same title,
//!   else the app's only one left), once.

use std::collections::{BTreeMap, BTreeSet};

use super::{Action, DisplayId, Home, Model, Observation, Pid, SpaceId, StageId, WindowId, WindowMeta, WindowRole};
use crate::engine::corner::park::clamp_to_visible;
use crate::engine::persist::{SavedRole, SavedStage, SavedWindow, live_key};
use crate::engine::geometry::Rect;
use crate::engine::restore::{QUIT_FRAMES_KEEP, QUIT_KEEP};
use crate::engine::window_match::{Grade, Key, LowRule, Saved, assign, fingerprint, match_windows};

/// The most quit frames kept (the oldest go first): an app opening and quitting windows all
/// day keeps no more.
const QUIT_FRAMES_MAX: usize = 256;

/// A window's real frame when its app quit, kept a day by app and title (W2).
#[derive(Debug, Clone, PartialEq)]
pub struct QuitFrame {
    /// Its app's bundle id.
    pub bundle_id: String,
    /// Its title then.
    pub title: String,
    /// Its restore frame then (never a park frame).
    pub frame: Rect,
    /// When its app quit (Unix seconds).
    pub quit_at: u64,
}

/// A window's saved entry read just before it left the model (its app may be quitting).
#[derive(Debug, Clone, PartialEq)]
pub struct Closing {
    /// The window's app.
    pub pid: Pid,
    /// The window.
    pub id: WindowId,
    /// Its Space.
    pub space: SpaceId,
    /// Its stage (a pinned window's: its Space's active stage, flagged pinned).
    pub stage: StageId,
    /// The stage's name.
    pub name: Option<String>,
    /// The stage's recency.
    pub last_active: u64,
    /// The stage's place in the strip then, if it had a card.
    pub slot: Option<usize>,
    /// The stage's windows then, front to back (the window's own place among them).
    pub order: Vec<WindowId>,
    /// The stage's key window then.
    pub key: Option<WindowId>,
    /// The entry as a save writes it (`z` and `key` as of the stage then).
    pub window: SavedWindow,
}

/// The saved entry of a window whose app quit, kept for the file and for the app's next
/// launch ([`Model::rejoin`]).
#[derive(Debug, Clone, PartialEq)]
pub struct QuitWindow {
    /// Its app's process then: a window of that very process is no relaunch.
    pub pid: Pid,
    /// Its Space.
    pub space: SpaceId,
    /// Its stage (may be gone from the model by now).
    pub stage: StageId,
    /// The stage's name.
    pub name: Option<String>,
    /// The stage's recency.
    pub last_active: u64,
    /// The stage's place in the strip when the window left.
    pub slot: Option<usize>,
    /// The entry, `quit_at` set.
    pub window: SavedWindow,
}

impl Model {
    /// Window `id`'s saved entry as it is now, for [`Model::keep_quit`] should its app be
    /// quitting; `None` for a child or a window not managed. Its frame is its restore frame
    /// (never a park frame).
    pub fn closing(&self, id: WindowId) -> Option<Closing> {
        let w = self.windows.get(&id)?;
        if w.meta.role != WindowRole::Standard {
            return None;
        }
        let (stage, pinned) = match w.home {
            Home::Stage(s) => (s, false),
            Home::Pinned => (self.active_stage_in(w.space)?, true),
        };
        let st = self.stage(stage)?;
        let d = self.display(w.meta.display);
        let frame = if self.no_restore(w.meta.display, w.restore) || w.restore.is_degenerate() { clamp_to_visible(w.restore, d.visible) } else { w.restore };
        let z = st.windows.iter().position(|&x| x == id).unwrap_or(st.windows.len());
        let fp = fingerprint(&w.meta.title);
        Some(Closing {
            pid: w.meta.pid,
            id,
            space: st.space,
            stage,
            name: st.name.clone(),
            last_active: st.last_active,
            slot: self.slots.get(&st.space).and_then(|s| s.iter().position(|&x| x == stage)),
            order: st.windows.clone(),
            key: st.key,
            window: SavedWindow {
                bundle_id: w.meta.bundle_id.clone(),
                title: w.meta.title.clone(),
                frame,
                z,
                key: st.key == Some(id) && !pinned,
                pinned,
                role: SavedRole::Standard,
                original: w.original,
                window: Some(id.0),
                fp: (!fp.is_empty()).then_some(fp),
                pending: None,
                quit_at: None,
                setups: self.setup_frames.get(&id).cloned().unwrap_or_default(),
            },
        })
    }

    /// The windows `closing` (read by [`Model::closing`] as they left, in that order) belonged
    /// to an app that quit at `now` (Unix seconds): their entries are kept for the file. Each
    /// stage's front-to-back order and key are the ones its first window to leave saw (the
    /// others left one by one after it). Older entries are pruned.
    pub fn keep_quit(&mut self, closing: Vec<Closing>, now: u64) {
        let mut first: BTreeMap<StageId, (Vec<WindowId>, Option<WindowId>)> = BTreeMap::new();
        for c in &closing {
            first.entry(c.stage).or_insert_with(|| (c.order.clone(), c.key));
        }
        for c in closing {
            if c.window.bundle_id.is_empty() {
                continue;
            }
            let (order, key) = &first[&c.stage];
            let mut window = c.window;
            if let Some(z) = order.iter().position(|&x| x == c.id) {
                window.z = z;
            }
            window.key = !window.pinned && *key == Some(c.id);
            window.quit_at = Some(now);
            self.quit_frames.push(QuitFrame { bundle_id: window.bundle_id.clone(), title: window.title.clone(), frame: window.frame, quit_at: now });
            self.quit.retain(|q| q.window.window != window.window || q.window.bundle_id != window.bundle_id);
            self.quit.push(QuitWindow { pid: c.pid, space: c.space, stage: c.stage, name: c.name, last_active: c.last_active, slot: c.slot, window });
        }
        self.prune_quit(now);
    }

    /// An app quit, and its windows are gone from the model: `left` are the stages they were
    /// in ([`Closing::stage`]). Where one of those is in front on a Desktop shown and has no
    /// window left, the most recent stage there whose card shows comes in front
    /// ([`Model::most_recent_card`], as a card click brings it), as Apple's Stage Manager
    /// brings it, unless macOS's own activation of another app does that
    /// ([`Model::macos_fronts_after_quit`]: the Corner engine). `switches(display)`: whether
    /// a stage may come in front on that screen now ([`Model::apps_hidden`]'s rule). Nothing
    /// when no such stage is in front.
    pub fn front_after_quit(&mut self, left: &BTreeSet<StageId>, obs: &Observation, switches: impl Fn(DisplayId) -> bool) -> Vec<Action> {
        if self.macos_fronts_after_quit() || left.is_empty() {
            return Vec::new();
        }
        let mut shown: Vec<SpaceId> = self.current.values().copied().collect();
        shown.sort_by_key(|s| s.0);
        shown.dedup();
        let mut actions = Vec::new();
        for space in shown {
            let Some(active) = self.active_stage_in(space) else { continue };
            let emptied = left.contains(&active) && self.stage(active).is_some_and(|s| s.windows.is_empty());
            if !emptied || !switches(self.space_display(space)) {
                continue;
            }
            if let Some(target) = self.most_recent_card(space, active) {
                tracing::info!(stage = target.0, left = active.0, "the app in front quit: the most recent stage comes in front");
                actions.extend(self.switch_to(target, obs));
            }
        }
        actions
    }

    /// Drops the entries of apps that quit longer than [`QUIT_KEEP`] before `now` (Unix
    /// seconds): a login does not reopen them, nor does the app opening again
    /// ([`Model::rejoin`]). The platform calls it at each save and before a new window is
    /// placed; `now` is the clock the rejoin counts by.
    pub fn prune_quit(&mut self, now: u64) {
        self.quit_clock = self.quit_clock.max(now);
        let keep = QUIT_KEEP.as_secs();
        self.quit.retain(|q| q.window.quit_at.is_some_and(|t| t.saturating_add(keep) >= now));
        let day = QUIT_FRAMES_KEEP.as_secs();
        self.quit_frames.retain(|f| f.quit_at.saturating_add(day) >= now);
        let over = self.quit_frames.len().saturating_sub(QUIT_FRAMES_MAX);
        self.quit_frames.drain(..over);
    }

    /// The frame a window of app `bundle` titled `title` had when its app quit within the
    /// last day (W2): the same title first, else the app's only frame left
    /// ([`match_windows`]); used once.
    pub(crate) fn take_quit_frame(&mut self, bundle: &str, title: &str) -> Option<Rect> {
        let mine: Vec<usize> = (0..self.quit_frames.len()).rev().filter(|&i| self.quit_frames[i].bundle_id == bundle).collect();
        let keys: Vec<Key> = mine.iter().map(|&i| Key { id: None, bundle, title: &self.quit_frames[i].title }).collect();
        let found = match_windows(&keys, &[Key { id: None, bundle, title }], |_| true)[0]?;
        Some(self.quit_frames.remove(mine[found.0]).frame)
    }

    /// App `bundle` shows a window again in this session, `[stages] restore_after_relaunch`
    /// off: its entries from its quit go (its windows go by the usual rules now).
    pub(crate) fn forget_quit_of(&mut self, bundle: &str) {
        if !bundle.is_empty() {
            self.quit.retain(|q| q.window.bundle_id != bundle);
        }
    }

    /// `[stages] restore_after_relaunch` as config says now
    /// ([`super::ModelOptions::relaunch_fresh`]).
    pub fn set_restore_after_relaunch(&mut self, on: bool) {
        self.options.relaunch_fresh = !on;
    }

    /// True when an app opened again within [`QUIT_KEEP`] of its quit gets its windows back
    /// in their stages (`[stages] restore_after_relaunch`).
    pub fn rejoins_after_relaunch(&self) -> bool {
        !self.options.relaunch_fresh
    }

    /// Standard window `meta`, new on `space` and left to Apple's rule (no rule, no Shift, no
    /// saved entry of the restore took it), of an app that quit within [`QUIT_KEEP`]: the
    /// stage it goes back to, from its app's kept entries ([`Model::quit`]), or `None` (the
    /// usual rules). See the module docs.
    ///
    /// - Only a window of another process than the one that quit, of the same app (bundle
    ///   id), counts.
    /// - The app's only entry is the app's first window's (its new process has no standard
    ///   window yet), whatever its title and frame. With several, the restore's scored matcher
    ///   decides ([`assign`]): a confident match takes its entry; a low one goes only into
    ///   the stage shown, when that is the entry's, and leaves the entry (as the restore
    ///   leaves a pending one); nothing else.
    /// - A taken entry is used once. Its Desktop is the entry's own when the window can be
    ///   taken there ([`Model::rejoin_home`]), else `space`. The stage it names, when still on
    ///   that Desktop, takes the window; else the stage of its name there, else it is made
    ///   again there with its name and recency, among the stages where it was
    ///   ([`Model::place_among_stages`]).
    pub(crate) fn rejoin(&mut self, meta: &WindowMeta, space: SpaceId) -> Option<Rejoin> {
        if !self.rejoins_after_relaunch() || meta.role != WindowRole::Standard || meta.bundle_id.is_empty() {
            return None;
        }
        let keep = QUIT_KEEP.as_secs();
        let now = self.quit_clock;
        let mine: Vec<usize> = (0..self.quit.len())
            .filter(|&i| {
                let q = &self.quit[i];
                q.window.bundle_id == meta.bundle_id && q.pid != meta.pid && q.window.quit_at.is_some_and(|t| t.saturating_add(keep) >= now)
            })
            .collect();
        if mine.is_empty() {
            return None;
        }
        let (at, how) = if let [only] = mine[..]
            && self.app_is_new(meta.pid)
        {
            (only, RejoinHow::OnlyWindow)
        } else {
            let keys: Vec<Saved> = mine.iter().map(|&i| self.quit[i].window.scorer_key(self.quit[i].stage.0)).collect();
            let shown = self.active_stage_in(space).map(|s| s.0);
            let live = live_key(meta, self.seen_hidden(meta));
            let pick = assign(&keys, std::slice::from_ref(&live), LowRule { shown }).into_iter().next().flatten()?;
            (mine[pick.saved], RejoinHow::Matched(pick.grade, pick.points))
        };
        let taken = how.takes_entry();
        let q = if taken { self.quit.remove(at) } else { self.quit[at].clone() };
        let seconds = q.window.quit_at.map_or(0, |t| now.saturating_sub(t));
        // The Desktop its stage is on: the entry's own where the window can be taken there,
        // else the one it opened on.
        let (home, desktop) = match self.rejoin_home(q.space, space) {
            Ok(home) if home == space => (space, "the one it opened on".to_string()),
            Ok(home) => (home, "moved to its Desktop".to_string()),
            Err(why) => (space, format!("kept where it opened: {why}")),
        };
        let alive = self.stage(q.stage).is_some_and(|s| s.space == home);
        let named = q.name.as_deref().and_then(|n| self.find_named(home, n));
        let (stage, made) = match (alive, named) {
            (true, _) => (q.stage, false),
            (false, Some(s)) => (s, false),
            (false, None) => {
                let s = self.create_stage(home, q.name.clone());
                self.place_among_stages(s, q.stage);
                if let Some(st) = self.stage_mut(s) {
                    st.last_active = q.last_active;
                }
                (s, true)
            }
        };
        tracing::info!(
            id = meta.id.0,
            pid = meta.pid,
            stage = stage.0,
            how = how.text(),
            grade = how.grade().map_or("", Grade::name),
            points = how.points(),
            made_again = made,
            seconds,
            other_desktop = q.space != space,
            desktop,
            "an app opened again within two minutes of its quit: its window back in the stage it was in"
        );
        Some(Rejoin { stage, made, slot: if made { q.slot } else { None }, space: home, z: q.window.z, key: q.window.key })
    }

    /// The Desktop a relaunched app's window goes back to: `was`, its entry's, when that is
    /// the Desktop it opened on (`opened`) or the window can be taken there; `Err` with why
    /// it stays where it opened (the log's words). Taken there only when `was` is still a
    /// Space of the model, on the same screen as `opened` (a window's frame is its screen's),
    /// bound to a Desktop the window server lists now, and the window engine can put a window
    /// on a Desktop that does not show ([`Model::set_desktops_to_cross`]).
    pub(crate) fn rejoin_home(&self, was: SpaceId, opened: SpaceId) -> Result<SpaceId, &'static str> {
        if was == opened {
            return Ok(opened);
        }
        if !self.has_space(was) {
            return Err("its Desktop is gone");
        }
        if self.space_display(was) != self.space_display(opened) {
            return Err("its Desktop is on another screen");
        }
        let Some(listed) = self.cross_desks.as_ref() else {
            return Err("the window engine takes no window to a Desktop not shown, or the window server's listing does not decide now");
        };
        match self.desk_of_space(was) {
            None => Err("its Desktop is not one the window server's listing named"),
            Some(desk) if !listed.contains(&desk) => Err("the window server lists its Desktop no more"),
            Some(_) => Ok(was),
        }
    }

    /// The Desktops a relaunched app's window may be taken to ([`Model::rejoin_home`]): every
    /// Desktop the window server lists now (its ids), when the window engine can put a window
    /// on, or hide it in a stage of, a Desktop that does not show; `None` when it cannot, or
    /// the listing does not decide now. The platform's word, said before a new window is
    /// placed.
    pub fn set_desktops_to_cross(&mut self, listed: Option<BTreeSet<u64>>) {
        self.cross_desks = listed;
    }

    /// What the last new window did when it went back to a stage of its app's quit
    /// ([`Model::rejoin`]), once: the platform has the window engine take a window whose
    /// stage is on another Desktop there, and judges the launch's activation
    /// ([`crate::engine::relaunch`]).
    pub fn take_rejoined(&mut self) -> Option<Rejoined> {
        self.rejoined.take()
    }

    /// True while a window of the app of `pid` (opened again) is still expected on a Desktop
    /// shown: an entry of its quit there not taken yet, within [`QUIT_KEEP`]. The app's bundle
    /// is read from a window of `pid` the model knows.
    pub fn relaunch_expected_here(&self, pid: Pid) -> bool {
        let Some(bundle) = self.windows.values().find(|w| w.meta.pid == pid && !w.meta.bundle_id.is_empty()).map(|w| w.meta.bundle_id.as_str()) else {
            return false;
        };
        let (keep, now) = (QUIT_KEEP.as_secs(), self.quit_clock);
        self.quit.iter().any(|q| {
            q.window.bundle_id == bundle && q.pid != pid && self.is_shown_space(q.space) && q.window.quit_at.is_some_and(|t| t.saturating_add(keep) >= now)
        })
    }

    /// The window of app `pid` in the stage in front on a Desktop shown (the main screen's
    /// first): that stage's key window when it is the app's, else the app's frontmost one
    /// there. Where the keyboard goes when the app's own key window was taken to another
    /// Desktop at its launch.
    pub fn relaunch_window_here(&self, pid: Pid) -> Option<WindowId> {
        self.displays.iter().filter_map(|d| self.active_stage(d.id)).find_map(|stage| self.activated_key(stage, pid, None))
    }

    /// What the model knows of app `pid`, opened again, for its launch's activation
    /// ([`crate::engine::relaunch::judge`]); `said`: the window the app names as its key one
    /// (asked now), if it names one.
    pub fn relaunch_facts(&self, pid: Pid, said: Option<WindowId>) -> crate::engine::relaunch::Launch {
        let mine = |w: &&super::WindowState| w.meta.pid == pid && w.meta.role == WindowRole::Standard;
        let here = self.windows.values().filter(mine).any(|w| w.sticky || self.is_shown_space(w.space));
        let elsewhere = |id: WindowId| self.windows.get(&id).filter(mine).filter(|w| !w.sticky && !self.is_shown_space(w.space)).map(|w| w.meta.id);
        let key = said.and_then(|id| self.resolve_standard(id)).and_then(elsewhere);
        let recent = self
            .stages
            .iter()
            .filter(|s| !self.is_shown_space(s.space) && s.windows.iter().any(|id| elsewhere(*id).is_some()))
            .max_by_key(|s| s.last_active)
            .and_then(|s| s.key.and_then(elsewhere).or_else(|| s.windows.iter().copied().find_map(elsewhere)));
        crate::engine::relaunch::Launch { switches_spaces: self.options.settings.switch_to_app_space, here, key, recent }
    }

    /// Stage `stage`, just made again for an entry of stage `was` (gone), goes back among its
    /// Desktop's stages where `was` stood: before the first stage made after it (stage ids
    /// grow with creation), as [`merge_quit`] writes it, so its number is the one it had.
    fn place_among_stages(&mut self, stage: StageId, was: StageId) {
        let Some(from) = self.stages.iter().position(|s| s.id == stage) else { return };
        let moved = self.stages.remove(from);
        let at = self.stages.iter().position(|s| s.id > was).unwrap_or(self.stages.len());
        self.stages.insert(at, moved);
    }

    /// A stage made again for a relaunched app's window ([`Model::rejoin`]) that does not
    /// come in front: its card back at the strip slot it had, as far as the strip holds.
    pub(crate) fn back_in_slot(&mut self, space: SpaceId, stage: StageId, slot: usize) {
        let Some(slots) = self.slots.get_mut(&space) else { return };
        let Some(at) = slots.iter().position(|&s| s == stage) else { return };
        slots.remove(at);
        slots.insert(slot.min(slots.len()), stage);
    }

    /// The entries of windows whose app quit, kept for the file.
    pub fn quit_windows(&self) -> &[QuitWindow] {
        &self.quit
    }

    /// True when Space `space` has entries of windows whose app quit.
    pub(crate) fn space_has_quit(&self, space: SpaceId) -> bool {
        self.quit.iter().any(|q| q.space == space)
    }

    /// The Space's saved stages with the entries of its windows whose app quit
    /// ([`merge_quit`]); `live`: the ids of `stages` in order.
    pub(crate) fn with_quit(&self, space: SpaceId, live: &[StageId], stages: Vec<SavedStage>, active: Option<usize>, slots: Vec<usize>) -> (Vec<SavedStage>, Option<usize>, Vec<usize>) {
        let quit: Vec<&QuitWindow> = self.quit.iter().filter(|q| q.space == space).collect();
        merge_quit(live, stages, active, slots, &quit)
    }
}

/// How a relaunched app's window was matched to its kept entry ([`Model::rejoin`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RejoinHow {
    /// The app's only entry, its first window: whatever its title and frame.
    OnlyWindow,
    /// By the restore's scored matcher (title, frame, fingerprint): its grade and points.
    Matched(Grade, u32),
}

impl RejoinHow {
    /// For the log.
    fn text(self) -> &'static str {
        match self {
            RejoinHow::OnlyWindow => "the app's only window",
            RejoinHow::Matched(..) => "by title and frame",
        }
    }

    /// The scored match's grade.
    fn grade(self) -> Option<Grade> {
        match self {
            RejoinHow::OnlyWindow => None,
            RejoinHow::Matched(g, _) => Some(g),
        }
    }

    /// The scored match's points (none for the app's only window).
    fn points(self) -> u32 {
        match self {
            RejoinHow::OnlyWindow => 0,
            RejoinHow::Matched(_, p) => p,
        }
    }

    /// True when the entry is used (a low match into the stage shown leaves it).
    fn takes_entry(self) -> bool {
        self.grade().is_none_or(Grade::confident)
    }
}

/// Where [`Model::rejoin`] sends a relaunched app's window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rejoin {
    /// Its stage.
    pub stage: StageId,
    /// The stage was made again (it went with the app's last window).
    pub made: bool,
    /// Its card's slot when it was made again (and had one).
    pub slot: Option<usize>,
    /// The Desktop its stage is on: the one the window opened on, or its entry's
    /// ([`Model::rejoin_home`]).
    pub space: SpaceId,
    /// Its place among its stage's windows when its app quit, front to back.
    pub z: usize,
    /// It was its stage's key window then.
    pub key: bool,
}

/// What a relaunched app's new window did ([`Model::take_rejoined`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rejoined {
    /// The window.
    pub window: WindowId,
    /// Its app's new process.
    pub pid: Pid,
    /// The stage it went back to.
    pub stage: StageId,
    /// The Desktop that stage is on.
    pub space: SpaceId,
    /// That Desktop is another than the one the window opened on: the window engine takes
    /// the window there (into its stage's hiding place when the model counts it hidden).
    pub crossed: bool,
}

/// One Space's saved stages (`stages`, their ids `live`, the active index and strip slots as
/// indices into them) with the entries `quit` of its windows whose app quit: an entry whose
/// stage is still there goes after that stage's windows; the others make the stages they had
/// again (name, recency, windows front to back, the first key only), each among the stages
/// where its id puts it (creation order) and in the strip where its card was.
pub(crate) fn merge_quit(live: &[StageId], stages: Vec<SavedStage>, active: Option<usize>, slots: Vec<usize>, quit: &[&QuitWindow]) -> (Vec<SavedStage>, Option<usize>, Vec<usize>) {
    if quit.is_empty() {
        return (stages, active, slots);
    }
    let mut stages = stages;
    let mut sorted: Vec<&QuitWindow> = quit.to_vec();
    sorted.sort_by_key(|q| (q.window.z, q.window.quit_at));
    let mut ghosts: BTreeMap<StageId, (SavedStage, Option<usize>)> = BTreeMap::new();
    for q in sorted {
        let (stage, has_key) = match live.iter().position(|&s| s == q.stage) {
            Some(i) => {
                let has_key = stages[i].windows.iter().any(|w| w.key);
                (&mut stages[i], has_key)
            }
            None => {
                let (g, slot) = ghosts.entry(q.stage).or_insert_with(|| {
                    (SavedStage { name: q.name.clone(), windows: Vec::new(), last_active: Some(q.last_active) }, q.slot)
                });
                *slot = match (*slot, q.slot) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
                let has_key = g.windows.iter().any(|w| w.key);
                (g, has_key)
            }
        };
        let z = stage.windows.len();
        stage.windows.push(SavedWindow { z, key: q.window.key && !has_key, ..q.window.clone() });
    }
    // Each stage that left with its windows goes back before the first stage made after it.
    let mut ids: Vec<Option<StageId>> = live.iter().copied().map(Some).collect();
    let mut placed_slots: Vec<(usize, StageId)> = Vec::new();
    for (id, (stage, slot)) in ghosts {
        let at = ids.iter().position(|x| x.is_some_and(|x| x > id)).unwrap_or(ids.len());
        ids.insert(at, Some(id));
        stages.insert(at, stage);
        if let Some(slot) = slot {
            placed_slots.push((slot, id));
        }
    }
    let index_of = |id: StageId| ids.iter().position(|x| *x == Some(id));
    let active = active.and_then(|i| live.get(i)).and_then(|&id| index_of(id));
    let mut slots: Vec<usize> = slots.iter().filter_map(|&i| live.get(i)).filter_map(|&id| index_of(id)).collect();
    placed_slots.sort();
    for (slot, id) in placed_slots {
        if let Some(i) = index_of(id) {
            slots.insert(slot.min(slots.len()), i);
        }
    }
    (stages, active, slots)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod rejoin_tests;
