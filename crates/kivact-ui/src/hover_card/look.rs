//! Role: The hover card recipe state, recipe table and default looks.

use crate::theme::Look;
use crate::tooltip::look::popup;

use crate::recipe::recipe_table;
use kivact_core::style::{Length, ThemeVar};
use kivact_core::style::{Style, Theme};
use kivact_core::view::{OverlayAlign, Placement, SurfacePlacement};

/// The margin a hover card keeps from the viewport's edges, in logical px.
pub static VIEWPORT_MARGIN_VAR: ThemeVar<f64> = ThemeVar::new("hover_card.viewport_margin", 8.0);
/// [`VIEWPORT_MARGIN_VAR`] as a length for a style.
pub const VIEWPORT_MARGIN: Length = Length::var(&VIEWPORT_MARGIN_VAR);

pub(crate) fn hover_card(t: &Theme, _: &Look<HoverCardSurfaceState>) -> Style {
    popup(t)
}

/// The state of a hover card's surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoverCardSurfaceState {
    pub input: kivact_core::custom::PartState,
    pub open: bool,
    /// The side of its trigger it was asked to open on.
    pub side: Placement,
}

recipe_table! {
    /// Theme surface of a hover preview.
    HoverCardTheme {
        surface(surface_recipe): HoverCardSurfaceState = hover_card,
    }
    settings {
        /// Where the preview opens, as far as the caller's `placement` leaves
        /// it open.
        placement(placement_value): SurfacePlacement =
            Placement::Below.align(OverlayAlign::Center).offset(4.0),
    }
}
