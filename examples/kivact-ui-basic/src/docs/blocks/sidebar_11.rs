//! Block sidebar-11: a tree of files.

use super::parts::{page_header, placeholder_page};
use kivact::prelude::*;
use kivact::ui::{
    SidebarChevron, sidebar, sidebar_group, sidebar_menu, sidebar_menu_button, sidebar_provider,
};
use kivact_ui_basic as basic;

// example: sidebar-11
/// A file, or a folder with what it holds.
enum Entry {
    File(&'static str),
    Folder(&'static str, &'static [Entry]),
}

use Entry::{File, Folder};

const FILES: [Entry; 10] = [
    Folder(
        "app",
        &[
            Folder(
                "api",
                &[
                    Folder("hello", &[File("route.ts")]),
                    File("page.tsx"),
                    File("layout.tsx"),
                ],
            ),
            Folder("blog", &[File("page.tsx")]),
        ],
    ),
    Folder(
        "components",
        &[
            Folder("ui", &[File("button.tsx"), File("card.tsx")]),
            File("header.tsx"),
            File("footer.tsx"),
        ],
    ),
    Folder("lib", &[File("util.ts")]),
    Folder("public", &[File("favicon.ico"), File("vercel.svg")]),
    File(".eslintrc.json"),
    File(".gitignore"),
    File("next.config.js"),
    File("tailwind.config.js"),
    File("package.json"),
    File("README.md"),
];

const CHANGES: [(&str, &str); 3] = [
    ("README.md", "M"),
    ("api/hello/route.ts", "U"),
    ("app/layout.tsx", "M"),
];

pub(super) fn block() -> impl IntoView {
    let page = column((
        page_header(&["components", "ui"], "button.tsx")
            .style(style().border_bottom(1, basic::BORDER)),
        placeholder_page(),
    ));
    sidebar_provider(signal(true), navigation, page.style(style().flex_grow(1)))
}

fn navigation() -> impl IntoView {
    let changes = CHANGES
        .into_iter()
        .map(|(file, state)| sidebar_menu_button(file).icon(icon("file")).badge(state))
        .collect::<Vec<_>>();
    sidebar().rail(true).content((
        sidebar_group("Changes").content(sidebar_menu(changes)),
        sidebar_group("Files").content(sidebar_menu(tree(&FILES))),
    ))
}

/// One row per entry; a folder's row opens the rows of what it holds.
fn tree(entries: &'static [Entry]) -> Vec<View> {
    entries
        .iter()
        .map(|entry| match *entry {
            File(name) => sidebar_menu_button(name)
                .icon(icon("file"))
                .active(name == "button.tsx")
                .into_view(),
            Folder(name, inside) => sidebar_menu_button(name)
                .icon(icon("folder"))
                .chevron(SidebarChevron::Start)
                .open(signal(matches!(name, "components" | "ui")))
                .sub(tree(inside))
                .into_view(),
        })
        .collect()
}
// end example
