//! The strip: which stages show as cards, in which slots.
//!
//! Apple's strip is slot stable (measured 2026-10-12; `docs/UX-SPEC.md`, "Where we match Apple"):
//!
//! - Switching to a stage whose card is in the strip is a **swap**: the stage being left takes
//!   the slot the clicked card vacated.
//! - A stage that **enters** the strip (the stage left by a desktop reveal or a hotkey switch to
//!   an out-of-view stage, a new inactive stage) takes a free slot at the bottom; with none
//!   free it takes the slot of the **least recently used** card, which drops out of view (its
//!   windows stay parked).
//! - At most `capacity` cards show; the platform computes it from the screen height
//!   (`[strip] capacity*`, Apple: 5 at 1130 pt, 6 at 1410 pt).
//!
//! [`StripOrder::InPlace`] (an extension, "Keep stages in place") instead gives every stage a
//! place of its own, in creation order per Space (hotkey numbers follow it), whatever was
//! clicked: the stage you leave goes back to its own place. [`ActiveCard`] says how the active
//! stage's place shows, and [`Model::strip_in`] how stages past the capacity share the last
//! place. [`StripOrder::Dock`] ("Follow the Dock") is the same with the places ordered by the
//! Dock's order of the stages' apps instead of creation order (`dock.rs`).
//!
//! Every Space has its own strip: slots, order and recency are kept per Space, and a
//! display's strip shows the Space it shows now.

use std::collections::HashSet;

use super::{DisplayId, Model, Pid, SpaceId, StageId, WindowId, WindowRole};
use crate::engine::settings::AppWindows;

mod dock;

pub use dock::DockApp;

/// How cards are ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StripOrder {
    /// Apple's slot-stable order with swap and least-recently-used eviction (`"native"`).
    #[default]
    Native,
    /// Every stage in a place of its own, in creation order per Space, never moved by a click
    /// (`"in_place"`; `"fixed"` is its older name).
    InPlace,
    /// Every stage in a place of its own as in [`StripOrder::InPlace`], the places in the
    /// Dock's order of the stages' apps (`"dock"`, "Follow the Dock"). Cards cannot be
    /// dragged to another place: the Dock decides.
    Dock,
}

impl StripOrder {
    /// The value of `[strip] order` that names it.
    pub fn name(self) -> &'static str {
        match self {
            StripOrder::Native => "native",
            StripOrder::InPlace => "in_place",
            StripOrder::Dock => "dock",
        }
    }

    /// True when every stage has a place of its own ([`StripOrder::InPlace`],
    /// [`StripOrder::Dock`]).
    pub fn in_place(self) -> bool {
        self != StripOrder::Native
    }
}

/// How the active stage's place shows in place ([`StripOrder::InPlace`], [`StripOrder::Dock`];
/// `[strip] active`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveCard {
    /// No card, as Apple's: the cards below its place close up (`"close"`).
    #[default]
    Close,
    /// An empty slot the size of its card, so every other card stays exactly where it was
    /// (`"gap"`).
    Gap,
    /// A highlighted card (`"card"`; the older `show_active = true`).
    Card,
}

/// Strip options: ours, since macOS has no setting for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripOptions {
    /// Card order.
    pub order: StripOrder,
    /// How the active stage shows. Applies in place only ([`StripOrder::InPlace`],
    /// [`StripOrder::Dock`]); Apple's native strip never shows the active stage.
    pub active: ActiveCard,
    /// The most cards shown (Apple: 6 at 1440 pt height); computed by the platform. In
    /// place, with [`ActiveCard::Gap`] or [`ActiveCard::Card`], the active stage's place
    /// counts as one.
    pub capacity: usize,
}

impl Default for StripOptions {
    fn default() -> Self {
        Self {
            order: StripOrder::Native,
            active: ActiveCard::Close,
            capacity: 6,
        }
    }
}

