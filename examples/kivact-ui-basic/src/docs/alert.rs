//! Catalog page of Alert: titles, descriptions, icons, the danger tone and actions.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::Tone;
use kivact::prelude::*;
use kivact::ui::{alert, badge, link_span, link_text};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("alert", "Alert", "Components", include_str!("alert.rs"))
        .description("A message in the page that needs the user's attention. Assistive technology reads it when it appears.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::alert;\nuse kivact::interaction::Tone;")
        .align(PreviewAlign::Fill)
        .example(
            Example::new(
                "basic",
                "Basic",
                "The argument is the title. With an empty title the alert is its description alone.",
                titles,
            ).centered()
            .wide(),
        )
        .example(
            Example::new(
                "icons",
                "With Icons",
                "icon goes to the left of the texts, which wrap. title_content and description_content take rich text.",
                with_icons,
            ).centered()
            .wide(),
        )
        .example(
            Example::new(
                "destructive",
                "Destructive",
                "Tone::Danger draws the message in the destructive color.",
                destructive,
            ).centered()
            .wide(),
        )
        .example(
            Example::new(
                "actions",
                "With Actions",
                "actions go to the top right corner.",
                with_actions,
            ).centered()
            .wide(),
        )
}

/// The column of alerts of every example: 512 px wide.
fn alerts() -> Style {
    style().width(pct(100)).max_width(512).gap(16)
}

/// A line of a list with a dot before it.
fn bullet(line: &'static str) -> impl IntoView {
    row((
        text("•").style(style().width(17).flex_shrink(0)),
        text(line),
    ))
}

// example: basic
fn titles() -> impl IntoView {
    column((
        alert("Success! Your changes have been saved."),
        alert("Success! Your changes have been saved.")
            .description("This is an alert with title and description."),
        alert("").description("This one has a description only. No title. No icon."),
    ))
    .style(alerts())
}
// end example

// example: icons
fn with_icons() -> impl IntoView {
    column((
        alert("Let's try one with icon, title and a link.")
            .icon(icon("circle-alert"))
            .title_content(link_text((
                "Let's try one with icon, title and a ",
                link_span("link", || {}),
                ".",
            ))),
        alert("")
            .icon(icon("circle-alert"))
            .description("This one has an icon and a description only. No title. But it has a link and a second link.")
            .description_content(link_text((
                "This one has an icon and a description only. No title. ",
                link_span("But it has a link", || {}),
                " and a ",
                link_span("second link", || {}),
                ".",
            ))),
        alert("Success! Your changes have been saved")
            .icon(icon("circle-alert"))
            .description("This is an alert with icon, title and description."),
        alert("This is a very long alert title that demonstrates how the component handles extended text content and potentially wraps across multiple lines")
            .icon(icon("circle-alert")),
        alert("")
            .icon(icon("circle-alert"))
            .description("This is a very long alert description that demonstrates how the component handles extended text content and potentially wraps across multiple lines"),
        alert("This is an extremely long alert title that spans multiple lines to demonstrate how the component handles very lengthy headings while maintaining readability and proper text wrapping behavior")
            .icon(icon("circle-alert"))
            .description("This is an equally long description that contains detailed information about the alert. It shows how the component can accommodate extensive content while preserving proper spacing, alignment, and readability across different screen sizes and viewport widths. This helps ensure the user experience remains consistent regardless of the content length."),
    ))
    .style(alerts())
}
// end example

// example: destructive
fn destructive() -> impl IntoView {
    column((
        alert("Something went wrong!")
            .tone(Tone::Danger)
            .icon(icon("circle-alert"))
            .description("Your session has expired. Please log in again."),
        alert("Unable to process your payment.")
            .tone(Tone::Danger)
            .icon(icon("circle-alert"))
            .description("Please verify your billing information and try again.")
            .description_content(column((
                link_text((
                    "Please verify your ",
                    link_span("billing information", || {}),
                    " and try again.",
                ))
                .style(style().margin_bottom(8)),
                bullet("Check your card details"),
                bullet("Ensure sufficient funds"),
                bullet("Verify billing address"),
            ))),
    ))
    .style(alerts())
}
// end example

// example: actions
fn with_actions() -> impl IntoView {
    column((
        alert("The selected emails have been marked as spam.")
            .icon(icon("circle-alert"))
            .actions(button("Undo").size(ControlSize::ExtraSmall)),
        alert("The selected emails have been marked as spam.")
            .icon(icon("circle-alert"))
            .description("This is a very long alert title that demonstrates how the component handles extended text content.")
            .actions(badge("Badge").variant(basic::BadgeVariant::Secondary)),
    ))
    .style(alerts())
}
// end example
