//! Catalog page of Attachment: files, pictures, states, sizes, groups and triggers.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::view::{ImageFit, Orientation};
use kivact_ui_basic as basic;
use kivact_ui_basic::AttachmentStatus;

pub(crate) fn page() -> Page {
    Page::new("attachment", "Attachment", "Components", include_str!("attachment.rs"))
        .description("Displays a file or image attachment with media, metadata, upload state, and actions.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "files",
            "Files",
            "Give attachment the name of the file, an icon, a description and actions. Orientation::Vertical puts the media on top; attachment_group puts attachments in a row that scrolls.",
            files,
        ))
        .example(Example::new(
            "content-only",
            "Content Only",
            "Without an icon or an image the frame holds the text alone. on_press makes the whole attachment a button.",
            content_only,
        ))
        .example(Example::new(
            "states",
            "States",
            "state shows the progress: Idle has a dashed border, Uploading a spinner, Processing a shimmering title and Error the destructive colors.",
            states,
        ))
        .example(Example::new(
            "images",
            "Images",
            "image fills the square with a picture instead of an icon.",
            images,
        ))
        .example(Example::new(
            "image-states",
            "Image States",
            "A picture is dimmed while it is sent or read, and after an error.",
            image_states,
        ))
        .example(Example::new(
            "sizes",
            "Sizes",
            "AttachmentSize sets the media square, the gap and the padding.",
            sizes,
        ))
        .example(Example::new(
            "group",
            "Scrollable Group",
            "The edges of a group fade while more attachments are hidden past them.",
            scrollable_group,
        ))
        .example(Example::new(
            "triggers",
            "Triggers",
            "on_press and the actions are separate buttons: the actions stay reachable.",
            triggers,
        ))
}

/// A picture of the catalog.
fn photo(name: &str) -> &'static [u8] {
    match name {
        "desk" => include_bytes!("../../assets/images/avatar.png"),
        _ => include_bytes!("../../assets/images/landscape.png"),
    }
}

/// A small heading over its content.
fn section(title: &'static str, gap: i32, content: impl IntoView) -> impl IntoView {
    column((
        row(title).style(
            style()
                .padding_x(4)
                .font_size(12)
                .font_weight(500)
                .color(basic::MUTED_FOREGROUND),
        ),
        content.into_view(),
    ))
    .style(style().gap(gap))
}

// example: files
fn files() -> impl IntoView {
    let files = [
        ("sales-dashboard.pdf", "PDF · 2.4 MB", "file-text"),
        ("customer-import.csv", "CSV · 18 KB", "table"),
        ("message-renderer.tsx", "TypeScript · 12 KB", "file-code"),
        ("source-assets.zip", "ZIP · 4.2 MB", "file-archive"),
        ("quarterly-review.key", "Keynote · 9 MB", "presentation"),
    ];
    let attachment = |(name, details, glyph): (&'static str, &'static str, &'static str)| {
        basic::attachment(name)
            .icon(icon(glyph))
            .description(details)
            .actions(icon_button("x", format!("Remove {name}")))
    };
    let rows: Vec<_> = files[..3].iter().map(|file| attachment(*file)).collect();
    let tiles: Vec<_> = files
        .iter()
        .map(|file| attachment(*file).orientation(Orientation::Vertical))
        .collect();
    column((
        section("Horizontal", 8, column(rows).style(style().gap(12))),
        section("Vertical", 8, basic::attachment_group(tiles)),
    ))
    .style(style().width(pct(100)).gap(32))
}
// end example

// example: content-only
fn content_only() -> impl IntoView {
    let removable = |name: &'static str| {
        basic::attachment(name).actions(icon_button("x", format!("Remove {name}")))
    };
    let titles = column((
        removable("React Documentation"),
        removable("Tailwind CSS"),
        basic::attachment("shadcn/ui")
            .size(basic::AttachmentSize::Sm)
            .on_press(|| {})
            .style(style().width(192)),
    ));
    let described = column((
        removable("Building accessible components").description("react.dev · 8 min read"),
        removable("Utility-first CSS framework").description("tailwindcss.com"),
        basic::attachment("Compound components in React")
            .description("ui.shadcn.com/docs")
            .size(basic::AttachmentSize::Sm)
            .on_press(|| {})
            .style(style().max_width(320)),
    ));
    column((
        section("Title", 8, titles.style(style().gap(12))),
        section("Title and Description", 8, described.style(style().gap(12))),
    ))
    .style(style().width(pct(100)).gap(32))
}
// end example