/// One card to draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StripCard {
    /// The stage.
    pub stage: StageId,
    /// Its 1-based hotkey number.
    pub number: usize,
    /// Its name, if any.
    pub name: Option<String>,
    /// Standard member windows, front to back.
    pub windows: Vec<WindowId>,
    /// Distinct apps in icon order (by their front-most window).
    pub apps: Vec<Pid>,
    /// True for the active stage (in place, with [`ActiveCard::Gap`] or [`ActiveCard::Card`]).
    pub active: bool,
    /// An empty slot, not drawn: the active stage's place with [`ActiveCard::Gap`], laid out
    /// at the size of its card so every other card keeps its place.
    pub gap: bool,
}

impl Model {
    /// The cards for the main display (the Space it shows now).
    pub fn strip(&self) -> Vec<StripCard> {
        self.strip_for(self.displays[0].id)
    }

    /// True when the strip stays hidden until edge hover (Apple's "Show recent apps" off).
    pub fn strip_auto_hides(&self) -> bool {
        self.options.settings.hide_recent_apps
    }

    /// The cards for one display: those of the Space it shows now.
    pub fn strip_for(&self, display: DisplayId) -> Vec<StripCard> {
        self.strip_in(self.current_space(display))
    }

    /// The cards of one Space, top to bottom.
    ///
    /// In place ([`StripOrder::InPlace`]) every stage holding windows (or declared in config)
    /// has a place in creation order ([`StripOrder::Dock`]: in Dock order,
    /// [`Model::place_order`]); the active stage's place shows as [`ActiveCard`] says.
    /// With more places than `capacity`, the first `capacity - 1` stages of the Space (the
    /// active one included, whatever it shows) keep theirs, and the stages past them share
    /// the places left at the bottom: the most recently used of them show, in creation order.
    /// So no stage is ever without a way back through the strip, the head never moves for a
    /// click, and only the bottom place changes hands (two with [`ActiveCard::Close`] while
    /// the active stage sits in the head and so frees its place).
    pub fn strip_in(&self, space: SpaceId) -> Vec<StripCard> {
        let opts = self.options.strip;
        let active = self.active_stage_in(space);
        let one_at_a_time = self.options.settings.app_windows == AppWindows::OneAtATime;
        if opts.order == StripOrder::Native {
            let ids = self.slots.get(&space).cloned().unwrap_or_default();
            let cards: Vec<StripCard> = ids.into_iter().filter_map(|id| self.card(id, Some(id) == active)).collect();
            return if one_at_a_time {
                self.group_one_at_a_time(space, cards, false).into_iter().map(|(_, c)| c).collect()
            } else {
                cards
            };
        }
        self.in_place_cards(space).into_iter().map(|(_, c)| c).collect()
    }

    /// [`Model::strip_in`] in place ([`StripOrder::InPlace`], [`StripOrder::Dock`]): each card
    /// with the stage whose place it shows (the card's own stage, or with "One at a Time" the
    /// first stage of its app's group).
    fn in_place_cards(&self, space: SpaceId) -> Vec<(StageId, StripCard)> {
        let opts = self.options.strip;
        let active = self.active_stage_in(space);
        let one_at_a_time = self.options.settings.app_windows == AppWindows::OneAtATime;
        // Every place, the active stage's too (while it shows windows).
        let places: Vec<StripCard> = self
            .place_order(space)
            .into_iter()
            .filter(|s| {
                s.space == space
                    && if Some(s.id) == active { !s.windows.is_empty() } else { self.strip_shows(s.id) }
            })
            .filter_map(|s| self.card(s.id, Some(s.id) == active))
            .collect();
        let places: Vec<(StageId, StripCard)> = if one_at_a_time {
            self.group_one_at_a_time(space, places, true)
        } else {
            places.into_iter().map(|c| (c.stage, c)).collect()
        };
        let holds = |c: &StripCard| !c.active || opts.active != ActiveCard::Close;
        let capacity = self.capacity_of(space);
        let shown: Vec<(StageId, StripCard)> = if places.iter().filter(|(_, c)| holds(c)).count() <= capacity {
            places.into_iter().filter(|(_, c)| holds(c)).collect()
        } else {
            let head = capacity.saturating_sub(1).min(places.len());
            let room = capacity - places[..head].iter().filter(|(_, c)| holds(c)).count();
            let mut tail: Vec<(u64, usize)> = places
                .iter()
                .enumerate()
                .skip(head)
                .filter(|(_, (_, c))| !c.active)
                .map(|(i, (_, c))| (self.card_recency(c), i))
                .collect();
            tail.sort_by(|a, b| b.cmp(a));
            let keep: HashSet<usize> = tail.into_iter().take(room).map(|t| t.1).collect();
            places
                .into_iter()
                .enumerate()
                .filter(|(i, (_, c))| (*i < head && holds(c)) || keep.contains(i))
                .map(|(_, p)| p)
                .collect()
        };
        shown
            .into_iter()
            .map(|(place, c)| (place, StripCard { gap: c.active && opts.active == ActiveCard::Gap, ..c }))
            .collect()
    }

