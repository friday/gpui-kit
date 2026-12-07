use gpui::App;

mod app_menu_bar;
mod context_menu;
mod dropdown_menu;
mod menu_item;
mod menu_settings;
mod popup_menu;
mod trigger_focus;

pub use app_menu_bar::AppMenuBar;
pub use context_menu::{ContextMenu, ContextMenuExt, ContextMenuState, ShowContextMenu};
pub(crate) use context_menu::{KeyboardTrigger, open_from_keyboard};
pub use dropdown_menu::DropdownMenu;
pub(crate) use menu_item::MenuItemElement;
pub use menu_settings::MenuSettings;
pub use popup_menu::{PopupMenu, PopupMenuEvent, PopupMenuItem};
pub use trigger_focus::TriggerFocus;

pub(crate) fn init(cx: &mut App) {
    app_menu_bar::init(cx);
    context_menu::init(cx);
    popup_menu::init(cx);
}
