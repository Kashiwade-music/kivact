//! Role: Verify the themed menu and menu bar: placement, highlight and choices.
use kivact::interaction::MenuItemState;
use kivact::prelude::*;
use kivact::ui::{disclosure_group, menubar};
use kivact::view::{OverlayAlign, Placement};
use kivact_public_api_tests::support::mount;
use std::time::Duration;

/// A menu whose rows say whether they are highlighted.
fn marked_menu() -> impl IntoView {
    menu(
        "Edit",
        [
            MenuEntry::item("cut", "Cut"),
            MenuEntry::item("copy", "Copy"),
        ],
    )
    .item(
        |entry: Value<MenuEntry<&'static str>>, state: Value<MenuItemState>| {
            text(move || {
                let mark = if state.get().is_highlighted() {
                    "*"
                } else {
                    ""
                };
                format!("{}{mark}", entry.get().label())
            })
            .into_view()
        },
    )
}

#[test]
fn a_menu_the_pointer_opened_highlights_nothing_until_a_row_is_reached() {
    let (screen, ()) = mount(|| ((), marked_menu()));
    let shown = |text: &str| screen.query_by_text(text).is_some();
    screen.get_by_role(Role::Button, "Edit").click();
    assert!(shown("Cut") && shown("Copy"));
    screen.get_by_text("Copy").hover();
    assert!(shown("Cut") && shown("Copy*"));
    screen.press_key(Key::ArrowUp);
    assert!(
        shown("Cut*") && shown("Copy"),
        "the keys take the highlight from the row under the pointer"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_menu_the_keys_opened_highlights_its_first_row() {
    let (screen, ()) = mount(|| ((), marked_menu()));
    screen.get_by_role(Role::Button, "Edit").focus();
    screen.press_key(Key::ArrowDown);
    assert!(screen.query_by_text("Cut*").is_some());
    screen.press_key(Key::ArrowDown);
    assert!(screen.query_by_text("Cut").is_some());
    assert!(screen.query_by_text("Copy*").is_some());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_menu_opens_where_its_placement_says_and_as_wide_as_asked() {
    let (screen, ()) = mount(|| {
        (
            (),
            row(menu("Edit", [MenuEntry::item("cut", "Cut")])
                .placement(Placement::Below.align(OverlayAlign::End).offset(12.0))
                .width(160.0))
            .style(style().padding_left(200)),
        )
    });
    let button = screen.get_by_role(Role::Button, "Edit");
    let anchor = button.rect().unwrap();
    button.click();
    screen.advance(Duration::from_millis(500));
    let surface = screen.get_by_role(Role::Menu, "Edit").rect().unwrap();
    assert!((surface.width - 160.0).abs() <= 1.0, "{surface:?}");
    assert!(
        (surface.x + surface.width - anchor.x - anchor.width).abs() <= 1.0,
        "{surface:?} {anchor:?}"
    );
    assert!(
        (surface.y - anchor.y - anchor.height - 12.0).abs() <= 1.0,
        "{surface:?} {anchor:?}"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_menu_bar_reports_the_choices_of_each_of_its_menus() {
    let (screen, chosen) = mount(|| {
        let chosen = signal(Vec::<&'static str>::new());
        let choose = move |key: &'static str| chosen.update(|keys| keys.push(key));
        (
            chosen,
            menubar([
                menu("File", [MenuEntry::item("new", "New")]).on_activate(choose),
                menu("Edit", [MenuEntry::item("undo", "Undo")]).on_activate(choose),
            ]),
        )
    });
    screen.get_by_role(Role::MenuItem, "File").click();
    screen.get_by_role(Role::MenuItem, "New").click();
    screen.get_by_role(Role::MenuItem, "File").click();
    screen.press_key(Key::ArrowRight);
    assert!(screen.query_by_role(Role::MenuItem, "New").is_none());
    screen.get_by_role(Role::MenuItem, "Undo").click();
    assert_eq!(chosen.get_untracked(), ["new", "undo"]);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn an_inset_row_lines_up_with_the_rows_that_have_a_mark() {
    let (screen, ()) = mount(|| {
        (
            (),
            menu(
                "View",
                [
                    MenuEntry::checkbox("bar", "Bar", true),
                    MenuEntry::checkbox("inset", "Inset bar", true).inset(true),
                    MenuEntry::item("zoom", "Zoom").inset(true),
                ],
            ),
        )
    });
    screen.get_by_role(Role::Button, "View").click();
    let left = |name: &str| screen.get_by_text(name).rect().unwrap().x;
    assert_eq!(left("Bar"), left("Inset bar"));
    assert_eq!(left("Bar"), left("Zoom"));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_disabled_disclosure_item_does_not_open() {
    let (screen, open) = mount(|| {
        let open = signal(None);
        (
            open,
            disclosure_group(
                [
                    kivact::ui::DisclosureItem::new("a", "Alpha", || text("Alpha body")),
                    kivact::ui::DisclosureItem::new("b", "Beta", || text("Beta body"))
                        .disabled(true),
                ],
                open,
            ),
        )
    });
    let beta = screen.get_by_role(Role::Button, "Beta");
    assert!(beta.is_disabled());
    beta.force_click();
    assert_eq!(open.get_untracked(), None);
    screen.get_by_role(Role::Button, "Alpha").click();
    assert_eq!(open.get_untracked(), Some("a"));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