    /// In place, `stage`'s card dragged right above `before`'s (the bottom for `None`), both
    /// cards in the strip: the stages shown trade places among the places they hold, and the
    /// stages out of view (and the active one with [`ActiveCard::Close`]) keep theirs and
    /// their numbers. So the strip shows the same stages after the drop, in the order the drag
    /// left them, which is what it drew at the release: the dropped card settles into the
    /// slot it was dropped in and no other card changes (round 9C). A card that lands in the
    /// bottom places, which go by recency, counts as used, as does one pushed down there.
    ///
    /// `None` when either card is not in the strip, or when the strip would come out other
    /// than drawn ("One at a Time" groups): the caller moves the stage in creation order.
    /// `Some(moved)` otherwise.
    pub(crate) fn reorder_shown(&mut self, space: SpaceId, stage: StageId, before: Option<StageId>) -> Option<bool> {
        let shown = self.in_place_cards(space);
        let place_of = |s: StageId| shown.iter().find(|(_, c)| c.stage == s).map(|(p, _)| *p);
        let from = place_of(stage)?;
        let before = match before {
            Some(b) => Some(place_of(b)?),
            None => None,
        };
        let old: Vec<StageId> = shown.iter().map(|(p, _)| *p).collect();
        let mut want: Vec<StageId> = old.iter().copied().filter(|&p| p != from).collect();
        let at = before.and_then(|b| want.iter().position(|&p| p == b)).unwrap_or(want.len());
        want.insert(at, from);
        if want == old {
            return Some(false);
        }
        let mut at: Vec<usize> = old.iter().filter_map(|p| self.stages.iter().position(|s| s.id == *p)).collect();
        if at.len() != old.len() {
            return None;
        }
        at.sort_unstable();
        let saved = self.stages.clone();
        let mut order: Vec<StageId> = self.stages.iter().map(|s| s.id).collect();
        for (i, p) in at.iter().zip(&want) {
            order[*i] = *p;
        }
        self.stages.sort_by_key(|s| order.iter().position(|id| *id == s.id));
        let places = |m: &Model| m.in_place_cards(space).into_iter().map(|(p, _)| p).collect::<Vec<_>>();
        if !self.is_active(stage) {
            self.touch(stage);
        }
        let now = places(self);
        if now != want {
            // A card pushed down into the bottom places keeps showing: it counts as used.
            let pushed: Vec<StageId> =
                want.iter().copied().filter(|p| !now.contains(p) && *p != stage && !self.is_active(*p)).collect();
            for p in pushed {
                self.touch(p);
            }
            if !self.is_active(stage) {
                self.touch(stage);
            }
        }
        if places(self) != want {
            self.stages = saved;
            return None;
        }
        Some(true)
    }

