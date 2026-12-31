//! Catalog page of Sonner: the toast with one line and with a description.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::use_toaster;
use kivact::prelude::*;

pub(crate) fn page() -> Page {
    Page::new("sonner", "Sonner", "Components", include_str!("sonner.rs"))
        .description("An opinionated toast component. shadcn has two; in this kit both are the toast of the Toast page, which also shows actions, tasks and tones.")
        .usage("use kivact::prelude::*;\nuse kivact::interaction::use_toaster;\nuse kivact::ui::toast_region;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "Push a Toast from any handler.",
            basic_toast,
        ).centered())
        .example(Example::new(
            "description",
            "With Description",
            "description is the second line.",
            with_description,
        ).centered())
}

// example: basic
fn basic_toast() -> impl IntoView {
    button("Show Toast")
        .variant(ButtonVariant::Outline)
        .on_press(|| {
            use_toaster().push(Toast::new("Event has been created"));
        })
}
// end example

// example: description
fn with_description() -> impl IntoView {
    button("Show Toast")
        .variant(ButtonVariant::Outline)
        .on_press(|| {
            use_toaster().push(
                Toast::new("Event has been created").description("Monday, January 3rd at 6:00pm"),
            );
        })
}
// end example
