//! Configuration: TOML at `~/.config/stage-manager/config.toml`.
//!
//! Out of the box the app looks and behaves like Apple's Stage Manager; every extension is
//! off until the file turns it on. Every key, with its type, range, default and a one-line
//! explanation, lives in [`schema::KEYS`]; the built-in defaults live in code, and the file
//! written on first run ([`schema::default_file`]) holds no live values (every key is
//! commented out), so new defaults reach existing users. Apple's own Stage Manager settings
//! are read from `com.apple.WindowManager` (see [`crate::engine::settings`]) and never
//! repeated here.
//!
//! Unknown keys and out-of-range numbers produce warnings (numbers are clamped), except the
//! keys of features taken out ([`schema::DROPPED`]), ignored with a debug line; a value of
//! the wrong type is an error, and a bad file keeps the previous config: at a reload the one
//! in force, at launch the last good copy ([`last_good`]).

pub(crate) mod app_check;
pub(crate) mod edit;
pub(crate) mod hotkey;
pub mod last_good;
pub(crate) mod schema;

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::engine::model::{ActiveCard, ModelOptions, StripOptions, StripOrder};
use crate::engine::rules::{Decision, Placement, Rule, RuleAction, RuleSet, same_bundle_id};
use crate::engine::settings::NativeSettings;

pub use hotkey::{Hotkey, HotkeyCommand, HotkeyConfig, Key, Mods, NumberedHotkey};
use schema::{DROPPED, KEYS, Kind, RETIRED, RULE_KEYS, SECTIONS};

/// The file written on first run: every key commented out with its default.
pub fn default_file() -> String {
    schema::default_file()
}

/// A number, or "auto" (computed from the display).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Auto {
    /// Computed from the display.
    Auto,
    /// This value.
    Value(f64),
}

impl Auto {
    /// The value, or `auto` when automatic.
    pub fn or(self, auto: f64) -> f64 {
        match self {
            Auto::Auto => auto,
            Auto::Value(v) => v,
        }
    }
}

/// An sRGB color with alpha, each channel 0..=1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl Rgba {
    /// Parses `#rrggbb` or `#rrggbbaa`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let hex = text.strip_prefix('#').ok_or_else(|| format!("{text:?} is not a #rrggbb color"))?;
        if !(hex.len() == 6 || hex.len() == 8) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("{text:?} is not a #rrggbb or #rrggbbaa color"));
        }
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map(|b| f64::from(b) / 255.0).unwrap_or(0.0);
        Ok(Self { r: byte(0), g: byte(2), b: byte(4), a: if hex.len() == 8 { byte(6) } else { 1.0 } })
    }
}

/// How the strip's card count is chosen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapacityRule {
    /// A fixed count; 0 counts from the visible height.
    pub fixed: usize,
    /// Room per card.
    pub pitch: f64,
    /// Room kept free above and below.
    pub margin: f64,
    /// Bounds of the counted value.
    pub min: usize,
    pub max: usize,
}

impl CapacityRule {
    /// The card count for a visible height, with strip lengths multiplied by `k`.
    pub fn for_height(&self, visible_height: f64, k: f64) -> usize {
        if self.fixed > 0 {
            return self.fixed;
        }
        let (lo, hi) = (self.min.min(self.max), self.max.max(self.min));
        let n = ((visible_height - 2.0 * self.margin * k) / (self.pitch * k)).floor();
        if !n.is_finite() || n < lo as f64 { lo } else { (n as usize).min(hi) }
    }
}

/// The `[strip]` keys the engine uses.
#[derive(Debug, Clone, PartialEq)]
pub struct StripConfig {
    /// Card order (`[strip] order`).
    pub order: StripOrder,
    /// How the active stage shows in place (`[strip] active`; the older `show_active = true`
    /// reads as [`ActiveCard::Card`]).
    pub active: ActiveCard,
    /// Bundle ids that give a stage its Dock place only when no other app of the stage has a
    /// Dock icon (`[strip] dock_ignore`; the Finder by default).
    pub dock_ignore: Vec<String>,
    /// Hide the strip while a wallpaper click shows the desktop (an option; Apple keeps it
    /// shown, as the way back to a stage). It comes back on any window activation.
    pub hide_while_desktop_shown: bool,
    /// How many cards show.
    pub capacity: CapacityRule,
    /// Thumbnail refresh interval.
    pub thumbnail_interval_ms: u64,
    /// Capture window pictures (thumbnails, switch snapshots).
    pub capture: bool,
}

/// `[cards]`: the look of each card.
#[derive(Debug, Clone, PartialEq)]
pub struct CardStyle {
    pub x: f64,
    pub full_height: f64,
    pub min_height: f64,
    pub max_width: f64,
    pub gap: f64,
    pub tilt: Auto,
    pub perspective: Auto,
    pub perspective_x: f64,
    pub perspective_y: f64,
    pub corner_radius: f64,
    pub border_width: f64,
    pub border_color: Rgba,
    pub shadow_radius: f64,
    pub shadow_opacity: f64,
    pub shadow_offset_x: f64,
    pub shadow_offset_y: f64,
    pub shadow_color: Rgba,
    pub max_windows: usize,
    pub stack_dx: f64,
    pub behind_scale: f64,
    pub second_app_dx: f64,
    pub second_app_dy: f64,
    pub third_app_dx: f64,
    pub third_app_dy: f64,
    /// `card_layout = "apple"`: the next window's left edge, this share of the width of the
    /// window left of it further right.
    pub spread_step: f64,
    /// ...plus this share of how much narrower the right one is.
    pub spread_narrow: f64,
    /// A third window: on the second's side, this share of its own width in from the second.
    pub spread_third: f64,
    /// The windows lined up this far down each (0 top, 1 bottom).
    pub spread_line: f64,
    /// The window behind the front one raised this far, the third `spread_raise_third`.
    pub spread_raise: f64,
    pub spread_raise_third: f64,
    /// The card's windows, top to bottom, held this tall...
    pub spread_height: f64,
    /// ...never smaller than this many card points per point of the window.
    pub spread_min_scale: f64,
    /// `card_layout = "spread_covered"`: a window showing less than this share of itself on
    /// the stacked card spreads the card.
    pub spread_covered_share: f64,
    pub hover_scale: f64,
    pub hover_ms: u64,
    /// A pressed card's size, of its resting one.
    pub press_scale: f64,
    pub press_ms: u64,
    pub fade_ms: u64,
    /// A window on a card before its picture arrives: its glass at this opacity.
    pub empty_opacity: f64,
    /// Each window's picture on a card (1: opaque; below, the wallpaper shows through).
    pub window_opacity: f64,
    /// The same on the card under the pointer (or a drop's target), eased with its growth.
    pub hover_window_opacity: f64,
    /// The wallpaper's colour behind it: saturation and brightness of the wallpaper's own.
    pub backdrop_saturation: f64,
    pub backdrop_brightness: f64,
}

/// `[icons]`.
#[derive(Debug, Clone, PartialEq)]
pub struct IconStyle {
    pub size: f64,
    pub center_dx: f64,
    pub center_dy: f64,
    pub step: f64,
    pub step_three: f64,
    pub max: usize,
    pub shadow_radius: f64,
    pub shadow_opacity: f64,
    pub shadow_offset_y: f64,
}

/// `[motion]`.
#[derive(Debug, Clone, PartialEq)]
pub struct MotionStyle {
    /// The cards' glide.
    pub spring_stiffness: f64,
    pub spring_damping: f64,
    pub spring_mass: f64,
    /// The strip's slide.
    pub slide_stiffness: f64,
    pub slide_damping: f64,
    pub slide_mass: f64,
    pub slide_distance: f64,
}

/// `[reveal]`.
#[derive(Debug, Clone, PartialEq)]
pub struct RevealStyle {
    pub edge_width: f64,
    pub delay_ms: u64,
    pub hide_delay_ms: u64,
    pub poll_ms: u64,
    /// A strip brought back at the edge shows its cards flat (Apple's, recorded 11-16).
    pub flat: bool,
    pub edge_tab: bool,
    pub launch_reveal: bool,
    pub launch_reveal_ms: u64,
}

/// `[drag]`.
#[derive(Debug, Clone, PartialEq)]
pub struct DragStyle {
    pub threshold: f64,
    /// The middle fraction of a card's height that takes a dropped card (a merge).
    pub merge_zone: f64,
    /// Past the strip, the window appearing under the pointer slides there this long.
    pub appear_ms: u64,
    /// Where a card dragged out holds its window: the pointer this far right of the window's
    /// left edge and this far below its top (points), whatever the press.
    pub window_grab_x: f64,
    pub window_grab_y: f64,
    pub lifted_opacity: f64,
    pub ghost_opacity: f64,
    /// A card dropped onto another shrinks into it and fades this long.
    pub merge_ms: u64,
}

/// `[animation]`: switches drawn as moving snapshots.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationStyle {
    pub enabled: bool,
    /// Multiplies the speed of every animation; 0 = none.
    pub speed: f64,
    /// Windows growing out of the strip (a switch's incoming windows).
    pub spring_stiffness: f64,
    pub spring_damping: f64,
    pub spring_mass: f64,
    /// Windows shrinking into the strip (a switch's outgoing windows).
    pub shrink_stiffness: f64,
    pub shrink_damping: f64,
    pub shrink_mass: f64,
    pub unpark_at: f64,
    pub cover_ms: u64,
    pub corner_radius: f64,
    /// A moving snapshot's shadow: macOS's window shadow, or one of its own.
    pub shadow: SnapshotShadow,
    /// `shadow = "custom"`: its blur radius, opacity and offset down.
    pub shadow_radius: f64,
    pub shadow_opacity: f64,
    pub shadow_offset_y: f64,
    pub snapshot_interval_ms: u64,
    pub snapshot_cache_mb: u64,
    /// When Reduce Motion applies: macOS's setting, always or never
    /// ([`ReduceMotion::applies`]).
    pub reduce_motion: ReduceMotion,
    /// An activation of an app in another stage (Cmd-Tab, Dock, a click on its sliver) grows
    /// its windows from their card like a card click, as Apple's does (the default; the park
    /// corner, where macOS has raised them, is covered meanwhile); off, they come to their
    /// frames at once.
    pub activation_grows: bool,
}

/// `[animation] reduce_motion`: when the app follows Reduce Motion (nothing flies, slides,
/// grows or turns; see `ui::display_options`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReduceMotion {
    /// As macOS says (System Settings > Accessibility > Display > Reduce motion).
    #[default]
    System,
    /// Always, whatever macOS says.
    On,
    /// Never: the full motion, whatever macOS says.
    Off,
}

impl ReduceMotion {
    /// True when motion is reduced, given macOS's Reduce Motion setting (`system`).
    pub fn applies(self, system: bool) -> bool {
        match self {
            Self::System => system,
            Self::On => true,
            Self::Off => false,
        }
    }
}

/// `[animation] shadow`: a moving snapshot's shadow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SnapshotShadow {
    /// macOS's own window shadow: the key window's on the window that is or becomes key, an
    /// inactive window's on the others (Apple's look).
    #[default]
    Window,
    /// One shadow from `shadow_radius`, `shadow_opacity` and `shadow_offset_y`.
    Custom,
}

/// `[strip] level`: where the strip sits among windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StripLevel {
    /// Apple's: below normal windows, so a window moved over it covers it.
    #[default]
    BelowWindows,
    /// Over every normal window.
    AboveWindows,
}

