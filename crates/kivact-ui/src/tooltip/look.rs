//! Role: The tooltip recipe state, recipe table and default looks.

use crate::recipe::recipe_table;
use crate::theme::Look;
use kivact_core::custom::PartState;
use kivact_core::style::{Align, Position, Style, Theme, style};
use kivact_core::view::{OverlayAlign, Placement, SurfacePlacement};

/// The state of a tooltip's surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipState {
    pub input: PartState,
    pub open: bool,
    /// The side of its trigger it was asked to show on.
    pub side: Placement,
    /// Key caps follow the label.
    pub shortcut: bool,
}

pub(crate) fn tooltip(t: &Theme, _: &Look<TooltipState>) -> Style {
    popup(t)
}

/// The small framed box of a tooltip and a hover card.
pub(crate) fn popup(t: &Theme) -> Style {
    style()
        .padding_x(8)
        .padding_y(4)
        .background(kivact_core::style::color::SURFACE)
        .border(1, kivact_core::style::color::BORDER)
        .border_radius(t.get(&kivact_core::style::radius::SM_VAR))
        .font_size(t.get(&kivact_core::style::font::SIZE_SMALL_VAR))
}

/// No arrow: an empty box out of the layout.
pub(crate) fn no_arrow(_: &Theme, _: &Look<TooltipArrowState>) -> Style {
    style().position(Position::Absolute)
}

/// The label and the key caps side by side, centred, 8 px apart.
pub(crate) fn shortcut_row(_: &Theme, _: &Look<TooltipState>) -> Style {
    style().gap(8).align_items(Align::Center)
}

/// Where a tooltip's arrow points, for the tooltip's arrow recipe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipArrowState {
    /// The side of the trigger the tooltip shows on (base-ui's
    /// `data-side`): `Top` when it is above the trigger, so the arrow sits
    /// at the tooltip's bottom edge. It follows the host's flip once the
    /// tooltip is placed; before that, it is the requested placement.
    pub side: kivact_core::geometry::Edge,
    /// Where the trigger's centre is along that edge, in logical pixels
    /// from the tooltip's left (`Top`, `Bottom`) or top (`Left`, `Right`)
    /// edge, within the tooltip.
    pub offset: f64,
}

recipe_table! {
    /// The recipes of a [`tooltip`](super::tooltip).
    TooltipTheme {
        surface(surface_recipe): TooltipState = tooltip,
        /// The arrow toward the trigger: an absolutely positioned box in the
        /// surface, given the side the tooltip shows on and where the
        /// trigger's centre is along that edge. The default draws no arrow.
        arrow(arrow_recipe): TooltipArrowState = no_arrow,
        /// The row of the label and the key caps of a tooltip with a shortcut.
        shortcut_row(shortcut_row_recipe): TooltipState = shortcut_row,
    }
    settings {
        /// Where the hint shows, as far as the caller's `placement` leaves it
        /// open.
        placement(placement_value): SurfacePlacement =
            Placement::Above.align(OverlayAlign::Center).offset(4.0),
    }
}