/// An attachment with a button that removes it, and one that retries after an error.
fn removable(
    name: &'static str,
    details: &'static str,
    status: AttachmentStatus,
) -> basic::Attachment {
    let retry = (status == AttachmentStatus::Error)
        .then(|| icon_button("refresh-cw", format!("Retry {name}")));
    basic::attachment(name)
        .description(details)
        .status(status)
        .actions((retry, icon_button("x", format!("Remove {name}"))))
}

// example: states
fn states() -> impl IntoView {
    use AttachmentStatus::{Done, Error, Idle, Processing, Uploading};
    let files = [
        (
            "selected-file.pdf",
            "Ready to upload",
            "Ready",
            "clock",
            Idle,
        ),
        (
            "design-system.zip",
            "Uploading · 64%",
            "Uploading",
            "file",
            Uploading,
        ),
        (
            "market-research.pdf",
            "Processing document",
            "Processing",
            "file-text",
            Processing,
        ),
        (
            "financial-model.xlsx",
            "Upload failed. Try again.",
            "Failed",
            "file-warning",
            Error,
        ),
        (
            "uploaded-report.pdf",
            "Uploaded · 1.8 MB",
            "Done",
            "check",
            Done,
        ),
    ];
    let rows = files.map(|(name, details, _, glyph, status)| {
        removable(name, details, status)
            .icon(icon(glyph))
            .into_view()
    });
    let tiles = files.map(|(name, _, short, glyph, status)| {
        removable(name, short, status)
            .icon(icon(glyph))
            .orientation(Orientation::Vertical)
            .into_view()
    });
    column((
        section(
            "Horizontal",
            12,
            column(Vec::from(rows)).style(style().gap(8)),
        ),
        section("Vertical", 12, basic::attachment_group(Vec::from(tiles))),
    ))
    .style(style().width(pct(100)).gap(32))
}
// end example

/// A picture for the `image` slot, cropped to its square.
fn picture(name: &'static str) -> View {
    image(photo(name))
        .name(name)
        .fit(ImageFit::Cover)
        .style(style().size(pct(100), pct(100)))
        .into_view()
}

// example: images
fn images() -> impl IntoView {
    let photos = [
        ("workspace.png", "PNG · 820 KB", "workspace"),
        ("desk-reference.jpg", "JPG · 1.1 MB", "desk"),
        ("office-reference.jpg", "JPG · 940 KB", "office"),
        ("patio-reference.jpg", "JPG · 1.6 MB", "patio"),
        ("house-exterior.jpg", "JPG · 1.4 MB", "house"),
    ];
    let attachment = |(name, details, photo): (&'static str, &'static str, &'static str)| {
        basic::attachment(name)
            .image(picture(photo))
            .description(details)
            .actions(icon_button("x", format!("Remove {name}")))
            .on_press(|| {})
    };
    let rows: Vec<_> = photos[..3].iter().map(|photo| attachment(*photo)).collect();
    let tiles: Vec<_> = photos
        .iter()
        .map(|photo| attachment(*photo).orientation(Orientation::Vertical))
        .collect();
    column((
        section("Horizontal", 12, column(rows).style(style().gap(8))),
        section("Vertical", 8, basic::attachment_group(tiles)),
    ))
    .style(style().width(pct(100)).gap(32))
}
// end example

