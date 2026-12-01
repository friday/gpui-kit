use gpui::{AbsoluteLength, App, Pixels, px, rems};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ActiveTheme as _;

/// How popup menus are sized and shaped, for every menu the app opens,
/// including the ones components open on their own.
///
/// The defaults draw menus as the kit always has, but for a separator 1px
/// thick rather than 2px.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct MenuSettings {
    /// The space between a menu's edges and its items, default 0.25rem.
    pub padding: AbsoluteLength,
    /// The height of an item in a menu of the default size, default 1.625rem.
    pub item_height: AbsoluteLength,
    /// The height of an item in a small menu, default 1.25rem.
    pub small_item_height: AbsoluteLength,
    /// The corner radius of an item, or `None` for the theme's radius, up to
    /// 8px. Zero draws square items.
    pub item_radius: Option<Pixels>,
    /// The corner radius of a menu, or `None` for the theme's radius.
    pub radius: Option<Pixels>,
    /// Whether a separator stops where the items do, rather than running
    /// through the padding to the menu's edges, default false.
    pub inset_separators: bool,
    /// The thickness of a separator, default 1px.
    pub separator_width: Pixels,
}

impl Default for MenuSettings {
    fn default() -> Self {
        Self {
            padding: rems(0.25).into(),
            item_height: rems(1.625).into(),
            small_item_height: rems(1.25).into(),
            item_radius: None,
            radius: None,
            inset_separators: false,
            separator_width: px(1.),
        }
    }
}

impl MenuSettings {
    /// The corner radius of an item in a menu of the default size.
    pub fn resolved_item_radius(&self, cx: &App) -> Pixels {
        self.item_radius
            .unwrap_or_else(|| cx.theme().radius.min(px(8.)))
    }

    /// The corner radius of a menu.
    pub fn resolved_radius(&self, cx: &App) -> Pixels {
        self.radius.unwrap_or(cx.theme().radius)
    }
}
