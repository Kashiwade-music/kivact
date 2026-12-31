//! Role: Verify semantic static collections through the public UI builders.
use kivact::prelude::*;
use kivact::ui::{
    ItemPosition, item_list, item_row, table, table_body, table_cell, table_footer, table_head,
    table_header, table_row,
};
use kivact::view::A11yAction;
use kivact_public_api_tests::support::mount;

#[test]
fn static_table_exposes_rows_and_cells() {
    let (screen, span) = mount(|| {
        let span = signal(2usize);
        (
            span,
            table((
                table_header(table_row((
                    table_head("Name").name("Name"),
                    table_head("Amount").name("Amount"),
                ))),
                table_body(table_row((
                    table_cell("Invoice").name("Invoice"),
                    table_cell("42").name("Total").align(TextAlign::End),
                ))),
                table_footer(table_row(
                    table_cell("Summary").name("Summary").col_span(span),
                )),
            ))
            .name("Invoices"),
        )
    });
    let table = screen.within(screen.get_by_role(Role::Table, "Invoices"));
    assert_eq!(table.all_by_role(Role::RowGroup, "").len(), 3);
    assert_eq!(table.all_by_role(Role::Row, "").len(), 3);
    table.get_by_role(Role::ColumnHeader, "Name");
    table.get_by_role(Role::Cell, "Invoice");
    assert_eq!(
        table.get_by_role(Role::Cell, "Summary").column_span(),
        Some(2)
    );
    span.set(0);
    screen.run_until_idle();
    assert_eq!(
        table.get_by_role(Role::Cell, "Summary").column_span(),
        Some(1)
    );
    assert!(screen.query_by_role(Role::Grid, "Invoices").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn item_list_exposes_list_semantics() {
    let (screen, presses) = mount(|| {
        let presses = signal(0);
        (
            presses,
            item_list((
                item_row("First")
                    .media(text("1"))
                    .description("Details")
                    .actions(button("Inspect")),
                item_row("Second")
                    .header(text("Header"))
                    .footer(text("Footer"))
                    .on_press(move || presses.update(|n| *n += 1)),
            ))
            .name("Items"),
        )
    });
    let list = screen.within(screen.get_by_role(Role::List, "Items"));
    list.get_by_role(Role::ListItem, "First");
    list.get_by_role(Role::Button, "Inspect");
    let second = list.get_by_role(Role::ListItem, "Second");
    second.focus();
    second.press_key(Key::Enter);
    second.press_key(Key::Space);
    second.a11y(A11yAction::Activate);
    assert_eq!(presses.get_untracked(), 3);
    assert!(screen.query_by_role(Role::ListBox, "Items").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_separated_item_list_counts_only_its_rows() {
    let screen = kivact::test::render(|| {
        item_list((item_row("First"), item_row("Second"), item_row("Third"))).separated(true)
    });
    assert_eq!(screen.all_by_role(Role::Separator, "").len(), 2);
    let last = screen.get_by_role(Role::ListItem, "Third");
    assert_eq!((last.pos_in_set(), last.set_size()), (Some(3), Some(3)));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn an_item_row_keeps_no_room_for_a_marker_it_does_not_have() {
    let (screen, marker) = mount(|| {
        let marker = signal(kivact::ui::ItemListMarker::None);
        (
            marker,
            item_list((item_row("Plain"), item_row("Own").marker(text("*")))).marker(marker),
        )
    });
    let left = |name: &str| screen.get_by_text(name).rect().expect("laid out").x;
    let bare = left("Plain");
    assert!(left("Own") > bare);
    screen.get_by_text("*");
    marker.set(kivact::ui::ItemListMarker::Decimal);
    screen.run_until_idle();
    screen.get_by_text("1.");
    assert!(left("Plain") > bare);
    assert!(
        screen.query_by_text("2.").is_none(),
        "the row's own marker replaces the list's"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn item_list_positions_and_delegation_use_the_actual_children() {
    let (screen, presses) = mount(|| {
        let presses = signal(0);
        let target = node_ref();
        (
            presses,
            item_list((
                item_row("Delegate").delegate_to(target).actions(
                    button("Inspect target").node_ref(target).on_press(move || {
                        presses.update(|count| *count += 1);
                    }),
                ),
                item_row("Explicit position").position(ItemPosition { index: 4, count: 8 }),
            ))
            .header(text("Documents"))
            .marker(kivact::ui::ItemListMarker::Decimal)
            .start(3),
        )
    });
    let list = screen.get_by_role(Role::List, "");
    let labels = list.labelled_by();
    assert_eq!(labels.len(), 1);
    screen
        .within(labels[0])
        .get_by_role(Role::Text, "Documents");
    let first = screen.get_by_role(Role::ListItem, "Delegate");
    assert_eq!(first.pos_in_set(), Some(1));
    assert_eq!(first.set_size(), Some(2));
    let explicit = screen.get_by_role(Role::ListItem, "Explicit position");
    assert_eq!(explicit.pos_in_set(), Some(5));
    assert_eq!(explicit.set_size(), Some(8));
    first.click();
    assert_eq!(presses.get_untracked(), 1);
    assert!(
        screen
            .get_by_role(Role::Button, "Inspect target")
            .is_focused()
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_dynamic_list_of_cells_or_rows_without_places_is_reported() {
    let names = || signal(vec!["Ada", "Grace"]);
    let shares_a_place = |screen: &kivact::test::Screen| {
        let errors = screen.errors();
        errors
            .iter()
            .any(|error| format!("{error:?}").contains("shares its place"))
    };
    let screen = kivact::test::render(move || {
        let cells = for_each(
            names(),
            |name| *name,
            |name: Signal<&'static str>| table_cell(name.get_untracked()),
        );
        table(table_body(table_row(cells))).name("Names")
    });
    assert!(shares_a_place(&screen), "{:?}", screen.errors());
    let screen = kivact::test::render(move || {
        item_list(for_each(
            names(),
            |name| *name,
            |name: Signal<&'static str>| item_row(name.get_untracked()),
        ))
    });
    assert!(shares_a_place(&screen), "{:?}", screen.errors());
    let screen = kivact::test::render(move || {
        item_list(for_each(
            names(),
            |name| *name,
            |name: Signal<&'static str>| {
                let index = usize::from(name.get_untracked() == "Grace");
                item_row(name.get_untracked()).position(ItemPosition { index, count: 2 })
            },
        ))
    });
    let grace = screen.get_by_role(Role::ListItem, "Grace");
    assert_eq!((grace.pos_in_set(), grace.set_size()), (Some(2), Some(2)));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_modifiers_of_an_item_list_go_to_the_list_with_and_without_a_header() {
    let screen = kivact::test::render(|| {
        let list = |id: &'static str| {
            item_list((item_row("First"), item_row("Second")))
                .test_id(id)
                .style(style().width(240))
        };
        column((list("bare"), list("headed").header(text("Documents"))))
    });
    for id in ["bare", "headed"] {
        let list = screen.get_by_test_id(id);
        assert_eq!(list.role(), Some(Role::List), "{id}");
        assert_eq!(list.rect().expect("laid out").width, 240.0, "{id}");
        assert_eq!(
            screen
                .within(list)
                .all_by_role(Role::ListItem, "First")
                .len(),
            1
        );
    }
    let headed = screen.get_by_test_id("headed");
    screen.within(headed).get_by_text("Documents");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
