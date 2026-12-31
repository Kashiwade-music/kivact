//! Catalog page of Popover: sides, alignments, a form and one inside a dialog.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{DialogKind, FieldOrientation};
use kivact::view::{OverlayAlign, Placement, SurfacePlacement};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new(
        "popover",
        "Popover",
        "Components",
        include_str!("popover.rs"),
    )
    .description("Content in a small panel at the button that opens it. The page stays in use.")
    .usage("use kivact::prelude::*;\nuse kivact::ui::DialogKind;")
    .align(PreviewAlign::Fill)
    .example(Example::new(
        "basic",
        "Basic",
        "A dialog of DialogKind::Popover, attached to its button.",
        basic_popover,
    ))
    .example(Example::new(
        "sides",
        "Sides",
        "placement chooses the side of the button.",
        sides,
    ))
    .example(Example::new(
        "form",
        "With Form",
        "The focus goes to the first control of the content.",
        with_form,
    ))
    .example(Example::new(
        "alignments",
        "Alignments",
        "align lines the panel up with the button's start or end instead of its middle.",
        alignments,
    ))
    .example(Example::new(
        "in-dialog",
        "In Dialog",
        "A popover in a dialog closes before the dialog does.",
        in_dialog,
    ))
}

// example: basic
fn basic_popover() -> impl IntoView {
    dialog("Dimensions", signal(false))
        .kind(DialogKind::Popover)
        .placement(Placement::Below.align(OverlayAlign::Start))
        .description("Set the dimensions for the layer.")
        .attach(button("Open Popover").variant(ButtonVariant::Outline))
}
// end example

// example: sides
fn sides() -> impl IntoView {
    let side = |name: &'static str, placement: Placement| {
        dialog(name, signal(false))
            .kind(DialogKind::Popover)
            .hide_title(true)
            .placement(placement)
            .style(style().width(160))
            .content(move || text(format!("Popover on {}", name.to_lowercase())))
            .attach(button(name).variant(ButtonVariant::Outline))
    };
    column((
        row((
            side("Inline Start", Placement::Start),
            side("Left", Placement::Start),
            side("Top", Placement::Above),
        ))
        .style(style().flex_wrap(true).gap(8)),
        row((
            side("Bottom", Placement::Below),
            side("Right", Placement::End),
            side("Inline End", Placement::End),
        ))
        .style(style().flex_wrap(true).gap(8)),
    ))
    .style(style().gap(8))
}
// end example

// example: form
fn with_form() -> impl IntoView {
    let width = signal("100%".to_owned());
    let height = signal("25px".to_owned());
    dialog("Dimensions", signal(false))
        .kind(DialogKind::Popover)
        .placement(Placement::Below.align(OverlayAlign::Start))
        .style(style().width(256))
        .description("Set the dimensions for the layer.")
        .content(move || {
            basic::field_group((
                field("Width", text_input(width)).orientation(FieldOrientation::Horizontal),
                field("Height", text_input(height)).orientation(FieldOrientation::Horizontal),
            ))
            .style(style().gap(16))
        })
        .attach(button("Open Popover").variant(ButtonVariant::Outline))
}
// end example

// example: alignments
fn alignments() -> impl IntoView {
    let aligned = |name: &'static str, placement: SurfacePlacement| {
        dialog(name, signal(false))
            .kind(DialogKind::Popover)
            .hide_title(true)
            .placement(placement)
            .style(style().width(160))
            .content(move || text(format!("Aligned to {}", name.to_lowercase())))
            .attach(
                button(name)
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Small),
            )
    };
    row((
        aligned("Start", Placement::Below.align(OverlayAlign::Start)),
        aligned("Center", Placement::Below.align(OverlayAlign::Center)),
        aligned("End", Placement::Below.align(OverlayAlign::End)),
    ))
    .style(style().gap(24))
}
// end example

// example: in-dialog
fn in_dialog() -> impl IntoView {
    dialog("Popover Example", signal(false))
        .description("Click the button below to see the popover.")
        .content(|| {
            let popover = dialog("Popover in Dialog", signal(false))
                .kind(DialogKind::Popover)
                .placement(Placement::Below.align(OverlayAlign::Start))
                .description("This popover appears inside a dialog. Click the button to open it.")
                .attach(button("Open Popover").variant(ButtonVariant::Outline));
            row(popover)
        })
        .attach(button("Open Dialog").variant(ButtonVariant::Outline))
}
// end example
