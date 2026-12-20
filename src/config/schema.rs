//! Every configuration key in one table: its section, type, valid range, built-in default
//! (Apple's value where Apple has one) and a one-line explanation.
//!
//! The table is the single source for parsing and validation ([`super::Config::parse`]),
//! for the commented file written on first run ([`default_file`]), for
//! `stage-manager config --print-defaults` and `--explain <key>`, and for the configuration
//! reference in `docs/CONFIG.md` ([`markdown_reference`]; a test keeps it in sync).

use std::fmt::Write as _;

/// The full configuration reference on GitHub (`docs/CONFIG.md`, generated from this table).
pub const REFERENCE_URL: &str = "https://github.com/eugene-tea/stage-manager/blob/HEAD/docs/CONFIG.md";

/// A key's type and valid values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// `true` or `false`.
    Bool,
    /// A number in `min..=max` (integers are accepted).
    Float { min: f64, max: f64 },
    /// A whole number in `min..=max`.
    Int { min: i64, max: i64 },
    /// A number in `min..=max`, or the string `"auto"` (a value computed from the display).
    FloatOrAuto { min: f64, max: f64 },
    /// One of these strings.
    Choice(&'static [&'static str]),
    /// A color: `"#rrggbb"` or `"#rrggbbaa"`.
    Color,
    /// A hotkey such as `"ctrl+alt+n"`, or `""` for none.
    Hotkey,
    /// A numbered hotkey template with `{n}`, or `""` for none.
    NumberedHotkey,
    /// A list of stage names.
    Names,
    /// A list of app bundle ids, such as `"com.apple.finder"`.
    Bundles,
    /// A rule action (`native`, `current`, `new`, `stage:<name>`, `float`, `ignore`).
    Action,
    /// A placement (`as-is`, `center`, `cascade`).
    Placement,
}

impl Kind {
    /// How the type reads in docs.
    pub fn describe(&self) -> String {
        match self {
            Kind::Bool => "true or false".into(),
            Kind::Float { min, max } => format!("number, {min} to {max}"),
            Kind::Int { min, max } => format!("whole number, {min} to {max}"),
            Kind::FloatOrAuto { min, max } => format!("\"auto\" or a number, {min} to {max}"),
            Kind::Choice(c) => c.iter().map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(", "),
            Kind::Color => "color \"#rrggbb\" or \"#rrggbbaa\"".into(),
            Kind::Hotkey => "hotkey such as \"ctrl+alt+n\", or \"\" for none".into(),
            Kind::NumberedHotkey => "hotkey with {n} for the digits 1-9, or \"\" for none".into(),
            Kind::Names => "list of names".into(),
            Kind::Bundles => "list of bundle ids such as \"com.apple.finder\"".into(),
            Kind::Action => "\"native\", \"current\", \"new\", \"stage:<name>\", \"float\", \"ignore\"".into(),
            Kind::Placement => "\"as-is\", \"center\", \"cascade\"".into(),
        }
    }
}

/// When a changed value takes effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applies {
    /// Within a second of saving the file.
    Live,
    /// At the next launch.
    Restart,
}

/// One configuration key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyDef {
    /// The `[section]` it lives in.
    pub section: &'static str,
    /// The key's name.
    pub key: &'static str,
    /// Type and range.
    pub kind: Kind,
    /// The built-in default as a TOML literal.
    pub default: &'static str,
    /// One line: what it does (and Apple's value when the default is Apple's).
    pub doc: &'static str,
    /// When a change applies.
    pub applies: Applies,
}

impl KeyDef {
    /// `section.key`.
    pub fn path(&self) -> String {
        format!("{}.{}", self.section, self.key)
    }
}

/// One `[section]` with its heading comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionDef {
    /// Its name.
    pub name: &'static str,
    /// Comment lines written above its keys.
    pub doc: &'static [&'static str],
}

const fn k(section: &'static str, key: &'static str, kind: Kind, default: &'static str, doc: &'static str) -> KeyDef {
    KeyDef { section, key, kind, default, doc, applies: Applies::Live }
}

const fn f(min: f64, max: f64) -> Kind {
    Kind::Float { min, max }
}

const fn i(min: i64, max: i64) -> Kind {
    Kind::Int { min, max }
}

/// The sections, in file order.
pub const SECTIONS: &[SectionDef] = &[
    SectionDef {
        name: "app",
        doc: &[
            "The app itself. Settings (the menu bar icon, then Settings…) writes these keys; an edit",
            "here shows there.",
        ],
    },
    SectionDef {
        name: "strip",
        doc: &["The strip of recent stages on the left. Lengths are points."],
    },
    SectionDef {
        name: "cards",
        doc: &[
            "Each card is its stage's windows drawn small and turned in perspective, as Apple does:",
            "every window is scaled by one factor (`full_height` over the screen's visible height),",
            "turned about its left edge, and seen from a point at the screen's vertical middle.",
        ],
    },
    SectionDef { name: "icons", doc: &["The app icon over each card's bottom-left corner."] },
    SectionDef {
        name: "motion",
        doc: &[
            "Cards glide and the strip slides on springs, Apple's as measured (critically damped:",
            "omega = sqrt(stiffness / mass), 99 % of the way at about 6.6 / omega seconds).",
        ],
    },
    SectionDef { name: "reveal", doc: &["When the strip hides and comes back."] },
    SectionDef {
        name: "drag",
        doc: &["Dragging a card out of the strip or within it, and dragging a window onto the strip."],
    },
    SectionDef {
        name: "animation",
        doc: &[
            "Stage switches move as Apple's do: incoming windows grow from their card, outgoing ones",
            "shrink into their slot. Live windows cannot be scaled, so snapshots move in a",
            "click-through layer above everything while the real windows jump behind them.",
            "`enabled` and `speed` rule every animation, the strip's ([motion], [cards], [drag]) too.",
        ],
    },
    SectionDef { name: "windows", doc: &["How windows are treated."] },
    SectionDef {
        name: "displays",
        doc: &[
            "Screens. Every screen has its own strip and stages, as Apple's Stage Manager does: a",
            "window dragged to another screen starts a stage of its own there.",
        ],
    },
    SectionDef {
        name: "sugar",
        doc: &["Extras that ride on gestures you already make; invisible until used."],
    },
    SectionDef {
        name: "hotkeys",
        doc: &[
            "Global hotkeys (an extension; Apple's Stage Manager has none). Off by default because",
            "they take key combinations other apps may use. Modifiers: ctrl, alt (option), shift, cmd.",
        ],
    },
    SectionDef { name: "stages", doc: &[] },
    SectionDef { name: "restore", doc: &["Stages coming back after a restart or a new login ([stages] restore_after_restart)."] },
    SectionDef { name: "defaults", doc: &["What a new window does when no [[rule]] matches."] },
    SectionDef {
        name: "log",
        doc: &[
            "The daily log: ~/Library/Logs/Stage Manager/YYYY-MM-DD.log, local times. It never",
            "leaves this Mac and keeps no window titles unless `titles` is on. RUST_LOG overrides",
            "`level`.",
        ],
    },
];

