//! Views the blocks share: the header bar, the placeholder content and the brand mark.

use kivact::prelude::*;
use kivact::style::Track;
use kivact::view::{Node, Orientation};
use kivact_ui_basic as basic;

/// A gray stand-in for content.
pub(crate) fn placeholder(radius: f64) -> Node {
    node().style(move || {
        style()
            .background(basic::MUTED.with_alpha(0.5))
            .border_radius(radius)
            .min_width(0)
    })
}

/// Three 16:9 placeholders over a large one: the page of most sidebar blocks.
pub(crate) fn placeholder_page() -> Node {
    let tile = || placeholder(14.0).style(style().aspect_ratio(16.0 / 9.0));
    column((
        grid((tile(), tile(), tile())).style(
            style()
                .grid_template_columns(Track::repeat(3, Track::fr(1)))
                .gap(16),
        ),
        placeholder(14.0).style(style().flex_grow(1)),
    ))
    .style(style().flex_grow(1).min_height(0).gap(16).padding(16))
}

/// A page of 24 placeholder rows that scrolls.
pub(crate) fn placeholder_rows() -> impl IntoView {
    let rows = (0..24)
        .map(|_| placeholder(10.0).style(style().height(48).flex_shrink(0)))
        .collect::<Vec<_>>();
    scroll(column(rows).style(style().gap(16).padding(16)))
        .style(style().flex_grow(1).min_height(0))
}

/// The short upright line between the parts of a header bar.
pub(crate) fn divider() -> impl IntoView {
    basic::separator()
        .orientation(Orientation::Vertical)
        .style(style().height(16).align_self(Align::Center))
}

/// The path to `current`, the page on show.
pub(crate) fn trail(path: &[&'static str], current: &'static str) -> impl IntoView {
    let items = path
        .iter()
        .chain([&current])
        .map(|&label| ListItem::new(label, label))
        .collect::<Vec<_>>();
    kivact::ui::breadcrumb(items)
}

/// A bar over the page: 64 px high, its parts 8 px apart.
pub(crate) fn header_bar(parts: impl IntoView) -> Node {
    row(parts).style(
        style()
            .height(64)
            .flex_shrink(0)
            .align_items(Align::Center)
            .gap(8)
            .padding_x(16),
    )
}

/// The header bar of a page beside a sidebar: the trigger and the path.
pub(crate) fn page_header(path: &[&'static str], current: &'static str) -> Node {
    header_bar((
        kivact::ui::sidebar_trigger().style(style().margin_left(-4)),
        divider(),
        row(trail(path, current)).style(style().margin_left(8)),
    ))
}

/// The official blocks' page: the path to "Data Fetching" and the placeholders.
pub(crate) fn data_fetching() -> Node {
    column((
        page_header(&["Build Your Application"], "Data Fetching")
            .style(style().border_bottom(1, basic::BORDER)),
        placeholder_page(),
    ))
    .style(style().flex_grow(1).min_height(0))
}

/// [`data_fetching`] without a line under the header.
pub(crate) fn data_fetching_plain() -> Node {
    column((
        page_header(&["Build Your Application"], "Data Fetching"),
        placeholder_page().style(style().padding_top(0)),
    ))
    .style(style().flex_grow(1).min_height(0))
}

/// The user's picture, or the initials while there is none.
pub(crate) fn user_avatar() -> impl IntoView {
    kivact::ui::avatar("shadcn").fallback_content(|| text("CN"))
}
