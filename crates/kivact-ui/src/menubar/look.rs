//! Role: The menu bar's recipe table and default look.

use crate::recipe::recipe_table;
use crate::theme::Look;
use kivact_core::custom::PartState;
use kivact_core::style::{Align, FlexDirection, Style, Theme, style};

/// A bordered row of titles.
pub(crate) fn menubar_root(t: &Theme, _: &Look<PartState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(2)
        .padding(t.get(&kivact_core::style::space::XS_VAR))
        .border(1, kivact_core::style::color::BORDER)
        .border_radius(t.get(&kivact_core::style::radius::MD_VAR))
}

recipe_table! {
    /// The recipe of a [`menubar`](super::menubar). Its titles and menus are
    /// drawn with the [`MenuTheme`](crate::theme::MenuTheme), which knows
    /// them by [`MenuKind::Menubar`](crate::theme::MenuKind).
    MenubarTheme {
        /// The row of titles.
        root(root_recipe): PartState = menubar_root,
    }
}
