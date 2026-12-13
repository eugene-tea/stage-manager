//! Windows minimized out of one stage share a card ([`super`]): the group kept, its order and
//! frames, what ends the memory and what does not, the key off. Every test states the key's
//! value. Made-up titles only.

use crate::engine::model::{Model, ModelOptions, StageId, StripOrder, Target, WindowId};
use crate::engine::geometry::Rect;
use crate::engine::rules::{Decision, Placement, RuleAction};
use crate::engine::testkit::*;

/// A model plus a fake desktop that runs every action.
struct Env {
    m: Model,
    d: Desk,
}

impl Env {
    /// `[windows] minimize_keeps_group = keeps`, the strip in Apple's order.
    fn new(keeps: bool) -> Self {
        Self::with(keeps, ModelOptions::default())
    }

    fn with(keeps: bool, options: ModelOptions) -> Self {
        let mut m = model_with(options);
        m.set_minimize_keeps_group(keeps);
        Self { m, d: Desk::default() }
    }

    /// Opens window `id` of app `pid` (its own bundle id).
    fn add(&mut self, id: u32, pid: i32, action: RuleAction) {
        let mt = meta(id, pid, &format!("com.example.app{pid}"));
        self.d.open(&mt);
        let obs = self.d.obs();
        let a = self.m.add_window(mt, &Decision { action, placement: Placement::AsIs, ..Decision::default() }, &obs);
        self.d.apply(&self.m, &a);
    }

    /// One stage in front holding windows `ids`, the first in front (each its own app).
    fn stage_of_windows(&mut self, ids: &[u32]) -> StageId {
        for (i, &id) in ids.iter().rev().enumerate() {
            self.add(id, 100 + id as i32, if i == 0 { RuleAction::New } else { RuleAction::Current });
        }
        let s = self.s(ids[0]);
        assert_eq!(self.m.stage(s).map(|s| s.windows.clone()), Some(ids.iter().map(|&i| w(i)).collect()), "set up front to back");
        s
    }

    fn minimize(&mut self, id: u32) {
        let obs = self.d.obs();
        let a = self.m.minimize_to_strip(w(id), &obs);
        assert!(!a.is_empty(), "window {id} minimized");
        self.d.apply(&self.m, &a);
    }

    fn switch(&mut self, stage: StageId) {
        let obs = self.d.obs();
        let a = self.m.switch_to(stage, &obs);
        assert!(!a.is_empty(), "switched");
        self.d.apply(&self.m, &a);
    }

    fn s(&self, id: u32) -> StageId {
        self.m.stage_of(w(id)).expect("in a stage")
    }

    /// The windows of the stage holding `id`, front to back.
    fn card(&self, id: u32) -> Vec<u32> {
        self.m.stage(self.s(id)).map(|s| s.windows.iter().map(|w| w.0).collect()).unwrap_or_default()
    }

    fn restore(&self, id: u32) -> Rect {
        self.m.window(w(id)).map(|x| x.restore).expect("managed")
    }

    fn active(&self) -> Option<StageId> {
        self.m.main_active_stage()
    }
}