/// `[strip] card_layout`: how a card of several apps places its windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardArrangement {
    /// Stacked at the fixed offsets of the 11-09 measurements (`second_app_dx` and the rest):
    /// a window behind a wider one can hide behind it.
    Stacked,
    /// Apple's spread, measured 11-16 (`spread_*`): each window stepped out by a share of the
    /// one beside it, a narrower one further. The default, as Apple's.
    #[default]
    Apple,
    /// Stacked, unless a window shows less than `spread_covered_share` of itself: then spread.
    SpreadCovered,
}

/// Everything the strip panel draws with; changes apply live.
#[derive(Debug, Clone, PartialEq)]
pub struct StripStyle {
    /// Below or above windows.
    pub level: StripLevel,
    /// How a card of several apps places its windows.
    pub card_layout: CardArrangement,
    /// Cards can be dragged to another slot.
    pub reorder: bool,
    /// A card dropped onto another card merges the two stages.
    pub merge_on_drop: bool,
    /// Column width.
    pub width: f64,
    /// Multiplies every strip length.
    pub scale: f64,
    /// Also shrink by display area.
    pub scale_to_display: bool,
    /// Number badges.
    pub show_numbers: bool,
    /// Stage names.
    pub show_names: bool,
    /// Thumbnail capture resolution (multiple of the drawn size).
    pub thumbnail_resolution: f64,
    pub cards: CardStyle,
    pub icons: IconStyle,
    pub motion: MotionStyle,
    pub reveal: RevealStyle,
    pub drag: DragStyle,
    pub animation: AnimationStyle,
}

impl Default for StripStyle {
    fn default() -> Self {
        Config::default().style
    }
}

/// The slowest `[animation] speed` other than 0 (none).
pub const MIN_SPEED: f64 = 0.25;

impl AnimationStyle {
    /// `[animation] speed` as applied: 0 when `enabled = false` or `speed = 0` (nothing
    /// animates), else at least [`MIN_SPEED`].
    pub fn speed(&self) -> f64 {
        if !self.enabled || self.speed <= 0.0 { 0.0 } else { self.speed.max(MIN_SPEED) }
    }

    /// True when anything animates.
    pub fn animates(&self) -> bool {
        self.speed() > 0.0
    }

    /// True when motion is reduced (`[animation] reduce_motion`, given macOS's Reduce Motion
    /// setting `system`): what animates then only fades, nothing moves, grows or turns.
    pub fn reduces_motion(&self, system: bool) -> bool {
        self.reduce_motion.applies(system)
    }

    /// A duration of `ms` milliseconds at this speed, in seconds (0 when nothing animates).
    pub fn seconds(&self, ms: u64) -> f64 {
        let speed = self.speed();
        if speed <= 0.0 { 0.0 } else { ms as f64 / 1000.0 / speed }
    }
}

/// `[windows] fit`: keeping placed windows clear of the strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FitMode {
    /// Apple's: windows keep their exact frames.
    #[default]
    Off,
    /// Move right just enough.
    Move,
    /// Move, and narrow a window too wide for the room.
    Narrow,
}

/// `[windows]`.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowsConfig {
    pub fit: FitMode,
    pub fit_margin: f64,
    pub minimize_to_strip: bool,
    /// A window minimized out of a stage joins the card of the windows minimized out of it
    /// before, while that card is as they left it ([`crate::engine::model::ModelOptions::minimize_alone`]).
    pub minimize_keeps_group: bool,
    pub focus_echo_ms: u64,
    /// A press on a parked window's sliver does nothing (Apple's parked windows cannot be
    /// grabbed); off, it reaches the app and its stage comes on release.
    pub inert_slivers: bool,
    /// Points of a parked window asked to stay inside the corner's side.
    pub park_inside: f64,
    /// How far below the display's bottom a parked window's top is asked.
    pub park_drop: f64,
    /// The desktop picture, drawn from its file, over the parked windows' slivers (a
    /// prototype).
    pub corner_patch: bool,
    /// `[windows] engine`: which window engines a launch may choose from (read at launch,
    /// [`crate::engine::engine_choice`]).
    pub engine: crate::engine::engine_choice::ConfigEngine,
    /// `[windows] apple_stage_manager_on`: what the app does while Apple's Stage Manager is on (stand
    /// down, or follow it: [`crate::engine::stand_down::WithApple`]). Read on every reload.
    pub with_apple: crate::engine::stand_down::WithApple,
    /// `[windows] mission_control_stages`: whether, and when, the hidden stages' windows are
    /// put on their Desktop for Mission Control under the Spaces engine
    /// ([`crate::engine::mission_control::Mode`]). Read on every reload.
    pub mission_control: crate::engine::mission_control::Mode,
    /// `[windows] mission_control_key_keeps_stage`: a close of Mission Control by its key keeps
    /// the stage in front ([`crate::engine::mission_close::verdict`]); off is Apple's, the
    /// stage of the app macOS brings in front comes with it. Read on every reload.
    pub mission_key_keeps_stage: bool,
    /// How far past a sliver the patch reaches (its shadow): `auto`, an inactive window's
    /// shadow side by side ([`crate::engine::corner::corner_patch::DEFAULT_REACH`]), or one number for
    /// every side ([`WindowsConfig::patch_reach`]).
    pub corner_patch_reach: Auto,
}

impl WindowsConfig {
    /// The corner patch's reach past each side of a sliver: the user's number on every side
    /// when `[windows] corner_patch_reach` is set, else an inactive window's shadow.
    pub fn patch_reach(&self) -> crate::engine::corner::corner_patch::Reach {
        use crate::engine::corner::corner_patch::{DEFAULT_REACH, Reach};
        match self.corner_patch_reach {
            Auto::Auto => DEFAULT_REACH,
            Auto::Value(v) => Reach::even(v).clean(),
        }
    }
}

/// The `[displays]` section: screens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplaysConfig {
    /// Only the main screen is managed (the first version's behaviour; off by default: every
    /// screen has its own strip and stages, as Apple's).
    pub main_only: bool,
    /// Windows keep their frame per screen setup and go back to it when the same screens
    /// are connected again ([`crate::engine::setup_frames`]).
    pub frames_per_setup: bool,
}

/// The `[sugar]` section: shortcuts that ride on gestures people already make.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SugarConfig {
    /// Shift held while opening an app, on a Dock click or on a card click brings windows
    /// into the current stage instead of switching.
    pub shift_brings_here: bool,
    /// A newly opened app's first window counts a Shift held this long before.
    pub launch_window_ms: u64,
    /// An activation counts a Shift held this long before.
    pub activation_window_ms: u64,
}

/// The `[stages]` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagesConfig {
    /// Named stages created at launch, in order.
    pub names: Vec<String>,
    /// After a restart or a new login, saved windows not on screen yet wait in their stages
    /// for their apps to reopen them (on by default); off is 1.2.0's behaviour. Read at
    /// launch.
    pub restore_after_restart: bool,
    /// A newly opened app's first windows join the active stage instead of a stage of their
    /// own (off by default, Apple's rule); Shift held then gives the app a stage of its own.
    /// Restored windows and the restore window keep Apple's rule.
    pub new_apps_join_current: bool,
    /// An app that quits and opens again within two minutes gets its windows back in the
    /// stages they were in (on by default); off, a stage of its own, as any newly opened app
    /// (Apple's).
    pub restore_after_relaunch: bool,
    /// A plain click on the Dock item of the app in front brings its next stage on the
    /// same Desktop in front, the one in front longest ago, or its last one when none of its
    /// windows is in front (on by default); off, Apple's: nothing changes. A window of the app on another Desktop comes first (macOS goes
    /// there).
    pub dock_click_cycles: bool,
    /// With `[windows] apple_stage_manager_on = "integrate"`, after a restart or a new login Apple's stages
    /// are put back as saved once their windows have reopened (on by default).
    pub restore_apple_stages: bool,
}

impl Default for StagesConfig {
    fn default() -> Self {
        Self { names: Vec::new(), restore_after_restart: true, new_apps_join_current: false, restore_after_relaunch: true, dock_click_cycles: true, restore_apple_stages: true }
    }
}

/// The `[restore]` section: how stages coming back after a restart treat window frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreConfig {
    /// A window its app reopens much smaller than saved (under half the area, matched by its
    /// title) gets its saved frame back when first shown (on by default; off: every window
    /// keeps the frame its app gives it).
    pub saved_size: bool,
}

impl Default for RestoreConfig {
    fn default() -> Self {
        Self { saved_size: true }
    }
}

/// `[log] level`: how much the daily log keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogLevel {
    /// Errors only.
    Error,
    /// Warnings and errors.
    Warn,
    /// The main events (the default).
    #[default]
    Info,
    /// Every decision the app makes.
    Debug,
    /// Also per-move and per-frame detail.
    Trace,
}

impl LogLevel {
    /// The level named in the config (`"debug"`, …); anything else is the default.
    pub fn parse(text: &str) -> Self {
        match text {
            "error" => Self::Error,
            "warn" => Self::Warn,
            "debug" => Self::Debug,
            "trace" => Self::Trace,
            _ => Self::Info,
        }
    }

    /// The filter directives it stands for (`RUST_LOG` syntax): other crates stay at
    /// `info` while ours are at `debug` or `trace`: the app's own code and its update code
    /// (the crate `mac_app_updater`, Stage Manager's update code made into a crate).
    pub fn directives(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "info,stage_manager=debug,mac_app_updater=debug",
            Self::Trace => "info,stage_manager=trace,mac_app_updater=trace",
        }
    }
}

/// `[log]`: the daily log's level and limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogConfig {
    /// How much it keeps.
    pub level: LogLevel,
    /// Day files kept (today included).
    pub days: u32,
    /// A day's file cap, in MB.
    pub max_mb_per_day: u64,
    /// The folder's cap, in MB.
    pub max_mb_total: u64,
    /// Window titles go into the log and problem marks as they are (for debugging); off, a
    /// short hash stands in for each ([`crate::logbook::titles::title`]).
    pub titles: bool,
}

impl Default for LogConfig {
    fn default() -> Self {
        Config::default().log
    }
}

fn log_config(v: &Values) -> LogConfig {
    LogConfig {
        level: LogLevel::parse(v.text("log.level")),
        days: v.int("log.days").clamp(1, 365) as u32,
        max_mb_per_day: v.uint("log.max_mb_per_day"),
        max_mb_total: v.uint("log.max_mb_total"),
        titles: v.flag("log.titles"),
    }
}

/// `[app] login_start`: how launch at login registers (round reopen-list).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoginStart {
    /// `SMAppService.mainApp`: a login item, opened after the apps macOS reopens.
    #[default]
    LoginItem,
    /// A launchd agent (round early-start), listed under "Allow in the Background".
    BackgroundItem,
}

/// `[app]`: the app itself (Settings writes these).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppConfig {
    /// Open at login (an installed copy registers a login item).
    pub launch_at_login: bool,
    /// How launch at login registers.
    pub login_start: LoginStart,
    /// Turn regular at a logout so macOS reopens the app with the others at login.
    pub reopen_with_apps: bool,
    /// The menu bar icon shows.
    pub show_menu_bar_icon: bool,
    /// Check for a newer release at most once a day.
    pub check_for_updates: bool,
    /// Install a newer release without asking (when checks are on).
    pub install_updates: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Config::default().app
    }
}

