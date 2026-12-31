//! Catalog page of Sheet: a form, one without a close button and the four sides.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::geometry::Edge;
use kivact::platform::window_size;
use kivact::prelude::*;
use kivact::ui::{DialogKind, dialog_close};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("sheet", "Sheet", "Components", include_str!("sheet.rs"))
        .description("A dialog along an edge of the window, for content beside the page.")
        .usage("use kivact::geometry::Edge;\nuse kivact::prelude::*;\nuse kivact::ui::DialogKind;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "form",
            "With Form",
            "A dialog of DialogKind::Sheet with the edge it stands at.",
            with_form,
        ))
        .example(Example::new(
            "no-close-button",
            "No Close Button",
            "closable(false) leaves the button in the corner out.",
            no_close_button,
        ))
        .example(Example::new(
            "sides",
            "Sides",
            "A sheet at the top or the bottom is as high as its content; style limits it.",
            sides,
        ))
}

// example: form
fn with_form() -> impl IntoView {
    let name = signal("Pedro Duarte".to_owned());
    let username = signal("@peduarte".to_owned());
    dialog("Edit profile", signal(false))
        .kind(DialogKind::Sheet(Edge::Right))
        .description("Make changes to your profile here. Click save when you're done.")
        .content(move || {
            basic::field_group((
                field("Name", text_input(name)),
                field("Username", text_input(username)),
            ))
        })
        .footer(|| {
            (
                dialog_close("Save changes").variant(ButtonVariant::Primary),
                dialog_close("Close"),
            )
        })
        .attach(button("Open").variant(ButtonVariant::Outline))
}
// end example

// example: no-close-button
fn no_close_button() -> impl IntoView {
    dialog("No Close Button", signal(false))
        .kind(DialogKind::Sheet(Edge::Right))
        .description("This sheet doesn't have a close button in the top-right corner. You can only close it using the button below.")
        .closable(false)
        .attach(button("No Close Button").variant(ButtonVariant::Outline))
}
// end example

// example: sides
fn sides() -> impl IntoView {
    let side = |label: &'static str, edge: Edge| {
        let window = window_size();
        let sheet = dialog("Edit profile", signal(false))
            .kind(DialogKind::Sheet(edge))
            .description("Make changes to your profile here. Click save when you're done.")
            .content(paragraphs)
            .footer(|| {
                (
                    dialog_close("Save changes").variant(ButtonVariant::Primary),
                    dialog_close("Cancel"),
                )
            });
        let sheet = match edge {
            Edge::Top | Edge::Bottom => {
                sheet.style(move || style().max_height(window.get().height / 2.0))
            }
            Edge::Left | Edge::Right => sheet,
        };
        sheet.attach(button(label).variant(ButtonVariant::Outline))
    };
    row((
        side("Top", Edge::Top),
        side("Right", Edge::Right),
        side("Bottom", Edge::Bottom),
        side("Left", Edge::Left),
    ))
    .style(style().flex_wrap(true).gap(8))
}

fn paragraphs() -> impl IntoView {
    let line = || {
        text("Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.")
            .style(style().margin_bottom(8))
    };
    (0..10).map(|_| line()).collect::<Vec<_>>()
}
// end example