    /// When a card's stages were last used: the most recent of the stages its windows sit in
    /// (a "One at a Time" card stands for several).
    fn card_recency(&self, card: &StripCard) -> u64 {
        let own = self.stage(card.stage).map_or(0, |s| s.last_active);
        card.windows
            .iter()
            .filter_map(|w| self.stage_of(*w))
            .filter_map(|s| self.stage(s))
            .map(|s| s.last_active)
            .fold(own, u64::max)
    }

    /// The stage whose slot shows `target`'s card on `space` (native order): `target` itself,
    /// or with "One at a Time" the first stage of its app's group, whose slot the grouped card
    /// takes while carrying `target` (the app's next window). `None` when no card shows it.
    pub(crate) fn slot_showing(&self, space: SpaceId, target: StageId) -> Option<StageId> {
        if self.options.strip.order != StripOrder::Native {
            return None;
        }
        let active = self.active_stage_in(space);
        let slots = self.slots.get(&space)?;
        let cards: Vec<StripCard> = slots.iter().filter_map(|&id| self.card(id, Some(id) == active)).collect();
        if self.options.settings.app_windows != AppWindows::OneAtATime {
            return slots.contains(&target).then_some(target);
        }
        self.group_one_at_a_time(space, cards, false)
            .into_iter()
            .find(|(_, c)| c.stage == target)
            .map(|(slot, _)| slot)
    }

    /// With "One at a Time", an app's windows sit in stages of one window each; Apple shows
    /// the app once on the left, and clicking it again opens the next window. So the cards
    /// of single-app stages of one app become one card (in the first one's slot) whose stage
    /// is the app's least recently shown window (clicks cycle through them all), with the
    /// app's other waiting windows stacked behind it. Each card comes with the stage whose
    /// slot it takes.
    ///
    /// `active_joins` (in place): the active stage's own card, when it is one of these
    /// single-app stages, counts as one of the app's places too, so the grouped card keeps
    /// the app's first place whichever of its windows shows; while the app has waiting
    /// windows the active one takes no place of its own.
    fn group_one_at_a_time(&self, space: SpaceId, cards: Vec<StripCard>, active_joins: bool) -> Vec<(StageId, StripCard)> {
        let single_app = |c: &StripCard| (c.apps.len() == 1).then(|| c.apps[0]);
        let mut out: Vec<(StageId, StripCard)> = Vec::new();
        let mut done: Vec<Pid> = Vec::new();
        for card in cards {
            let slot = card.stage;
            let Some(pid) = single_app(&card).filter(|_| !card.active || active_joins) else {
                out.push((slot, card));
                continue;
            };
            if done.contains(&pid) {
                continue;
            }
            done.push(pid);
            // Every inactive single-window-app stage of this app on the Space, also the
            // ones out of view, least recently shown first.
            let mut group: Vec<(u64, StageId)> = self
                .stages
                .iter()
                .filter(|s| s.space == space && !self.is_active(s.id) && !s.windows.is_empty())
                .filter(|s| s.windows.iter().all(|w| self.windows.get(w).is_some_and(|w| w.meta.pid == pid)))
                .map(|s| (s.last_active, s.id))
                .collect();
            group.sort();
            let Some(next) = group.first().map(|g| g.1).and_then(|id| self.card(id, false)) else {
                out.push((slot, card));
                continue;
            };
            let mut windows = next.windows.clone();
            for (_, id) in group.iter().skip(1) {
                if let Some(s) = self.stage(*id) {
                    for w in &s.windows {
                        if !windows.contains(w) {
                            windows.push(*w);
                        }
                    }
                }
            }
            out.push((slot, StripCard { windows, active: false, gap: false, ..next }));
        }
        out
    }

    /// Updates the strip options; capacity changes evict least recently used cards or refill.
    pub fn set_strip_options(&mut self, options: StripOptions) {
        self.options.strip = options;
        self.normalize_slots();
    }