/// The whole configuration, validated.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// The app itself: login item, menu bar icon, update checks.
    pub app: AppConfig,
    /// Strip order and capacity.
    pub strip: StripConfig,
    /// How the strip looks and moves.
    pub style: StripStyle,
    /// Window treatment.
    pub windows: WindowsConfig,
    /// Screens.
    pub displays: DisplaysConfig,
    /// New-window rules with the `[defaults]` decision.
    pub rules: RuleSet,
    /// Hotkeys (an extension; off unless `[hotkeys] enabled = true`).
    pub hotkeys: HotkeyConfig,
    /// Named stages.
    pub stages: StagesConfig,
    /// Frames of windows coming back after a restart.
    pub restore: RestoreConfig,
    /// Modifier sugar.
    pub sugar: SugarConfig,
    /// The daily log.
    pub log: LogConfig,
}

impl Default for Config {
    fn default() -> Self {
        match Config::parse("") {
            Ok(p) => p.config,
            // The built-in defaults are static and tested; this cannot happen.
            Err(e) => panic!("built-in config defaults are invalid: {e}"),
        }
    }
}

/// A config problem that stops a file from loading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError(pub String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

/// A parsed config with any warnings (unknown keys, clamped values, hotkey conflicts).
#[derive(Debug, Clone, PartialEq)]
pub struct Parsed {
    /// The config.
    pub config: Config,
    /// Human-readable warnings.
    pub warnings: Vec<String>,
}

/// Validated values by `section.key`, defaults filled in.
struct Values(BTreeMap<String, toml::Value>);

impl Values {
    fn get(&self, path: &str) -> &toml::Value {
        match self.0.get(path) {
            Some(v) => v,
            None => panic!("config key {path} is not in the schema"),
        }
    }
    fn num(&self, path: &str) -> f64 {
        let v = self.get(path);
        v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).unwrap_or(0.0)
    }
    fn int(&self, path: &str) -> i64 {
        self.get(path).as_integer().unwrap_or(0)
    }
    fn uint(&self, path: &str) -> u64 {
        self.int(path).max(0) as u64
    }
    fn count(&self, path: &str) -> usize {
        self.int(path).max(0) as usize
    }
    fn flag(&self, path: &str) -> bool {
        self.get(path).as_bool().unwrap_or(false)
    }
    fn text(&self, path: &str) -> &str {
        self.get(path).as_str().unwrap_or("")
    }
    fn auto(&self, path: &str) -> Auto {
        match self.get(path).as_str() {
            Some(_) => Auto::Auto,
            None => Auto::Value(self.num(path)),
        }
    }
    fn color(&self, path: &str) -> Rgba {
        Rgba::parse(self.text(path)).unwrap_or(Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 })
    }
}

/// `[strip] thumbnail_interval_ms` as used: 0 (no timer, cards at events) as it is, any other
/// value 250 at least (the floor before 0 was allowed).
fn thumbnail_interval(ms: u64) -> u64 {
    if ms == 0 { 0 } else { ms.max(250) }
}

/// Checks one value against its kind; numbers out of range are clamped with a warning.
fn validate(d: &schema::KeyDef, v: &toml::Value, warnings: &mut Vec<String>) -> Result<toml::Value, String> {
    let path = d.path();
    let ty = || format!("[{}] {}: expected {}", d.section, d.key, d.kind.describe());
    let clamp_f = |x: f64, min: f64, max: f64, warnings: &mut Vec<String>| {
        if x < min || x > max || !x.is_finite() {
            let c = if x.is_finite() { x.clamp(min, max) } else { min };
            warnings.push(format!("{path} = {x} is outside {min}..{max}; using {c}"));
            c
        } else {
            x
        }
    };
    let number = |v: &toml::Value| v.as_float().or_else(|| v.as_integer().map(|i| i as f64));
    Ok(match d.kind {
        Kind::Bool => toml::Value::Boolean(v.as_bool().ok_or_else(ty)?),
        Kind::Float { min, max } => toml::Value::Float(clamp_f(number(v).ok_or_else(ty)?, min, max, warnings)),
        Kind::Int { min, max } => {
            // A whole float (`50.0`) is the whole number it says (review C1).
            let whole = || v.as_float().filter(|f| f.fract() == 0.0 && f.abs() < 9.0e15).map(|f| f as i64);
            let x = v.as_integer().or_else(whole).ok_or_else(ty)?;
            if x < min || x > max {
                let c = x.clamp(min, max);
                warnings.push(format!("{path} = {x} is outside {min}..{max}; using {c}"));
                toml::Value::Integer(c)
            } else {
                toml::Value::Integer(x)
            }
        }
        Kind::FloatOrAuto { min, max } => match (v.as_str(), number(v)) {
            (Some("auto"), _) => toml::Value::String("auto".into()),
            (None, Some(x)) => toml::Value::Float(clamp_f(x, min, max, warnings)),
            _ => return Err(ty()),
        },
        Kind::Choice(choices) => {
            let s = v.as_str().ok_or_else(ty)?;
            if !choices.contains(&s) {
                return Err(format!("[{}] {} {s:?}: expected {}", d.section, d.key, d.kind.describe()));
            }
            v.clone()
        }
        Kind::Color => {
            Rgba::parse(v.as_str().ok_or_else(ty)?).map_err(|e| format!("[{}] {}: {e}", d.section, d.key))?;
            v.clone()
        }
        Kind::Hotkey => {
            hotkey::parse_hotkey(v.as_str().ok_or_else(ty)?)?;
            v.clone()
        }
        Kind::NumberedHotkey => {
            hotkey::parse_numbered(v.as_str().ok_or_else(ty)?)?;
            v.clone()
        }
        Kind::Names | Kind::Bundles => {
            let items = v.as_array().ok_or_else(ty)?;
            if items.iter().any(|i| !i.is_str()) {
                return Err(ty());
            }
            v.clone()
        }
        Kind::Action => {
            RuleAction::parse(v.as_str().ok_or_else(ty)?)?;
            v.clone()
        }
        Kind::Placement => {
            Placement::parse(v.as_str().ok_or_else(ty)?)?;
            v.clone()
        }
    })
}

/// The 1-based line of `key` in `[section]` of `text`, if it sits there as a plain
/// `key = value` line (not in a dotted key or an inline table).
pub fn locate(text: &str, section: &str, key: &str) -> Option<usize> {
    let mut current = String::new();
    for (n, line) in text.lines().enumerate() {
        let t = line.trim();
        if t.starts_with("[[") {
            // An array of tables (`[[rule]]`): no section's keys from here on.
            current = String::from("[[");
            continue;
        }
        if let Some(name) = t.strip_prefix('[') {
            current = name.split(']').next().unwrap_or("").trim().to_string();
            continue;
        }
        if current == section
            && let Some(rest) = t.strip_prefix(key)
            && rest.trim_start().starts_with('=')
        {
            return Some(n + 1);
        }
    }
    None
}

/// `message` prefixed with the line of `[section] key` in `text`, when it can be found.
fn at_line(text: &str, section: &str, key: &str, message: String) -> String {
    match locate(text, section, key) {
        Some(line) => format!("line {line}: {message}"),
        None => message,
    }
}

fn default_values() -> BTreeMap<String, toml::Value> {
    KEYS.iter()
        .map(|d| {
            let doc = format!("v = {}", d.default);
            let value = toml::from_str::<toml::Table>(&doc).ok().and_then(|mut t| t.remove("v"));
            match value {
                Some(v) => (d.path(), v),
                None => panic!("schema default for {} is not TOML: {}", d.path(), d.default),
            }
        })
        .collect()
}