/// Every key, grouped by section in [`SECTIONS`] order.
pub const KEYS: &[KeyDef] = &[
    // [app]
    k("app", "launch_at_login", Kind::Bool, "true",
        "Open Stage Manager when you log in (a login item; System Settings → General → Login Items can also turn it off). Only an installed copy (in Applications) registers."),
    k("app", "login_start", Kind::Choice(&["login_item", "background_item"]), "\"login_item\"",
        "How launch at login starts it: \"login_item\" (listed under Open at Login) or \"background_item\" (a launchd agent, listed under Allow in the Background). Both start after the apps macOS reopens at login; a change moves the registration over."),
    k("app", "reopen_with_apps", Kind::Bool, "true",
        "Start with the apps macOS reopens at login: Stage Manager shows in the Dock for a moment as you log out. Needs launch at login on; \"Reopen windows when logging back in\" decides, as for every app."),
    k("app", "show_menu_bar_icon", Kind::Bool, "true",
        "Show the menu bar icon (Apple's Stage Manager has none). Without it, open Stage Manager again from Applications to reach Settings."),
    k("app", "check_for_updates", Kind::Bool, "true",
        "Check GitHub for a newer release at most once a day and offer it; nothing about you or this Mac is sent. Check for Updates… in the menu works either way."),
    k("app", "install_updates", Kind::Bool, "false",
        "Install a newer release without asking: downloaded and verified in the background, installed while you are away from the Mac (windows come back first, then the new version opens). Off: the app asks first."),
    // [strip]
    k("strip", "order", Kind::Choice(&["native", "in_place", "fixed", "dock"]), "\"native\"",
        "Card order (Settings: Strip order): \"native\" is Apple's (the stage you leave takes the clicked card's slot); \"in_place\" keeps every stage in a place of its own, in creation order, whatever you click (\"fixed\" is its older name); \"dock\" keeps those places in the Dock's order of the stages' apps (a stage sits at its leftmost app, the apps of dock_ignore counting only when no other app of the stage is in the Dock; apps not in the Dock last), and a card cannot be dragged to another slot."),
    k("strip", "dock_ignore", Kind::Bundles, "[\"com.apple.finder\"]",
        "With order = \"dock\", apps (bundle ids) that give a stage its place only when no other app of the stage is in the Dock: the Finder, whose windows join every stage, would otherwise pull each stage it joins to the Finder's place at the top. A stage of these apps alone still sits at their place."),
    k("strip", "active", Kind::Choice(&["close", "gap", "card"]), "\"close\"",
        "With order = \"in_place\" or \"dock\", the active stage's place: \"close\" shows no card and the cards below close up; \"gap\" leaves its slot empty so no other card moves; \"card\" shows it as a highlighted card."),
    k("strip", "level", Kind::Choice(&["below_windows", "above_windows"]), "\"below_windows\"",
        "Where the strip sits: \"below_windows\" is Apple's (a window moved over it covers it); \"above_windows\" keeps it over windows."),
    k("strip", "card_layout", Kind::Choice(&["apple", "stacked", "spread_covered"]), "\"apple\"",
        "How a card of several apps places its windows: \"apple\" spreads them as Apple's does (spread_*: a window behind stays readable); \"stacked\" at the fixed offsets below (second_app_dx and the rest), so a window behind a wider one can hide; \"spread_covered\" stacks them unless a window would show less than spread_covered_share of itself, then spreads. Cards of one app step stack_dx either way."),
    k("strip", "reorder", Kind::Bool, "true",
        "Drag a card up or down within the strip to give it another slot (an extension; Apple's cannot, invisible until used). Off while order = \"dock\"."),
    k("strip", "merge_on_drop", Kind::Bool, "true",
        "Drop a card onto another card to merge the two stages (an extension; Apple's draws no such drop, invisible until used)."),
    k("strip", "hide_while_desktop_shown", Kind::Bool, "false",
        "Hide the strip while a wallpaper click shows the desktop; it comes back on any window activation. Apple keeps it shown."),
    k("strip", "show_numbers", Kind::Bool, "false", "Draw each card's stage number (for the hotkeys). Apple shows none."),
    k("strip", "show_names", Kind::Bool, "false", "Draw stage names under cards. Apple shows none."),
    k("strip", "width", f(60.0, 800.0), "200.0",
        "Width of the strip column, the area windows keep clear of with fit (cards draw past it where they reach)."),
    k("strip", "capacity", i(0, 30), "0",
        "Most cards shown; 0 counts them from the screen's visible height (Apple: 5 at 1130 pt, 6 at 1410 pt)."),
    k("strip", "capacity_pitch", f(20.0, 2000.0), "190.0", "With capacity = 0: room per card, in points of visible height."),
    k("strip", "capacity_margin", f(0.0, 2000.0), "60.0", "With capacity = 0: visible height kept free above and below the cards."),
    k("strip", "capacity_min", i(1, 30), "3", "With capacity = 0: never fewer cards than this."),
    k("strip", "capacity_max", i(1, 30), "9", "With capacity = 0: never more cards than this."),
    k("strip", "scale", f(0.25, 4.0), "1.0", "Multiplies every strip length (cards, gaps, icons, width). Apple: 1."),
    k("strip", "scale_to_display", Kind::Bool, "false",
        "Also shrink strip lengths on screens smaller than 2560 x 1410 pt (by area, at least half). Apple does not."),
    k("strip", "thumbnail_interval_ms", i(0, 60_000), "0",
        "How often thumbnails are refreshed, in milliseconds (250 at least); 0 = only when a stage leaves for its card, the pointer reaches a card or the strip comes into view."),
    k("strip", "thumbnail_resolution", f(0.5, 4.0), "2.0", "Thumbnails are captured at this multiple of their drawn size."),
    k("strip", "capture", Kind::Bool, "true",
        "Capture pictures of windows (Screen Recording) for card thumbnails and switch animations; false draws plain cards and ghosts and never uses screen capture."),
    // [cards]
    k("cards", "x", f(-100.0, 400.0), "15.0", "Left edge of every card, from the screen's left edge."),
    k("cards", "full_height", f(10.0, 1000.0), "161.0",
        "A window as tall as the visible screen becomes a card this tall; every window gets the same scale."),
    k("cards", "min_height", f(0.0, 1000.0), "97.0", "Small windows are drawn at least this tall."),
    k("cards", "max_width", f(0.0, 2000.0), "0.0", "Widest card before the turn; 0 = as wide as a card of the whole screen."),
    k("cards", "gap", f(0.0, 500.0), "29.5", "Space between cards. The column is centered on the visible screen."),
    k("cards", "tilt", Kind::FloatOrAuto { min: 0.0, max: 85.0 }, "\"auto\"",
        "Turn of each card in degrees; \"auto\" is Apple's for the screen (44.2 at 1800 pt wide, 47.9 at 2560)."),
    k("cards", "perspective", Kind::FloatOrAuto { min: 50.0, max: 50_000.0 }, "\"auto\"",
        "Eye distance in points; \"auto\" is Apple's for the screen (1346 at 1800 pt wide, 2260 at 2560)."),
    k("cards", "perspective_x", f(-3000.0, 3000.0), "15.0", "The eye's horizontal position, from the screen's left edge."),
    k("cards", "perspective_y", f(-3000.0, 3000.0), "0.0", "The eye's height, from the screen's vertical middle (down is positive)."),
    k("cards", "corner_radius", f(0.0, 60.0), "8.0", "Corner radius of each window's thumbnail (Apple's, measured on a 5K display: 8)."),
    k("cards", "border_width", f(0.0, 10.0), "0.5", "Width of the thin edge around each thumbnail."),
    k("cards", "border_color", Kind::Color, "\"#ffffff2e\"", "Color of that edge."),
    k("cards", "shadow_radius", f(0.0, 100.0), "1.0", "Blur radius of each thumbnail's shadow (Apple's is barely there: about 2 pt below a card, 1 pt beside it)."),
    k("cards", "shadow_opacity", f(0.0, 1.0), "0.3", "Opacity of that shadow."),
    k("cards", "shadow_offset_x", f(-100.0, 100.0), "0.0", "Horizontal offset of that shadow."),
    k("cards", "shadow_offset_y", f(-100.0, 100.0), "1.0", "Vertical offset of that shadow (down is positive)."),
    k("cards", "shadow_color", Kind::Color, "\"#000000\"", "Color of that shadow."),
    k("cards", "max_windows", i(1, 8), "3", "Most windows drawn on one card."),
    k("cards", "stack_dx", f(-200.0, 200.0), "16.0", "Windows of one app step this far right toward the front one (the one behind peeks out on the left)."),
    k("cards", "behind_scale", f(0.3, 1.0), "1.0", "Each window behind another of the same app is drawn this much smaller."),
    k("cards", "second_app_dx", f(-300.0, 300.0), "42.0", "On a card of several apps, a second app's window sits this far from the front window, toward its side on the screen (it peeks out on that side)."),
    k("cards", "second_app_dy", f(-300.0, 300.0), "15.0", "...and this far up (the windows centered on one line otherwise)."),
    k("cards", "third_app_dx", f(-300.0, 300.0), "12.0", "On a card of three apps, the third app's window sits this far from the front window, toward the second app's side (Apple's, measured: about 0.29 of the second's)."),
    k("cards", "third_app_dy", f(-300.0, 300.0), "24.0", "...and this far up, behind the others at the top (Apple's, measured: about 1.6 times the second's)."),
    k("cards", "spread_step", f(0.0, 2.0), "0.25",
        "With card_layout = \"apple\": each window's left edge sits this share of the width of the window left of it further right (Apple's, measured on the laptop's window list: 0.25)."),
    k("cards", "spread_narrow", f(0.0, 2.0), "0.65", "...plus this share of how much narrower the right one is, so a small window comes out beside a big one (Apple's: 0.65)."),
    k("cards", "spread_third", f(0.0, 2.0), "0.165", "A third window goes to the second's side, this share of its own width in from the second, toward the front one (Apple's: 0.165)."),
    k("cards", "spread_line", f(0.0, 1.0), "0.85", "The windows are lined up this far down each, 0 their tops, 1 their bottoms (Apple's: 0.85)..."),
    k("cards", "spread_raise", f(-300.0, 300.0), "13.0", "...the window behind the front one raised this far (Apple's: 12 to 15)..."),
    k("cards", "spread_raise_third", f(-300.0, 300.0), "19.0", "...and the third this far (Apple's: 19)."),
    k("cards", "spread_height", f(10.0, 1000.0), "102.0", "The spread card's windows, top to bottom, are scaled together to this height (Apple's, on its window list: 100 to 104)..."),
    k("cards", "spread_min_scale", f(0.01, 1.0), "0.124", "...never smaller than this many card points per point of the window (Apple's, the same on a laptop and a 2560 × 1440 display: 0.124)."),
    k("cards", "spread_covered_share", f(0.0, 1.0), "0.3",
        "With card_layout = \"spread_covered\": a window showing less than this share of itself on the stacked card spreads the card."),
    k("cards", "hover_scale", f(1.0, 2.0), "1.11",
        "The card under the pointer grows by this factor, about its center (Apple's, measured on a card of one window: 1.11)."),
    k("cards", "hover_ms", i(0, 3000), "400",
        "How long the hover growth (and its undoing) takes, in milliseconds: a spring, 99 % there by then, half way at a quarter of it (Apple's, measured: about 400)."),
    k("cards", "press_scale", f(0.5, 1.0), "0.987",
        "A pressed card eases to this size of its resting one, from the mouse-down (Apple's, measured: 0.987, the hover growth undone and a little more)."),
    k("cards", "press_ms", i(0, 3000), "100", "How long the press takes, eased out, in milliseconds (Apple's, measured: 90 % at 72 ms, done by 100)."),
    k("cards", "fade_ms", i(0, 3000), "200",
        "How long a new card takes to fade in, and a window's picture arriving on a card drawn without one, in milliseconds (not measured on Apple's)."),
    k("cards", "empty_opacity", f(0.0, 1.0), "0.35",
        "A window on a card before its picture arrives (at launch): its glass at this opacity, nearly see-through, with the card's edge; its picture fades in over fade_ms."),
    k("cards", "window_opacity", f(0.0, 1.0), "0.78",
        "How opaque each window's picture is on its card: Apple's cards let the wallpaper through (0.78, measured on a card read white, black and grey); 1 draws them opaque."),
    k("cards", "hover_window_opacity", f(0.0, 1.0), "1.0",
        "The same on the card under the pointer (or a dragged card's target), eased with its growth: Apple's hovered card turns solid. The value of window_opacity turns the fade off."),
    k("cards", "backdrop_saturation", f(0.0, 2.0), "0.95",
        "Behind each window's picture on a card, the wallpaper's colour there (its average behind the thumbnail), at this saturation of the wallpaper's own: 0 grey, 1 as it is."),
    k("cards", "backdrop_brightness", f(0.0, 2.0), "0.78", "...and at this brightness of the wallpaper's own (Apple's darkens it a little)."),
    // [icons]
    k("icons", "size", f(0.0, 300.0), "38.0", "Size of the app icon image (macOS icons carry a margin; about 31 pt shows). 0 hides icons."),
    k("icons", "center_dx", f(-300.0, 300.0), "10.5", "The icon's center, right of the card's leftmost window's left edge."),
    k("icons", "center_dy", f(-300.0, 300.0), "-10.5", "The icon's center, below the card's bottom (its lowest window's; up is negative)."),
    k("icons", "step", f(0.0, 300.0), "36.0", "A second app's icon sits this far right of the first."),
    k("icons", "step_three", f(0.0, 300.0), "18.0", "On a card of three apps or more, each icon sits this far right of the one before (Apple's, measured: 18, the icons overlapping)."),
    k("icons", "max", i(0, 10), "3", "Most icons on one card."),
    k("icons", "shadow_radius", f(0.0, 100.0), "2.0", "Blur radius of the icon's shadow."),
    k("icons", "shadow_opacity", f(0.0, 1.0), "0.3", "Opacity of the icon's shadow."),
    k("icons", "shadow_offset_y", f(-100.0, 100.0), "1.0", "Vertical offset of the icon's shadow (down is positive)."),
    // [motion]
    k("motion", "spring_stiffness", f(1.0, 10_000.0), "289.0",
        "Spring stiffness of cards gliding to new slots (a switch's swap, a reorder, a drop making room). Apple's, measured: 289 (99 % by about 375 ms)."),
    k("motion", "spring_damping", f(0.0, 1000.0), "34.0", "Spring damping of the cards' glide (34 with stiffness 289 and mass 1: critically damped, no overshoot)."),
    k("motion", "spring_mass", f(0.01, 100.0), "1.0", "Spring mass of the cards' glide."),
    k("motion", "slide_stiffness", f(1.0, 10_000.0), "282.0",
        "Spring stiffness of the strip sliding out and back in (auto-hide, a window over it). Apple's, measured: 282 (99 % by about 400 ms)."),
    k("motion", "slide_damping", f(0.0, 1000.0), "33.6", "Spring damping of the slide (33.6 with stiffness 282 and mass 1: critically damped)."),
    k("motion", "slide_mass", f(0.01, 100.0), "1.0", "Spring mass of the slide."),
    k("motion", "slide_distance", f(0.0, 3000.0), "286.0", "How far left the cards slide when the strip hides; further when the widest card needs it to leave the screen."),
    // [reveal]
    k("reveal", "edge_width", f(0.0, 100.0), "2.0", "The pointer within this many points of the left edge counts as at the edge."),
    k("reveal", "delay_ms", i(0, 10_000), "130",
        "Resting at the left edge this long brings a hidden strip back; a move starts the rest again (Apple's slide starts about 180 ms after the pointer comes to rest there; the poll and the drawing take the rest)."),
    k("reveal", "hide_delay_ms", i(0, 10_000), "500", "A strip brought back hides again this long after the pointer leaves it."),
    k("reveal", "poll_ms", i(10, 1000), "30", "How often the pointer is checked while it rests at the edge or the strip is brought back."),
    k("reveal", "flat", Kind::Bool, "true",
        "A strip brought back at the left edge shows its cards flat, facing the viewer, and turns them back as it slides away, as Apple's does; false keeps them turned."),
    k("reveal", "edge_tab", Kind::Bool, "false", "Show a slim tab at the left edge while a window hides the strip (an extension)."),
    k("reveal", "launch_reveal", Kind::Bool, "false", "Show a covered strip for a moment at launch (an extension)."),
    k("reveal", "launch_reveal_ms", i(0, 60_000), "3000", "How long that launch showing lasts."),
    // [drag]
    k("drag", "threshold", f(0.0, 100.0), "5.0", "A press that moves farther than this (points, at least 5) drags the card; less is a click."),
    k("drag", "merge_zone", f(0.0, 1.0), "0.5",
        "With merge_on_drop: the middle part of a card's height (0.5 = the middle half) where a dragged card drops onto it; above and below, it goes between cards."),
    k("drag", "appear_ms", i(0, 2000), "100",
        "Past the strip a dragged card shows its window, turned as the card; the window slides under the pointer in this many milliseconds (Apple's, measured: about 100)."),
    k("drag", "window_grab_x", f(0.0, 1000.0), "96.0",
        "A card dragged out holds its window with the pointer this far right of the window's left edge, wherever the card was pressed (Apple's, measured: 96; at most half the window's width)."),
    k("drag", "window_grab_y", f(0.0, 1000.0), "100.0",
        "...and this far below the window's top edge (Apple's, measured: 100; at most half its height)."),
    k("drag", "lifted_opacity", f(0.0, 1.0), "0.3", "Opacity of a card in the strip while it is dragged out."),
    k("drag", "ghost_opacity", f(0.0, 1.0), "0.92", "Opacity of the dragged copy of the card, and of a window's card while it is dragged over the strip."),
    k("drag", "merge_ms", i(0, 3000), "200",
        "How long a card dropped onto another takes to shrink into it and fade, in milliseconds (an extension; Apple's has no merge)."),
    // [animation]
    k("animation", "enabled", Kind::Bool, "true",
        "Animate as Apple does: switches, the desktop reveal, Cmd-M and drops, and the strip's slides, glides, hover and press. false: everything jumps."),
    k("animation", "speed", f(0.0, 4.0), "1.0",
        "Speed of every animation: 1 is Apple's, 2 twice as fast, 0.5 half as fast (0.25 to 4); 0 is no animation, as enabled = false. It multiplies every spring and duration of [animation], [motion], [cards] and [drag]."),
    k("animation", "spring_stiffness", f(1.0, 10_000.0), "289.0",
        "Spring stiffness of windows growing out of the strip: a switch's incoming windows, the desktop coming back, a card dropped in the middle. Apple's, measured: 289 (99 % by about 390 ms; the window's sideways motion and width run ahead of it, as Apple's do)."),
    k("animation", "spring_damping", f(0.0, 1000.0), "34.0",
        "Spring damping of windows growing out of the strip (34 with stiffness 289 and mass 1: critically damped, no overshoot)."),
    k("animation", "spring_mass", f(0.01, 100.0), "1.0", "Spring mass of windows growing out of the strip."),
    k("animation", "shrink_stiffness", f(1.0, 10_000.0), "289.0",
        "Spring stiffness of windows shrinking into the strip: the stage you leave, the desktop reveal, Cmd-M, a window dropped on the strip. Apple's, measured: 289, the growing windows' spring (the window drops and loses height on it; its sideways motion and width trail it)."),
    k("animation", "shrink_damping", f(0.0, 1000.0), "34.0",
        "Spring damping of windows shrinking into the strip (34 with stiffness 289 and mass 1: critically damped)."),
    k("animation", "shrink_mass", f(0.01, 100.0), "1.0", "Spring mass of windows shrinking into the strip."),
    k("animation", "unpark_at", f(0.5, 1.0), "0.99",
        "The earliest an incoming window takes its place behind its growing snapshot: the motion as shown at least this far along (0.99 = 99 %). It waits longer when the snapshot is still more than 1 pt from the window on any edge (about 600 ms for a window growing from its card)."),
    k("animation", "cover_ms", i(0, 500), "20",
        "Outgoing windows leave this long after their snapshots are drawn over them, so the snapshots are on screen first."),
    k("animation", "corner_radius", f(0.0, 60.0), "0.0",
        "Corner radius of a snapshot at full size; 0 keeps the window's own shape (the card's radius is [cards] corner_radius)."),
    k("animation", "shadow", Kind::Choice(&["window", "custom"]), "\"window\"",
        "A moving snapshot's shadow: \"window\" is macOS's own window shadow (the key window's on the window that is or becomes key, an inactive window's on the others), turning into the card's shadow on a card; \"custom\" is one shadow from shadow_radius, shadow_opacity and shadow_offset_y."),
    k("animation", "shadow_radius", f(0.0, 100.0), "24.0", "Blur radius of a moving snapshot's shadow with shadow = \"custom\"."),
    k("animation", "shadow_opacity", f(0.0, 1.0), "0.35", "Opacity of that shadow."),
    k("animation", "shadow_offset_y", f(-100.0, 100.0), "10.0", "Vertical offset of that shadow (down is positive)."),
    k("animation", "snapshot_interval_ms", i(0, 60_000), "0",
        "Full-size snapshots of the shown windows are also taken again this often, on a timer; 0 = no timer: they are taken when a switch starts and as the pointer nears the strip."),
    k("animation", "snapshot_cache_mb", i(16, 8192), "512", "Most memory kept for full-size window snapshots; the oldest go first."),
    k("animation", "reduce_motion", Kind::Choice(&["system", "on", "off"]), "\"system\"",
        "Reduce Motion: \"system\" follows macOS (System Settings > Accessibility > Display > Reduce motion); \"on\" always, \"off\" never. With it, nothing flies, slides, grows or turns: a switch is a short cross-fade, the strip fades in and out, cards change place with a fade and do not grow under the pointer."),
    k("animation", "activation_grows", Kind::Bool, "true",
        "Cmd-Tab, a Dock click or a click on a parked sliver to an app in another stage: true grows its windows from their card like a card click, as Apple does (the corner where they wait is covered meanwhile); false brings them to their frames at once, with no motion."),
    // [windows]
    k("windows", "fit", Kind::Choice(&["off", "move", "narrow"]), "\"off\"",
        "Keep placed windows clear of the strip: \"move\" right just enough, \"narrow\" also too-wide ones. Apple: \"off\"."),
    k("windows", "fit_margin", f(0.0, 500.0), "16.0", "With fit: room kept between the strip column and the windows."),
    k("windows", "minimize_to_strip", Kind::Bool, "true",
        "Cmd-M (minimize) sends the window to the strip as a card of its own, as Apple does, instead of the Dock."),
    k("windows", "minimize_keeps_group", Kind::Bool, "true",
        "With minimize_to_strip: a window minimized out of a stage joins the card of the windows minimized out of that stage before it, behind them, while that card is unchanged (not shown, no window put in or taken out); false gives every minimized window a card of its own."),
    k("windows", "focus_echo_ms", i(0, 10_000), "700",
        "How long after an action of ours on a window or an app a further notice about it still counts as our own doing. The first answer to a focus or a move of ours is told by order, however late."),
    k("windows", "park_inside", f(-10_000.0, 32.0), "1.0",
        "Points of a parked window asked to stay inside the display's side (0: none; negative: asked beyond it). macOS keeps what it keeps; scripts/probe_park.py measures it."),
    k("windows", "park_drop", f(-32.0, 10_000.0), "-1.0",
        "How far below the display's bottom edge a parked window's top is asked (-1: one point above it). macOS keeps each app's title strip on screen; scripts/probe_park.py measures it."),
    k("windows", "corner_patch", Kind::Bool, "true",
        "Cover the parked windows' slivers with the desktop under them, so the corner is clean as Apple's: a still of the desktop (wallpaper, icons and widgets as shown) where Screen Recording is allowed, else the desktop picture drawn from its file, which steps aside while it cannot be drawn exactly (videos, aerials, shuffles, Photos; Center and Tile, and Fit with no fill colour) or a desktop icon lies under it."),
    k("windows", "corner_patch_reach", Kind::FloatOrAuto { min: 0.0, max: 400.0 }, "\"auto\"",
        "How far past a sliver the corner patch reaches, in points, to cover its shadow: \"auto\" is a parked (inactive) window's shadow, side by side; a number is used on every side."),
    k("windows", "inert_slivers", Kind::Bool, "true",
        "A press on the strip macOS keeps on screen of a parked window (the bottom-right corner) does nothing, as Apple's parked windows cannot be grabbed; false lets it reach the app (its stage comes on release)."),
    KeyDef {
        applies: Applies::Restart,
        ..k("windows", "engine", Kind::Choice(&["accessibility", "spaces"]), "\"accessibility\"",
            "How a stage's windows are hidden: \"accessibility\" keeps them in the Accessibility park corner and never tries Spaces; \"spaces\" puts each hidden stage in a Space of the window server's own where a trial at launch works, with the park corner otherwise and for the rest of a run in which a Space call fails. \"spaces\" is set in this file only: Settings shows Spaces mode only while it is set, so it can be left there. macOS 27.3 and later turn the Space calls down, so the trial fails and the park corner runs there. \"accessibility\" is the way back if windows go missing or flicker on a switch. Read at launch.")
    },
    k("windows", "apple_stage_manager_on", Kind::Choice(&["pause", "integrate"]), "\"pause\"",
        "What Stage Manager does while Apple's Stage Manager is on: \"pause\" brings every window back and arranges nothing until Apple's is off; \"integrate\" follows Apple's stages instead: the stage hotkeys and `ctl switch` switch between them, and Stage Manager shows no strip of its own. With Apple's off, Stage Manager runs its own stages either way."),
    k("windows", "mission_control_stages", Kind::Choice(&["off", "shown", "key"]), "\"shown\"",
        "With [windows] engine = \"spaces\": Mission Control and App Exposé show every stage's windows, as Apple's Stage Manager does and as they do with \"accessibility\". \"shown\" puts the hidden stages' windows on the Desktop, out of view at the screen's corner, once Mission Control shows, and back into their stages when it closes; \"key\" already at its keyboard shortcut; \"off\" leaves them hidden, so Mission Control shows only the stage in front."),
    k("windows", "mission_control_key_keeps_stage", Kind::Bool, "false",
        "Closing Mission Control with its key or Escape keeps the stage in front. Off is Apple's: macOS brings in front the app whose window is under the pointer, and its stage comes in front with it."),
    // [displays]
    KeyDef {
        applies: Applies::Restart,
        ..k("displays", "main_only", Kind::Bool, "false",
            "Manage the main screen only (the one with the menu bar): no strip on the other screens, and a window moved to one leaves its stage and is left alone there until it comes back. Off is Apple's: every screen has its own strip and stages. Read at launch: quit and open Stage Manager again after changing it.")
    },
    k("displays", "frames_per_setup", Kind::Bool, if crate::engine::setup_frames::ON_BY_DEFAULT { "true" } else { "false" },
        "Windows keep their size and place for each set of screens: a screen plugged in or out, or a resolution changed, puts each window back where it was the last time the same screens were connected, once the change settles (10 s). A window moved, resized or clicked since the change stays where it is; a set of screens not seen before keeps macOS's placement. Off leaves the windows where macOS puts them."),
    // [sugar]
    k("sugar", "shift_brings_here", Kind::Bool, "true",
        "Hold Shift while opening or activating an app (Dock, Finder, Spotlight Shift-Return, Launchpad) to bring it here; with [stages] new_apps_join_current on, Shift while opening an app gives it a stage of its own instead. A Shift-click on a card (Apple's) works either way."),
    k("sugar", "launch_window_ms", i(0, 60_000), "10000", "A newly opened app's first window counts a Shift held this long before."),
    k("sugar", "activation_window_ms", i(0, 60_000), "2000", "An activation counts a Shift held this long before."),
    // [hotkeys]
    k("hotkeys", "enabled", Kind::Bool, "false", "Register the hotkeys below."),
    k("hotkeys", "switch", Kind::NumberedHotkey, "\"ctrl+alt+{n}\"", "Switch to stage N."),
    k("hotkeys", "send", Kind::NumberedHotkey, "\"ctrl+alt+shift+{n}\"", "Send the focused window to stage N (N = count + 1 makes a stage)."),
    k("hotkeys", "new_stage", Kind::Hotkey, "\"ctrl+alt+n\"", "Send the focused window to a new stage."),
    k("hotkeys", "toggle_pin", Kind::Hotkey, "\"ctrl+alt+p\"", "Pin or unpin the focused window (shown on every stage)."),
    k("hotkeys", "toggle_strip", Kind::Hotkey, "\"ctrl+alt+s\"", "Show or hide the strip."),
    // [stages]
    k("stages", "names", Kind::Names, "[]",
        "Named stages created at launch in this order (hotkey numbers 1, 2, ...); they stay when empty."),
    k("stages", "restore_after_restart", Kind::Bool, "true",
        "After a restart or a new login, windows go back to the stages and places they had, as their apps reopen them (with macOS's \"Reopen windows when logging back in\"). Off: saved windows not on screen at launch are forgotten and every app starts in a stage of its own, as Apple's does. Read at launch."),
    k("stages", "restore_after_relaunch", Kind::Bool, "true",
        "An app that quits and opens again within two minutes gets its windows back in the stages they were in. Off: an app opened again gets a stage of its own, as any newly opened app (Apple's)."),
    k("stages", "dock_click_cycles", Kind::Bool, "true",
        "A click on the Dock icon of the app in front brings its next stage on the same Desktop in front, the one in front longest ago, so repeated clicks go round every stage holding a window of the app; with none of its windows in front (the desktop revealed, say), its last stage comes. A window of the app on another Desktop comes first: macOS goes there. Off is Apple's: such a click changes nothing."),
    k("stages", "new_apps_join_current", Kind::Bool, "false",
        "A newly opened app's first windows join the current stage; Shift held while opening it ([sugar] shift_brings_here) gives it a stage of its own. Off is Apple's: a newly opened app gets a stage of its own. Rules and a non-native [defaults] action come first; windows going back to their saved stages, and apps opening while stages come back after a launch, keep Apple's rule; an app opened again within two minutes of its quit goes back to its stages ([stages] restore_after_relaunch)."),
    k("stages", "restore_apple_stages", Kind::Bool, "true",
        "With [windows] apple_stage_manager_on = \"integrate\", after a restart or a new login Apple's Stage Manager's stages are put back as they were, once their windows have reopened: a window of each stage brought to the front, the stage's other windows Shift-clicked in from Apple's strip and windows of other stages dragged out of it (the pointer jumps for each and comes back; nothing is posted during a click, typing or a held key). An app's windows stay in one stage under \"Show windows from an application: All at Once\". Off: Apple's Stage Manager arranges the reopened windows its own way. `ctl apple restore` puts back the stages saved when Stage Manager started following Apple's."),
    // [restore]
    k("restore", "saved_size", Kind::Bool, "true",
        "A window its app reopens after a restart at under half its saved size (matched by its title, on the screen it was saved on) gets its saved frame back once, when first shown; moved or resized by you first, it keeps yours. Off: every window keeps the frame its app gives it, as Apple's does."),
    // [defaults]
    k("defaults", "action", Kind::Action, "\"native\"",
        "\"native\" is Apple's: a window joins its app's stage, a newly opened app gets its own."),
    k("defaults", "placement", Kind::Placement, "\"as-is\"",
        "Where it goes: \"as-is\", \"center\", or \"cascade\" (offset from the front window)."),
    // [log]
    k("log", "level", Kind::Choice(&["error", "warn", "info", "debug", "trace"]), "\"info\"",
        "How much the log keeps: \"info\" the main events, \"debug\" every decision (and shows Mark a Problem in the menu)."),
    k("log", "titles", Kind::Bool, "false",
        "Write window titles into the log and problem marks, for debugging; off, a short hash stands in for each."),
    k("log", "days", i(1, 365), "14", "Day files older than this many days are deleted."),
    k("log", "max_mb_per_day", i(1, 10_000), "100",
        "A day's file this big takes only warnings, errors, marks and counts from then on."),
    k("log", "max_mb_total", i(1, 100_000), "500", "The log folder's cap: the oldest days go first, never today's."),
];

