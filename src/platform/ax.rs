//! Accessibility wrappers: [`AxElement`] over `AXUIElement`, and [`AxObserver`] per app.
//!
//! Every call returns `Result<_, AxError>` and never panics. Call these on the WM thread
//! only: AX messaging blocks for up to the messaging timeout on a hung app.

use std::ffi::c_void;
use std::fmt;
use std::ptr::NonNull;

use objc2_application_services::{
    AXCopyMultipleAttributeOptions, AXError as RawAxError, AXObserver, AXUIElement, AXValue, AXValueType,
};
use objc2_core_foundation::{
    CFArray, CFBoolean, CFHash, CFIndex, CFNumber, CFRetained, CFRunLoop, CFRunLoopSource, CFString, CFType, CFURL, CFURLPathStyle,
    CGPoint, CGRect, CGSize, kCFRunLoopDefaultMode,
};

use crate::engine::geometry::{Point, Rect, Size};
use crate::engine::minimize_menu::ItemKeys;

/// Attribute, action and value names used by the app.
pub(crate) mod names {
    pub const ROLE: &str = "AXRole";
    pub const SUBROLE: &str = "AXSubrole";
    pub const TITLE: &str = "AXTitle";
    pub const POSITION: &str = "AXPosition";
    pub const SIZE: &str = "AXSize";
    pub const WINDOWS: &str = "AXWindows";
    pub const FOCUSED_WINDOW: &str = "AXFocusedWindow";
    pub const MAIN_WINDOW: &str = "AXMainWindow";
    pub const MAIN: &str = "AXMain";
    pub const MINIMIZED: &str = "AXMinimized";
    pub const FULLSCREEN: &str = "AXFullScreen";
    pub const FULLSCREEN_BUTTON: &str = "AXFullScreenButton";
    pub const CLOSE_BUTTON: &str = "AXCloseButton";
    /// A window's minimize button (`kAXMinimizeButtonAttribute`), and that button's subrole
    /// (`kAXMinimizeButtonSubrole`): the same name.
    pub const MINIMIZE_BUTTON: &str = "AXMinimizeButton";
    /// The window an element belongs to (`kAXWindowAttribute`).
    pub const WINDOW: &str = "AXWindow";
    pub const ENABLED: &str = "AXEnabled";
    pub const PRESS: &str = "AXPress";
    pub const HIDDEN: &str = "AXHidden";
    pub const ENHANCED_USER_INTERFACE: &str = "AXEnhancedUserInterface";
    pub const FRONTMOST: &str = "AXFrontmost";
    pub const RAISE: &str = "AXRaise";
    pub const FOCUSED_APPLICATION: &str = "AXFocusedApplication";
    pub const CHILDREN: &str = "AXChildren";
    pub const PARENT: &str = "AXParent";
    pub const URL: &str = "AXURL";
    pub const ROLE_DOCK_ITEM: &str = "AXDockItem";
    pub const SUBROLE_APPLICATION_DOCK_ITEM: &str = "AXApplicationDockItem";
    /// A minimized window's own tile in the Dock (`kAXMinimizedWindowDockItemSubrole`; none
    /// with "Minimize windows into application icon", the owner's setting on 11-09).
    pub const SUBROLE_MINIMIZED_WINDOW_DOCK_ITEM: &str = "AXMinimizedWindowDockItem";

    pub const ROLE_WINDOW: &str = "AXWindow";
    pub const SUBROLE_STANDARD: &str = "AXStandardWindow";

    /// An application's menu bar (`kAXMenuBarAttribute`).
    pub const MENU_BAR: &str = "AXMenuBar";
    /// A menu item's shortcut: its character, modifiers (`AXMenuItemModifiers`) and key code
    /// (`kAXMenuItemCmdCharAttribute`, `…CmdModifiersAttribute`, `…CmdVirtualKeyAttribute`).
    pub const MENU_ITEM_CMD_CHAR: &str = "AXMenuItemCmdChar";
    pub const MENU_ITEM_CMD_MODIFIERS: &str = "AXMenuItemCmdModifiers";
    pub const MENU_ITEM_CMD_VIRTUAL_KEY: &str = "AXMenuItemCmdVirtualKey";
    /// An element's identifier (`kAXIdentifierAttribute`: a developer's, never localized).
    pub const IDENTIFIER: &str = "AXIdentifier";
}

/// AX notification names observed by the app.
pub(crate) mod notifications {
    pub const WINDOW_CREATED: &str = "AXWindowCreated";
    pub const FOCUSED_WINDOW_CHANGED: &str = "AXFocusedWindowChanged";
    pub const APPLICATION_ACTIVATED: &str = "AXApplicationActivated";
    pub const ELEMENT_DESTROYED: &str = "AXUIElementDestroyed";
    pub const WINDOW_MOVED: &str = "AXWindowMoved";
    pub const WINDOW_RESIZED: &str = "AXWindowResized";
    pub const WINDOW_MINIATURIZED: &str = "AXWindowMiniaturized";
    /// Posted once a window's un-minimize animation is over and AppKit has set it down
    /// (measured 11-09: about 0.1 s after the animation's last frame, with its move).
    pub const WINDOW_DEMINIATURIZED: &str = "AXWindowDeminiaturized";
    pub const TITLE_CHANGED: &str = "AXTitleChanged";

    /// Registered on each application element.
    pub const APP_LEVEL: [&str; 3] = [WINDOW_CREATED, FOCUSED_WINDOW_CHANGED, APPLICATION_ACTIVATED];
    /// Registered on each tracked window element.
    pub const WINDOW_LEVEL: [&str; 6] =
        [ELEMENT_DESTROYED, WINDOW_MOVED, WINDOW_RESIZED, WINDOW_MINIATURIZED, WINDOW_DEMINIATURIZED, TITLE_CHANGED];
}