impl Config {
    /// Parses and validates config text.
    pub fn parse(text: &str) -> Result<Parsed, ConfigError> {
        let err = |e: String| ConfigError(format!("config.toml: {e}"));
        let table: toml::Table = toml::from_str(text).map_err(|e| ConfigError(format!("config.toml: {e}")))?;
        let mut warnings = Vec::new();
        let mut values = default_values();
        let mut raw_rules: Vec<toml::Table> = Vec::new();
        // `[strip] show_active = true`, the older spelling of `active = "card"`: still read,
        // without a warning, unless `active` itself is set.
        let mut legacy_show_active = false;
        let active_set = table.get("strip").and_then(toml::Value::as_table).is_some_and(|t| t.contains_key("active"));
        for (section, value) in &table {
            if section == "rule" {
                let items = value.as_array().ok_or_else(|| err("[[rule]] must be an array of tables".into()))?;
                for item in items {
                    let t = item.as_table().ok_or_else(|| err("[[rule]] must be an array of tables".into()))?;
                    for key in t.keys() {
                        if !RULE_KEYS.contains(&key.as_str()) {
                            warnings.push(format!("unknown key {key:?} in [[rule]] ignored"));
                        }
                    }
                    raw_rules.push(t.clone());
                }
                continue;
            }
            if !SECTIONS.iter().any(|s| s.name == section) {
                warnings.push(format!("unknown section [{section}] ignored"));
                continue;
            }
            let t = value.as_table().ok_or_else(|| err(format!("[{section}] must be a table")))?;
            for (key, v) in t {
                if section == "strip" && key == "show_active" {
                    let on = v.as_bool().ok_or_else(|| err(at_line(text, section, key, "[strip] show_active: expected true or false".into())))?;
                    legacy_show_active = on;
                    continue;
                }
                if DROPPED.iter().any(|(s, k)| s == section && k == key) {
                    tracing::debug!("config: [{section}] {key} is no longer read (its feature was taken out); ignored");
                    continue;
                }
                if let Some((_, _, why)) = RETIRED.iter().find(|(s, k, _)| s == section && k == key) {
                    // A retired switch left off asks nothing of the user: noted at debug only.
                    if v.as_bool() == Some(false) {
                        tracing::debug!("config: [{section}] {key} = false is no longer used; ignored");
                    } else {
                        warnings.push(format!("[{section}] {key}: {why}"));
                    }
                    continue;
                }
                let Some(d) = KEYS.iter().find(|d| d.section == section && d.key == key) else {
                    warnings.push(at_line(text, section, key, format!("unknown key {key:?} in [{section}] ignored")));
                    continue;
                };
                let checked = validate(d, v, &mut warnings).map_err(|e| err(at_line(text, section, key, e)))?;
                values.insert(d.path(), checked);
            }
        }
        let v = Values(values);

        let rules = raw_rules
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let s = |k: &str| t.get(k).map(|v| v.as_str().ok_or(format!("[[rule]] #{}: {k} must be a string", i + 1)));
                let app = s("app").ok_or(format!("[[rule]] #{}: missing app", i + 1))??;
                let title = s("title").transpose()?;
                let action = s("action").transpose()?;
                let placement = s("placement").transpose()?;
                Rule::parse(app, title, action, placement).map_err(|e| format!("[[rule]] #{}: {e}", i + 1))
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        let defaults = Decision {
            action: RuleAction::parse(v.text("defaults.action")).map_err(err)?,
            placement: Placement::parse(v.text("defaults.placement")).map_err(err)?,
            ..Decision::default()
        };

        let numbered = |p: &str| hotkey::parse_numbered(v.text(p)).map_err(err);
        let fixed = |p: &str| hotkey::parse_hotkey(v.text(p)).map_err(err);
        let hotkeys = HotkeyConfig {
            enabled: v.flag("hotkeys.enabled"),
            switch: numbered("hotkeys.switch")?,
            send: numbered("hotkeys.send")?,
            new_stage: fixed("hotkeys.new_stage")?,
            toggle_pin: fixed("hotkeys.toggle_pin")?,
            toggle_strip: fixed("hotkeys.toggle_strip")?,
        };
        if hotkeys.enabled {
            warnings.extend(hotkeys.conflicts());
        }

        let mut names: Vec<String> = Vec::new();
        for n in v.get("stages.names").as_array().into_iter().flatten().filter_map(toml::Value::as_str) {
            let n = n.trim().to_string();
            if n.is_empty() {
                warnings.push("[stages] an empty name was ignored".to_string());
            } else if names.iter().any(|m| m.eq_ignore_ascii_case(&n)) {
                warnings.push(format!("[stages] duplicate name {n:?} ignored"));
            } else {
                names.push(n);
            }
        }

        let mut dock_ignore: Vec<String> = Vec::new();
        for b in v.get("strip.dock_ignore").as_array().into_iter().flatten().filter_map(toml::Value::as_str) {
            let b = b.trim();
            if b.is_empty() {
                warnings.push("[strip] dock_ignore: an empty bundle id was ignored".to_string());
            } else if !dock_ignore.iter().any(|d| same_bundle_id(d, b)) {
                // The first spelling stays; one in other case names the same app.
                dock_ignore.push(b.to_string());
            }
        }

        let speed = v.num("animation.speed");
        if speed > 0.0 && speed < MIN_SPEED {
            warnings.push(format!("animation.speed = {speed} is outside {MIN_SPEED}..4 (0 = none); using {MIN_SPEED}"));
        }

        let config = Config {
            app: AppConfig {
                launch_at_login: v.flag("app.launch_at_login"),
                login_start: match v.text("app.login_start") {
                    "background_item" => LoginStart::BackgroundItem,
                    _ => LoginStart::LoginItem,
                },
                reopen_with_apps: v.flag("app.reopen_with_apps"),
                show_menu_bar_icon: v.flag("app.show_menu_bar_icon"),
                check_for_updates: v.flag("app.check_for_updates"),
                install_updates: v.flag("app.install_updates"),
            },
            strip: StripConfig {
                order: match v.text("strip.order") {
                    "in_place" | "fixed" => StripOrder::InPlace,
                    "dock" => StripOrder::Dock,
                    _ => StripOrder::Native,
                },
                active: match v.text("strip.active") {
                    "gap" => ActiveCard::Gap,
                    "card" => ActiveCard::Card,
                    _ if legacy_show_active && !active_set => ActiveCard::Card,
                    _ => ActiveCard::Close,
                },
                dock_ignore,
                hide_while_desktop_shown: v.flag("strip.hide_while_desktop_shown"),
                capacity: CapacityRule {
                    fixed: v.count("strip.capacity"),
                    pitch: v.num("strip.capacity_pitch"),
                    margin: v.num("strip.capacity_margin"),
                    min: v.count("strip.capacity_min"),
                    max: v.count("strip.capacity_max"),
                },
                thumbnail_interval_ms: thumbnail_interval(v.uint("strip.thumbnail_interval_ms")),
                capture: v.flag("strip.capture"),
            },
            style: StripStyle {
                level: match v.text("strip.level") {
                    "above_windows" => StripLevel::AboveWindows,
                    _ => StripLevel::BelowWindows,
                },
                card_layout: match v.text("strip.card_layout") {
                    "stacked" => CardArrangement::Stacked,
                    "spread_covered" => CardArrangement::SpreadCovered,
                    _ => CardArrangement::Apple,
                },
                reorder: v.flag("strip.reorder"),
                merge_on_drop: v.flag("strip.merge_on_drop"),
                width: v.num("strip.width"),
                scale: v.num("strip.scale"),
                scale_to_display: v.flag("strip.scale_to_display"),
                show_numbers: v.flag("strip.show_numbers"),
                show_names: v.flag("strip.show_names"),
                thumbnail_resolution: v.num("strip.thumbnail_resolution"),
                cards: CardStyle {
                    x: v.num("cards.x"),
                    full_height: v.num("cards.full_height"),
                    min_height: v.num("cards.min_height"),
                    max_width: v.num("cards.max_width"),
                    gap: v.num("cards.gap"),
                    tilt: v.auto("cards.tilt"),
                    perspective: v.auto("cards.perspective"),
                    perspective_x: v.num("cards.perspective_x"),
                    perspective_y: v.num("cards.perspective_y"),
                    corner_radius: v.num("cards.corner_radius"),
                    border_width: v.num("cards.border_width"),
                    border_color: v.color("cards.border_color"),
                    shadow_radius: v.num("cards.shadow_radius"),
                    shadow_opacity: v.num("cards.shadow_opacity"),
                    shadow_offset_x: v.num("cards.shadow_offset_x"),
                    shadow_offset_y: v.num("cards.shadow_offset_y"),
                    shadow_color: v.color("cards.shadow_color"),
                    max_windows: v.count("cards.max_windows"),
                    stack_dx: v.num("cards.stack_dx"),
                    behind_scale: v.num("cards.behind_scale"),
                    second_app_dx: v.num("cards.second_app_dx"),
                    second_app_dy: v.num("cards.second_app_dy"),
                    third_app_dx: v.num("cards.third_app_dx"),
                    third_app_dy: v.num("cards.third_app_dy"),
                    spread_step: v.num("cards.spread_step"),
                    spread_narrow: v.num("cards.spread_narrow"),
                    spread_third: v.num("cards.spread_third"),
                    spread_line: v.num("cards.spread_line"),
                    spread_raise: v.num("cards.spread_raise"),
                    spread_raise_third: v.num("cards.spread_raise_third"),
                    spread_height: v.num("cards.spread_height"),
                    spread_min_scale: v.num("cards.spread_min_scale"),
                    spread_covered_share: v.num("cards.spread_covered_share"),
                    hover_scale: v.num("cards.hover_scale"),
                    hover_ms: v.uint("cards.hover_ms"),
                    press_scale: v.num("cards.press_scale"),
                    press_ms: v.uint("cards.press_ms"),
                    fade_ms: v.uint("cards.fade_ms"),
                    empty_opacity: v.num("cards.empty_opacity"),
                    window_opacity: v.num("cards.window_opacity"),
                    hover_window_opacity: v.num("cards.hover_window_opacity"),
                    backdrop_saturation: v.num("cards.backdrop_saturation"),
                    backdrop_brightness: v.num("cards.backdrop_brightness"),
                },
                icons: IconStyle {
                    size: v.num("icons.size"),
                    center_dx: v.num("icons.center_dx"),
                    center_dy: v.num("icons.center_dy"),
                    step: v.num("icons.step"),
                    step_three: v.num("icons.step_three"),
                    max: v.count("icons.max"),
                    shadow_radius: v.num("icons.shadow_radius"),
                    shadow_opacity: v.num("icons.shadow_opacity"),
                    shadow_offset_y: v.num("icons.shadow_offset_y"),
                },
                motion: MotionStyle {
                    spring_stiffness: v.num("motion.spring_stiffness"),
                    spring_damping: v.num("motion.spring_damping"),
                    spring_mass: v.num("motion.spring_mass"),
                    slide_stiffness: v.num("motion.slide_stiffness"),
                    slide_damping: v.num("motion.slide_damping"),
                    slide_mass: v.num("motion.slide_mass"),
                    slide_distance: v.num("motion.slide_distance"),
                },
                reveal: RevealStyle {
                    edge_width: v.num("reveal.edge_width"),
                    delay_ms: v.uint("reveal.delay_ms"),
                    hide_delay_ms: v.uint("reveal.hide_delay_ms"),
                    poll_ms: v.uint("reveal.poll_ms"),
                    flat: v.flag("reveal.flat"),
                    edge_tab: v.flag("reveal.edge_tab"),
                    launch_reveal: v.flag("reveal.launch_reveal"),
                    launch_reveal_ms: v.uint("reveal.launch_reveal_ms"),
                },
                drag: DragStyle {
                    threshold: v.num("drag.threshold"),
                    merge_zone: v.num("drag.merge_zone"),
                    appear_ms: v.uint("drag.appear_ms"),
                    window_grab_x: v.num("drag.window_grab_x"),
                    window_grab_y: v.num("drag.window_grab_y"),
                    lifted_opacity: v.num("drag.lifted_opacity"),
                    ghost_opacity: v.num("drag.ghost_opacity"),
                    merge_ms: v.uint("drag.merge_ms"),
                },
                animation: AnimationStyle {
                    enabled: v.flag("animation.enabled"),
                    speed: v.num("animation.speed"),
                    spring_stiffness: v.num("animation.spring_stiffness"),
                    spring_damping: v.num("animation.spring_damping"),
                    spring_mass: v.num("animation.spring_mass"),
                    shrink_stiffness: v.num("animation.shrink_stiffness"),
                    shrink_damping: v.num("animation.shrink_damping"),
                    shrink_mass: v.num("animation.shrink_mass"),
                    unpark_at: v.num("animation.unpark_at"),
                    cover_ms: v.uint("animation.cover_ms"),
                    corner_radius: v.num("animation.corner_radius"),
                    shadow: match v.text("animation.shadow") {
                        "custom" => SnapshotShadow::Custom,
                        _ => SnapshotShadow::Window,
                    },
                    shadow_radius: v.num("animation.shadow_radius"),
                    shadow_opacity: v.num("animation.shadow_opacity"),
                    shadow_offset_y: v.num("animation.shadow_offset_y"),
                    snapshot_interval_ms: v.uint("animation.snapshot_interval_ms"),
                    snapshot_cache_mb: v.uint("animation.snapshot_cache_mb"),
                    reduce_motion: match v.text("animation.reduce_motion") {
                        "on" => ReduceMotion::On,
                        "off" => ReduceMotion::Off,
                        _ => ReduceMotion::System,
                    },
                    activation_grows: v.flag("animation.activation_grows"),
                },
            },
            windows: WindowsConfig {
                fit: match v.text("windows.fit") {
                    "move" => FitMode::Move,
                    "narrow" => FitMode::Narrow,
                    _ => FitMode::Off,
                },
                fit_margin: v.num("windows.fit_margin"),
                minimize_to_strip: v.flag("windows.minimize_to_strip"),
                minimize_keeps_group: v.flag("windows.minimize_keeps_group"),
                focus_echo_ms: v.uint("windows.focus_echo_ms"),
                inert_slivers: v.flag("windows.inert_slivers"),
                park_inside: v.num("windows.park_inside"),
                park_drop: v.num("windows.park_drop"),
                corner_patch: v.flag("windows.corner_patch"),
                corner_patch_reach: v.auto("windows.corner_patch_reach"),
                engine: crate::engine::engine_choice::ConfigEngine::parse(v.text("windows.engine")),
                with_apple: crate::engine::stand_down::WithApple::parse(v.text("windows.apple_stage_manager_on")),
                mission_control: crate::engine::mission_control::Mode::parse(v.text("windows.mission_control_stages")),
                mission_key_keeps_stage: v.flag("windows.mission_control_key_keeps_stage"),
            },
            displays: DisplaysConfig { main_only: v.flag("displays.main_only"), frames_per_setup: v.flag("displays.frames_per_setup") },
            rules: RuleSet::new(rules, defaults),
            hotkeys,
            stages: StagesConfig {
                names,
                restore_after_restart: v.flag("stages.restore_after_restart"),
                new_apps_join_current: v.flag("stages.new_apps_join_current"),
                restore_after_relaunch: v.flag("stages.restore_after_relaunch"),
                dock_click_cycles: v.flag("stages.dock_click_cycles"),
                restore_apple_stages: v.flag("stages.restore_apple_stages"),
            },
            restore: RestoreConfig { saved_size: v.flag("restore.saved_size") },
            sugar: SugarConfig {
                shift_brings_here: v.flag("sugar.shift_brings_here"),
                launch_window_ms: v.uint("sugar.launch_window_ms"),
                activation_window_ms: v.uint("sugar.activation_window_ms"),
            },
            log: log_config(&v),
        };
        Ok(Parsed { config, warnings })
    }

