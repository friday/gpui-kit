//! The area inside a window's client-drawn frame.
//!
//! A window that draws its own frame reserves room around the visible edge for
//! its shadow and border. A modal scrim covers the frame's content area, not
//! that ring: dimming the ring reads as a second shadow around the window. The
//! root plugin that draws the frame reports it through
//! [`RootPlugin::window_frame`](crate::RootPlugin::window_frame), and every
//! modal layer reads it from there.

use gpui::{App, Bounds, Corners, Pixels, Point, Window};

use crate::Root;

/// The area a window's client-drawn frame leaves to content, in window
/// coordinates, and the frame's corner radii.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowFrame {
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
}

impl WindowFrame {
    pub fn new(bounds: Bounds<Pixels>, corners: Corners<Pixels>) -> Self {
        Self { bounds, corners }
    }

    /// The whole viewport with square corners.
    pub fn of(window: &Window) -> Self {
        Self::new(
            Bounds::new(Point::default(), window.viewport_size()),
            Corners::default(),
        )
    }

    /// The area a modal scrim covers.
    pub fn bounds(&self) -> Bounds<Pixels> {
        self.bounds
    }

    pub fn corners(&self) -> Corners<Pixels> {
        self.corners
    }
}

/// The frame a plugin of the window's [`Root`] draws, or the whole viewport
/// with square corners when none does or the window has no `Root`.
///
/// Call it while building elements, not from a root plugin's own hooks, which
/// run while the `Root` renders.
pub fn window_frame(window: &Window, cx: &App) -> WindowFrame {
    window
        .root::<Root>()
        .flatten()
        .and_then(|root| root.read(cx).window_frame(window, cx))
        .unwrap_or_else(|| WindowFrame::of(window))
}