both_engines! {
    /// The owner's report (12-13): a stage of two windows, ⌘M on one, then on the other. Kept, one
    /// card holding both, the first minimized in front, each at its own frame; the view stays.
    #[test]
    fn two_windows_minimized_one_after_another_share_one_card() {
        let mut e = Env::new(true);
        let source = e.stage_of_windows(&[1, 2]);
        let frames = (e.restore(1), e.restore(2));
        e.minimize(1);
        e.minimize(2);
        let card = e.s(1);
        assert_eq!(e.card(1), [1, 2], "one card, the first minimized in front");
        assert_eq!(e.s(2), card);
        assert_eq!(e.m.stage(card).and_then(|s| s.key), Some(w(1)), "the front one is its key");
        assert_eq!((e.restore(1), e.restore(2)), frames, "each keeps its own frame");
        assert!(e.d.parked(w(1)) && e.d.parked(w(2)));
        assert_eq!(e.active(), Some(source), "the view does not switch");
        assert!(e.m.stage(source).is_some_and(|s| s.windows.is_empty()), "the source is left empty, as today");
        let cards: Vec<Vec<WindowId>> = e.m.strip().into_iter().filter(|c| !c.active).map(|c| c.windows).collect();
        assert_eq!(cards, [vec![w(1), w(2)]], "one card in the strip");
        // Shown again, the stage comes back in the order it had.
        e.switch(card);
        assert_eq!(e.d.obs().z_order.iter().filter(|x| x.0 <= 2).map(|x| x.0).collect::<Vec<_>>(), [1, 2], "back in its order");
        assert_eq!((e.restore(1), e.restore(2)), frames);
    }

    #[test]
    fn three_windows_minimized_one_at_a_time_grow_one_card() {
        let mut e = Env::new(true);
        e.stage_of_windows(&[1, 2, 3]);
        e.minimize(1);
        assert_eq!(e.card(1), [1]);
        e.minimize(2);
        assert_eq!(e.card(1), [1, 2]);
        e.minimize(3);
        assert_eq!(e.card(1), [1, 2, 3], "the third joins too");
    }

    #[test]
    fn with_the_key_off_every_minimized_window_gets_a_card_of_its_own() {
        let mut e = Env::new(false);
        e.stage_of_windows(&[1, 2]);
        e.minimize(1);
        e.minimize(2);
        assert_ne!(e.s(1), e.s(2), "two cards, as before");
        assert_eq!((e.card(1), e.card(2)), (vec![1], vec![2]));
        assert_eq!(e.m.strip_slots(MAIN)[0], e.s(2), "the last one's card on top");
        assert!(e.m.minimized.is_empty(), "nothing remembered");
    }

    /// Minimizes out of two stages, in turn: each joins the card of its own stage, and a card
    /// joined takes the top slot again (Apple's for a minimize's card).
    #[test]
    fn minimizes_out_of_two_stages_make_a_card_for_each() {
        let mut e = Env::new(true);
        let a = e.stage_of_windows(&[1, 2]);
        let b = e.stage_of_windows(&[3, 4]);
        e.minimize(3);
        e.switch(a);
        e.minimize(1);
        assert_eq!(e.m.strip_slots(MAIN)[0], e.s(1));
        e.switch(b);
        e.minimize(4);
        assert_eq!(e.card(3), [3, 4], "out of the second stage: its own card");
        assert_eq!(e.m.strip_slots(MAIN)[0], e.s(3), "the card joined is on top again");
        e.switch(a);
        e.minimize(2);
        assert_eq!(e.card(1), [1, 2], "out of the first: the first's card");
        assert_ne!(e.s(1), e.s(3));
        assert_eq!(e.m.strip_slots(MAIN)[0], e.s(1), "on top again");
    }

    #[test]
    fn the_card_shown_in_between_makes_the_next_minimize_a_card_of_its_own() {
        let mut e = Env::new(true);
        let source = e.stage_of_windows(&[1, 2]);
        e.minimize(1);
        let card = e.s(1);
        e.switch(card);
        e.switch(source);
        e.minimize(2);
        assert_eq!((e.card(1), e.card(2)), (vec![1], vec![2]), "the card was shown: a new one");
    }

    #[test]
    fn a_window_sent_into_the_card_makes_the_next_minimize_a_card_of_its_own() {
        let mut e = Env::new(true);
        e.stage_of_windows(&[1, 2, 3]);
        e.minimize(1);
        let number = e.m.stage_number(e.s(1)).expect("numbered");
        let obs = e.d.obs();
        let a = e.m.send_window(w(2), Target::Number(number), &obs);
        e.d.apply(&e.m, &a);
        assert_eq!(e.card(1), [2, 1], "sent in front");
        e.minimize(3);
        assert_eq!(e.card(3), [3], "a card of its own");
    }

    /// A window dragged onto the card and off it again: the card holds what the minimizes left,
    /// and still the next minimize makes a card of its own (forgotten at the first change).
    #[test]
    fn a_window_dragged_into_the_card_and_out_again_still_ends_the_group() {
        let mut e = Env::new(true);
        let other = e.stage_of_windows(&[5, 6]);
        let source = e.stage_of_windows(&[1, 2]);
        e.minimize(1);
        let card = e.s(1);
        let a = e.m.move_window_to_stage(other, w(5), card, &e.d.obs());
        e.d.apply(&e.m, &a);
        assert_eq!(e.card(1), [5, 1]);
        let a = e.m.move_window_to_new_stage(card, w(5), None);
        e.d.apply(&e.m, &a);
        assert_eq!(e.card(1), [1], "as the minimize left it, by its windows");
        assert_eq!(e.active(), Some(source));
        e.minimize(2);
        assert_eq!(e.card(2), [2], "a card of its own");
    }

    #[test]
    fn a_window_dragged_out_of_the_card_makes_the_next_minimize_a_card_of_its_own() {
        let mut e = Env::new(true);
        e.stage_of_windows(&[1, 2, 3]);
        e.minimize(1);
        e.minimize(2);
        let card = e.s(1);
        let a = e.m.move_window_to_new_stage(card, w(2), None);
        e.d.apply(&e.m, &a);
        assert_eq!(e.card(1), [1]);
        e.minimize(3);
        assert_eq!(e.card(3), [3], "a card of its own");
    }

    #[test]
    fn a_card_dropped_on_the_card_makes_the_next_minimize_a_card_of_its_own() {
        let mut e = Env::new(true);
        let other = e.stage_of_windows(&[5]);
        e.stage_of_windows(&[1, 2]);
        e.minimize(1);
        let a = e.m.merge_stages(other, e.s(1), &e.d.obs());
        e.d.apply(&e.m, &a);
        assert_eq!(e.card(1), [5, 1], "merged: the dropped card's window in front");
        e.minimize(2);
        assert_eq!(e.card(2), [2], "a card of its own");
    }

    #[test]
    fn a_window_of_the_card_closed_in_between_does_not_end_the_group() {
        let mut e = Env::new(true);
        e.stage_of_windows(&[1, 2, 3]);
        e.minimize(1);
        e.minimize(2);
        e.d.close(w(1));
        let a = e.m.remove_window(w(1));
        e.d.apply(&e.m, &a);
        assert_eq!(e.card(2), [2]);
        e.minimize(3);
        assert_eq!(e.card(2), [2, 3], "still joins");
    }

    /// The source emptied by the last minimize stays the empty stage in front, as today; a new
    /// app's window opening there is not of the group: its minimize makes a card of its own.
    #[test]
    fn a_window_opened_in_the_emptied_source_is_not_of_the_group() {
        let mut e = Env::new(true);
        let source = e.stage_of_windows(&[1, 2]);
        e.minimize(1);
        e.minimize(2);
        e.add(7, 107, RuleAction::Native);
        assert_eq!(e.s(7), source, "the empty stage in front is used");
        e.minimize(7);
        assert_eq!(e.card(7), [7], "a card of its own");
        assert_eq!(e.card(1), [1, 2]);
    }

    #[test]
    fn the_key_turned_off_between_two_minimizes_gives_a_card_of_its_own() {
        let mut e = Env::new(true);
        e.stage_of_windows(&[1, 2, 3]);
        e.minimize(1);
        e.m.set_minimize_keeps_group(false);
        e.minimize(2);
        assert_eq!(e.card(2), [2]);
        e.m.set_minimize_keeps_group(true);
        e.minimize(3);
        assert_eq!(e.card(3), [3], "on again: nothing was noted while off");
    }

    /// In place (`[strip] order`): the card keeps its own place when a window joins it.
    #[test]
    fn in_place_the_card_joined_keeps_its_place() {
        let mut options = ModelOptions::default();
        options.strip.order = StripOrder::InPlace;
        let mut e = Env::with(true, options);
        e.stage_of_windows(&[5]);
        e.stage_of_windows(&[1, 2]);
        e.minimize(1);
        let slots = e.m.strip_slots(MAIN);
        assert_eq!(slots.last().copied(), Some(e.s(1)), "its own place, last");
        e.minimize(2);
        assert_eq!(e.m.strip_slots(MAIN), slots, "the cards keep their places");
        assert_eq!(e.card(1), [1, 2]);
    }
}
