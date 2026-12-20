//! Test support: the Desktop switch keys, posted the way a person types them.
//!
//! macOS switches to the neighbouring Desktop on "Move left a space" / "Move right a space"
//! (Keyboard Shortcuts → Mission Control; symbolic hotkeys 79 and 81, Control-← and
//! Control-→ by default). The hands-free Spaces check (`ctl debug-space`, and the one-shot
//! `stage-manager debug-post-space` for moments when the app is not running) posts that key
//! at the HID event tap from the app, which has Accessibility. Public API only: the key is
//! read from the user's own `com.apple.symbolichotkeys` settings (so a remapped shortcut is
//! honoured) and posted with `CGEventPost`; nothing asks the window server for Spaces.
//!
//! The Mission Control check (`ctl debug-expose`) posts Mission Control's own shortcuts the
//! same way ("Mission Control", "Application windows", "Show Desktop": symbolic hotkeys 32,
//! 33 and 36, Control-↑, Control-↓ and F11 by default), and Escape to leave.

use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use objc2_core_foundation::{
    CFArray, CFBoolean, CFDictionary, CFNumber, CFPreferencesAppSynchronize, CFPreferencesCopyAppValue, CFRetained,
    CFString, CFType,
};
use objc2_core_graphics::{CGEvent, CGEventFlags, CGEventTapLocation};
use serde::Serialize;

/// Which neighbour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// The Desktop to the left ("Move left a space").
    Left,
    /// The Desktop to the right ("Move right a space").
    Right,
}

impl Direction {
    /// `left` or `right`.
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            _ => None,
        }
    }

    /// `left` or `right`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    /// The symbolic hotkey's id in `com.apple.symbolichotkeys`.
    pub fn hotkey_id(self) -> u32 {
        match self {
            Self::Left => 79,
            Self::Right => 81,
        }
    }

    /// The arrow's virtual key code (the default shortcut's key).
    fn default_keycode(self) -> u16 {
        match self {
            Self::Left => 123,
            Self::Right => 124,
        }
    }
}

/// One of Exposé's own shortcuts (Keyboard Shortcuts → Mission Control).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expose {
    /// "Mission Control" (every window of the Desktop; F3 or Control-↑).
    MissionControl,
    /// "Application windows" (App Exposé: the front app's windows; Control-↓).
    AppWindows,
    /// "Show Desktop" (windows pushed aside; F11).
    ShowDesktop,
}

impl Expose {
    /// `mission-control`, `app-windows` or `show-desktop`.
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "mission-control" => Some(Self::MissionControl),
            "app-windows" => Some(Self::AppWindows),
            "show-desktop" => Some(Self::ShowDesktop),
            _ => None,
        }
    }

    /// The word [`Expose::parse`] takes.
    pub fn name(self) -> &'static str {
        match self {
            Self::MissionControl => "mission-control",
            Self::AppWindows => "app-windows",
            Self::ShowDesktop => "show-desktop",
        }
    }

    /// The symbolic hotkey's id in `com.apple.symbolichotkeys`.
    pub fn hotkey_id(self) -> u32 {
        match self {
            Self::MissionControl => 32,
            Self::AppWindows => 33,
            Self::ShowDesktop => 36,
        }
    }

    /// The macOS default: key code and modifiers (Control-↑, Control-↓, F11; Fn as macOS
    /// stores it for arrow and function keys).
    fn default_key(self) -> (u16, u64) {
        match self {
            Self::MissionControl => (126, DEFAULT_MODIFIERS),
            Self::AppWindows => (125, DEFAULT_MODIFIERS),
            Self::ShowDesktop => (103, FN),
        }
    }
}

/// The Fn modifier bit (`CGEventFlags::MaskSecondaryFn`).
const FN: u64 = 0x80_0000;

/// The Escape key's virtual key code (leaves Mission Control and App Exposé).
pub const ESCAPE_KEY: u16 = 53;

/// Control plus Fn, as macOS stores the default shortcut's modifiers (arrow keys carry the
/// Fn flag).
pub const DEFAULT_MODIFIERS: u64 = 0x84_0000;

/// The Control modifier bit (the same in `NSEvent` and `CGEvent` flags).
const CONTROL: u64 = 0x4_0000;

/// The key code of the left Control key.
const CONTROL_KEY: u16 = 59;

/// A shortcut as the user's settings have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpaceKey {
    /// Virtual key code.
    pub keycode: u16,
    /// Modifier flags (`CGEventFlags` bits).
    pub modifiers: u64,
    /// Turned on in Keyboard Shortcuts (absent means on).
    pub enabled: bool,
    /// True when the settings named the key; false for the macOS default.
    pub from_settings: bool,
}