    /// Strip options for the model; `capacity` is computed by the platform from the screen.
    pub fn strip_options(&self, capacity: usize) -> StripOptions {
        StripOptions { order: self.strip.order, active: self.strip.active, capacity }
    }

    /// How the strip draws and moves: [`Config::style`], with dragging a card to another slot
    /// off while the strip follows the Dock (`order = "dock"`: the Dock decides the order; a
    /// card dragged within the strip springs back, and dropping it on a card or out of the
    /// strip still works).
    pub fn strip_style(&self) -> StripStyle {
        StripStyle { reorder: self.style.reorder && self.strip.order != StripOrder::Dock, ..self.style.clone() }
    }

    /// Model options from this config plus Apple's settings and the strip capacity.
    pub fn model_options(&self, settings: NativeSettings, capacity: usize) -> ModelOptions {
        ModelOptions {
            settings,
            strip: self.strip_options(capacity),
            dock_ignore: self.strip.dock_ignore.clone(),
            named_stages: self.stages.names.clone(),
            fit: crate::engine::stage_area::FitOptions::default(),
            engine: crate::engine::recovery::EngineKind::default(),
            park: crate::engine::corner::park::ParkRequest { inside: self.windows.park_inside, drop: self.windows.park_drop },
            main_only: self.displays.main_only,
            keep_app_frames: !self.restore.saved_size,
            relaunch_fresh: !self.stages.restore_after_relaunch,
            minimize_alone: !self.windows.minimize_keeps_group,
        }
    }
}

/// The environment variable that moves every file of the app (config, state, ctl socket,
/// log) into one directory, so test runs never touch the real ones.
pub const HOME_ENV: &str = "STAGE_MANAGER_HOME";

/// `$STAGE_MANAGER_HOME` when set (and not empty), else `~/.config/stage-manager`.
pub fn config_dir() -> Option<PathBuf> {
    #[cfg(test)]
    if let Some(dir) = test_home::get() {
        return Some(dir);
    }
    if let Some(dir) = std::env::var_os(HOME_ENV).filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("stage-manager"))
}

/// Test only: a home of this thread's own ([`config_dir`] answers it while set), so a test
/// that builds the real controller writes its `state.json` and parked file in a scratch
/// folder, never in the real one and never through the process's environment (tests run
/// side by side).
#[cfg(test)]
pub(crate) mod test_home {
    use std::cell::RefCell;
    use std::path::PathBuf;

    thread_local! {
        static HOME: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    }

    /// This thread's home from now on (`None`: the environment's again).
    pub fn set(dir: Option<PathBuf>) {
        HOME.with(|h| *h.borrow_mut() = dir);
    }

    /// This thread's home, when a test set one.
    pub fn get() -> Option<PathBuf> {
        HOME.with(|h| h.borrow().clone())
    }
}

/// `config.toml` in [`config_dir`].
pub fn default_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("config.toml"))
}

/// What [`load_or_create`] did to the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileAction {
    /// Read it as it was.
    Read,
    /// It was missing: wrote the commented default file.
    Created,
    /// It was an unedited default file of an earlier version: replaced it with today's.
    Upgraded,
}

/// Result of [`load_or_create`].
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    /// The config.
    pub config: Config,
    /// Warnings from parsing.
    pub warnings: Vec<String>,
    /// What happened to the file.
    pub action: FileAction,
}

/// True when `text` is a default file some earlier version wrote, never edited.
pub fn is_legacy_default(text: &str) -> bool {
    schema::LEGACY_DEFAULTS.contains(&text)
}

/// Loads `path`. A missing file is written with [`default_file`] first (and its directory);
/// a file byte-identical to an earlier version's default is replaced with it. Any other
/// file is left alone.
pub fn load_or_create(path: &Path) -> Result<Loaded, ConfigError> {
    let (text, action) = read_or_create(path)?;
    let Parsed { config, warnings } = Config::parse(&text)?;
    Ok(Loaded { config, warnings, action })
}

/// [`load_or_create`]'s file handling: the text to parse and what was done to the file.
fn read_or_create(path: &Path) -> Result<(String, FileAction), ConfigError> {
    let mut action = FileAction::Read;
    let write = |path: &Path| {
        std::fs::write(path, default_file()).map_err(|e| ConfigError(format!("cannot write {}: {e}", path.display())))
    };
    if !path.exists() {
        if let Some(dir) = path.parent() {
            crate::private_files::ensure_dir(dir)
                .map_err(|e| ConfigError(format!("cannot create {}: {e}", dir.display())))?;
        }
        write(path)?;
        action = FileAction::Created;
    } else if std::fs::read_to_string(path).is_ok_and(|t| is_legacy_default(&t)) {
        write(path)?;
        action = FileAction::Upgraded;
    }
    let text = std::fs::read_to_string(path).map_err(|e| ConfigError(format!("cannot read {}: {e}", path.display())))?;
    Ok((text, action))
}

/// The config in force plus where it came from. A failed reload keeps the previous config;
/// a file that fails at launch, the last good copy ([`last_good`]), kept after every load.
#[derive(Debug, Clone)]
pub struct ConfigStore {
    path: PathBuf,
    config: Config,
    fallback: Option<last_good::Source>,
}

impl ConfigStore {
    /// Opens `path`, creating (or upgrading an unedited) default file. A bad file yields its
    /// last good copy, else the built-in defaults with update checks off
    /// ([`last_good::fallback`], [`Self::fallback`]), plus the error. Warnings and what
    /// happened to the file come back for logging.
    pub fn open(path: PathBuf) -> (Self, Result<(Vec<String>, FileAction), ConfigError>) {
        let loaded = read_or_create(&path).and_then(|(text, action)| Ok((Config::parse(&text)?, text, action)));
        match loaded {
            Ok((Parsed { config, warnings }, text, action)) => {
                last_good::keep(&path, &text);
                (Self { path, config, fallback: None }, Ok((warnings, action)))
            }
            Err(e) => {
                let (config, source) = last_good::fallback(&path);
                (Self { path, config, fallback: Some(source) }, Err(e))
            }
        }
    }

    /// Re-reads the file. On error the previous config stays in force and the error returns.
    pub fn reload(&mut self) -> Result<Vec<String>, ConfigError> {
        let text = std::fs::read_to_string(&self.path)
            .map_err(|e| ConfigError(format!("cannot read {}: {e}", self.path.display())))?;
        let Parsed { config, warnings } = Config::parse(&text)?;
        last_good::keep(&self.path, &text);
        self.config = config;
        self.fallback = None;
        Ok(warnings)
    }

    /// What runs in place of a file that failed at launch, until a load succeeds.
    pub fn fallback(&self) -> Option<last_good::Source> {
        self.fallback
    }

