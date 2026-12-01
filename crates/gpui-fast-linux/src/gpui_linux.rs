// Modified by Longbridge for gpui-fast.
#![cfg(any(target_os = "linux", target_os = "freebsd"))]
mod fast;
mod linux;

pub use linux::{activate_next_window_with_token, current_platform, linux_platform};
#[cfg(any(feature = "wayland", feature = "x11"))]
pub use linux::window_identifier;