    /// Sets how many cards fit on every display (the platform computes it from the display
    /// height); a display's own number ([`Model::set_display_capacity`]) is forgotten.
    pub fn set_strip_capacity(&mut self, capacity: usize) {
        self.options.strip.capacity = capacity;
        self.capacity.clear();
        self.normalize_slots();
    }

    /// Sets how many cards fit on one display's strip (its height decides: Apple shows 5 on
    /// a laptop's screen, 6 on a 5K one).
    pub fn set_display_capacity(&mut self, display: DisplayId, capacity: usize) {
        self.capacity.insert(display, capacity);
        self.normalize_slots();
    }

    fn card(&self, id: StageId, active: bool) -> Option<StripCard> {
        let s = self.stage(id)?;
        let windows: Vec<WindowId> = s
            .windows
            .iter()
            .copied()
            .filter(|w| {
                self.windows
                    .get(w)
                    .is_some_and(|w| w.meta.role == WindowRole::Standard && !self.hidden_apps.contains(&w.meta.pid))
            })
            .collect();
        let mut apps = Vec::new();
        for w in &windows {
            if let Some(pid) = self.windows.get(w).map(|w| w.meta.pid)
                && !apps.contains(&pid)
            {
                apps.push(pid);
            }
        }
        Some(StripCard {
            stage: id,
            number: self.stage_number(id)?,
            name: s.name.clone(),
            windows,
            apps,
            active,
            gap: false,
        })
    }

    /// An inactive stage that may hold a card: it has windows or is declared in config.
    pub(crate) fn strip_eligible(&self, id: StageId) -> bool {
        let Some(s) = self.stage(id) else {
            return false;
        };
        !self.is_active(id)
            && (!s.windows.is_empty() || s.name.as_deref().is_some_and(|n| self.is_declared(n)))
    }

    /// An eligible stage ([`Model::strip_eligible`]) whose card shows: not one whose windows
    /// all belong to hidden apps ([`Model::hidden_stage`]).
    pub(crate) fn strip_shows(&self, id: StageId) -> bool {
        self.strip_eligible(id) && !self.hidden_stage(id)
    }

    /// The stage `leaving` gives up the active spot to `target`, whose card showed in the slot
    /// of `clicked` ([`Model::slot_showing`]; `target` itself unless "One at a Time" grouped
    /// it): `leaving` takes that slot. A grouped card's slot stage moves to `target`'s own
    /// slot (or enters the strip when `target` had none), so the app's card stays in view. With
    /// no card for `target`, `leaving` enters the strip.
    pub(crate) fn strip_swap(&mut self, space: SpaceId, leaving: StageId, target: StageId, clicked: Option<StageId>) {
        let slots = self.slots.entry(space).or_default();
        let shown_at = clicked.and_then(|c| slots.iter().position(|&s| s == c));
        let own = slots.iter().position(|&s| s == target);
        match (shown_at, own) {
            (Some(i), _) if slots[i] == target => slots[i] = leaving,
            (Some(i), own) => {
                let displaced = slots[i];
                slots[i] = leaving;
                match own {
                    Some(j) => slots[j] = displaced,
                    None => self.strip_enter(space, displaced),
                }
            }
            (None, Some(j)) => slots[j] = leaving,
            (None, None) => self.strip_enter(space, leaving),
        }
    }

    /// A stage enters the strip: a free slot at the bottom, else the least recently used
    /// card's slot.
    pub(crate) fn strip_enter(&mut self, space: SpaceId, stage: StageId) {
        // In place, the stages past the capacity show by recency: a stage never used yet (a
        // window dropped on the strip, a new stage in the background) counts as used now, or
        // it would enter the strip with no card.
        if self.options.strip.order.in_place() && self.stage(stage).is_some_and(|s| s.last_active == 0) {
            self.touch(stage);
        }
        let capacity = self.capacity_of(space);
        if capacity == 0 {
            return;
        }
        let recency: Vec<(StageId, u64)> =
            self.stages.iter().map(|s| (s.id, s.last_active)).collect();
        let slots = self.slots.entry(space).or_default();
        if slots.contains(&stage) {
            return;
        }
        if slots.len() < capacity {
            slots.push(stage);
            return;
        }
        let age = |id: StageId| recency.iter().find(|r| r.0 == id).map_or(0, |r| r.1);
        if let Some((i, _)) = slots.iter().enumerate().min_by_key(|(_, s)| age(**s)) {
            slots[i] = stage;
        }
    }