    /// The config in force.
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// The file path.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// `stage-manager config ...`: `check [file]` (or `--check`: errors and warnings with their
/// line numbers, and a note for each bundle ID no app on this Mac has, [`app_check`]),
/// `--print-defaults`, `--explain <section.key>`, `--reference` (the table in
/// `docs/CONFIG.md`). Returns the exit code and output.
pub fn command(args: &[String]) -> (i32, String) {
    command_with(args, &app_on_this_mac)
}

/// Launch Services' answer for `config check`'s notes.
#[cfg(target_os = "macos")]
fn app_on_this_mac(bundle_id: &str) -> bool {
    crate::platform::apps::app_exists(bundle_id)
}

/// No Launch Services (not macOS): every app counts as there and nothing is noted.
#[cfg(not(target_os = "macos"))]
fn app_on_this_mac(_: &str) -> bool {
    true
}

/// [`command`] with the lookup of `config check`'s notes passed in (a fake in tests).
fn command_with(args: &[String], installed: app_check::Installed) -> (i32, String) {
    match args.first().map(String::as_str) {
        Some("--print-defaults") => (0, default_file()),
        Some("--reference") => (0, schema::markdown_reference()),
        Some("--explain") => match args.get(1) {
            Some(key) => match schema::explain(key) {
                Some(text) => (0, text),
                None => {
                    let close: Vec<String> = KEYS
                        .iter()
                        .map(|d| d.path())
                        .filter(|p| p.contains(key.as_str()) || key.contains(p.split('.').next_back().unwrap_or("")))
                        .collect();
                    let hint = if close.is_empty() { String::new() } else { format!(" (did you mean {}?)", close.join(", ")) };
                    (1, format!("unknown key {key:?}{hint}; keys are section.key, for example windows.fit\nEvery key: {}\n", schema::REFERENCE_URL))
                }
            },
            None => (2, "usage: stage-manager config --explain <section.key>\n".into()),
        },
        Some("check" | "--check") => {
            let path = args.get(1).map(PathBuf::from).or_else(default_path);
            let Some(path) = path else { return (2, "no config path\n".into()) };
            let checked = std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|t| Config::parse(&t).map(|p| (t, p)).map_err(|e| e.0));
            match checked {
                Ok((text, p)) => {
                    let mut out = format!("{}: ok\n", path.display());
                    for w in p.warnings {
                        out.push_str(&format!("warning: {w}\n"));
                    }
                    for n in app_check::notes(&text, &p.config, installed) {
                        out.push_str(&format!("note: {n}\n"));
                    }
                    (0, out)
                }
                Err(e) => (1, format!("{e}\n")),
            }
        }
        _ => (
            2,
            "usage: stage-manager config check [file] | --print-defaults | --explain <section.key> | --reference\n".into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduce_motion_follows_macos_unless_set() {
        assert!(ReduceMotion::System.applies(true) && !ReduceMotion::System.applies(false));
        assert!(ReduceMotion::On.applies(false) && ReduceMotion::On.applies(true));
        assert!(!ReduceMotion::Off.applies(true) && !ReduceMotion::Off.applies(false));
        let a = AnimationStyle { reduce_motion: ReduceMotion::Off, ..Config::default().style.animation };
        assert!(!a.reduces_motion(true), "off keeps the full motion whatever macOS says");
    }
    use crate::engine::rules::AppMatch;

    fn parse(text: &str) -> Parsed {
        Config::parse(text).expect("parses")
    }

    #[test]
    fn the_default_file_parses_to_the_defaults_without_warnings() {
        let p = parse(&default_file());
        assert_eq!(p.config, Config::default());
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    }

    #[test]
    fn every_key_uncommented_with_its_default_parses_to_the_defaults() {
        let uncommented: String = default_file()
            .lines()
            .map(|l| match l.strip_prefix("# ") {
                Some(rest) if KEYS.iter().any(|d| rest == format!("{} = {}", d.key, d.default)) => rest,
                _ => l,
            })
            .collect::<Vec<_>>()
            .join("\n");
        let p = parse(&uncommented);
        assert_eq!(p.config, Config::default());
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    }

    #[test]
    fn the_corner_patch_reach_is_an_inactive_shadow_unless_set() {
        use crate::engine::corner::corner_patch::{DEFAULT_REACH, Reach};
        assert_eq!(Config::default().windows.corner_patch_reach, Auto::Auto);
        assert_eq!(Config::default().windows.patch_reach(), DEFAULT_REACH, "not set: per side");
        assert_eq!(parse("[windows]\ncorner_patch_reach = \"auto\"\n").config.windows.patch_reach(), DEFAULT_REACH);
        let set = parse("[windows]\ncorner_patch_reach = 60\n");
        assert!(set.warnings.is_empty(), "{:?}", set.warnings);
        assert_eq!(set.config.windows.patch_reach(), Reach::even(60.0), "set: one number, every side");
        assert_eq!(parse("[windows]\ncorner_patch_reach = 0.0\n").config.windows.patch_reach(), Reach::even(0.0));
        let far = parse("[windows]\ncorner_patch_reach = 900\n");
        assert_eq!(far.config.windows.patch_reach(), Reach::even(400.0));
        assert!(!far.warnings.is_empty());
    }

    #[test]
    fn restore_after_restart_can_be_turned_off() {
        let p = parse("[stages]\nrestore_after_restart = false\n");
        assert!(!p.config.stages.restore_after_restart && p.warnings.is_empty(), "{:?}", p.warnings);
        assert!(parse("[stages]\nnames = [\"Mail\"]\n").config.stages.restore_after_restart);
    }

    #[test]
    fn restore_after_relaunch_is_on_by_default_apart_from_restore_after_restart() {
        // The owner's word, 12-07: it fills a gap Apple left, so it ships on.
        let d = Config::default();
        assert!(d.stages.restore_after_relaunch && !d.model_options(NativeSettings::default(), 5).relaunch_fresh);
        let p = parse("[stages]\nrestore_after_relaunch = false\n");
        assert!(!p.config.stages.restore_after_relaunch && p.warnings.is_empty(), "{:?}", p.warnings);
        assert!(p.config.model_options(NativeSettings::default(), 5).relaunch_fresh, "off: a stage of its own (Apple's)");
        // Each key alone: one off leaves the other on.
        assert!(p.config.stages.restore_after_restart);
        assert!(parse("[stages]\nrestore_after_restart = false\n").config.stages.restore_after_relaunch);
    }

    #[test]
    fn dock_click_cycles_is_on_by_default_and_can_be_turned_off() {
        // It fills a gap Apple left (a Dock click on the app in front does nothing), so it
        // ships on; off is Apple's.
        assert!(Config::default().stages.dock_click_cycles);
        let p = parse("[stages]\ndock_click_cycles = false\n");
        assert!(!p.config.stages.dock_click_cycles && p.warnings.is_empty(), "{:?}", p.warnings);
        assert!(p.config.stages.restore_after_relaunch, "one key alone");
    }

    #[test]
    fn restore_saved_size_is_on_by_default_and_can_be_turned_off() {
        let c = Config::default();
        assert!(c.restore.saved_size && !c.model_options(NativeSettings::default(), 5).keep_app_frames);
        let p = parse("[restore]\nsaved_size = false\n");
        assert!(!p.config.restore.saved_size && p.warnings.is_empty(), "{:?}", p.warnings);
        assert!(p.config.model_options(NativeSettings::default(), 5).keep_app_frames, "the frames apps give, as Apple's");
    }

    #[test]
    fn restore_apple_stages_is_on_by_default_and_can_be_turned_off() {
        assert!(Config::default().stages.restore_apple_stages, "functionality Apple's never built ships on");
        let p = parse("[stages]\nrestore_apple_stages = false\n");
        assert!(!p.config.stages.restore_apple_stages && p.warnings.is_empty(), "{:?}", p.warnings);
    }

    #[test]
    fn new_apps_join_current_is_off_by_default_and_can_be_turned_on() {
        assert!(!Config::default().stages.new_apps_join_current, "Apple's: a newly opened app gets a stage of its own");
        let p = parse("[stages]\nnew_apps_join_current = true\n");
        assert!(p.config.stages.new_apps_join_current && p.warnings.is_empty(), "{:?}", p.warnings);
        assert!(Config::parse("[stages]\nnew_apps_join_current = \"yes\"").is_err(), "a switch: true or false");
    }

    #[test]
    fn the_rule_examples_parse_when_uncommented() {
        let uncommented: String = default_file()
            .lines()
            .skip_while(|l| !l.starts_with("# Rules for new windows"))
            .map(|l| match l.strip_prefix("# ") {
                Some(rest) if rest.starts_with("[[rule]]") || rest.contains(" = ") => rest,
                _ => l,
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(parse(&uncommented).config.rules.rules.len(), 2);
    }

    #[test]
    fn the_defaults_are_apples() {
        let c = Config::default();
        assert_eq!(
            c.app,
            AppConfig {
                launch_at_login: true,
                login_start: LoginStart::LoginItem,
                reopen_with_apps: true,
                show_menu_bar_icon: true,
                check_for_updates: true,
                install_updates: false
            },
            "the menu bar icon and launch at login are on (the owner's word, 10-13; Apple's Stage Manager has neither)"
        );
        assert_eq!(c.windows.fit, FitMode::Off, "windows keep their exact frames");
        assert!(!c.style.reveal.edge_tab && !c.style.reveal.launch_reveal);
        assert!(!c.style.show_numbers && !c.style.show_names);
        assert!(!c.hotkeys.enabled && c.hotkeys.bindings().is_empty(), "no global hotkeys");
        assert!(!c.style.scale_to_display && c.style.scale == 1.0);
        assert!(c.sugar.shift_brings_here, "invisible until Shift is held");
        assert!(c.windows.minimize_to_strip);
        assert_eq!(
            c.windows.mission_control,
            crate::engine::mission_control::Mode::Shown,
            "under the Spaces engine Mission Control shows every stage's windows, as Apple's; nothing moves before it shows"
        );
        assert_eq!(c.style.level, StripLevel::BelowWindows, "a window moved over the strip covers it");
        assert_eq!(c.style.card_layout, CardArrangement::Apple, "spread as Apple's, a window behind readable");
        for (text, layout) in [("apple", CardArrangement::Apple), ("spread_covered", CardArrangement::SpreadCovered), ("stacked", CardArrangement::Stacked)] {
            let p = parse(&format!("[strip]\ncard_layout = \"{text}\"\n"));
            assert_eq!(p.config.style.card_layout, layout);
        }
        assert!(Config::parse("[strip]\ncard_layout = \"real\"\n").is_err(), "only the three");
        assert!(c.style.reorder, "invisible until a card is dragged");
        assert!(c.style.merge_on_drop, "invisible until a card is dropped on a card (the owner's word, 10-12)");
        assert_eq!(c.style.drag.merge_zone, 0.5);
        assert!(!c.strip.hide_while_desktop_shown, "the strip stays shown while the desktop is revealed");
        assert!(c.stages.restore_after_restart, "stages come back after a restart (the owner's word, 10-13)");
        let a = &c.style.animation;
        assert!(a.enabled && a.speed == 1.0 && a.speed() == 1.0, "every animation at Apple's speed");
        assert_eq!((a.spring_stiffness, a.spring_damping, a.spring_mass), (289.0, 34.0, 1.0), "Apple's windows growing out of a card, measured 11-09 with the path");
        assert_eq!((a.shrink_stiffness, a.shrink_damping, a.shrink_mass), (289.0, 34.0, 1.0), "Apple's windows shrinking into a card: the same spring");
        let m = &c.style.motion;
        assert_eq!((m.spring_stiffness, m.spring_damping, m.spring_mass), (289.0, 34.0, 1.0), "Apple's card glide");
        assert_eq!((m.slide_stiffness, m.slide_damping, m.slide_mass), (282.0, 33.6, 1.0), "Apple's slide");
        let k = &c.style.cards;
        assert_eq!((k.hover_scale, k.hover_ms, k.press_scale, k.press_ms), (1.11, 400, 0.987, 100), "Apple's hover (measured 11-09) and press");
        let d = &c.style.drag;
        assert_eq!((d.appear_ms, d.window_grab_x, d.window_grab_y), (100, 96.0, 100.0), "Apple's card dragged out, measured 11-09");
        let r = &c.style.reveal;
        assert_eq!((r.delay_ms, r.poll_ms), (130, 30), "Apple's edge reveal, measured 11-09");
        assert!(r.flat, "a strip brought back at the edge shows its cards flat, as Apple's (recorded 11-16)");
        assert_eq!(c.strip.capacity.for_height(1130.0, 1.0), 5, "the owner's laptop");
        assert_eq!(c.strip.capacity.for_height(1410.0, 1.0), 6, "5K");
    }

    #[test]
    fn the_log_section_keeps_main_events_without_titles_by_default_and_parses() {
        let c = Config::default().log;
        assert_eq!(c, LogConfig { level: LogLevel::Info, days: 14, max_mb_per_day: 100, max_mb_total: 500, titles: false });
        assert_eq!(c.level.directives(), "info");
        let p = parse("[log]\nlevel = \"debug\"\ndays = 3\nmax_mb_per_day = 5\nmax_mb_total = 0\ntitles = true\n");
        assert_eq!(p.config.log, LogConfig { level: LogLevel::Debug, days: 3, max_mb_per_day: 5, max_mb_total: 1, titles: true });
        assert_eq!(p.config.log.level.directives(), "info,stage_manager=debug,mac_app_updater=debug");
        assert_eq!(p.warnings.len(), 1, "max_mb_total clamped: {:?}", p.warnings);
        assert!(Config::parse("[log]\nlevel = \"loud\"\n").is_err());
    }

    #[test]
    fn animation_speed_scales_or_stops_everything() {
        let speed = |text: &str| parse(text).config.style.animation;
        let a = speed("[animation]\nspeed = 2\n");
        assert_eq!((a.speed(), a.seconds(210)), (2.0, 0.105));
        let a = speed("[animation]\nspeed = 0.5\n");
        assert_eq!((a.speed(), a.seconds(100)), (0.5, 0.2));
        let a = speed("[animation]\nspeed = 0\n");
        assert!(!a.animates() && a.seconds(210) == 0.0, "0 is no animation");
        let p = parse("[animation]\nspeed = 0.1\n");
        assert_eq!(p.config.style.animation.speed(), MIN_SPEED, "the slowest other than none");
        assert_eq!(p.warnings.len(), 1, "raised with a warning: {:?}", p.warnings);
        assert!(p.warnings[0].contains("animation.speed = 0.1") && p.warnings[0].contains("using 0.25"), "{:?}", p.warnings);
        assert!(parse("[animation]\nspeed = 0.25\n").warnings.is_empty(), "the slowest itself is fine");
        assert!(parse("[animation]\nspeed = 0\n").warnings.is_empty(), "0 (none) is fine");
        let p = parse("[animation]\nspeed = 9\n");
        assert_eq!(p.config.style.animation.speed(), 4.0);
        assert_eq!(p.warnings.len(), 1, "clamped with a warning: {:?}", p.warnings);
        let a = speed("[animation]\nenabled = false\nspeed = 2\n");
        assert!(!a.animates(), "enabled = false wins");
    }

    /// Every animation's timing ([`schema`] keys of the guide's "Animations" table).
    const ANIMATION_KEYS: &[&str] = &[
        "animation.enabled",
        "animation.speed",
        "animation.spring_stiffness",
        "animation.spring_damping",
        "animation.spring_mass",
        "animation.shrink_stiffness",
        "animation.shrink_damping",
        "animation.shrink_mass",
        "animation.unpark_at",
        "motion.spring_stiffness",
        "motion.spring_damping",
        "motion.spring_mass",
        "motion.slide_stiffness",
        "motion.slide_damping",
        "motion.slide_mass",
        "motion.slide_distance",
        "cards.hover_ms",
        "cards.hover_scale",
        "cards.press_ms",
        "cards.press_scale",
        "cards.fade_ms",
        "drag.merge_ms",
        "drag.appear_ms",
    ];

    #[test]
    fn every_animation_key_reaches_the_strip_live() {
        // A reload hands the strip a new style whenever it differs (the controller's
        // `reload_config`), and every motion reads it at its start: each key must be part of
        // the style.
        let base = Config::default().style;
        for path in ANIMATION_KEYS {
            let d = schema::find(path).unwrap_or_else(|| panic!("{path} is a key"));
            let other = match d.kind {
                Kind::Bool => (d.default != "true").to_string(),
                Kind::Float { min, max } => format!("{:?}", if d.default.parse::<f64>().ok() == Some(max) { min } else { max }),
                Kind::Int { min, max } => (if d.default.parse::<i64>().ok() == Some(max) { min } else { max }).to_string(),
                _ => panic!("{path}: not a timing"),
            };
            let text = format!("[{}]\n{} = {other}\n", d.section, d.key);
            assert_ne!(parse(&text).config.style, base, "{path} = {other} changes the strip's style");
        }
    }

    #[test]
    fn config_md_has_the_generated_reference() {
        let doc = include_str!("../docs/CONFIG.md");
        assert!(
            doc.contains(&schema::markdown_reference()),
            "docs/CONFIG.md's configuration reference is out of date: paste `stage-manager config --reference`"
        );
    }

    /// R8 L2: a `[[rule]]` table ends the section before it.
    #[test]
    fn line_numbers_never_point_into_a_later_rule() {
        let text = "[defaults]\nplacement = \"center\"\n\n[[rule]]\napp = \"x\"\naction = \"new\"\n";
        assert_eq!(locate(text, "defaults", "placement"), Some(2));
        assert_eq!(locate(text, "defaults", "action"), None, "the rule's action is not [defaults]'");
        let err = Config::parse("[[rule]]\napp = \"x\"\naction = \"new\"\n\n[defaults]\naction = 3\n").expect_err("bad");
        assert!(err.0.contains("line 6"), "{}", err.0);
    }

    #[test]
    fn empty_file_is_all_defaults() {
        assert_eq!(parse("").config, Config::default());
    }

    #[test]
    fn full_config() {
        let p = parse(
            r##"
[strip]
order = "fixed"
level = "above_windows"
reorder = false
merge_on_drop = false
show_active = true
show_numbers = true
hide_while_desktop_shown = true
thumbnail_interval_ms = 2000
capacity = 4

[cards]
tilt = 30
perspective = 900.5
shadow_color = "#11223380"

[windows]
fit = "narrow"
minimize_to_strip = false

[defaults]
action = "new"
placement = "cascade"

[[rule]]
app = "com.example.chat"
action = "stage:Chat"

[[rule]]
app = "*"
title = "(?i)picture in picture"
action = "float"
placement = "center"

[hotkeys]
enabled = true
switch = "cmd+alt+{n}"
toggle_strip = ""

[stages]
names = ["Work", "Chat", "work", " "]

[sugar]
shift_brings_here = false

[animation]
enabled = false
unpark_at = 0.9
activation_grows = false
reduce_motion = "on"
"##,
        );
        let c = p.config;
        assert_eq!(c.style.level, StripLevel::AboveWindows);
        assert!(!c.style.reorder && !c.style.merge_on_drop);
        assert!(!c.style.animation.enabled && c.style.animation.unpark_at == 0.9);
        assert!(!c.style.animation.activation_grows, "kept: false brings an activation's windows at once");
        assert!(Config::default().style.animation.activation_grows, "an activation grows from its card by default, as Apple's (8L)");
        assert_eq!(c.style.animation.reduce_motion, ReduceMotion::On);
        assert_eq!(Config::default().style.animation.reduce_motion, ReduceMotion::System, "macOS's Reduce Motion decides by default");
        assert_eq!(c.strip.order, StripOrder::InPlace, "\"fixed\" is the older name of \"in_place\"");
        assert_eq!(c.strip.active, ActiveCard::Card, "show_active = true is the older active = \"card\"");
        assert!(!p.warnings.iter().any(|w| w.contains("show_active") || w.contains("order")), "the older spellings read without a warning: {:?}", p.warnings);
        assert!(c.style.show_numbers && c.strip.hide_while_desktop_shown);
        assert_eq!(c.strip.thumbnail_interval_ms, 2000);
        assert_eq!(c.strip.capacity.for_height(1410.0, 1.0), 4);
        assert_eq!(c.style.cards.tilt, Auto::Value(30.0));
        assert_eq!(c.style.cards.perspective, Auto::Value(900.5));
        assert!((c.style.cards.shadow_color.a - 128.0 / 255.0).abs() < 1e-9);
        assert_eq!(c.windows.fit, FitMode::Narrow);
        assert!(!c.windows.minimize_to_strip);
        assert_eq!(c.rules.defaults, Decision { action: RuleAction::New, placement: Placement::Cascade, ..Decision::default() });
        assert_eq!(c.rules.rules.len(), 2);
        assert_eq!(c.rules.rules[1].app, AppMatch::Any);
        assert_eq!(c.rules.decide("com.example.chat", "x").action, RuleAction::Stage("Chat".into()));
        assert_eq!(c.rules.decide("com.example.video", "Picture in Picture").action, RuleAction::Float);
        assert!(c.hotkeys.enabled);
        assert!(c.hotkeys.switch.is_some_and(|s| s.mods.cmd && s.mods.alt && !s.mods.ctrl));
        assert_eq!(c.hotkeys.toggle_strip, None);
        assert_eq!(c.hotkeys.new_stage, HotkeyConfig::default().new_stage, "unset keeps default");
        assert_eq!(c.stages.names, ["Work", "Chat"]);
        assert!(!c.sugar.shift_brings_here);
        assert_eq!(p.warnings.len(), 2, "{:?}", p.warnings);
    }

    #[test]
    fn unknown_and_retired_keys_warn_and_do_not_fail() {
        let p = parse(
            r#"
[strip]
order = "native"
position = "left"

[stages]
fit_windows = true

[[rule]]
app = "com.example.a"
when = "always"

[gestures]
swipe = true
"#,
        );
        assert_eq!(p.config.strip, Config::default().strip);
        assert_eq!(p.config.windows, Config::default().windows);
        assert_eq!(p.warnings.len(), 4, "{:?}", p.warnings);
        assert!(p.warnings.iter().any(|w| w.contains("position")));
        assert!(p.warnings.iter().any(|w| w.contains("[gestures]")));
        assert!(p.warnings.iter().any(|w| w.contains("fit_windows") && w.contains("[windows] fit")));
    }

    /// `[windows] hide_parked_apps`, retired 11-09: set, a gentle notice; left off (the
    /// owner's file), not a word.
    #[test]
    fn a_retired_switch_left_off_loads_without_a_word() {
        let on = parse("[windows]\nhide_parked_apps = true\n");
        assert_eq!(on.warnings.len(), 1, "{:?}", on.warnings);
        assert!(on.warnings[0].starts_with("[windows] hide_parked_apps: no longer used"), "{:?}", on.warnings);
        let off = parse("[windows]\nhide_parked_apps = false\nfit = \"move\"\n");
        assert!(off.warnings.is_empty(), "{:?}", off.warnings);
        assert_eq!(off.config.windows.fit, FitMode::Move, "the rest still read");
    }

    #[test]
    fn a_key_of_a_feature_taken_out_loads_without_a_word() {
        for text in ["[stages]\nrestore_notice = true\n", "[stages]\nrestore_notice = false\nrestore_after_restart = false\n"] {
            let p = parse(text);
            assert!(p.warnings.is_empty(), "{text}: {:?}", p.warnings);
            assert_eq!(p.config.stages.names, Config::default().stages.names);
        }
        assert!(!parse("[stages]\nrestore_notice = false\nrestore_after_restart = false\n").config.stages.restore_after_restart, "the rest still read");
    }

    #[test]
    fn bad_values_are_errors() {
        for text in [
            "[strip]\norder = \"recent\"",
            "[strip]\nshow_numbers = \"yes\"",
            "[strip]\ncapacity = 2.5",
            "[cards]\ntilt = \"steep\"",
            "[cards]\nborder_color = \"white\"",
            "[windows]\nfit = \"tile\"",
            "[defaults]\naction = \"tile\"",
            "[defaults]\nplacement = \"grid\"",
            "[[rule]]\ntitle = \"x\"",
            "[[rule]]\napp = \"a\"\ntitle = \"(\"",
            "[hotkeys]\nswitch = \"ctrl+alt+s\"",
            "[hotkeys]\nnew_stage = \"ctrl+alt+{n}\"",
            "[hotkeys]\ntoggle_pin = \"p\"",
            "[sugar]\nshift_brings_here = \"yes\"",
            "[stages]\nnames = [1]",
            "strip = 5",
            "not toml at all [",
        ] {
            assert!(Config::parse(text).is_err(), "should fail: {text}");
        }
    }

    #[test]
    fn out_of_range_numbers_are_clamped_with_a_warning() {
        let p = parse("[strip]\nthumbnail_interval_ms = 70000\n[cards]\nhover_scale = 9.0");
        assert_eq!(p.config.strip.thumbnail_interval_ms, 60_000);
        assert_eq!(p.config.style.cards.hover_scale, 2.0);
        assert_eq!(p.warnings.len(), 2, "{:?}", p.warnings);
    }

    /// Cards at events by default (1.9): no thumbnail timer unless the key is set, and a value
    /// set keeps working as before (250 ms at least).
    #[test]
    fn thumbnails_have_no_timer_unless_one_is_set() {
        assert_eq!(Config::default().strip.thumbnail_interval_ms, 0);
        assert_eq!(parse("[strip]\nthumbnail_interval_ms = 1500").config.strip.thumbnail_interval_ms, 1500);
        assert_eq!(parse("[strip]\nthumbnail_interval_ms = 10").config.strip.thumbnail_interval_ms, 250);
        assert_eq!(parse("[strip]\nthumbnail_interval_ms = 0").config.strip.thumbnail_interval_ms, 0);
    }

    #[test]
    fn the_cards_let_the_wallpaper_through_by_default_as_apples_do() {
        let glass = |c: &CardStyle| (c.window_opacity, c.backdrop_saturation, c.backdrop_brightness);
        assert_eq!(glass(&Config::default().style.cards), (0.78, 0.95, 0.78));
        let p = parse("[cards]\nwindow_opacity = 1.0\nbackdrop_saturation = 0\nbackdrop_brightness = 1.25");
        assert_eq!(glass(&p.config.style.cards), (1.0, 0.0, 1.25), "opaque cards: the old look");
        let p = parse("[cards]\nwindow_opacity = 1.5\nbackdrop_saturation = -1");
        assert_eq!(glass(&p.config.style.cards), (1.0, 0.0, 0.78), "clamped");
        assert_eq!(p.warnings.len(), 2, "{:?}", p.warnings);
    }

    #[test]
    fn the_hovered_card_turns_solid_by_default_as_apples_does() {
        assert_eq!(Config::default().style.cards.hover_window_opacity, 1.0);
        let p = parse("[cards]\nwindow_opacity = 0.6\nhover_window_opacity = 0.6");
        let c = &p.config.style.cards;
        assert_eq!((c.window_opacity, c.hover_window_opacity), (0.6, 0.6), "the fade off");
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    }

    #[test]
    fn hotkey_conflicts_warn_only_when_enabled() {
        assert_eq!(parse("[hotkeys]\ntoggle_pin = \"ctrl+alt+n\"").warnings.len(), 0);
        let p = parse("[hotkeys]\nenabled = true\ntoggle_pin = \"ctrl+alt+n\"");
        assert_eq!(p.warnings.len(), 1, "{:?}", p.warnings);
    }

    #[test]
    fn capacity_counts_from_the_height() {
        let c = Config::default().strip.capacity;
        assert_eq!(c.for_height(875.0, 1.0), 3, "small screens keep three");
        assert_eq!(c.for_height(2500.0, 1.0), 9);
        assert_eq!(c.for_height(f64::NAN, 1.0), 3);
        assert_eq!(c.for_height(1130.0, 0.5), 9, "smaller cards fit more");
    }

    #[test]
    fn model_options_carry_config_and_settings() {
        let p = parse("[strip]\norder = \"fixed\"\n[stages]\nnames = [\"Work\"]");
        let o = p.config.model_options(NativeSettings::default(), 5);
        assert_eq!(o.strip, StripOptions { order: StripOrder::InPlace, active: ActiveCard::Close, capacity: 5 });
        assert_eq!(o.named_stages, ["Work"]);
    }

    #[test]
    fn following_the_dock_a_card_never_drags_to_another_slot_but_still_merges() {
        let style = |t: &str| parse(t).config.strip_style();
        assert!(style("").reorder && style("[strip]\norder = \"in_place\"").reorder, "dragging reorders elsewhere");
        let dock = style("[strip]\norder = \"dock\"");
        assert!(!dock.reorder, "the Dock decides: a card dragged within the strip springs back");
        assert!(dock.merge_on_drop, "dropping a card on a card still merges");
        assert!(!style("[strip]\nreorder = false").reorder);
    }

    #[test]
    fn following_the_dock_the_finder_is_left_out_of_a_stages_place_by_default() {
        let read = |t: &str| parse(t).config.strip.dock_ignore;
        assert_eq!(Config::default().strip.dock_ignore, ["com.apple.finder"]);
        assert_eq!(read("[strip]\ndock_ignore = []"), Vec::<String>::new(), "an empty list: every app counts");
        let p = parse("[strip]\ndock_ignore = [\" com.example.files \", \"\", \"com.example.files\", \"COM.Example.Files\", \"com.apple.finder\"]");
        assert_eq!(p.config.strip.dock_ignore, ["com.example.files", "com.apple.finder"], "trimmed, no empties, no repeats in any case");
        assert_eq!(p.warnings.len(), 1, "the empty id warns: {:?}", p.warnings);
        assert_eq!(read("[strip]\ndock_ignore = [\"Com.Example.Files\", \"com.example.files\"]"), ["Com.Example.Files"], "the first spelling, as written");
        assert_eq!(p.config.model_options(NativeSettings::default(), 5).dock_ignore, p.config.strip.dock_ignore);
        assert!(Config::parse("[strip]\ndock_ignore = \"com.apple.finder\"").is_err(), "a list");
        assert!(Config::parse("[strip]\ndock_ignore = [1]").is_err(), "of bundle ids");
    }

    #[test]
    fn keep_stages_in_place_and_the_active_stage_modes() {
        let c = Config::default().strip;
        assert_eq!((c.order, c.active), (StripOrder::Native, ActiveCard::Close), "Apple's swap by default");
        let read = |t: &str| parse(t).config.strip;
        assert_eq!(read("[strip]\norder = \"in_place\"").order, StripOrder::InPlace);
        assert_eq!(read("[strip]\norder = \"fixed\"").order, StripOrder::InPlace, "the older name");
        assert_eq!(read("[strip]\norder = \"dock\"").order, StripOrder::Dock);
        for order in [StripOrder::Native, StripOrder::InPlace, StripOrder::Dock] {
            assert_eq!(read(&format!("[strip]\norder = \"{}\"", order.name())).order, order, "its name reads back");
        }
        for (text, want) in [("close", ActiveCard::Close), ("gap", ActiveCard::Gap), ("card", ActiveCard::Card)] {
            assert_eq!(read(&format!("[strip]\nactive = \"{text}\"")).active, want);
        }
        let legacy = parse("[strip]\nshow_active = true");
        assert_eq!(legacy.config.strip.active, ActiveCard::Card, "show_active = true reads as \"card\"");
        assert!(legacy.warnings.is_empty(), "with no warning: {:?}", legacy.warnings);
        assert_eq!(read("[strip]\nshow_active = false").active, ActiveCard::Close);
        assert_eq!(read("[strip]\nshow_active = true\nactive = \"gap\"").active, ActiveCard::Gap, "active itself wins");
        assert_eq!(read("[strip]\nactive = \"close\"\nshow_active = true").active, ActiveCard::Close);
        assert!(Config::parse("[strip]\nshow_active = 1").is_err(), "still a switch");
        assert!(Config::parse("[strip]\nactive = \"hidden\"").is_err());
    }

    #[test]
    fn first_run_writes_the_commented_file_and_old_defaults_are_upgraded() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("nested").join("config.toml");
        let l = load_or_create(&path).expect("loads");
        assert_eq!(l.action, FileAction::Created);
        assert_eq!(std::fs::read_to_string(&path).expect("written"), default_file());
        assert_eq!(l.config, Config::default());
        assert_eq!(load_or_create(&path).expect("loads").action, FileAction::Read);

        for old in schema::LEGACY_DEFAULTS {
            std::fs::write(&path, old).expect("write");
            let l = load_or_create(&path).expect("loads");
            assert_eq!(l.action, FileAction::Upgraded);
            assert_eq!(std::fs::read_to_string(&path).expect("read"), default_file());
            assert_eq!(l.config, Config::default());
        }
        // An edited file is left alone, even one that differs by a byte.
        let edited = format!("{} ", schema::LEGACY_DEFAULTS[2]);
        std::fs::write(&path, &edited).expect("write");
        let l = load_or_create(&path).expect("loads");
        assert_eq!(l.action, FileAction::Read);
        assert_eq!(std::fs::read_to_string(&path).expect("read"), edited);
        assert!(l.config.style.show_numbers, "its old values stay");
    }

    #[test]
    fn a_bad_reload_keeps_the_previous_config() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[strip]\norder = \"fixed\"").expect("write");
        let (mut store, first) = ConfigStore::open(path.clone());
        assert_eq!(first, Ok((vec![], FileAction::Read)));
        assert_eq!(store.config().strip.order, StripOrder::InPlace);
        std::fs::write(&path, "[strip]\norder = \"sideways\"").expect("write");
        let e = store.reload().expect_err("bad file");
        assert!(e.to_string().contains("sideways"));
        assert_eq!(store.config().strip.order, StripOrder::InPlace);
        std::fs::write(&path, "[strip]\norder = \"native\"\nbogus = 1").expect("write");
        assert_eq!(store.reload().expect("good").len(), 1);
        assert_eq!(store.config().strip.order, StripOrder::Native);
        assert_eq!(store.path(), path.as_path());
    }

    /// Review C1: a file that fails at launch keeps the settings it last loaded with (update
    /// checks and the menu bar icon off stay off), as a failed reload does.
    #[test]
    fn a_bad_file_at_launch_keeps_the_last_good_config() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[app]\ncheck_for_updates = false\nshow_menu_bar_icon = false\n").expect("write");
        let (store, result) = ConfigStore::open(path.clone());
        assert!(result.is_ok());
        let good = store.config().clone();
        assert!(!good.app.check_for_updates && !good.app.show_menu_bar_icon);
        std::fs::write(&path, "[[rule]]\napp = 3").expect("write");
        let (store, result) = ConfigStore::open(path.clone());
        assert!(result.is_err());
        assert_eq!(store.config(), &good, "the last good config, not the defaults");
        assert_eq!(store.fallback(), Some(last_good::Source::LastGood));
        assert_eq!(last_good::read_in_force(&path), good, "the shell and the log read the same");
        // A reload keeps the copy fresh; a later bad launch gets the newer settings.
        let (mut store, _) = ConfigStore::open(path.clone());
        std::fs::write(&path, "[app]\ncheck_for_updates = false\n").expect("write");
        store.reload().expect("good");
        assert_eq!(store.fallback(), None);
        std::fs::write(&path, "[app\nbroken").expect("write");
        let (store, _) = ConfigStore::open(path.clone());
        assert!(!store.config().app.check_for_updates && store.config().app.show_menu_bar_icon);
        // With no copy that parses, the defaults with update checks off.
        std::fs::remove_file(last_good::path_for(&path)).expect("remove");
        let (store, result) = ConfigStore::open(path);
        assert!(result.is_err());
        assert_eq!(store.fallback(), Some(last_good::Source::SafeDefaults));
        assert!(!store.config().app.check_for_updates && !store.config().app.install_updates);
    }

