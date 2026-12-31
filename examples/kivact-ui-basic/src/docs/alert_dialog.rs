//! Catalog page of Alert Dialog: sizes, media, a destructive one and one over a dialog.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::style::TextDecorationLine;
use kivact::ui::{DialogKind, dialog_close};
use kivact::view::span;
use kivact_ui_basic as basic;

use basic::AlertDialogSize;

pub(crate) fn page() -> Page {
    Page::new("alert-dialog", "Alert Dialog", "Components", include_str!("alert_dialog.rs"))
        .description("A question that has to be answered before the page can be used again.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::DialogKind;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "A dialog of DialogKind::AlertModal has no close button and stays when you press outside it.",
            basic_alert,
        ).centered())
        .example(Example::new(
            "small",
            "Small",
            "AlertDialogSize::Sm centers the text and gives the buttons equal widths.",
            small,
        ).centered())
        .example(Example::new(
            "media",
            "With Media",
            "media puts an icon beside the title.",
            with_media,
        ).centered())
        .example(Example::new(
            "small-media",
            "Small With Media",
            "In a small one the icon stands over the title.",
            small_with_media,
        ).centered())
        .example(Example::new(
            "destructive",
            "Destructive",
            "description_spans styles parts of the description.",
            destructive,
        ).centered())
        .example(Example::new(
            "in-dialog",
            "In Dialog",
            "An alert opens over a dialog; the page is dimmed once.",
            in_dialog,
        ).centered())
}

// example: basic
fn basic_alert() -> impl IntoView {
    let alert = dialog("Are you absolutely sure?", signal(false))
        .kind(DialogKind::AlertModal)
        .description("This action cannot be undone. This will permanently delete your account and remove your data from our servers.")
        .footer(|| answers("Cancel", "Continue"));
    alert.attach(button("Default").variant(ButtonVariant::Outline))
}

/// The two buttons of a question, which close the dialog.
fn answers(no: &'static str, yes: &'static str) -> impl IntoView {
    (
        dialog_close(no),
        dialog_close(yes).variant(ButtonVariant::Primary),
    )
}
// end example

// example: small
fn small() -> impl IntoView {
    let alert = dialog("Allow accessory to connect?", signal(false))
        .kind(DialogKind::AlertModal)
        .variant(AlertDialogSize::Sm)
        .description("Do you want to allow the USB accessory to connect to this device?")
        .footer(|| answers("Don't allow", "Allow"));
    alert.attach(button("Small").variant(ButtonVariant::Outline))
}
// end example

// example: media
fn with_media() -> impl IntoView {
    let alert = dialog("Are you absolutely sure?", signal(false))
        .kind(DialogKind::AlertModal)
        .media(|| basic::alert_dialog_media("bluetooth"))
        .description(
            "This will permanently delete your account and remove your data from our servers.",
        )
        .footer(|| answers("Cancel", "Continue"));
    alert.attach(button("Default (Media)").variant(ButtonVariant::Outline))
}
// end example

// example: small-media
fn small_with_media() -> impl IntoView {
    let alert = dialog("Allow accessory to connect?", signal(false))
        .kind(DialogKind::AlertModal)
        .variant(AlertDialogSize::Sm)
        .media(|| basic::alert_dialog_media("bluetooth"))
        .description("Do you want to allow the USB accessory to connect to this device?")
        .footer(|| answers("Don't allow", "Allow"));
    alert.attach(button("Small (Media)").variant(ButtonVariant::Outline))
}
// end example

// example: destructive
fn destructive() -> impl IntoView {
    let alert = dialog("Delete chat?", signal(false))
        .kind(DialogKind::AlertModal)
        .variant(AlertDialogSize::Sm)
        .variant(basic::AlertDialogMediaVariant::Destructive)
        .media(|| basic::alert_dialog_media("trash-2"))
        .description_spans(vec![
            span("This will permanently delete this chat conversation. View "),
            span("Settings")
                .text_decoration(TextDecorationLine::UNDERLINE)
                .text_underline_offset(3),
            span(" delete any memories saved during this chat."),
        ])
        .footer(|| {
            (
                dialog_close("Cancel").variant(ButtonVariant::Ghost),
                dialog_close("Delete").variant(ButtonVariant::Danger),
            )
        });
    alert.attach(button("Delete Chat").variant(ButtonVariant::Danger))
}
// end example

// example: in-dialog
fn in_dialog() -> impl IntoView {
    let around = dialog("Alert Dialog Example", signal(false))
        .description("Click the button below to open an alert dialog.")
        .footer(|| {
                    dialog("Are you absolutely sure?", signal(false))
                .kind(DialogKind::AlertModal)
                .variant(AlertDialogSize::Sm)
                .description("This action cannot be undone. This will permanently delete your account and remove your data from our servers.")
                .footer(|| answers("Cancel", "Continue"))
                .attach(button("Open Alert Dialog"))
        });
    around.attach(button("Open Dialog").variant(ButtonVariant::Outline))
}
// end example
