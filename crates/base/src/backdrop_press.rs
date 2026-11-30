//! The press handling shared by a modal's full-window backdrop: a dialog's
//! backdrop and a sheet's overlay.

use std::rc::Rc;

use gpui::{
    App, Div, ElementId, Entity, InteractiveElement as _, MouseButton, Pixels, Point, Window,
};

/// How far a press on a backdrop may travel and still be the click that
/// dismisses. A hand rarely holds still, and a move taken as a window move
/// swallows the release.
const DRAG_THRESHOLD: f64 = 6.;

/// Ends the modal a backdrop belongs to.
pub(crate) type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;

/// Whether a backdrop moves and zooms the window itself, as a title bar does.
///
/// Windows moves the window for a press that a backdrop tagged as a drag area
/// lets through, above the dismiss line, through its window-control hit test,
/// and zooms it on a double click there. Linux and macOS ignore that hit test,
/// so the backdrop takes both there. A browser page has no window to move
/// (`start_window_move` does nothing), so holding the press would only lose a
/// click that drifted.
const BACKDROP_DRIVES_WINDOW: bool = cfg!(not(any(target_os = "windows", target_family = "wasm")));

/// A left press on a backdrop, held until the press ends.
///
/// Where [`BACKDROP_DRIVES_WINDOW`], the press is kept until the pointer has
/// gone far enough to mean a drag, and a release before that is still the
/// click that dismisses or zooms.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct BackdropPress {
    /// Where the press landed.
    at: Point<Pixels>,
    /// What its release does, unless the press became a window move.
    click: Click,
}

/// What the release of a backdrop press that did not move the window does.
#[derive(Clone, Copy, PartialEq)]
enum Click {
    /// The press landed at or below the dismiss line of a backdrop that
    /// dismisses.
    Dismiss,
    /// The press is the second of a double click that does not dismiss. A
    /// title bar zooms on that click, so on its release over the backdrop.
    Zoom,
    /// The press is a single click that does not dismiss.
    Nothing,
}

/// The held press of the backdrop under `key`, kept across frames.
pub(crate) fn use_backdrop_press(
    key: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Option<BackdropPress>> {
    window.use_keyed_state(key, cx, |_, _| None)
}

/// Ends a held backdrop press, with no write when nothing is held.
pub(crate) fn clear_press(press: &Entity<Option<BackdropPress>>, cx: &mut App) {
    if press.read(cx).is_some() {
        press.update(cx, |press, _| *press = None);
    }
}

/// Gives `backdrop` the press of a modal's backdrop.
///
/// A left press at or below `dismiss_below_y` ends the modal through
/// `dismiss`, on its release where [`BACKDROP_DRIVES_WINDOW`] and on the press
/// elsewhere. A press above it is the title band's and reaches what lies
/// under the backdrop. Where [`BACKDROP_DRIVES_WINDOW`], the backdrop is the
/// window's handle, as GTK's dimming behind a dialog is: a left press that
/// travels past the threshold moves the window instead, and a double click
/// that does not dismiss zooms it on its release, the way the platform's
/// title bar does. A right press there opens the window manager's window
/// menu, where it has one. With no `dismiss` both work anywhere, and the
/// backdrop closes nothing.
pub(crate) fn hold_backdrop_press(
    backdrop: Div,
    press: Entity<Option<BackdropPress>>,
    dismiss_below_y: Pixels,
    dismiss: Option<Dismiss>,
) -> Div {
    let release = {
        let press = press.clone();
        let dismiss = dismiss.clone();
        move |over_backdrop: bool, window: &mut Window, cx: &mut App| {
            let Some(held) = press.read(cx).as_ref().copied() else {
                return;
            };
            clear_press(&press, cx);
            match held.click {
                Click::Dismiss => {
                    if let Some(dismiss) = &dismiss {
                        dismiss(window, cx);
                    }
                }
                Click::Zoom if over_backdrop => {
                    if cfg!(target_os = "macos") {
                        window.titlebar_double_click();
                    } else {
                        window.zoom_window();
                    }
                }
                Click::Zoom | Click::Nothing => {}
            }
        }
    };
    let release_out = release.clone();
    backdrop
        .on_any_mouse_down({
            let press = press.clone();
            move |event, window, cx| {
                let left = event.button == MouseButton::Left;
                let dismisses = event.position.y >= dismiss_below_y;
                let closes = dismisses && dismiss.is_some();
                // A press that no control in the backdrop took may become a
                // window move, so it waits for its release before it
                // dismisses or zooms. Only the left button owns that gesture.
                let held = left && BACKDROP_DRIVES_WINDOW && !window.default_prevented();
                if left {
                    let at = event.position;
                    let click = if closes {
                        Click::Dismiss
                    } else if event.click_count == 2 {
                        Click::Zoom
                    } else {
                        Click::Nothing
                    };
                    let next = held.then_some(BackdropPress { at, click });
                    if *press.read(cx) != next {
                        press.update(cx, |press, _| *press = next);
                    }
                }
                if event.button == MouseButton::Right
                    && !closes
                    && BACKDROP_DRIVES_WINDOW
                    && !window.default_prevented()
                    && window.window_controls().window_menu
                {
                    window.show_window_menu(event.position);
                }
                if !dismisses {
                    return;
                }
                cx.stop_propagation();
                if left
                    && !held
                    && let Some(dismiss) = &dismiss
                {
                    dismiss(window, cx);
                }
            }
        })
        .capture_any_mouse_up(move |event, window, cx| {
            if BACKDROP_DRIVES_WINDOW && event.button == MouseButton::Left {
                release(true, window, cx);
            }
        })
        // A press that leaves the backdrop ends here without its release: the
        // pointer is over the modal itself or over one opened above it. That
        // release is still the click that dismisses, and the press must not
        // outlive the gesture to move the window on a later drag.
        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
            release_out(false, window, cx)
        })
        .on_mouse_move(move |event, window, cx| {
            if !BACKDROP_DRIVES_WINDOW {
                return;
            }
            let Some(landing) = press.read(cx).as_ref().map(|press| press.at) else {
                return;
            };
            if event.pressed_button != Some(MouseButton::Left) {
                clear_press(&press, cx);
                return;
            }
            if (event.position - landing).magnitude() > DRAG_THRESHOLD {
                clear_press(&press, cx);
                window.start_window_move();
            }
        })
}
