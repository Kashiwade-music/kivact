//! Catalog page of Item: every variant and size, links, groups, bands and pictures.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{ItemRow, item_list, item_row};
use kivact::view::Asset;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    let page = Page::new("item", "Item", "Components", include_str!("item.rs"))
        .description("A row with a picture or an icon, a title, a description and actions. Items stand alone or in an item_list.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{item_list, item_row};\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "default",
            "Default",
            "Only the title is required. description, media and actions add the other parts; actions takes one view or a tuple.",
            default,
        ))
        .example(Example::new(
            "outline",
            "Outline",
            "ItemVariant::Outline draws the border. The rows are those of the first example.",
            outline,
        ))
        .example(Example::new(
            "muted",
            "Muted",
            "ItemVariant::Muted fills the row.",
            muted,
        ))
        .example(Example::new(
            "small",
            "Small",
            "ItemSize::Sm keeps the padding and makes pictures smaller.",
            small,
        ))
        .example(Example::new(
            "outline-small",
            "Outline - Small",
            "A variant and a size are given with two variant calls.",
            outline_small,
        ))
        .example(Example::new(
            "muted-small",
            "Muted - Small",
            "The small size with the muted fill.",
            muted_small,
        ))
        .example(Example::new(
            "extra-small",
            "Extra Small",
            "ItemSize::Xs is the most compact row.",
            extra_small,
        ))
        .example(Example::new(
            "outline-extra-small",
            "Outline - Extra Small",
            "The extra small size with a border.",
            outline_extra_small,
        ))
        .example(Example::new(
            "muted-extra-small",
            "Muted - Extra Small",
            "The extra small size with the muted fill.",
            muted_extra_small,
        ));
    bands_and_pictures(links_and_groups(page))
}

fn links_and_groups(page: Page) -> Page {
    page.example(Example::new(
        "link",
        "asChild",
        "With on_press the whole row is pressed, by pointer or keyboard. A button inside it keeps its own press.",
        links,
    ))
    .example(Example::new(
        "outline-link",
        "Outline - asChild",
        "Give the variant to the item_list and all its rows take it.",
        outline_links,
    ))
    .example(Example::new(
        "muted-link",
        "Muted - asChild",
        "Pressable rows with the muted fill.",
        muted_links,
    ))
    .example(Example::new(
        "group",
        "ItemGroup",
        "item_list stacks the rows and tells assistive technology the place of each one.",
        group,
    ))
    .example(Example::new(
        "outline-group",
        "Outline - ItemGroup",
        "A list of outlined rows with icons.",
        outline_group,
    ))
    .example(Example::new(
        "muted-group",
        "Muted - ItemGroup",
        "A list of muted rows with an action each.",
        muted_group,
    ))
    .example(Example::new(
        "separator",
        "ItemSeparator",
        "separated draws a rule between the rows of the list.",
        separated,
    ))
}

fn bands_and_pictures(page: Page) -> Page {
    page.example(Example::new(
        "header",
        "ItemHeader",
        "header is a band across the top of the row.",
        headers,
    ))
    .example(Example::new(
        "footer",
        "ItemFooter",
        "footer is a band across the bottom of the row.",
        footers,
    ))
    .example(Example::new(
        "header-footer",
        "ItemHeader + ItemFooter",
        "Both bands take any view.",
        headers_and_footers,
    ))
    .example(Example::new(
        "image",
        "Default - ItemMedia image",
        "ItemMediaVariant::Image makes the media a square that the picture fills.",
        images,
    ))
    .example(Example::new(
        "outline-image",
        "Outline - ItemMedia image",
        "Pictures in outlined rows.",
        outline_images,
    ))
    .example(Example::new(
        "outline-image-small",
        "Outline - ItemMedia image - Small",
        "The picture follows the size of the row: 32 px for Sm.",
        outline_images_small,
    ))
    .example(Example::new(
        "outline-image-extra-small",
        "Outline - ItemMedia image - Extra Small",
        "24 px for Xs.",
        outline_images_extra_small,
    ))
    .example(Example::new(
        "muted-image",
        "Muted - ItemMedia image",
        "Pictures in muted rows.",
        muted_images,
    ))
}

// example: default
fn default() -> impl IntoView {
    rows(basic::ItemVariant::Default, basic::ItemSize::Default)
}