/// An Accessibility failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxError {
    /// The API returned this `AXError` code.
    Api(i32),
    /// The attribute exists but holds an unexpected type.
    WrongType(&'static str),
    /// A value could not be created or decoded.
    Value,
}

impl AxError {
    /// `kAXErrorFailure`: also what a window engine answers when its own call, not an
    /// Accessibility one, did not do what was asked.
    pub const FAILURE: Self = Self::Api(-25200);
    /// `kAXErrorAPIDisabled`: the process is not trusted for Accessibility.
    pub const API_DISABLED: Self = Self::Api(-25211);
    /// `kAXErrorNoValue`: the attribute has no value.
    pub const NO_VALUE: Self = Self::Api(-25212);
    /// `kAXErrorCannotComplete`: messaging failed (hung app, app still launching).
    pub const CANNOT_COMPLETE: Self = Self::Api(-25204);
    /// `kAXErrorInvalidUIElement`: the element is no longer valid (its window went away, or
    /// was reported destroyed while ordered out).
    pub const INVALID_ELEMENT: Self = Self::Api(-25202);
    /// `kAXErrorAttributeUnsupported`.
    pub const ATTRIBUTE_UNSUPPORTED: Self = Self::Api(-25205);
    /// `kAXErrorNotificationAlreadyRegistered`.
    pub const ALREADY_REGISTERED: Self = Self::Api(-25209);

    fn check(code: RawAxError) -> Result<(), AxError> {
        if code == RawAxError::Success { Ok(()) } else { Err(Self::Api(code.0)) }
    }
}

impl fmt::Display for AxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api(code) => {
                let name = match code {
                    -25200 => "Failure",
                    -25201 => "IllegalArgument",
                    -25202 => "InvalidUIElement",
                    -25203 => "InvalidUIElementObserver",
                    -25204 => "CannotComplete",
                    -25205 => "AttributeUnsupported",
                    -25206 => "ActionUnsupported",
                    -25207 => "NotificationUnsupported",
                    -25208 => "NotImplemented",
                    -25209 => "NotificationAlreadyRegistered",
                    -25210 => "NotificationNotRegistered",
                    -25211 => "APIDisabled",
                    -25212 => "NoValue",
                    _ => "Unknown",
                };
                write!(f, "AX error {code} ({name})")
            }
            Self::WrongType(attr) => write!(f, "AX attribute {attr} has an unexpected type"),
            Self::Value => write!(f, "AX value could not be converted"),
        }
    }
}

impl std::error::Error for AxError {}

/// Result of an Accessibility call.
pub type AxResult<T> = Result<T, AxError>;

unsafe extern "C" {
    /// Private but stable: the `CGWindowID` behind an AX window element. The one private
    /// symbol the project allows.
    fn _AXUIElementGetWindow(element: &AXUIElement, window_id: *mut u32) -> RawAxError;
}

/// An Accessibility element (application, window, or the system-wide element). Under
/// `cfg(test)` it can also be an element of the fake desk ([`super::fake`]): made in place of
/// a real one while a desk is installed on the thread, answered by the desk.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AxElement(Repr);

/// What an [`AxElement`] holds.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Repr {
    /// macOS's element.
    Real(CFRetained<AXUIElement>),
    /// The fake desk's.
    #[cfg(test)]
    Fake(super::fake::El),
}

/// The fake desk's answer for element `$el` when `$self` is a fake one (`cfg(test)` only):
/// returns it from the calling method. An element that outlived its desk is invalid.
macro_rules! faked {
    ($self:ident, |$d:ident, $el:ident| $body:expr) => {
        #[cfg(test)]
        if let Repr::Fake($el) = $self.0 {
            return super::fake::with(|$d| $body).unwrap_or(Err(AxError::INVALID_ELEMENT));
        }
    };
}

// SAFETY: AXUIElementRef is an immutable CF handle that the AX API accepts from any thread;
// the app still confines AX calls to the WM thread for blocking reasons, not safety.
unsafe impl Send for AxElement {}
// SAFETY: as above; the handle is never mutated through a shared reference.
unsafe impl Sync for AxElement {}

impl fmt::Debug for AxElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Repr::Real(e) => write!(f, "AxElement({:p})", CFRetained::as_ptr(e)),
            #[cfg(test)]
            Repr::Fake(el) => write!(f, "AxElement({el:?})"),
        }
    }
}

impl AxElement {
    /// The application element of `pid`.
    pub fn application(pid: libc::pid_t) -> Self {
        #[cfg(test)]
        if super::fake::active() {
            return Self(Repr::Fake(super::fake::El::App(pid)));
        }
        // SAFETY: creating an element for any pid is valid; a dead pid yields errors later.
        Self(Repr::Real(unsafe { AXUIElement::new_application(pid) }))
    }

    /// The system-wide element.
    pub fn system_wide() -> Self {
        #[cfg(test)]
        if super::fake::active() {
            return Self(Repr::Fake(super::fake::El::System));
        }
        // SAFETY: no preconditions.
        Self(Repr::Real(unsafe { AXUIElement::new_system_wide() }))
    }

    /// Wraps a borrowed element from a callback, retaining it.
    ///
    /// # Safety
    /// `ptr` must point at a live `AXUIElement`.
    pub unsafe fn from_borrowed(ptr: NonNull<AXUIElement>) -> Self {
        // SAFETY: the caller guarantees `ptr` is a live element; retain balances our drop.
        Self(Repr::Real(unsafe { CFRetained::retain(ptr) }))
    }