/// The `[[rule]]` keys (an array of tables, documented by example in the file).
pub const RULE_KEYS: &[&str] = &["app", "title", "action", "placement"];

/// Keys from earlier versions that are no longer read, with what replaced them: a warning
/// when an old file sets one, but not for a switch left off (`false`), which asked for
/// nothing.
pub const RETIRED: &[(&str, &str, &str)] = &[
    ("stages", "fit_windows", "it is ignored; [windows] fit = \"off\", \"move\" or \"narrow\" replaced it"),
    (
        "windows",
        "corner_patch_fps",
        "it is ignored; the corner patch draws the wallpaper from its file, with no live capture",
    ),
    (
        "drag",
        "grow_distance",
        "it is ignored; a card dragged out of the strip shows its window as soon as it leaves the strip, as Apple's does ([drag] appear_ms)",
    ),
    (
        "windows",
        "hide_parked_apps",
        "no longer used; it is ignored",
    ),
];

/// Keys of features taken out: an old file that still sets one loads as if it did not, with
/// no warning (the user has nothing to change; a debug line notes it). `[stages]
/// restore_notice`: the menu's list of windows a restart reopened on another Desktop (1.6.0).
pub const DROPPED: &[(&str, &str)] = &[("stages", "restore_notice")];

/// A key by `section.key` path.
pub fn find(path: &str) -> Option<&'static KeyDef> {
    let (section, key) = path.split_once('.')?;
    KEYS.iter().find(|d| d.section == section && d.key == key)
}