/// The parts of a row, in every combination.
fn rows(variant: basic::ItemVariant, size: basic::ItemSize) -> impl IntoView {
    let item = move |title| item_row(title).variant(variant).variant(size);
    let compact = |label| button(label).size(ControlSize::Small);
    // The action of the first rows is a button of the default size only in a default row.
    let action = move || {
        button("Action")
            .variant(ButtonVariant::Outline)
            .size(match size {
                basic::ItemSize::Default => ControlSize::Medium,
                basic::ItemSize::Sm | basic::ItemSize::Xs => ControlSize::Small,
            })
    };
    (
        item("Title Only"),
        item("Title + Button").actions(action()),
        item("Title + Description")
            .description("This is a description that provides additional context."),
        item("Title + Description + Button")
            .description("This item includes a title, description, and action button.")
            .actions(action()),
        item("Media + Title").media(icon("inbox")),
        item("Media + Title + Button")
            .media(icon("inbox"))
            .actions(compact("Action")),
        item("Media + Title + Description")
            .media(icon("inbox"))
            .description("This item includes media, title, and description."),
        item("Media + Title + Description + Button")
            .media(icon("inbox"))
            .description(
                "Complete item with all components: media, title, description, and button.",
            )
            .actions(compact("Action")),
        item("Multiple Actions")
            .description("Item with multiple action buttons in the actions area.")
            .actions((
                compact("Cancel").variant(ButtonVariant::Outline),
                compact("Confirm"),
            )),
    )
}
// end example

// example: outline
fn outline() -> impl IntoView {
    rows(basic::ItemVariant::Outline, basic::ItemSize::Default)
}
// end example

// example: muted
fn muted() -> impl IntoView {
    rows(basic::ItemVariant::Muted, basic::ItemSize::Default)
}
// end example

// example: small
fn small() -> impl IntoView {
    rows(basic::ItemVariant::Default, basic::ItemSize::Sm)
}
// end example

// example: outline-small
fn outline_small() -> impl IntoView {
    rows(basic::ItemVariant::Outline, basic::ItemSize::Sm)
}
// end example

// example: muted-small
fn muted_small() -> impl IntoView {
    rows(basic::ItemVariant::Muted, basic::ItemSize::Sm)
}
// end example

// example: extra-small
fn extra_small() -> impl IntoView {
    rows(basic::ItemVariant::Default, basic::ItemSize::Xs)
}
// end example

// example: outline-extra-small
fn outline_extra_small() -> impl IntoView {
    rows(basic::ItemVariant::Outline, basic::ItemSize::Xs)
}
// end example

// example: muted-extra-small
fn muted_extra_small() -> impl IntoView {
    rows(basic::ItemVariant::Muted, basic::ItemSize::Xs)
}
// end example

// example: link
fn links() -> impl IntoView {
    link_list(basic::ItemVariant::Default)
}

fn link_list(variant: basic::ItemVariant) -> impl IntoView {
    let opened = signal(String::new());
    let link =
        move |title: &'static str| item_row(title).on_press(move || opened.set(title.to_owned()));
    item_list((
        link("Title Only (Link)"),
        link("Title + Description (Link)")
            .description("Clickable item with title and description."),
        link("Media + Title (Link)").media(icon("inbox")),
        link("Media + Title + Description (Link)")
            .media(icon("inbox"))
            .description("Complete link item with media, title, and description."),
        link("With Actions (Link)")
            .description("Link item that also has action buttons.")
            .actions(
                button("Share")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Small),
            ),
    ))
    .variant(variant)
}
// end example

// example: outline-link
fn outline_links() -> impl IntoView {
    link_list(basic::ItemVariant::Outline)
}
// end example

// example: muted-link
fn muted_links() -> impl IntoView {
    link_list(basic::ItemVariant::Muted)
}
// end example

// example: group
fn group() -> impl IntoView {
    item_list((
        item_row("Item 1").description("First item in the group."),
        item_row("Item 2").description("Second item in the group."),
        item_row("Item 3").description("Third item in the group."),
    ))
}
// end example

// example: outline-group
fn outline_group() -> impl IntoView {
    item_list((
        item_row("Item 1")
            .media(icon("inbox"))
            .description("First item with icon."),
        item_row("Item 2")
            .media(icon("inbox"))
            .description("Second item with icon."),
        item_row("Item 3")
            .media(icon("inbox"))
            .description("Third item with icon."),
    ))
    .variant(basic::ItemVariant::Outline)
}
// end example

// example: muted-group
fn muted_group() -> impl IntoView {
    let action = || {
        button("Action")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Small)
    };
    item_list((
        item_row("Item 1")
            .description("First item in muted group.")
            .actions(action()),
        item_row("Item 2")
            .description("Second item in muted group.")
            .actions(action()),
        item_row("Item 3")
            .description("Third item in muted group.")
            .actions(action()),
    ))
    .variant(basic::ItemVariant::Muted)
}
// end example

// example: separator
fn separated() -> impl IntoView {
    let folder = |title, description: &'static str| {
        item_row(title)
            .media(icon("inbox"))
            .description(description)
    };
    item_list((
        folder("Inbox", "View all incoming messages."),
        folder("Sent", "View all sent messages."),
        folder("Drafts", "View all draft messages."),
        folder("Archive", "View archived messages."),
    ))
    .variant(basic::ItemVariant::Outline)
    .separated(true)
}
// end example

