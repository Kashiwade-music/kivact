//! Role: The pagination recipe state, recipe table and default looks.

use crate::recipe::Look;
use crate::recipe::recipe_table;
use kivact_core::style::{Align, FlexDirection, Style, Theme, style};
use kivact_core::style::{Length, ThemeVar};

/// The gap between the items of a pagination, in logical px.
pub static GAP_VAR: ThemeVar<f64> = ThemeVar::new("pagination.gap", 8.0);
/// [`GAP_VAR`] as a length for a style.
pub const GAP: Length = Length::var(&GAP_VAR);

/// The padding of a pagination, in logical px.
pub static PADDING_VAR: ThemeVar<f64> = ThemeVar::new("pagination.padding", 4.0);
/// [`PADDING_VAR`] as a length for a style.
pub const PADDING: Length = Length::var(&PADDING_VAR);

pub(crate) fn root<S>(t: &Theme, _: &Look<S>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(GAP)
        .padding(PADDING)
        .font_size(t.get(&kivact_core::style::font::SIZE_VAR))
        .color(kivact_core::style::color::TEXT)
}

pub(crate) fn pagination_item(t: &Theme, s: &Look<PaginationItemState>) -> Style {
    style()
        .color(if s.current {
            t.get(&kivact_core::style::color::TEXT_VAR)
        } else {
            t.get(&kivact_core::style::color::TEXT_MUTED_VAR)
        })
        .font_weight(if s.current { 600 } else { 400 })
}

pub(crate) fn pagination_arrow(_: &Theme, _: &Look<PaginationItemState>) -> Style {
    style().size(16, 16).flex_shrink(0)
}

pub(crate) fn pagination_wrapper(_: &Theme, _: &Look<PaginationSummary>) -> Style {
    style().display(kivact_core::style::Display::Contents)
}

/// Actual page cell and selection supplied to the cell recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaginationItemState {
    pub current: bool,
    pub item: PageItem,
    pub mode: PaginationMode,
}

/// Actual inputs for a caller's pagination summary; no duplicate range endpoints are stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaginationSummary {
    /// Zero-based actual page index.
    pub page: usize,
    /// The number of pages.
    pub count: usize,
    /// The number of items, when they are what is counted.
    pub total_items: Option<u64>,
    /// The items on a page; 1 when the pages are counted.
    pub page_size: u32,
    pub has_more: bool,
}

recipe_table! {
    /// Page control and gap recipes.
    PaginationTheme {
        root(root_recipe): () = root,
        item(item_recipe): PaginationItemState = pagination_item,
        /// The icon of an arrow button, or of an ellipsis.
        arrow(arrow_recipe): PaginationItemState = pagination_arrow,
        ellipsis(ellipsis_recipe): () = crate::look_common::part,
        dots(dots_recipe): () = crate::look_common::part,
        controls(controls_recipe): PaginationSummary = pagination_wrapper,
        sizes(sizes_recipe): PaginationSummary = pagination_wrapper,
        input(input_recipe): PaginationSummary = pagination_wrapper,
        summary(summary_recipe): PaginationSummary = crate::look_common::part,
    }
}

/// A cell in a pagination bar; page indices are zero based.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PageItem {
    First,
    Previous,
    Page(usize),
    Ellipsis,
    Next,
    Last,
}

/// What a pagination shows between its previous and next buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaginationMode {
    /// The page numbers, with an ellipsis for the ones left out.
    #[default]
    Pages,
    /// The page and the page count: "2 / 10".
    Compact,
    /// A dot for each page.
    Dots,
    /// A field to type the page number in.
    Input,
    /// Nothing: the buttons stand alone.
    Arrows,
}
