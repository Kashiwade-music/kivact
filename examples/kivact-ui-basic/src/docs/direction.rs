//! Catalog page of Direction: provide a reading direction and read it back.

use catalog_shell::{Example, Page};
use kivact::prelude::*;
use kivact::ui::{breadcrumb, pagination};
use kivact::view::{ReadingDirection, provide_direction, use_direction};

pub(crate) fn page() -> Page {
    Page::new("direction", "Direction", "Components", include_str!("direction.rs"))
        .description("The way a part of the window is read: left to right, or right to left. The components inside follow it: rows start at the right, arrows turn around and the arrow keys move the other way.")
        .usage("use kivact::view::{ReadingDirection, provide_direction, use_direction};")
        .example(Example::new(
            "components",
            "Components",
            "provide_direction takes a direction and a function that builds what follows it.",
            components,
        ))
        .example(Example::new(
            "read",
            "Read the direction",
            "use_direction returns the direction a view of your own is built in.",
            read,
        ))
}

// example: components
fn components() -> impl IntoView {
    let page = signal(1);
    let content = move || {
        column((
            breadcrumb([
                ListItem::new("home", "Home"),
                ListItem::new("components", "Components"),
                ListItem::new("page", "Direction"),
            ])
            .on_activate(|_: &'static str| ()),
            pagination(5, page),
        ))
        .style(style().gap(24).width(pct(100)))
    };
    provide_direction(ReadingDirection::Rtl, content)
}
// end example

// example: read
fn read() -> impl IntoView {
    let direction = || text(format!("{:?}", use_direction()));
    row((
        provide_direction(ReadingDirection::Ltr, direction),
        provide_direction(ReadingDirection::Rtl, direction),
    ))
    .style(style().gap(16))
}
// end example