    /// An element of the fake desk.
    #[cfg(test)]
    pub fn fake(el: super::fake::El) -> Self {
        Self(Repr::Fake(el))
    }

    /// The fake desk's element behind this one, when it is one.
    #[cfg(test)]
    pub fn as_fake(&self) -> Option<super::fake::El> {
        match &self.0 {
            Repr::Fake(el) => Some(*el),
            Repr::Real(_) => None,
        }
    }

    /// The raw element. (A fake one has none: every call that needs it answers from the desk
    /// before; reaching this with one is a test's bug.)
    pub fn raw(&self) -> &AXUIElement {
        match &self.0 {
            Repr::Real(e) => e,
            #[cfg(test)]
            Repr::Fake(el) => panic!("a fake Accessibility element ({el:?}) reached a real Accessibility call"),
        }
    }

    /// Sets the messaging timeout; on the system-wide element it becomes the global default.
    pub fn set_messaging_timeout(&self, seconds: f32) -> AxResult<()> {
        faked!(self, |d, el| {
            d.ax_timeout(el, seconds);
            Ok(())
        });
        // SAFETY: valid element; plain float argument.
        AxError::check(unsafe { self.raw().set_messaging_timeout(seconds) })
    }

    /// Runs `f` on this element with a messaging timeout of `seconds`, then puts the
    /// element's app back on the global timeout (0 resets it): a query that must not hold
    /// the WM thread up never leaves the app with a short budget for later actions.
    pub fn bounded<T>(&self, seconds: f32, f: impl FnOnce(&AxElement) -> T) -> T {
        let _ = self.set_messaging_timeout(seconds);
        let out = f(self);
        let _ = self.set_messaging_timeout(0.0);
        out
    }

    /// The process id owning this element.
    pub fn pid(&self) -> AxResult<libc::pid_t> {
        faked!(self, |d, el| d.ax_pid(el));
        let mut pid: libc::pid_t = 0;
        // SAFETY: `pid` is a valid out pointer.
        AxError::check(unsafe { self.raw().pid(NonNull::from(&mut pid)) })?;
        Ok(pid)
    }

    /// Copies an attribute value.
    pub fn attribute(&self, name: &str) -> AxResult<CFRetained<CFType>> {
        faked!(self, |_d, _el| Err(AxError::ATTRIBUTE_UNSUPPORTED));
        let attr = CFString::from_str(name);
        let mut value: *const CFType = std::ptr::null();
        // SAFETY: `value` is a valid out pointer; on success it holds a +1 reference.
        let code = unsafe { self.raw().copy_attribute_value(&attr, NonNull::from(&mut value)) };
        AxError::check(code)?;
        let ptr = NonNull::new(value.cast_mut()).ok_or(AxError::NO_VALUE)?;
        // SAFETY: the Copy rule hands us ownership of one reference.
        Ok(unsafe { CFRetained::from_raw(ptr) })
    }

    /// Sets an attribute value (a window write: the wake's window list is stale after it,
    /// [`super::windows::note_write`]).
    pub fn set_attribute(&self, name: &str, value: &CFType) -> AxResult<()> {
        super::windows::note_write();
        faked!(self, |_d, _el| Err(AxError::ATTRIBUTE_UNSUPPORTED));
        let attr = CFString::from_str(name);
        // SAFETY: valid element, attribute name and CF value.
        AxError::check(unsafe { self.raw().set_attribute_value(&attr, value) })
    }

    /// Performs an action such as `AXRaise` (a window write, as [`Self::set_attribute`]).
    pub fn perform_action(&self, name: &str) -> AxResult<()> {
        super::windows::note_write();
        faked!(self, |d, el| d.ax_action(el, name));
        let action = CFString::from_str(name);
        // SAFETY: valid element and action name.
        AxError::check(unsafe { self.raw().perform_action(&action) })
    }

    fn string_attr(&self, name: &'static str) -> AxResult<String> {
        faked!(self, |d, el| match d.ax_get(el, name)? {
            super::fake::Val::Str(s) => Ok(s),
            _ => Err(AxError::WrongType(name)),
        });
        let v = self.attribute(name)?;
        v.downcast_ref::<CFString>().map(|s| s.to_string()).ok_or(AxError::WrongType(name))
    }

    fn bool_attr(&self, name: &'static str) -> AxResult<bool> {
        faked!(self, |d, el| match d.ax_get(el, name)? {
            super::fake::Val::Bool(b) => Ok(b),
            _ => Err(AxError::WrongType(name)),
        });
        let v = self.attribute(name)?;
        v.downcast_ref::<CFBoolean>().map(|b| b.as_bool()).ok_or(AxError::WrongType(name))
    }

    fn set_bool_attr(&self, name: &'static str, value: bool) -> AxResult<()> {
        #[cfg(test)]
        if self.as_fake().is_some() {
            super::windows::note_write();
        }
        faked!(self, |d, el| d.ax_set_bool(el, name, value));
        self.set_attribute(name, CFBoolean::new(value))
    }

    fn element_attr(&self, name: &'static str) -> AxResult<AxElement> {
        faked!(self, |d, el| match d.ax_get(el, name)? {
            super::fake::Val::El(e) => Ok(AxElement::fake(e)),
            _ => Err(AxError::WrongType(name)),
        });
        let v = self.attribute(name)?;
        v.downcast::<AXUIElement>().map(|e| AxElement(Repr::Real(e))).map_err(|_| AxError::WrongType(name))
    }

    fn value_attr<T: Default>(&self, name: &'static str, kind: AXValueType) -> AxResult<T> {
        let v = self.attribute(name)?;
        let value = v.downcast_ref::<AXValue>().ok_or(AxError::WrongType(name))?;
        let mut out = T::default();
        // SAFETY: `out` has the C layout of `kind` (CGPoint/CGSize) and is writable.
        let ok = unsafe { value.value(kind, NonNull::from(&mut out).cast::<c_void>()) };
        if ok { Ok(out) } else { Err(AxError::Value) }
    }