impl SpaceKey {
    /// From a hotkey entry's `enabled` and `value.parameters` (`[character, keycode,
    /// modifiers]`); anything missing or malformed is the macOS default.
    pub fn from_parameters(direction: Direction, enabled: Option<bool>, parameters: Option<&[i64]>) -> Self {
        Self::from_entry((direction.default_keycode(), DEFAULT_MODIFIERS), enabled, parameters)
    }

    /// Exposé's shortcut from a hotkey entry, as [`SpaceKey::from_parameters`].
    pub fn expose_from_parameters(which: Expose, enabled: Option<bool>, parameters: Option<&[i64]>) -> Self {
        Self::from_entry(which.default_key(), enabled, parameters)
    }

    /// Reads one of Exposé's shortcuts from `com.apple.symbolichotkeys`.
    pub fn read_expose(which: Expose) -> Self {
        let (enabled, parameters) = read_entry(which.hotkey_id());
        Self::expose_from_parameters(which, enabled, parameters.as_deref())
    }

    fn from_entry(default: (u16, u64), enabled: Option<bool>, parameters: Option<&[i64]>) -> Self {
        let named = parameters.and_then(|p| match p {
            [_, code, mods] if (0..=0xFFFF).contains(code) && *mods >= 0 => Some((*code as u16, *mods as u64)),
            _ => None,
        });
        Self {
            keycode: named.map_or(default.0, |n| n.0),
            modifiers: named.map_or(default.1, |n| n.1),
            enabled: enabled.unwrap_or(true),
            from_settings: named.is_some(),
        }
    }

    /// Reads the shortcut from `com.apple.symbolichotkeys`.
    pub fn read(direction: Direction) -> Self {
        let (enabled, parameters) = read_entry(direction.hotkey_id());
        Self::from_parameters(direction, enabled, parameters.as_deref())
    }

    /// Short description for replies and logs (`ctrl+fn+124`).
    pub fn describe(&self) -> String {
        let names = [(0x2_0000, "shift"), (CONTROL, "ctrl"), (0x8_0000, "alt"), (0x10_0000, "cmd"), (FN, "fn")];
        let mut parts: Vec<String> =
            names.iter().filter(|(bit, _)| self.modifiers & bit != 0).map(|(_, n)| n.to_string()).collect();
        parts.push(self.keycode.to_string());
        parts.join("+")
    }
}

/// `enabled` and `value.parameters` of one symbolic hotkey, as far as they are there.
fn read_entry(id: u32) -> (Option<bool>, Option<Vec<i64>>) {
    let domain = CFString::from_static_str("com.apple.symbolichotkeys");
    CFPreferencesAppSynchronize(&domain);
    let Some(all) = CFPreferencesCopyAppValue(&CFString::from_static_str("AppleSymbolicHotKeys"), &domain) else {
        return (None, None);
    };
    let Some(entry) = dictionary(&all).and_then(|d| d.get(&CFString::from_str(&id.to_string()))) else {
        return (None, None);
    };
    let Some(entry) = dictionary(&entry) else { return (None, None) };
    let enabled = entry.get(&CFString::from_static_str("enabled")).and_then(|v| boolean(&v));
    let parameters = entry
        .get(&CFString::from_static_str("value"))
        .and_then(|v| dictionary(&v))
        .and_then(|v| v.get(&CFString::from_static_str("parameters")))
        .and_then(|p| p.downcast::<CFArray>().ok())
        .map(|array| {
            // SAFETY: a plist array holds CF objects; each item is type-checked below.
            let array: CFRetained<CFArray<CFType>> = unsafe { CFRetained::cast_unchecked(array) };
            array.iter().filter_map(|n| n.downcast_ref::<CFNumber>().and_then(|n| n.as_i64())).collect()
        });
    (enabled, parameters)
}

fn dictionary(value: &CFType) -> Option<CFRetained<CFDictionary<CFString, CFType>>> {
    let dict = value.downcast_ref::<CFDictionary>()?;
    // SAFETY: `dict` is a live dictionary (retained for the result); a preferences
    // dictionary has string keys and CF object values, each type-checked where it is read.
    Some(unsafe { CFRetained::cast_unchecked(CFRetained::retain(NonNull::from(dict))) })
}

fn boolean(value: &CFType) -> Option<bool> {
    if let Some(b) = value.downcast_ref::<CFBoolean>() {
        return Some(b.as_bool());
    }
    value.downcast_ref::<CFNumber>().and_then(|n| n.as_i64()).map(|n| n != 0)
}

/// Posts one key event (`down` or up) with modifier `flags` at the HID tap.
pub(crate) fn post_key(keycode: u16, down: bool, flags: u64) -> Result<(), String> {
    let event = CGEvent::new_keyboard_event(None, keycode, down).ok_or("cannot create a key event")?;
    CGEvent::set_flags(Some(&event), CGEventFlags(flags));
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
    if keycode == COMMAND_KEY {
        POSTED_COMMAND.store(down, Ordering::Relaxed);
    }
    Ok(())
}

