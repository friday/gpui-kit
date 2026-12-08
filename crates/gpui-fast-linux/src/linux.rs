// Modified by Longbridge for gpui-fast.
mod dispatcher;
mod display_connection;
mod headless;
mod keyboard;
mod platform;
#[cfg(any(feature = "wayland", feature = "x11"))]
mod power;
mod system_notifications;
#[cfg(any(feature = "wayland", feature = "x11"))]
mod text_system;
#[cfg(feature = "wayland")]
pub(crate) mod wayland;
#[cfg(feature = "x11")]
mod x11;

#[cfg(any(feature = "wayland", feature = "x11"))]
mod xdg_desktop_portal;

pub use dispatcher::*;
pub(crate) use display_connection::{Backend, DisplayConnection, select_backend};
pub(crate) use headless::*;
pub(crate) use keyboard::*;
pub(crate) use platform::*;
#[cfg(any(feature = "wayland", feature = "x11"))]
pub(crate) use text_system::*;
#[cfg(feature = "wayland")]
pub(crate) use wayland::*;
#[cfg(feature = "x11")]
pub(crate) use x11::*;

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use gpui::WindowingModes;

thread_local! {
    static NEXT_ACTIVATION_TOKEN: RefCell<Option<String>> = const { RefCell::new(None) };
    static PLATFORM: RefCell<Weak<LinuxPlatform>> = const { RefCell::new(Weak::new()) };
}

/// Makes the next window activation hand `token` to the desktop, as the token another launch of
/// the app was started with.
///
/// On Wayland it is that launch's `XDG_ACTIVATION_TOKEN`, presented in place of a token the app
/// asks for itself, which the compositor is likely to refuse. On X11 it is that launch's
/// `DESKTOP_STARTUP_ID`. The activation asks for the window with the time of the user's action
/// that the ID ends in, which a window manager that guards against focus stealing wants, and
/// tells the desktop the launch is done, so its busy cursor goes.
// TODO: a side channel, since `PlatformWindow::activate` is in gpui, which this fork does not
// carry. Goes when `activate` takes the token.
pub fn activate_next_window_with_token(token: String) {
    NEXT_ACTIVATION_TOKEN.set(Some(token));
}

#[cfg(any(feature = "wayland", feature = "x11"))]
pub(crate) fn take_next_activation_token() -> Option<String> {
    NEXT_ACTIVATION_TOKEN.take()
}

/// Returns the default platform implementation for the current OS.
///
/// A windowed platform connects to the display server the process environment names, or starts
/// headless when it names none, and can switch between those modes later. A headless platform
/// stays headless.
pub fn current_platform(headless: bool) -> Rc<dyn gpui::Platform> {
    if headless || std::env::var_os("ZED_HEADLESS").is_some() {
        linux_platform(WindowingModes::HEADLESS)
    } else {
        linux_platform(WindowingModes::all())
    }
}

/// Returns a platform that may switch among `allowed_modes`.
///
/// It starts windowed in the process's own environment, or headless if that names no allowed
/// display server. Set another initial mode with [`gpui::Application::with_windowing`].
pub fn linux_platform(allowed_modes: WindowingModes) -> Rc<dyn gpui::Platform> {
    let platform = Rc::new(LinuxPlatform::new(allowed_modes));
    PLATFORM.set(Rc::downgrade(&platform));
    platform
}

/// Names `window` to a desktop portal as the parent of a dialog the portal shows, such as a file
/// chooser, so the dialog attaches to the window it was opened from. Call it while the window is
/// open: the future holds what it needs, so the window may close before it resolves. It resolves
/// to nothing for a window that is not open, or while headless.
///
/// On Wayland it holds GPUI's own proxy for the window's surface, which stays safe to use after
/// the window closes, where a raw window handle's pointer would name freed memory.
// TODO: a side channel, since `PlatformWindow` is in gpui, which this fork does not carry. Goes
// when gpui's `Window` offers its portal identifier.
#[cfg(any(feature = "wayland", feature = "x11"))]
pub fn window_identifier(
    window: gpui::AnyWindowHandle,
) -> futures::future::BoxFuture<'static, Option<ashpd::WindowIdentifier>> {
    match PLATFORM.with_borrow(Weak::upgrade) {
        Some(platform) => platform.window_identifier_of(window),
        None => Box::pin(std::future::ready(None)),
    }
}