// example: image-states
fn image_states() -> impl IntoView {
    let photo = |name, details, photo, state| removable(name, details, state).image(picture(photo));
    let tile = move |name, details, picture, state| {
        photo(name, details, picture, state).orientation(Orientation::Vertical)
    };
    column((
        section(
            "Horizontal",
            12,
            column((
                photo(
                    "office-reference.jpg",
                    "Ready to upload",
                    "office",
                    AttachmentStatus::Idle,
                ),
                photo(
                    "workspace.png",
                    "Uploading · 72%",
                    "workspace",
                    AttachmentStatus::Uploading,
                ),
                photo(
                    "desk-reference.jpg",
                    "Processing image",
                    "desk",
                    AttachmentStatus::Processing,
                ),
                photo(
                    "office-reference.jpg",
                    "Upload failed",
                    "office",
                    AttachmentStatus::Error,
                ),
                photo(
                    "workspace.png",
                    "Uploaded · 1.2 MB",
                    "workspace",
                    AttachmentStatus::Done,
                ),
            ))
            .style(style().gap(8)),
        ),
        section(
            "Vertical",
            8,
            basic::attachment_group((
                tile(
                    "office-reference.jpg",
                    "Ready",
                    "office",
                    AttachmentStatus::Idle,
                ),
                tile(
                    "workspace.png",
                    "Uploading",
                    "workspace",
                    AttachmentStatus::Uploading,
                ),
                tile(
                    "desk-reference.jpg",
                    "Processing",
                    "desk",
                    AttachmentStatus::Processing,
                ),
                tile(
                    "office-reference.jpg",
                    "Failed",
                    "office",
                    AttachmentStatus::Error,
                ),
                tile("workspace.png", "Done", "workspace", AttachmentStatus::Done),
            )),
        ),
    ))
    .style(style().width(pct(100)).gap(32))
}
// end example

// example: sizes
fn sizes() -> impl IntoView {
    column((
        basic::attachment("Default attachment")
            .icon(icon("file-text"))
            .description("PDF · 2.4 MB"),
        basic::attachment("Small attachment")
            .size(basic::AttachmentSize::Sm)
            .icon(icon("file-text"))
            .description("PDF · 2.4 MB"),
        basic::attachment("Extra small attachment")
            .size(basic::AttachmentSize::Xs)
            .icon(icon("file-text")),
    ))
    .style(style().width(pct(100)).gap(12))
}
// end example

// example: group
fn scrollable_group() -> impl IntoView {
    let file = |name: &'static str, details: &'static str| {
        basic::attachment(name)
            .description(details)
            .actions(icon_button("x", format!("Remove {name}")))
    };
    let wide = move |name, details| file(name, details).style(style().width(256));
    let tile = move |name, details| file(name, details).orientation(Orientation::Vertical);
    column((
        basic::attachment_group((
            wide("briefing-notes.pdf", "PDF · 1.4 MB").icon(icon("file-text")),
            wide("workspace.png", "PNG · 820 KB").image(picture("workspace")),
            wide("customers.csv", "CSV · 18 KB").icon(icon("table")),
            wide("renderer.tsx", "TSX · 12 KB").icon(icon("file-code")),
        )),
        basic::attachment_group((
            tile("invoice.pdf", "PDF").icon(icon("file-text")),
            tile("desk.jpg", "JPG").image(picture("desk")),
            tile("assets.zip", "ZIP").icon(icon("file-archive")),
            tile("office.jpg", "JPG").image(picture("office")),
            tile("notes.pdf", "PDF").icon(icon("file-text")),
        )),
    ))
    .style(style().width(pct(100)).gap(16))
}
// end example

// example: triggers
fn triggers() -> impl IntoView {
    let preview = signal(false);
    column((
        restorable(),
        basic::attachment("research-summary.pdf")
            .icon(icon("file-search"))
            .description("Open preview dialog")
            .actions((
                icon_button("copy", "Copy link"),
                icon_button("x", "Remove research-summary.pdf"),
            ))
            .on_press(move || preview.set(true)),
        dialog("research-summary.pdf", preview).description(
            "Attachment triggers can open dialogs while actions remain independently reachable.",
        ),
    ))
    .style(style().width(pct(100)).gap(12))
}

/// An attachment that a button removes and another one brings back.
fn restorable() -> impl IntoView {
    let visible = signal(true);
    let contract = move || {
        basic::attachment("contract-review.pdf")
            .icon(icon("file-text"))
            .description("PDF · 820 KB")
            .actions((
                icon_button("download", "Download attachment"),
                icon_button("x", "Remove attachment").on_press(move || visible.set(false)),
            ))
            .on_press(|| {})
    };
    show(visible, contract).fallback(move || {
        button("Restore attachment")
            .variant(ButtonVariant::Outline)
            .on_press(move || visible.set(true))
    })
}
// end example