/// The keys of one section, in order.
pub fn keys_of(section: &str) -> impl Iterator<Item = &'static KeyDef> + '_ {
    KEYS.iter().filter(move |d| d.section == section)
}

const HEADER: &str = "\
# Stage Manager configuration.
#
# Out of the box Stage Manager looks and behaves like Apple's Stage Manager. Every key below
# is commented out and shows its built-in default; uncomment a line to change it. The
# Settings window (menu bar icon > Settings…) changes the most used keys for you and keeps
# every comment. Settings macOS already has (\"Show recent apps\", \"Show windows from an
# application\", \"Click wallpaper to reveal desktop\") are read live from System Settings >
# Desktop & Dock and are not repeated here. Saved changes apply within a second.
#
# `stage-manager config check` checks this file; `stage-manager config --explain
# <section.key>` explains one key; `stage-manager config --print-defaults` prints this file.
# Every key, with its values: https://github.com/eugene-tea/stage-manager/blob/HEAD/docs/CONFIG.md
# Notes for AI agents: https://github.com/eugene-tea/stage-manager/blob/HEAD/docs/AGENTS.md
";

const RULES_DOC: &str = "\
# Rules for new windows, checked in order; the first match wins. `app` is a bundle ID (the
# case of its letters does not matter) or \"*\"; `title` is an optional regular expression.
# Leave out `action` or `placement` to use [defaults].
#
# [[rule]]
# app = \"com.example.chat\"
# action = \"stage:Chat\"
#
# [[rule]]
# app = \"com.example.terminal\"
# title = \"^Scratch\"
# action = \"float\"
# placement = \"center\"
";