    /// Marks `stage` as just used (its recency is the clock's next tick).
    pub(crate) fn touch(&mut self, stage: StageId) {
        let t = self.tick();
        if let Some(s) = self.stage_mut(stage) {
            s.last_active = t;
        }
    }

    /// Keeps the slots consistent: only eligible stages, no duplicates, at most `capacity`
    /// (evicting least recently used), and free room refilled with the most recent stages
    /// that are out of view. A stage whose apps are all hidden leaves its slot to the most
    /// recent stage out of view, in place, and the slot is noted for its return
    /// ([`Model::app_unhidden`]; Apple's, measured 11-09). The cards minimizes made that are no
    /// longer as they left them are forgotten here ([`Model::forget_changed_minimized`]).
    pub(crate) fn normalize_slots(&mut self) {
        let spaces: Vec<SpaceId> = self.spaces.iter().map(|s| s.id).collect();
        self.slots.retain(|d, _| spaces.contains(d));
        let alive: HashSet<StageId> = self.stages.iter().map(|s| s.id).collect();
        self.hidden_slots.retain(|s, _| alive.contains(s));
        for space in spaces {
            let capacity = self.capacity_of(space);
            let mut seen = Vec::new();
            // A hidden stage's slot stays as a hole (`None`) until refilled below.
            let mut holes: Vec<Option<StageId>> = Vec::new();
            for s in self.slots.remove(&space).unwrap_or_default() {
                if seen.contains(&s) || !self.stage(s).is_some_and(|st| st.space == space) || !self.strip_eligible(s) {
                    seen.push(s);
                    continue;
                }
                seen.push(s);
                if self.hidden_stage(s) {
                    self.hidden_slots.insert(s, holes.len());
                    holes.push(None);
                } else {
                    holes.push(Some(s));
                }
            }
            while holes.len() > capacity {
                let oldest = match holes.iter().rposition(Option::is_none) {
                    Some(i) => Some(i),
                    None => holes
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, s)| s.and_then(|s| self.stage(s)).map_or(0, |st| st.last_active))
                        .map(|(i, _)| i),
                };
                match oldest {
                    Some(i) => {
                        holes.remove(i);
                    }
                    None => break,
                }
            }
            let mut out_of_view: Vec<(u64, StageId)> = self
                .stages
                .iter()
                .filter(|s| s.space == space && !holes.contains(&Some(s.id)) && self.strip_shows(s.id))
                .map(|s| (s.last_active, s.id))
                .collect();
            out_of_view.sort_by(|a, b| b.cmp(a));
            let mut fill = out_of_view.into_iter().map(|o| o.1);
            for hole in holes.iter_mut().filter(|h| h.is_none()) {
                match fill.next() {
                    Some(id) => *hole = Some(id),
                    None => break,
                }
            }
            let mut slots: Vec<StageId> = holes.into_iter().flatten().collect();
            for id in fill {
                if slots.len() >= capacity {
                    break;
                }
                if !slots.contains(&id) {
                    slots.push(id);
                }
            }
            self.slots.insert(space, slots);
        }
        self.forget_changed_minimized();
    }

    /// Stage IDs in the strip's slots for a display's current Space (native order), top to
    /// bottom.
    pub fn strip_slots(&self, display: DisplayId) -> Vec<StageId> {
        self.slots.get(&self.current_space(display)).cloned().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod dock_tests;