    fn set_value_attr<T>(&self, name: &'static str, kind: AXValueType, value: &T) -> AxResult<()> {
        // SAFETY: `value` has the C layout of `kind` and outlives the call.
        let ax_value = unsafe { AXValue::new(kind, NonNull::from(value).cast::<c_void>()) }
            .ok_or(AxError::Value)?;
        self.set_attribute(name, &ax_value)
    }

    /// `AXRole`.
    pub fn role(&self) -> AxResult<String> {
        self.string_attr(names::ROLE)
    }

    /// `AXSubrole`.
    pub fn subrole(&self) -> AxResult<String> {
        self.string_attr(names::SUBROLE)
    }

    /// `AXTitle`.
    pub fn title(&self) -> AxResult<String> {
        self.string_attr(names::TITLE)
    }

    /// `AXPosition` (top-left origin). A value that is not finite is an error
    /// ([`AxError::Value`]): a garbled answer never becomes a frame.
    pub fn position(&self) -> AxResult<Point> {
        faked!(self, |d, el| d.ax_position(el));
        let p: CGPoint = self.value_attr(names::POSITION, AXValueType::CGPoint)?;
        if !(p.x.is_finite() && p.y.is_finite()) {
            return Err(AxError::Value);
        }
        Ok(Point { x: p.x, y: p.y })
    }

    /// `AXSize`. A value that is not finite is an error, as for [`Self::position`].
    pub fn size(&self) -> AxResult<Size> {
        faked!(self, |d, el| d.ax_size(el));
        let s: CGSize = self.value_attr(names::SIZE, AXValueType::CGSize)?;
        if !(s.width.is_finite() && s.height.is_finite()) {
            return Err(AxError::Value);
        }
        Ok(Size { w: s.width, h: s.height })
    }

    /// Position and size together.
    pub fn frame(&self) -> AxResult<Rect> {
        Ok(Rect::from_parts(self.position()?, self.size()?))
    }

    /// `AXRole`, `AXPosition` and `AXSize` in one message
    /// (`AXUIElementCopyMultipleAttributeValues`): the role, and the frame when the element
    /// has one (an attribute it lacks comes back as an error value, read as no frame).
    pub fn role_and_frame(&self) -> AxResult<(String, Option<Rect>)> {
        #[cfg(test)]
        if self.as_fake().is_some() {
            return Ok((self.role()?, self.frame().ok()));
        }
        let attrs = [names::ROLE, names::POSITION, names::SIZE].map(CFString::from_static_str);
        let attrs = CFArray::from_retained_objects(&attrs);
        let mut out: *const CFArray = std::ptr::null();
        // SAFETY: an array of attribute-name strings and a valid out pointer; on success it
        // holds a +1 reference to an array of the values, in order.
        let code = unsafe {
            self.raw().copy_multiple_attribute_values(attrs.as_opaque(), AXCopyMultipleAttributeOptions::empty(), NonNull::from(&mut out))
        };
        AxError::check(code)?;
        let ptr = NonNull::new(out.cast_mut()).ok_or(AxError::NO_VALUE)?;
        // SAFETY: the Copy rule hands us ownership of one reference to a CFArray of CF values.
        let values: CFRetained<CFArray<CFType>> = unsafe { CFRetained::cast_unchecked(CFRetained::from_raw(ptr)) };
        let role = values.get(0).and_then(|v| v.downcast_ref::<CFString>().map(|s| s.to_string())).ok_or(AxError::WrongType(names::ROLE))?;
        let position: Option<CGPoint> = values.get(1).and_then(|v| ax_value(&v, AXValueType::CGPoint));
        let size: Option<CGSize> = values.get(2).and_then(|v| ax_value(&v, AXValueType::CGSize));
        let frame = position.zip(size).map(|(p, s)| Rect::new(p.x, p.y, s.width, s.height)).filter(Rect::is_finite);
        Ok((role, frame))
    }

    /// What the minimize gate needs of the element under a press, in one message
    /// (`AXUIElementCopyMultipleAttributeValues`): its subrole, whether it is enabled, the
    /// window it belongs to and its frame; each `None` when the element lacks it.
    pub fn button_facts(&self) -> AxResult<ButtonFacts> {
        let attrs = [names::SUBROLE, names::ENABLED, names::WINDOW, names::POSITION, names::SIZE].map(CFString::from_static_str);
        let values = self.multiple(&attrs)?;
        let subrole = values.get(0).and_then(|v| v.downcast_ref::<CFString>().map(|s| s.to_string()));
        let enabled = values.get(1).and_then(|v| v.downcast_ref::<CFBoolean>().map(|b| b.as_bool()));
        let window = values.get(2).and_then(|v| v.downcast::<AXUIElement>().ok().map(|e| AxElement(Repr::Real(e))));
        let position: Option<CGPoint> = values.get(3).and_then(|v| ax_value(&v, AXValueType::CGPoint));
        let size: Option<CGSize> = values.get(4).and_then(|v| ax_value(&v, AXValueType::CGSize));
        let frame = position.zip(size).map(|(p, s)| Rect::new(p.x, p.y, s.width, s.height)).filter(Rect::is_finite);
        Ok(ButtonFacts { subrole, enabled, window, frame })
    }