/// The commented file written on first run and printed by `config --print-defaults`: every
/// key commented out with its default and a one-line explanation, so new built-in defaults
/// reach existing users.
pub fn default_file() -> String {
    let mut out = String::from(HEADER);
    for s in SECTIONS {
        out.push('\n');
        let _ = writeln!(out, "[{}]", s.name);
        for line in s.doc {
            let _ = writeln!(out, "# {line}");
        }
        for d in keys_of(s.name) {
            let _ = writeln!(out, "#");
            let _ = writeln!(out, "# {}", d.doc);
            let _ = writeln!(out, "# {} = {}", d.key, d.default);
        }
        if s.name == "defaults" {
            out.push('\n');
            out.push_str(RULES_DOC);
        }
    }
    out
}

/// `config --explain <key>`: the key's explanation, type, default and when it applies.
pub fn explain(path: &str) -> Option<String> {
    let d = find(path)?;
    Some(format!(
        "[{}] {}\n  {}\n  type: {}\n  default: {}\n  applies: {}\nEvery key: {REFERENCE_URL}\n",
        d.section,
        d.key,
        d.doc,
        d.kind.describe(),
        d.default,
        match d.applies {
            Applies::Live => "within a second of saving",
            Applies::Restart => "at the next launch",
        }
    ))
}

