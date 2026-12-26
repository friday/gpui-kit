//! Caret-anchored popups positioned from the input's current-frame geometry.
//!
//! The input stashes fresh caret geometry in its prepaint
//! ([`PrepaintCaretGeometry`]). Popups live inside
//! [`gpui_base::deferred_popup`], so their prepaint runs after the input's
//! prepaint but before its paint; resolving
//! the anchor there puts the popup at the current frame's caret instead of
//! the previous frame's.

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Point, Size, Style, WeakEntity, Window, px,
};

use crate::beyond_window::beyond_window_area;
use crate::input::{EditorState, PrepaintCaretGeometry};

const CARET_GAP: Pixels = px(4.);
/// The room kept between a popup and the right edge of the area it may take.
const EDGE_GAP: Pixels = px(8.);

/// Computes the caret-anchored popup origin from fresh prepaint geometry.
///
/// Shared by the completion and code-action menus so both anchor to the
/// same point: just below the caret, nudged left. The result is in window
/// coordinates, matching where the caret itself is painted.
pub(crate) fn caret_popup_anchor(geometry: PrepaintCaretGeometry) -> Point<Pixels> {
    Point::new(
        geometry.cursor_bounds().origin.x - CARET_GAP,
        caret_top(geometry) + geometry.line_height() + CARET_GAP,
    )
}

fn caret_top(geometry: PrepaintCaretGeometry) -> Pixels {
    geometry.cursor_bounds().origin.y + geometry.scroll_offset().y
}

/// The area a popup at the caret may take: the window, or the area around it
/// for a popup shown beyond the window.
pub(crate) struct PopupRoom(Bounds<Pixels>);

impl PopupRoom {
    /// Valid while the popup's own layer prepaints.
    pub(crate) fn of(window: &Window) -> Self {
        Self(
            beyond_window_area(window)
                .unwrap_or_else(|| Bounds::new(Point::default(), window.viewport_size())),
        )
    }

    /// The width a popup may have at most.
    pub(crate) fn width(&self) -> Pixels {
        self.width_from(self.0.left() + EDGE_GAP)
    }

    /// The width left for a popup that starts at `x`.
    pub(crate) fn width_from(&self, x: Pixels) -> Pixels {
        (self.0.right() - EDGE_GAP - x).max(px(0.))
    }

    /// Where a popup `width` wide starts: at the caret, or as far left of it
    /// as it needs to end before the right edge.
    pub(crate) fn left(&self, anchor_x: Pixels, width: Pixels) -> Pixels {
        anchor_x
            .min(self.0.right() - EDGE_GAP - width)
            .max(self.0.left())
    }
}

/// Moves a popup that does not fit below the caret in `room` above it, when
/// there is more room there, and one that would run past the right edge left.
fn fit_popup_origin(
    anchor: Point<Pixels>,
    popup_size: Size<Pixels>,
    geometry: PrepaintCaretGeometry,
    room: &PopupRoom,
) -> Point<Pixels> {
    let x = room.left(anchor.x, popup_size.width);
    let space_below = room.0.bottom() - anchor.y;
    let space_above = caret_top(geometry) - CARET_GAP - room.0.top();
    if popup_size.height <= space_below || space_above <= space_below {
        return Point::new(x, anchor.y);
    }
    Point::new(
        x,
        (caret_top(geometry) - CARET_GAP - popup_size.height).max(room.0.top()),
    )
}

/// A popup positioned at the caret from the input's current-frame prepaint.
///
/// The content is built in prepaint (not render) from the resolved anchor,
/// so position, hitboxes, accessibility bounds, and width/layout decisions
/// are all consistent with the current frame's caret. Always use inside
/// [`gpui_base::deferred_popup`] so the prepaint runs after the input's prepaint.
pub(crate) struct CaretAnchoredPopup {
    editor: WeakEntity<EditorState>,
    build: Box<dyn Fn(Point<Pixels>, &mut Window, &mut App) -> AnyElement>,
    content: Option<AnyElement>,
}

impl CaretAnchoredPopup {
    pub(crate) fn new(
        editor: WeakEntity<EditorState>,
        build: impl Fn(Point<Pixels>, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            editor,
            build: Box::new(build),
            content: None,
        }
    }
}

impl Element for CaretAnchoredPopup {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        // The real layout happens in prepaint, once the anchor is resolved.
        let layout_id = window.request_layout(Style::default(), [], cx);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(editor) = self.editor.upgrade() else {
            return;
        };
        let Some(geometry) = editor.read(cx).prepaint_caret_geometry() else {
            return;
        };
        let anchor = caret_popup_anchor(geometry);
        let mut content = (self.build)(anchor, window, cx);
        let room = PopupRoom::of(window);
        let size = content.layout_as_root(
            Size {
                width: AvailableSpace::Definite(room.0.size.width),
                height: AvailableSpace::Definite(room.0.size.height),
            },
            window,
            cx,
        );
        let origin = fit_popup_origin(anchor, size, geometry, &room);
        content.prepaint_at(origin, window, cx);
        self.content = Some(content);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(content) = self.content.as_mut() {
            content.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, size};

    use super::*;

    #[test]
    fn a_popup_near_the_right_edge_moves_left_instead_of_losing_width() {
        let room = PopupRoom(Bounds::new(point(px(0.), px(0.)), size(px(800.), px(500.))));

        assert_eq!(room.left(px(100.), px(480.)), px(100.));
        assert_eq!(room.left(px(700.), px(480.)), px(312.));
        // Wider than the room, it starts where the room does.
        assert_eq!(room.left(px(700.), px(900.)), px(0.));
    }
}