    /// What the menu read needs of a menu item, in one message
    /// (`AXUIElementCopyMultipleAttributeValues`): its shortcut, enabled state and identifier
    /// ([`crate::engine::minimize_menu::ItemKeys`]), and its submenu (its first child, an
    /// `AXMenu`, when it has one). No title is asked.
    pub fn menu_item_keys(&self) -> AxResult<(ItemKeys, Option<AxElement>)> {
        let attrs = [names::MENU_ITEM_CMD_CHAR, names::MENU_ITEM_CMD_MODIFIERS, names::MENU_ITEM_CMD_VIRTUAL_KEY, names::ENABLED, names::IDENTIFIER, names::CHILDREN]
            .map(CFString::from_static_str);
        let values = self.multiple(&attrs)?;
        let text = |i: usize| values.get(i).and_then(|v| v.downcast_ref::<CFString>().map(|s| s.to_string()));
        let number = |i: usize| values.get(i).and_then(|v| v.downcast_ref::<CFNumber>().and_then(|n| n.as_i64()));
        let keys = ItemKeys {
            cmd_char: text(0),
            modifiers: number(1).and_then(|n| u32::try_from(n).ok()),
            virtual_key: number(2).and_then(|n| u16::try_from(n).ok()),
            enabled: values.get(3).and_then(|v| v.downcast_ref::<CFBoolean>().map(|b| b.as_bool())),
            identifier: text(4),
        };
        let submenu = values.get(5).and_then(|v| v.downcast::<CFArray>().ok()).and_then(|array| {
            // SAFETY: AXChildren is documented as an array of AXUIElements; the item is
            // type-checked below.
            let array: CFRetained<CFArray<CFType>> = unsafe { CFRetained::cast_unchecked(array) };
            array.get(0).and_then(|item| item.downcast::<AXUIElement>().ok()).map(|e| AxElement(Repr::Real(e)))
        });
        Ok((keys, submenu))
    }

    /// `AXMenuBar` of an application element.
    pub fn menu_bar(&self) -> AxResult<AxElement> {
        self.element_attr(names::MENU_BAR)
    }

    /// How many values attribute `name` holds (`AXUIElementGetAttributeValueCount`): an
    /// array's length without copying it.
    pub fn count(&self, name: &str) -> AxResult<usize> {
        faked!(self, |_d, _el| Err(AxError::ATTRIBUTE_UNSUPPORTED));
        let attr = CFString::from_str(name);
        let mut n: CFIndex = 0;
        // SAFETY: valid element and attribute name; `n` is a valid out pointer.
        AxError::check(unsafe { self.raw().attribute_value_count(&attr, NonNull::from(&mut n)) })?;
        usize::try_from(n).map_err(|_| AxError::Value)
    }

    /// The element's `CFHash` (no message: equal elements hash alike).
    pub fn cf_hash(&self) -> u64 {
        #[cfg(test)]
        if let Repr::Fake(el) = &self.0 {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            el.hash(&mut h);
            return h.finish();
        }
        CFHash(Some(self.raw())) as u64
    }

    /// The values of `attrs` in one message, in order (an attribute the element lacks comes
    /// back as an error value).
    fn multiple(&self, attrs: &[CFRetained<CFString>]) -> AxResult<CFRetained<CFArray<CFType>>> {
        faked!(self, |_d, _el| Err(AxError::ATTRIBUTE_UNSUPPORTED));
        let attrs = CFArray::from_retained_objects(attrs);
        let mut out: *const CFArray = std::ptr::null();
        // SAFETY: an array of attribute-name strings and a valid out pointer; on success it
        // holds a +1 reference to an array of the values, in order.
        let code = unsafe {
            self.raw().copy_multiple_attribute_values(attrs.as_opaque(), AXCopyMultipleAttributeOptions::empty(), NonNull::from(&mut out))
        };
        AxError::check(code)?;
        let ptr = NonNull::new(out.cast_mut()).ok_or(AxError::NO_VALUE)?;
        // SAFETY: the Copy rule hands us ownership of one reference to a CFArray of CF values.
        Ok(unsafe { CFRetained::cast_unchecked(CFRetained::from_raw(ptr)) })
    }

    /// `AXMinimizeButton` of a window.
    pub fn minimize_button(&self) -> AxResult<AxElement> {
        self.element_attr(names::MINIMIZE_BUTTON)
    }

    /// `AXEnabled`; an element without the attribute is enabled.
    pub fn is_enabled(&self) -> AxResult<bool> {
        match self.bool_attr(names::ENABLED) {
            Err(e) if e == AxError::ATTRIBUTE_UNSUPPORTED || e == AxError::NO_VALUE => Ok(true),
            other => other,
        }
    }

    /// Whether attribute `name` is settable (`AXUIElementIsAttributeSettable`).
    pub fn is_settable(&self, name: &str) -> AxResult<bool> {
        faked!(self, |_d, _el| Ok(true));
        let attr = CFString::from_str(name);
        let mut settable: u8 = 0;
        // SAFETY: valid element and attribute name; `settable` is a valid out pointer.
        AxError::check(unsafe { self.raw().is_attribute_settable(&attr, NonNull::from(&mut settable)) })?;
        Ok(settable != 0)
    }

    /// `AXWindows` of an application element.
    pub fn windows(&self) -> AxResult<Vec<AxElement>> {
        faked!(self, |d, el| d.ax_windows(el).map(|ws| ws.into_iter().map(AxElement::fake).collect()));
        let v = self.attribute(names::WINDOWS)?;
        let array = v.downcast::<CFArray>().map_err(|_| AxError::WrongType(names::WINDOWS))?;
        // SAFETY: AXWindows is documented as an array of AXUIElements; each item is
        // type-checked again below.
        let array: CFRetained<CFArray<CFType>> = unsafe { CFRetained::cast_unchecked(array) };
        Ok(array.iter().filter_map(|item| item.downcast::<AXUIElement>().ok().map(|e| AxElement(Repr::Real(e)))).collect())
    }

