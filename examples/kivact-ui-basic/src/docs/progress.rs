//! Catalog page of Progress: a bar that shows how far a task is.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::progress;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("progress", "Progress", "Components", include_str!("progress.rs"))
        .description("A bar that shows how far a task is. The value runs from 0 to 1; None is a task of unknown length.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::progress;")
        .align(PreviewAlign::Fill)
        .example(Example::new("bar", "Progress Bar", "The value is a number, a signal or a closure. name says what the bar measures.", bar))
        .example(Example::new("label", "With Label", "label writes a title over the bar and names it; show_value writes the percentage at its end.", with_label))
        .example(Example::new("controlled", "Controlled", "A bar and a slider on one signal.", controlled))
        .example(Example::new("files", "File Upload List", "A bar in each row of a list.", files))
        .example(Example::new("indeterminate", "Indeterminate", "None moves a segment along the track until there is a value to show.", indeterminate))
}

// example: bar
fn bar() -> impl IntoView {
    column((
        progress(Some(0.0)).name("Not started"),
        progress(Some(0.25)).name("A quarter"),
        progress(Some(0.5)).name("Half"),
        progress(Some(0.75)).name("Three quarters"),
        progress(Some(1.0)).name("Done"),
    ))
    .style(style().gap(16).width(pct(100)))
}
// end example

// example: label
fn with_label() -> impl IntoView {
    progress(Some(0.56))
        .label("Upload progress")
        .show_value(true)
}
// end example

// example: controlled
fn controlled() -> impl IntoView {
    let value = signal(50.0);
    column((
        progress(move || Some(value.get() / 100.0)).name("Progress"),
        slider(value).label("Progress").step(1.0),
    ))
    .style(style().gap(16).width(pct(100)))
}
// end example

// example: files
fn files() -> impl IntoView {
    let files = [
        ("document.pdf", 0.45, "2m 30s"),
        ("presentation.pptx", 0.78, "45s"),
        ("spreadsheet.xlsx", 0.12, "5m 12s"),
        ("image.jpg", 1.0, "Complete"),
    ];
    let rows = files.map(|(name, done, left)| {
        row((
            icon("file").style(style().size(20, 20)),
            text(name).style(
                style()
                    .flex_basis(0)
                    .flex_grow(1)
                    .font_size(12)
                    .font_weight(500),
            ),
            progress(Some(done)).name(name).style(style().width(128)),
            basic::muted(left).style(
                style()
                    .width(64)
                    .text_align(TextAlign::End)
                    .line_height(20.0 / 14.0),
            ),
        ))
        .role(Role::ListItem)
        .style(
            style()
                .gap(8)
                .padding_y(9)
                .padding_x(1)
                .align_items(Align::Center),
        )
    });
    column(Vec::from(rows))
        .role(Role::List)
        .name("Uploads")
        .style(style().gap(8).width(pct(100)))
}
// end example

// example: indeterminate
fn indeterminate() -> impl IntoView {
    progress(None).label("Preparing the files")
}
// end example
