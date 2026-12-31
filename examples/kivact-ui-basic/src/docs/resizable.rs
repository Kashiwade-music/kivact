//! Catalog page of Resizable: panes whose shares the user changes.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::state::IntoText;
use kivact::ui::{split, split_pane};
use kivact::view::Orientation;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("resizable", "Resizable", "Components", include_str!("resizable.rs"))
        .description("Panes whose shares the user changes by dragging the line between them or with the arrow keys. split takes a signal of one fraction per pane.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::split;")
        .align(PreviewAlign::Fill)
        .example(Example::new("horizontal", "Horizontal", "The panes stand side by side. A double click on the line makes two panes equal.", horizontal))
        .example(Example::new("vertical", "Vertical", "orientation stacks the panes.", vertical))
        .example(Example::new("handle", "With Handle", "grip draws a handle on the line.", with_handle))
        .example(Example::new("nested", "Nested", "A pane can hold a split of its own.", nested))
        .example(Example::new("controlled", "Controlled", "The fractions are your signal, so the app can show, store or change them. split_pane gives a pane its least and greatest share.", controlled))
        .example(Example::new("collapsible", "Collapsible", "A collapsible pane closes when it is dragged far below min_size, and Enter on the line closes and opens it. default_size is the share it starts with and the one a double click gives back.", collapsible))
}

// example: horizontal
fn horizontal() -> impl IntoView {
    let sizes = signal(vec![0.25, 0.75]);
    split(sizes, (pane("Sidebar"), pane("Content"))).style(framed())
}

/// `min-h-[200px] rounded-lg border`.
fn framed() -> Style {
    style()
        .height(200)
        .border(1, basic::BORDER)
        .border_radius(10)
}

/// A pane with a word in its middle.
fn pane(label: impl IntoText) -> impl IntoView {
    column(text(label).style(style().font_size(16).line_height(1.5).font_weight(600))).style(
        style()
            .height(pct(100))
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .padding(24),
    )
}
// end example

// example: vertical
fn vertical() -> impl IntoView {
    let sizes = signal(vec![0.25, 0.75]);
    split(sizes, (pane("Header"), pane("Content")))
        .orientation(Orientation::Vertical)
        .style(framed())
}
// end example

// example: handle
fn with_handle() -> impl IntoView {
    let sizes = signal(vec![0.25, 0.75]);
    split(sizes, (pane("Sidebar"), pane("Content")))
        .grip(true)
        .style(framed().height(202))
}
// end example

// example: nested
fn nested() -> impl IntoView {
    let columns = signal(vec![0.5, 0.5]);
    split(columns, (pane("One"), right_half())).style(framed().height(202))
}

fn right_half() -> impl IntoView {
    let rows = signal(vec![0.25, 0.75]);
    split(rows, (pane("Two"), pane("Three"))).orientation(Orientation::Vertical)
}
// end example

// example: controlled
fn controlled() -> impl IntoView {
    let sizes = signal(vec![0.3, 0.7]);
    let share = move |at: usize| move || format!("{:.0}%", sizes.with(|sizes| sizes[at]) * 100.0);
    let first = split_pane(pane(share(0))).min_size(0.2);
    let second = split_pane(pane(share(1))).min_size(0.3).max_size(0.7);
    split(sizes, (first, second)).style(framed())
}
// end example

// example: collapsible
fn collapsible() -> impl IntoView {
    let sizes = signal(Vec::new());
    let sidebar = split_pane(pane("Sidebar"))
        .default_size(0.3)
        .min_size(0.2)
        .max_size(0.5)
        .collapsible(true);
    split(sizes, (sidebar, pane("Content")))
        .grip(true)
        .style(framed())
}
// end example