    /// `AXFocusedWindow` of an application element.
    pub fn focused_window(&self) -> AxResult<AxElement> {
        self.element_attr(names::FOCUSED_WINDOW)
    }

    /// `AXMainWindow` of an application element.
    pub fn main_window(&self) -> AxResult<AxElement> {
        self.element_attr(names::MAIN_WINDOW)
    }

    /// `AXFrontmost` of an application element: the app is the active one.
    pub fn is_frontmost(&self) -> AxResult<bool> {
        self.bool_attr(names::FRONTMOST)
    }

    /// `AXFocusedApplication` of the system-wide element: the frontmost app.
    pub fn focused_application(&self) -> AxResult<AxElement> {
        self.element_attr(names::FOCUSED_APPLICATION)
    }

    /// `AXMain` of a window.
    pub fn is_main(&self) -> AxResult<bool> {
        self.bool_attr(names::MAIN)
    }

    /// `AXMinimized` of a window.
    pub fn is_minimized(&self) -> AxResult<bool> {
        self.bool_attr(names::MINIMIZED)
    }

    /// Minimizes or restores the window (`AXMinimized`).
    pub fn set_minimized(&self, minimized: bool) -> AxResult<()> {
        self.set_bool_attr(names::MINIMIZED, minimized)
    }

    /// `AXFullScreen` of a window; a window without the attribute is not fullscreen.
    pub fn is_fullscreen(&self) -> AxResult<bool> {
        match self.bool_attr(names::FULLSCREEN) {
            Err(e) if e == AxError::ATTRIBUTE_UNSUPPORTED || e == AxError::NO_VALUE => Ok(false),
            other => other,
        }
    }

    /// Puts a window in or out of full screen (`AXFullScreen`; test support).
    pub fn set_fullscreen(&self, on: bool) -> AxResult<()> {
        self.set_bool_attr(names::FULLSCREEN, on)
    }

    /// Presses a window's full-screen button (the green button's full-screen action).
    pub fn press_fullscreen_button(&self) -> AxResult<()> {
        self.element_attr(names::FULLSCREEN_BUTTON)?.perform_action(names::PRESS)
    }

    /// Presses a window's close button (test support).
    pub fn press_close_button(&self) -> AxResult<()> {
        self.element_attr(names::CLOSE_BUTTON)?.perform_action(names::PRESS)
    }

    /// `AXHidden` of an application element (⌘H); an app without the attribute is shown.
    pub fn is_hidden(&self) -> AxResult<bool> {
        match self.bool_attr(names::HIDDEN) {
            Err(e) if e == AxError::ATTRIBUTE_UNSUPPORTED || e == AxError::NO_VALUE => Ok(false),
            other => other,
        }
    }

    /// `AXEnhancedUserInterface` of an application element (an assistive client turned it
    /// on: the app animates frame changes made through Accessibility).
    pub fn enhanced_user_interface(&self) -> AxResult<bool> {
        self.bool_attr(names::ENHANCED_USER_INTERFACE)
    }

    /// Sets `AXEnhancedUserInterface` on an application element (only
    /// [`super::enhanced_ui`] does, around our moves).
    pub fn set_enhanced_user_interface(&self, on: bool) -> AxResult<()> {
        self.set_bool_attr(names::ENHANCED_USER_INTERFACE, on)
    }

    /// Sets `AXPosition`, with the app's enhanced UI off ([`super::enhanced_ui`]).
    pub fn set_position(&self, p: Point) -> AxResult<()> {
        super::enhanced_ui::around(self, || self.write_position(p))
    }

    fn write_position(&self, p: Point) -> AxResult<()> {
        #[cfg(test)]
        if self.as_fake().is_some() {
            super::windows::note_write();
        }
        faked!(self, |d, el| d.ax_set_position(el, p));
        self.set_value_attr(names::POSITION, AXValueType::CGPoint, &CGPoint { x: p.x, y: p.y })
    }

    fn write_size(&self, s: Size) -> AxResult<()> {
        #[cfg(test)]
        if self.as_fake().is_some() {
            super::windows::note_write();
        }
        faked!(self, |d, el| d.ax_set_size(el, s));
        self.set_value_attr(names::SIZE, AXValueType::CGSize, &CGSize { width: s.w, height: s.h })
    }

    /// Sets the frame: size, then position, then size again (a window that cannot grow past
    /// a display edge at its old position gets its full size once moved). With the app's
    /// enhanced UI off ([`super::enhanced_ui`]): the app never animates it.
    ///
    /// A window that refuses a resize (a fixed-size dialog) still counts as done when its
    /// size already is the one asked for: only the move mattered.
    pub fn set_frame(&self, r: Rect) -> AxResult<()> {
        super::enhanced_ui::around(self, || self.write_frame(r))
    }

    fn write_frame(&self, r: Rect) -> AxResult<()> {
        let first = self.write_size(r.size());
        self.write_position(r.origin())?;
        match self.write_size(r.size()).or(first) {
            Ok(()) => Ok(()),
            Err(e) => match self.frame() {
                Ok(now) if (now.w - r.w).abs() <= 1.0 && (now.h - r.h).abs() <= 1.0 => Ok(()),
                _ => Err(e),
            },
        }
    }

    /// `AXRaise` on a window.
    pub fn raise(&self) -> AxResult<()> {
        self.perform_action(names::RAISE)
    }

    /// Sets `AXMain` on a window.
    pub fn set_main(&self, main: bool) -> AxResult<()> {
        self.set_bool_attr(names::MAIN, main)
    }

    /// Sets `AXFrontmost` on an application element.
    pub fn set_frontmost(&self, frontmost: bool) -> AxResult<()> {
        self.set_bool_attr(names::FRONTMOST, frontmost)
    }