/// A ⌘ this process posted ([`post_key`]) is down.
static POSTED_COMMAND: AtomicBool = AtomicBool::new(false);

/// True from a ⌘ this process posted going down to its posted release: a posted key may not
/// show in the session's modifier state. Only test paths post ⌘.
pub(crate) fn posted_command_down() -> bool {
    POSTED_COMMAND.load(Ordering::Relaxed)
}

/// Posts the shortcut at the HID tap: Control down, the key down and up with the shortcut's
/// modifiers, Control up with no flags (so the session's modifier state is clean after).
/// `numpad` adds the numeric-pad flag a hardware arrow key carries.
pub fn post(key: &SpaceKey, numpad: bool) -> Result<(), String> {
    if !key.enabled {
        return Err(format!("the shortcut {} is turned off in Keyboard Shortcuts", key.describe()));
    }
    let flags = key.modifiers | if numpad { CGEventFlags::MaskNumericPad.0 } else { 0 };
    let pause = Duration::from_millis(30);
    let control = key.modifiers & CONTROL != 0;
    if control {
        post_key(CONTROL_KEY, true, CONTROL)?;
        std::thread::sleep(pause);
    }
    let result = post_key(key.keycode, true, flags).and_then(|_| {
        std::thread::sleep(pause);
        post_key(key.keycode, false, flags)
    });
    std::thread::sleep(pause);
    if control {
        post_key(CONTROL_KEY, false, 0)?;
    }
    result
}

/// The Command key's virtual key code and flag.
pub(crate) const COMMAND_KEY: u16 = 55;
pub(crate) const COMMAND: u64 = 0x10_0000;

/// Posts ⌘ and one key (⌘M): Command down, the key down and up with the Command flag,
/// Command up with no flags (the session's modifier state clean after).
pub fn post_with_command(keycode: u16) -> Result<(), String> {
    let pause = Duration::from_millis(30);
    post_key(COMMAND_KEY, true, COMMAND)?;
    std::thread::sleep(pause);
    let result = post_key(keycode, true, COMMAND).and_then(|_| {
        std::thread::sleep(pause);
        post_key(keycode, false, COMMAND)
    });
    std::thread::sleep(pause);
    post_key(COMMAND_KEY, false, 0)?;
    result
}

/// Posts one key with no modifiers (Escape, to leave Mission Control or App Exposé).
pub fn post_plain(keycode: u16) -> Result<(), String> {
    post_key(keycode, true, 0)?;
    std::thread::sleep(Duration::from_millis(30));
    post_key(keycode, false, 0)
}

/// The Return key's virtual key code.
pub const RETURN_KEY: u16 = 36;

/// Posts one key with no modifiers to process `pid` alone (`CGEventPostToPid`): the app's own
/// alert's Return or Escape (`ctl debug-alert`), which no other app can get.
pub fn post_plain_to(pid: i32, keycode: u16) -> Result<(), String> {
    for down in [true, false] {
        let event = CGEvent::new_keyboard_event(None, keycode, down).ok_or("cannot create a key event")?;
        CGEvent::set_flags(Some(&event), CGEventFlags(0));
        CGEvent::post_to_pid(pid, Some(&event));
        if down {
            std::thread::sleep(Duration::from_millis(30));
        }
    }
    Ok(())
}

/// The Space shown as the engine sees it (`ctl space`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SpaceView {
    /// The engine's synthetic id of the Space shown.
    pub space: u64,
    /// A full-screen app's Space shows.
    pub fullscreen: bool,
    /// A change waits for a full-screen animation to settle.
    pub settling: bool,
    /// Space changes handled since launch.
    pub changes: u64,
}

impl SpaceView {
    /// From a `ctl space` reply.
    pub fn from_json(v: &serde_json::Value) -> Option<Self> {
        if v["ok"] != true {
            return None;
        }
        Some(Self {
            space: v["space"].as_u64()?,
            fullscreen: v["fullscreen"].as_bool()?,
            settling: v["settling"].as_bool()?,
            changes: v["changes"].as_u64()?,
        })
    }