/// The configuration reference for docs/CONFIG.md: one table row per key.
pub fn markdown_reference() -> String {
    let mut out = String::from("| Key | Default | Values | What it does |\n|---|---|---|---|\n");
    for d in KEYS {
        let _ = writeln!(
            out,
            "| `{}` | `{}` | {} | {} |",
            d.path(),
            d.default,
            d.kind.describe().replace('|', "\\|"),
            d.doc.replace('|', "\\|")
        );
    }
    out
}

/// Every default file an earlier version wrote, verbatim. A config file byte-identical to
/// one of them was never edited, so it is replaced with [`default_file`] at launch. When
/// [`default_file`] changes, its previous text is added here.
pub const LEGACY_DEFAULTS: &[&str] = &[
    include_str!("legacy/default-1.toml"),
    include_str!("legacy/default-2.toml"),
    include_str!("legacy/default-3.toml"),
    include_str!("legacy/default-4.toml"),
    include_str!("legacy/default-5.toml"),
    include_str!("legacy/default-6.toml"),
    include_str!("legacy/default-7.toml"),
    include_str!("legacy/default-8.toml"),
    include_str!("legacy/default-9.toml"),
    include_str!("legacy/default-10.toml"),
    include_str!("legacy/default-11.toml"),
    include_str!("legacy/default-12.toml"),
    include_str!("legacy/default-13.toml"),
    include_str!("legacy/default-14.toml"),
    include_str!("legacy/default-15.toml"),
    include_str!("legacy/default-16.toml"),
    include_str!("legacy/default-17.toml"),
    include_str!("legacy/default-18.toml"),
    include_str!("legacy/default-19.toml"),
    include_str!("legacy/default-20.toml"),
    include_str!("legacy/default-21.toml"),
    include_str!("legacy/default-22.toml"),
    include_str!("legacy/default-23.toml"),
    include_str!("legacy/default-24.toml"),
    include_str!("legacy/default-25.toml"),
    include_str!("legacy/default-26.toml"),
    include_str!("legacy/default-27.toml"),
    include_str!("legacy/default-28.toml"),
    include_str!("legacy/default-29.toml"),
    include_str!("legacy/default-30.toml"),
    include_str!("legacy/default-31.toml"),
    include_str!("legacy/default-32.toml"),
    include_str!("legacy/default-33.toml"),
    include_str!("legacy/default-34.toml"),
    include_str!("legacy/default-35.toml"),
    include_str!("legacy/default-36.toml"),
    include_str!("legacy/default-37.toml"),
    include_str!("legacy/default-38.toml"),
    include_str!("legacy/default-39.toml"),
    include_str!("legacy/default-40.toml"),
    include_str!("legacy/default-41.toml"),
    include_str!("legacy/default-42.toml"),
    include_str!("legacy/default-43.toml"),
    include_str!("legacy/default-44.toml"),
    include_str!("legacy/default-45.toml"),
    include_str!("legacy/default-46.toml"),
    include_str!("legacy/default-47.toml"),
    include_str!("legacy/default-48.toml"),
    include_str!("legacy/default-49.toml"),
    include_str!("legacy/default-50.toml"),
    include_str!("legacy/default-51.toml"),
    include_str!("legacy/default-52.toml"),
    include_str!("legacy/default-53.toml"),
    include_str!("legacy/default-54.toml"),
    include_str!("legacy/default-55.toml"),
    include_str!("legacy/default-56.toml"),
    include_str!("legacy/default-57.toml"),
    include_str!("legacy/default-58.toml"),
    include_str!("legacy/default-59.toml"),
    include_str!("legacy/default-60.toml"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_belongs_to_a_known_section_and_is_unique() {
        for (n, d) in KEYS.iter().enumerate() {
            assert!(SECTIONS.iter().any(|s| s.name == d.section), "{}", d.path());
            assert!(!KEYS[..n].iter().any(|e| e.path() == d.path()), "duplicate {}", d.path());
            assert!(!d.doc.is_empty() && !d.doc.contains('\n'), "{}: one line", d.path());
        }
    }

    #[test]
    fn the_default_file_has_every_key_commented_out_and_nothing_live() {
        let text = default_file();
        for d in KEYS {
            assert!(text.contains(&format!("\n# {} = {}\n", d.key, d.default)), "{}", d.path());
        }
        let table: toml::Table = toml::from_str(&text).expect("parses");
        assert!(table.values().all(|v| v.as_table().is_some_and(|t| t.is_empty())), "no live values: {table:?}");
    }

    #[test]
    fn explain_names_type_default_and_doc() {
        let e = explain("windows.fit").expect("known");
        assert!(e.contains("\"off\"") && e.contains("type:") && e.contains("Apple"));
        assert!(e.contains(REFERENCE_URL), "explain points at the full reference");
        assert!(explain("windows.nope").is_none());
        assert!(explain("nonsense").is_none());
        assert!(e.contains("applies: within a second of saving"));
    }

    /// The review's S3: a reloaded `[displays] main_only` never reached the model,
    /// though the key read as live; it is read at launch, and says so.
    #[test]
    fn main_only_applies_at_the_next_launch() {
        assert_eq!(find("displays.main_only").map(|d| d.applies), Some(Applies::Restart));
        let e = explain("displays.main_only").expect("known");
        assert!(e.contains("applies: at the next launch") && e.contains("Read at launch"));
    }

    #[test]
    fn legacy_defaults_are_distinct_from_the_current_file() {
        let now = default_file();
        assert!(LEGACY_DEFAULTS.iter().all(|t| *t != now));
        assert!(LEGACY_DEFAULTS.iter().all(|t| t.starts_with("# Stage Manager configuration.")));
    }

    #[test]
    fn the_default_file_points_at_the_full_reference() {
        assert!(default_file().contains(REFERENCE_URL));
    }
}