    /// The element at a global point (top-left origin) within this application element (or
    /// any app's, from the system-wide element): `AXUIElementCopyElementAtPosition`.
    pub fn element_at(&self, p: Point) -> AxResult<AxElement> {
        faked!(self, |d, el| d.ax_element_at(el, p).map(AxElement::fake));
        let mut out: *const AXUIElement = std::ptr::null();
        // SAFETY: valid element and out pointer; on success it holds a +1 reference.
        let code = unsafe { self.raw().copy_element_at_position(p.x as f32, p.y as f32, NonNull::from(&mut out)) };
        AxError::check(code)?;
        let ptr = NonNull::new(out.cast_mut()).ok_or(AxError::NO_VALUE)?;
        // SAFETY: the Copy rule hands us ownership of one reference.
        Ok(AxElement(Repr::Real(unsafe { CFRetained::from_raw(ptr) })))
    }

    /// `AXParent`.
    pub fn parent(&self) -> AxResult<AxElement> {
        self.element_attr(names::PARENT)
    }

    /// `AXChildren`.
    pub fn children(&self) -> AxResult<Vec<AxElement>> {
        let v = self.attribute(names::CHILDREN)?;
        let array = v.downcast::<CFArray>().map_err(|_| AxError::WrongType(names::CHILDREN))?;
        // SAFETY: AXChildren is documented as an array of AXUIElement; items are type-checked.
        let array: CFRetained<CFArray<CFType>> = unsafe { CFRetained::cast_unchecked(array) };
        Ok(array.iter().filter_map(|item| item.downcast::<AXUIElement>().ok().map(|e| AxElement(Repr::Real(e)))).collect())
    }

    /// The array of elements attribute `name` holds (`AXSelectedChildren`, …); items of
    /// another type are left out.
    pub fn elements(&self, name: &'static str) -> AxResult<Vec<AxElement>> {
        let v = self.attribute(name)?;
        let array = v.downcast::<CFArray>().map_err(|_| AxError::WrongType(name))?;
        // SAFETY: a CF array holds CF objects; each item is type-checked below.
        let array: CFRetained<CFArray<CFType>> = unsafe { CFRetained::cast_unchecked(array) };
        Ok(array.iter().filter_map(|item| item.downcast::<AXUIElement>().ok().map(|e| AxElement(Repr::Real(e)))).collect())
    }

    /// The boolean attribute `name` (`AXSelected`, …).
    pub fn flag(&self, name: &'static str) -> AxResult<bool> {
        self.bool_attr(name)
    }

    /// The string attribute `name` (`AXIdentifier`, …).
    pub fn text(&self, name: &'static str) -> AxResult<String> {
        self.string_attr(name)
    }

    /// The array of numbers attribute `name` holds (WindowManager's `AXWindowsIDs`); items
    /// that are not whole numbers are left out.
    pub fn numbers(&self, name: &'static str) -> AxResult<Vec<i64>> {
        let v = self.attribute(name)?;
        let array = v.downcast::<CFArray>().map_err(|_| AxError::WrongType(name))?;
        // SAFETY: a CF array holds CF objects; each item is type-checked below.
        let array: CFRetained<CFArray<CFType>> = unsafe { CFRetained::cast_unchecked(array) };
        Ok(array.iter().filter_map(|item| item.downcast_ref::<CFNumber>().and_then(|n| n.as_i64())).collect())
    }

    /// The rectangle attribute `name` (`AXFrame`), top-left origin; a value that is not
    /// finite is an error.
    pub fn rect(&self, name: &'static str) -> AxResult<Rect> {
        faked!(self, |_d, _el| Err(AxError::ATTRIBUTE_UNSUPPORTED));
        let r: CGRect = self.value_attr(name, AXValueType::CGRect)?;
        let out = Rect::new(r.origin.x, r.origin.y, r.size.width, r.size.height);
        if out.is_finite() { Ok(out) } else { Err(AxError::Value) }
    }

    /// The names of the attributes this element has (`AXUIElementCopyAttributeNames`; the
    /// probes' dumps).
    pub fn attribute_names(&self) -> AxResult<Vec<String>> {
        faked!(self, |_d, _el| Ok(Vec::new()));
        let mut names: *const CFArray = std::ptr::null();
        // SAFETY: valid element and out pointer; on success it holds a +1 reference.
        AxError::check(unsafe { self.raw().copy_attribute_names(NonNull::from(&mut names)) })?;
        let ptr = NonNull::new(names.cast_mut()).ok_or(AxError::NO_VALUE)?;
        // SAFETY: the Copy rule hands us ownership of one reference; the array holds strings,
        // each type-checked below.
        let array: CFRetained<CFArray<CFType>> = unsafe { CFRetained::cast_unchecked(CFRetained::from_raw(ptr)) };
        Ok(array.iter().filter_map(|n| n.downcast_ref::<CFString>().map(|s| s.to_string())).collect())
    }

    /// `AXURL` as a POSIX path (a Dock item's application bundle).
    pub fn url_path(&self) -> AxResult<String> {
        #[cfg(test)]
        if self.as_fake().is_some() {
            return self.string_attr(names::URL);
        }
        let v = self.attribute(names::URL)?;
        let url = v.downcast_ref::<CFURL>().ok_or(AxError::WrongType(names::URL))?;
        url.file_system_path(CFURLPathStyle::CFURLPOSIXPathStyle).map(|s| s.to_string()).ok_or(AxError::Value)
    }

