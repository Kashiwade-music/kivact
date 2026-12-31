//! Catalog page of Marker: notes, rules, separators, and markers that open more.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::geometry::Edge;
use kivact::interaction::use_toaster;
use kivact::prelude::*;
use kivact::style::FlexDirection;
use kivact::ui::{DialogKind, dialog_close, disclosure, link_span, link_text, spinner};
use kivact::view::{rich_text, span};
use kivact_ui_basic as basic;
use kivact_ui_basic::MarkerVariant;

pub(crate) fn page() -> Page {
    Page::new("marker", "Marker", "Components", include_str!("marker.rs"))
        .description("Displays an inline status, system note, bordered row, or labeled separator in a conversation.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "markers",
            "Markers",
            "marker takes a string or a view. icon stands before it, trailing at the end of the row, shimmer shows work in progress, and on_press makes it a button.",
            markers,
        ))
        .example(Example::new(
            "border",
            "Border",
            "MarkerVariant::Border puts a rule under the row.",
            border,
        ))
        .example(Example::new(
            "separator",
            "Separator",
            "MarkerVariant::Separator fills both sides of the content with a rule.",
            separator,
        ))
        .example(Example::new(
            "accordion",
            "Accordion",
            "A disclosure folds the details of a step.",
            accordion,
        ))
        .example(Example::new(
            "drawer",
            "Drawer",
            "A button in a separator opens the details in a drawer.",
            drawer,
        ))
}

// example: markers
fn markers() -> impl IntoView {
    let toaster = use_toaster();
    column((
        basic::marker("A default marker"),
        basic::marker("Marker with icon").icon(icon("file-text")),
        basic::marker("Marker with a spinner").icon(spinner()),
        basic::marker(basic::shimmer("Marker with shimmer effect")).icon(spinner()),
        basic::marker(basic::shimmer("Thinking...")),
        basic::marker("Marker as a link")
            .variant(MarkerVariant::Link)
            .icon(icon("git-branch"))
            .on_press(|| {}),
        basic::marker("Marker as a button")
            .icon(icon("clock"))
            .end(icon("chevron-right"))
            .on_press(move || {
                toaster.push(Toast::new("You clicked the button"));
            }),
        basic::marker("Rhea joined the chat").icon(icon("circle-user")),
        basic::marker(rich_text(vec![
            span("Olivia Rose").font_weight(500),
            span(" left the chat"),
        ]))
        .style(style().justify_content(Justify::Center)),
        basic::marker("Marker with icon at the top")
            .icon(icon("file-text"))
            .style(style().flex_direction(FlexDirection::Column)),
    ))
    .style(style().width(pct(100)).gap(32))
}
// end example

// example: border
fn border() -> impl IntoView {
    let step = |label: &'static str, glyph: &'static str| {
        basic::marker(label)
            .variant(MarkerVariant::Border)
            .icon(icon(glyph))
    };
    column((
        step("Switched to release-candidate", "git-branch"),
        step("Reviewed 8 related files", "search"),
        step("Opened implementation notes", "file-text"),
    ))
    .style(style().width(pct(100)).gap(12))
}
// end example

// example: separator
fn separator() -> impl IntoView {
    column((
        basic::marker("Worked for 42s").variant(MarkerVariant::Separator),
        basic::marker("Compacting conversation")
            .variant(MarkerVariant::Separator)
            .icon(spinner()),
        basic::marker(basic::shimmer("Reading 4 files")).variant(MarkerVariant::Separator),
        basic::marker("Conversation compacted")
            .variant(MarkerVariant::Separator)
            .icon(icon("check")),
        basic::marker(link_text((
            "With a ",
            link_span("link to learn more", || {}),
        )))
        .variant(MarkerVariant::Separator),
        basic::marker(
            button("Button")
                .variant(ButtonVariant::Outline)
                .icon(icon("git-branch")),
        )
        .variant(MarkerVariant::Separator),
    ))
    .style(style().width(pct(100)).gap(32))
}
// end example

// example: accordion
fn accordion() -> impl IntoView {
    disclosure("Worked for 42s", signal(false), || {
            text("The user asked for a list of all the files in the current directory. The assistant responded with a list of all the files in the current directory.")
                .style(style().font_size(14).color(basic::MUTED_FOREGROUND))
    })
    .title_content(basic::marker("Worked for 42s").icon(icon("clock")))
    .animated(true)
}
// end example

// example: drawer
fn drawer() -> impl IntoView {
    let open = signal(false);
    let file = |path: &'static str| {
        row((
            text(path).style(style().single_line()),
            text("read").style(style().color(basic::MUTED_FOREGROUND)),
        ))
        .style(
            style()
                .align_items(Align::Center)
                .justify_content(Justify::SpaceBetween)
                .gap(16)
                .padding_x(12)
                .padding_y(8)
                .border(1, basic::BORDER)
                .font_size(14),
        )
    };
    column((
        basic::marker(
            button("Explored 4 files")
                .variant(ButtonVariant::Outline)
                .icon(icon("search"))
                .on_press(move || open.set(true)),
        )
        .variant(MarkerVariant::Separator),
        dialog("File Activity", open)
            .kind(DialogKind::Drawer(Edge::Right))
            .description("Files read while preparing the response.")
            .content(move || {
                column((
                    file("app/chat/page.tsx"),
                    file("components/message.tsx"),
                    file("lib/ai.ts"),
                ))
                .style(style().gap(12))
            })
            .footer(|| dialog_close("Close")),
    ))
    .style(style().width(pct(100)))
}
// end example