    /// Review C1: `50.0` for a whole-number key is 50; `50.5` is still an error.
    #[test]
    fn whole_floats_are_accepted_for_whole_number_keys() {
        assert_eq!(parse("[log]\nmax_mb_per_day = 50.0").config.log.max_mb_per_day, 50);
        assert!(Config::parse("[log]\nmax_mb_per_day = 50.5").is_err());
    }

    #[test]
    fn the_config_command_prints_explains_and_checks() {
        let (code, out) = command(&["--print-defaults".into()]);
        assert_eq!((code, out), (0, default_file()));
        let (code, out) = command(&["--explain".into(), "cards.tilt".into()]);
        assert_eq!(code, 0);
        assert!(out.contains("auto"));
        let (code, out) = command(&["--explain".into(), "tilt".into()]);
        assert_eq!(code, 1);
        assert!(out.contains("cards.tilt"), "{out}");
        assert_eq!(command(&[]).0, 2);
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("c.toml");
        std::fs::write(&path, "[windows]\nfit = \"move\"\nx = 1").expect("write");
        let (code, out) = command(&["--check".into(), path.display().to_string()]);
        assert_eq!(code, 0);
        assert!(out.contains("warning"));
    }

    /// `config check` notes a rule's app no app on this Mac has, and still says ok (exit 0);
    /// an app's ID in other case, and `"*"`, get no note.
    #[test]
    fn config_check_notes_an_app_id_no_app_has() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("c.toml");
        let check = |text: &str| {
            std::fs::write(&path, text).expect("write");
            let here = |id: &str| id.eq_ignore_ascii_case("com.apple.TextEdit");
            command_with(&["check".into(), path.display().to_string()], &here)
        };
        let (code, out) = check("[[rule]]\napp = \"com.example.gone\"\naction = \"new\"\n");
        assert_eq!(code, 0);
        assert_eq!(
            out,
            format!("{}: ok\nnote: line 2: [[rule]] #1 app \"com.example.gone\": no app on this Mac has this ID\n", path.display())
        );
        let (code, out) = check("[[rule]]\napp = \"COM.Apple.TextEdit\"\naction = \"current\"\n\n[[rule]]\napp = \"*\"\naction = \"new\"\n");
        assert_eq!((code, out), (0, format!("{}: ok\n", path.display())));
        // After the warnings; an error still fails, with no notes.
        let (code, out) = check("[[rule]]\napp = \"com.example.gone\"\nbogus = 1\n");
        assert_eq!(code, 0);
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines.len() == 3 && lines[1].starts_with("warning: ") && lines[2].starts_with("note: "), "{out}");
        let (code, out) = check("[[rule]]\napp = \"com.example.gone\"\naction = \"sideways\"\n");
        assert!(code == 1 && !out.contains("note"), "{out}");
    }
}