    /// [`Self::window_id`] with this element's messaging timeout set to `seconds` first (a
    /// window element just asked of an app is on the global timeout, seconds long), put back
    /// after ([`Self::bounded`]).
    pub fn window_id_within(&self, seconds: f32) -> AxResult<u32> {
        self.bounded(seconds, AxElement::window_id)
    }

    /// The `CGWindowID` of a window element (via `_AXUIElementGetWindow`).
    pub fn window_id(&self) -> AxResult<u32> {
        faked!(self, |d, el| d.ax_window_id(el));
        let mut id: u32 = 0;
        // SAFETY: valid element and out pointer; the function only writes `id`.
        AxError::check(unsafe { _AXUIElementGetWindow(self.raw(), &mut id) })?;
        if id == 0 { Err(AxError::NO_VALUE) } else { Ok(id) }
    }
}

/// What [`AxElement::button_facts`] reads of an element.
#[derive(Debug, Clone, Default)]
pub struct ButtonFacts {
    /// `AXSubrole`.
    pub subrole: Option<String>,
    /// `AXEnabled`.
    pub enabled: Option<bool>,
    /// `AXWindow`.
    pub window: Option<AxElement>,
    /// `AXPosition` and `AXSize`.
    pub frame: Option<Rect>,
}

/// `v` as an `AXValue` of `kind` (`CGPoint`/`CGSize`); `None` for anything else (an error
/// value included).
fn ax_value<T: Default>(v: &CFType, kind: AXValueType) -> Option<T> {
    let value = v.downcast_ref::<AXValue>()?;
    let mut out = T::default();
    // SAFETY: `out` has the C layout of `kind` (CGPoint/CGSize) and is writable; the call
    // checks the value's type and writes nothing on a mismatch.
    let ok = unsafe { value.value(kind, NonNull::from(&mut out).cast::<c_void>()) };
    ok.then_some(out)
}

/// The C callback type of an observer.
pub type ObserverCallback =
    unsafe extern "C-unwind" fn(NonNull<AXObserver>, NonNull<AXUIElement>, NonNull<CFString>, *mut c_void);

/// An `AXObserver` for one process, attached to the run loop it was created on.
pub struct AxObserver {
    /// macOS's observer on this thread's run loop; `None` only for an app of the fake desk
    /// (`cfg(test)`), whose notices the bench delivers itself.
    real: Option<RealObserver>,
    pid: libc::pid_t,
}

/// macOS's observer and where it runs.
struct RealObserver {
    observer: CFRetained<AXObserver>,
    source: CFRetained<CFRunLoopSource>,
    run_loop: CFRetained<CFRunLoop>,
}

impl fmt::Debug for AxObserver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AxObserver(pid {})", self.pid)
    }
}

impl AxObserver {
    /// Creates an observer for `pid` and adds its source to the current thread's run loop
    /// (default mode).
    pub fn new(pid: libc::pid_t, callback: ObserverCallback) -> AxResult<Self> {
        #[cfg(test)]
        if super::fake::active() {
            return Ok(Self { real: None, pid });
        }
        let mut raw: *mut AXObserver = std::ptr::null_mut();
        // SAFETY: `raw` is a valid out pointer; the callback has the documented signature.
        let code = unsafe { AXObserver::create(pid, Some(callback), NonNull::from(&mut raw)) };
        AxError::check(code)?;
        let ptr = NonNull::new(raw).ok_or(AxError::Value)?;
        // SAFETY: AXObserverCreate follows the Create rule (+1 reference).
        let observer = unsafe { CFRetained::from_raw(ptr) };
        // SAFETY: valid observer.
        let source = unsafe { observer.run_loop_source() };
        let run_loop = CFRunLoop::current().ok_or(AxError::Value)?;
        // SAFETY: the default-mode constant is a valid static.
        run_loop.add_source(Some(&source), unsafe { kCFRunLoopDefaultMode });
        Ok(Self { real: Some(RealObserver { observer, source, run_loop }), pid })
    }

    /// Registers `notification` on `element`; `refcon` (an opaque integer, never
    /// dereferenced) is handed back to the callback.
    pub fn add(&self, element: &AxElement, notification: &str, refcon: usize) -> AxResult<()> {
        let Some(real) = &self.real else { return Ok(()) };
        let name = CFString::from_str(notification);
        let refcon = refcon as *mut c_void;
        // SAFETY: valid observer, element and name; refcon is an opaque integer for us.
        let code = unsafe { real.observer.add_notification(element.raw(), &name, refcon) };
        match AxError::check(code) {
            Err(e) if e == AxError::ALREADY_REGISTERED => Ok(()),
            other => other,
        }
    }

    /// Unregisters `notification` on `element`.
    pub fn remove(&self, element: &AxElement, notification: &str) -> AxResult<()> {
        let Some(real) = &self.real else { return Ok(()) };
        let name = CFString::from_str(notification);
        // SAFETY: valid observer, element and name.
        AxError::check(unsafe { real.observer.remove_notification(element.raw(), &name) })
    }
}

impl Drop for AxObserver {
    fn drop(&mut self) {
        let Some(real) = &self.real else { return };
        // SAFETY: the default-mode constant is a valid static; removing an absent source is
        // a no-op.
        real.run_loop.remove_source(Some(&real.source), unsafe { kCFRunLoopDefaultMode });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_name_their_codes() {
        assert_eq!(AxError::API_DISABLED.to_string(), "AX error -25211 (APIDisabled)");
        assert_eq!(AxError::Api(-1).to_string(), "AX error -1 (Unknown)");
        assert!(AxError::WrongType("AXRole").to_string().contains("AXRole"));
    }

    #[test]
    fn notification_sets_are_disjoint() {
        for n in notifications::APP_LEVEL {
            assert!(!notifications::WINDOW_LEVEL.contains(&n));
        }
    }
}
