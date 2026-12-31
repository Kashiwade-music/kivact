//! Catalog page of Collapsible: a region that a control of yours shows and hides.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::use_disclosure;
use kivact::motion::{Easing, Transition};
use kivact::prelude::*;
use kivact::style::{Icon, TransitionProp};
use kivact::ui::{card, disclosure};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("collapsible", "Collapsible", "Components", include_str!("collapsible.rs"))
        .description("A region that a control of yours shows and hides: disclosure with attach. The content is built while it is open.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::disclosure;")
        .align(PreviewAlign::Fill)
        .example(Example::new("tree", "File Tree", "A folder is a disclosure attached to a button; folders hold folders.", file_tree).centered())
        .example(Example::new("settings", "Settings", "use_disclosure gives the parts alone, for a trigger that stands beside its content.", settings).centered())
        .example(Example::new("details", "Without motion", "animated(false) opens at once. Without it the theme decides.", details))
}

// example: tree
/// A file, or a folder with its entries.
enum Entry {
    File(&'static str),
    Folder(&'static str, &'static [Entry]),
}

use Entry::{File, Folder};

static TREE: &[Entry] = &[
    Folder(
        "components",
        &[
            Folder(
                "ui",
                &[
                    File("button.tsx"),
                    File("card.tsx"),
                    File("dialog.tsx"),
                    File("input.tsx"),
                    File("select.tsx"),
                    File("table.tsx"),
                ],
            ),
            File("login-form.tsx"),
            File("register-form.tsx"),
        ],
    ),
    Folder("lib", &[File("utils.ts"), File("cn.ts"), File("api.ts")]),
    Folder(
        "hooks",
        &[
            File("use-media-query.ts"),
            File("use-debounce.ts"),
            File("use-local-storage.ts"),
        ],
    ),
    Folder("types", &[File("index.d.ts"), File("api.d.ts")]),
    Folder(
        "public",
        &[File("favicon.ico"), File("logo.svg"), File("images")],
    ),
    File("app.tsx"),
    File("layout.tsx"),
    File("globals.css"),
    File("package.json"),
    File("tsconfig.json"),
    File("README.md"),
    File(".gitignore"),
];

fn file_tree() -> impl IntoView {
    let shown = signal("explorer");
    card(column(entries(TREE)).style(style().gap(4)))
        .variant(basic::CardSize::Sm)
        .header(
            tabs(
                "Sidebar",
                [
                    ListItem::new("explorer", "Explorer"),
                    ListItem::new("outline", "Outline"),
                ],
                shown,
            )
            .stretch(true)
            .style(style().width(pct(100))),
        )
        .style(style().max_width(256).width(pct(100)).gap(8))
}

/// The 14 px icons of a small button.
fn small_icon() -> Style {
    style().size(14, 14)
}

fn entries(entries: &'static [Entry]) -> Vec<View> {
    entries.iter().map(entry).collect()
}

fn entry(entry: &'static Entry) -> View {
    let wide = style().width(pct(100)).justify_content(Justify::Start);
    match entry {
        File(name) => button(*name)
            .variant(ButtonVariant::Link)
            .size(ControlSize::Small)
            .hide_label(true)
            .children((
                icon("file").style(small_icon().margin_right(4)),
                text(*name),
            ))
            .style(wide.color(basic::FOREGROUND))
            .into_view(),
        Folder(name, inside) => {
            let open = signal(false);
            let chevron = icon("chevron-right").style(move || {
                small_icon()
                    .rotate(if open.get() { 90 } else { 0 })
                    .transition(
                        TransitionProp::Transform,
                        Transition::tween(150, Easing::EaseOut),
                    )
            });
            disclosure(*name, open, || {
                column(entries(inside)).style(style().gap(4).padding_top(4).padding_left(16))
            })
            .attach(
                button(*name)
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Small)
                    .hide_label(true)
                    .children((chevron, icon("folder").style(small_icon()), text(*name)))
                    .style(wide),
            )
            .into_view()
        }
    }
}
// end example

// example: settings
fn settings() -> impl IntoView {
    let open = signal(false);
    let details = use_disclosure(open);
    let toggle = button("Every corner")
        .variant(ButtonVariant::Outline)
        .hide_label(true)
        .icon(icon(move || {
            Icon::named(if open.get() { "minimize" } else { "maximize" })
        }))
        .with_node(move |button| button.part(details.trigger()));
    card(
        row((
            column((
                corners(["Top left", "Top right"]),
                show(open, || corners(["Bottom left", "Bottom right"])),
            ))
            .style(style().gap(8).flex_basis(0).flex_grow(1).min_width(0)),
            toggle,
        ))
        .style(style().gap(8).align_items(Align::Start)),
    )
    .variant(basic::CardSize::Sm)
    .header(basic::card_header("Radius").description("Set the corner radius of the element."))
    .style(style().max_width(320).width(pct(100)))
}

/// Two number fields in a row.
fn corners(names: [&'static str; 2]) -> impl IntoView {
    row(Vec::from(names.map(|name| {
        text_input(signal("0".to_string()))
            .label(name)
            .placeholder("0")
            .style(style().flex_basis(0).flex_grow(1).min_width(0))
            .into_view()
    })))
    .style(style().gap(8))
}
// end example

// example: details
fn details() -> impl IntoView {
    let open = signal(true);
    disclosure("Order details", open, || {
        column((text("2 items"), text("Ships in 2 days"))).style(style().padding_top(8).gap(4))
    })
    .animated(false)
    .attach(
        button("Order details")
            .variant(ButtonVariant::Outline)
            .end(icon("chevrons-up-down")),
    )
    .style(style().width(240))
}
// end example