// example: header
fn headers() -> impl IntoView {
    (
        item_row("Component Library")
            .header(heading("Design System"))
            .description("A comprehensive collection of reusable UI components for building consistent interfaces."),
        item_row("Campaign Analytics")
            .variant(basic::ItemVariant::Outline)
            .header(heading("Marketing"))
            .description("Track performance metrics and engagement rates across all marketing channels."),
        item_row("API Documentation")
            .variant(basic::ItemVariant::Muted)
            .header(heading("Engineering"))
            .description("Complete reference guide for all available endpoints and authentication methods."),
    )
}

fn heading(label: &'static str) -> impl IntoView {
    text(label).style(
        style()
            .font_size(14)
            .line_height(20.0 / 14.0)
            .font_weight(500),
    )
}
// end example

// example: footer
fn footers() -> impl IntoView {
    (
        item_row("Quarterly Report Q4 2024")
            .description("Financial overview including revenue, expenses, and growth metrics for the fourth quarter.")
            .footer(detail("Last updated 2 hours ago")),
        item_row("User Research Findings")
            .variant(basic::ItemVariant::Outline)
            .description("Insights from interviews and surveys conducted with 50+ users across different demographics.")
            .footer(detail("Created by Sarah Chen")),
        item_row("Product Roadmap")
            .variant(basic::ItemVariant::Muted)
            .description("Planned features and improvements scheduled for the next three months.")
            .footer(detail("12 comments")),
    )
}

fn detail(label: &'static str) -> impl IntoView {
    text(label).style(
        style()
            .font_size(14)
            .line_height(20.0 / 14.0)
            .color(basic::MUTED_FOREGROUND),
    )
}
// end example

// example: header-footer
fn headers_and_footers() -> impl IntoView {
    (
        item_row("Website Redesign")
            .header(heading("Team Project"))
            .description("Complete overhaul of the company website with modern design principles and improved user experience.")
            .footer(detail("Updated 5 minutes ago")),
        item_row("Mobile App Development")
            .variant(basic::ItemVariant::Outline)
            .header(heading("Client Work"))
            .description("Building a cross-platform mobile application for iOS and Android with React Native.")
            .footer(detail("Status: In Progress")),
        item_row("API Integration Guide")
            .variant(basic::ItemVariant::Muted)
            .header(heading("Documentation"))
            .description("Step-by-step instructions for integrating third-party APIs with authentication and error handling.")
            .footer(detail("Category: Technical • 3 attachments")),
    )
}
// end example

// example: image
fn images() -> impl IntoView {
    let [project, document, file] = picture_rows();
    (
        project.description("Overview of project settings and configuration."),
        document.description("A document with metadata displayed."),
        file.description("Complete file with image, title, description, and action button."),
    )
}

fn picture_rows() -> [ItemRow; 3] {
    const PROJECT: &[u8] = include_bytes!("../../assets/images/tone-mid.png");
    const DOCUMENT: &[u8] = include_bytes!("../../assets/images/tone-wide.png");
    const FILE: &[u8] = include_bytes!("../../assets/images/tone-dark.png");
    let row = |title, picture| {
        item_row(title)
            .media(image(Asset::from(picture)))
            .variant(basic::ItemMediaVariant::Image)
    };
    let action = |label| button(label).size(ControlSize::Small);
    [
        row("Project Dashboard", PROJECT),
        row("Document", DOCUMENT).actions(action("View").variant(ButtonVariant::Outline)),
        row("File Attachment", FILE).actions(action("Download")),
    ]
}
// end example

// example: outline-image
fn outline_images() -> impl IntoView {
    let [project, document, file] =
        picture_rows().map(|row| row.variant(basic::ItemVariant::Outline));
    (
        project.description("Overview of project settings and configuration."),
        document.description("A document with metadata displayed."),
        file.description("Complete file with image, title, description, and action button."),
    )
}
// end example

// example: outline-image-small
fn outline_images_small() -> impl IntoView {
    let [project, document, file] = picture_rows().map(|row| {
        row.variant(basic::ItemVariant::Outline)
            .variant(basic::ItemSize::Sm)
    });
    (
        project.description("Overview of project settings and configuration."),
        document.description("A document with metadata displayed."),
        file.description("Complete file with image, title, description, and action button."),
    )
}
// end example

// example: outline-image-extra-small
fn outline_images_extra_small() -> impl IntoView {
    picture_rows()
        .map(|row| {
            row.variant(basic::ItemVariant::Outline)
                .variant(basic::ItemSize::Xs)
        })
        .into_iter()
        .collect::<Vec<_>>()
}
// end example

// example: muted-image
fn muted_images() -> impl IntoView {
    let [project, document, file] =
        picture_rows().map(|row| row.variant(basic::ItemVariant::Muted));
    (
        project.description("Overview of project settings and configuration."),
        document.description("A document with metadata displayed."),
        file.description("Complete file with image, title, description, and action button."),
    )
}
// end example