    /// True once the engine has handled a Space change since `before` and it has settled:
    /// a change was counted, or the Space or its full-screen state differ.
    pub fn moved_from(&self, before: &Self) -> bool {
        !self.settling
            && (self.changes > before.changes || self.space != before.space || self.fullscreen != before.fullscreen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_settings_mean_the_macos_default() {
        let k = SpaceKey::from_parameters(Direction::Right, None, None);
        assert_eq!(k, SpaceKey { keycode: 124, modifiers: DEFAULT_MODIFIERS, enabled: true, from_settings: false });
        assert_eq!(k.describe(), "ctrl+fn+124");
        let k = SpaceKey::from_parameters(Direction::Left, Some(true), None);
        assert_eq!((k.keycode, k.enabled), (123, true));
    }

    #[test]
    fn named_parameters_win() {
        // Option-Shift-L, say.
        let k = SpaceKey::from_parameters(Direction::Left, Some(true), Some(&[108, 37, 0xA_0000]));
        assert_eq!((k.keycode, k.modifiers, k.from_settings), (37, 0xA_0000, true));
        assert_eq!(k.describe(), "shift+alt+37");
    }

    #[test]
    fn malformed_parameters_fall_back() {
        for p in [&[1_i64, 2][..], &[65535, -1, 0x84_0000], &[65535, 124, -5], &[]] {
            let k = SpaceKey::from_parameters(Direction::Right, None, Some(p));
            assert_eq!((k.keycode, k.modifiers, k.from_settings), (124, DEFAULT_MODIFIERS, false), "{p:?}");
        }
    }

    #[test]
    fn a_turned_off_shortcut_is_never_posted() {
        let k = SpaceKey::from_parameters(Direction::Right, Some(false), None);
        assert!(!k.enabled);
        assert!(post(&k, false).unwrap_err().contains("turned off"));
    }

    #[test]
    fn a_space_change_counts_once_settled() {
        let before = SpaceView { space: 1, fullscreen: false, settling: false, changes: 3 };
        assert!(!before.moved_from(&before), "nothing happened (the edge of the row of Desktops)");
        let settling = SpaceView { settling: true, changes: 4, ..before };
        assert!(!settling.moved_from(&before), "still settling");
        assert!(SpaceView { settling: false, ..settling }.moved_from(&before), "an empty Desktop to another keeps its id");
        assert!(SpaceView { space: 2, ..before }.moved_from(&before));
        assert!(SpaceView { fullscreen: true, ..before }.moved_from(&before));
    }

    #[test]
    fn space_views_come_from_ctl_replies() {
        let v = serde_json::json!({ "ok": true, "space": 2, "fullscreen": false, "settling": false, "changes": 7 });
        assert_eq!(
            SpaceView::from_json(&v),
            Some(SpaceView { space: 2, fullscreen: false, settling: false, changes: 7 })
        );
        assert_eq!(SpaceView::from_json(&serde_json::json!({ "ok": false, "error": "x" })), None);
        assert_eq!(SpaceView::from_json(&serde_json::json!({ "ok": true, "space": 2 })), None);
    }

    #[test]
    fn expose_shortcuts_default_to_macos_and_honour_settings() {
        let k = SpaceKey::expose_from_parameters(Expose::MissionControl, None, None);
        assert_eq!((k.keycode, k.modifiers, k.enabled), (126, DEFAULT_MODIFIERS, true));
        assert_eq!(k.describe(), "ctrl+fn+126");
        let k = SpaceKey::expose_from_parameters(Expose::AppWindows, None, None);
        assert_eq!(k.keycode, 125);
        let k = SpaceKey::expose_from_parameters(Expose::ShowDesktop, None, None);
        assert_eq!(k.describe(), "fn+103");
        // F3 set as Mission Control's key in Keyboard Shortcuts.
        let k = SpaceKey::expose_from_parameters(Expose::MissionControl, Some(true), Some(&[65535, 99, 0x80_0000]));
        assert_eq!((k.keycode, k.modifiers, k.from_settings), (99, FN, true));
        assert!(!SpaceKey::expose_from_parameters(Expose::ShowDesktop, Some(false), None).enabled);
    }

    #[test]
    fn expose_words_parse() {
        for e in [Expose::MissionControl, Expose::AppWindows, Expose::ShowDesktop] {
            assert_eq!(Expose::parse(e.name()), Some(e));
        }
        assert_eq!(Expose::parse("launchpad"), None);
        assert_eq!(
            [Expose::MissionControl, Expose::AppWindows, Expose::ShowDesktop].map(Expose::hotkey_id),
            [32, 33, 36]
        );
    }

    #[test]
    fn directions_parse() {
        assert_eq!(Direction::parse("left"), Some(Direction::Left));
        assert_eq!(Direction::parse("right").map(Direction::hotkey_id), Some(81));
        assert_eq!(Direction::parse("up"), None);
    }

    #[test]
    fn reading_the_real_settings_never_fails() {
        for d in [Direction::Left, Direction::Right] {
            let k = SpaceKey::read(d);
            assert!(k.keycode > 0);
        }
        for e in [Expose::MissionControl, Expose::AppWindows, Expose::ShowDesktop] {
            assert!(SpaceKey::read_expose(e).keycode > 0);
        }
    }
}
