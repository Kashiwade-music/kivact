//! Catalog page of Breadcrumb: the trail of pages to the current one.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::breadcrumb;
use kivact::view::{OverlayAlign, Placement};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("breadcrumb", "Breadcrumb", "Components", include_str!("breadcrumb.rs"))
        .description("The trail of pages to the current one. The last item is the current page; the others are links.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::breadcrumb;")
        .align(PreviewAlign::Fill)
        .example(Example::new("basic", "Basic", "on_activate gets the key of the chosen link.", basic_trail).centered())
        .example(Example::new("dropdown", "With Dropdown", "item replaces what an item shows, here with a menu of the pages left out. A disabled item is not a link.", with_dropdown).centered())
        .example(Example::new("link", "With Link", "breadcrumb_ellipsis stands for the pages left out.", with_link).centered())
        .example(Example::new("live", "Live trail", "The items can follow a signal, and separator is the mark between them.", live))
}

// example: basic
fn basic_trail() -> impl IntoView {
    breadcrumb([
        ListItem::new("home", "Home"),
        ListItem::new("components", "Components"),
        ListItem::new("breadcrumb", "Breadcrumb"),
    ])
    .on_activate(|_: &'static str| ())
}

// end example

// example: dropdown
fn with_dropdown() -> impl IntoView {
    let hidden = || {
        menu(
            "Hidden pages",
            [
                MenuEntry::item("docs", "Documentation"),
                MenuEntry::item("themes", "Themes"),
                MenuEntry::item("github", "GitHub"),
            ],
        )
        .placement(Placement::Below.align(OverlayAlign::Start))
        .attach(
            button("Toggle menu")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Small)
                .hide_label(true)
                .icon(icon("ellipsis").style(style().size(16, 16).color(basic::MUTED_FOREGROUND))),
        )
    };
    breadcrumb([
        ListItem::new("home", "Home"),
        ListItem::new("hidden", "Hidden pages").disabled(true),
        ListItem::new("components", "Components"),
        ListItem::new("breadcrumb", "Breadcrumb"),
    ])
    .on_activate(|_: &'static str| ())
    .item(move |item| match *item.key() {
        "hidden" => hidden(),
        _ => text(item.label()).into_view(),
    })
}
// end example

// example: link
fn with_link() -> impl IntoView {
    breadcrumb([
        ListItem::new("home", "Home"),
        ListItem::new("hidden", "Hidden pages").disabled(true),
        ListItem::new("components", "Components"),
        ListItem::new("breadcrumb", "Breadcrumb"),
    ])
    .on_activate(|_: &'static str| ())
    .item(|item| match *item.key() {
        "hidden" => basic::breadcrumb_ellipsis().into_view(),
        _ => text(item.label()).into_view(),
    })
}
// end example

// example: live
fn live() -> impl IntoView {
    let path = signal(vec!["Files", "Projects", "Kivact"]);
    let trail = move || {
        path.get()
            .into_iter()
            .enumerate()
            .map(|(depth, name)| ListItem::new(depth, name))
            .collect::<Vec<_>>()
    };
    breadcrumb(trail)
        .separator(|| text("/"))
        .on_activate(move |depth: usize| path.update(|path| path.truncate(depth + 1)))
}
// end example
