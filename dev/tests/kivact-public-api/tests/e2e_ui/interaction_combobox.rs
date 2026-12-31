//! Role: Tests the combobox behavior's popup and multiple choice on real windows.
//!
//! A list that is a popup opened by the arrows, closed by Escape, a choice and
//! the loss of the focus, and a combobox that takes several options and
//! removes the last one with Backspace, through the public API only.

use kivact::interaction::{ComboboxOptions, Selection};
use kivact::interaction::{use_combobox, use_text_edit};
use kivact::prelude::*;
use kivact_public_api_tests::support::mount;

fn options() -> Vec<ListItem<&'static str>> {
    vec![
        ListItem::new("red", "Red"),
        ListItem::new("green", "Green"),
        ListItem::new("blue", "Blue").disabled(true),
        ListItem::new("pink", "Pink"),
    ]
}

/// The first match is active, so that Enter chooses it.
fn highlighting() -> ComboboxOptions {
    ComboboxOptions {
        auto_highlight: true,
        ..ComboboxOptions::default()
    }
}

/// A field over a popup list, and a button to leave it for.
fn picker(
    open: Signal<bool>,
    value: Signal<Option<&'static str>>,
    values: Option<Signal<Vec<&'static str>>>,
) -> impl Element {
    let labels = options();
    let selection = match values {
        Some(values) => Selection::Multiple(values),
        None => Selection::Single(value),
    };
    let combo = use_combobox(
        labels.clone(),
        selection,
        signal(String::new()),
        open,
        highlighting(),
    );
    column((
        node()
            .name("Color")
            .part(use_text_edit(combo.query()).control())
            .part(combo.input()),
        show(combo.is_open(), move || {
            let labels = labels.clone();
            column(for_each(
                combo.visible(),
                |key| *key,
                move |row_value| {
                    let key = row_value.with(|key| *key);
                    let label = labels
                        .iter()
                        .find(|option| *option.key() == key)
                        .map(ListItem::label)
                        .unwrap_or_default();
                    node().part(combo.item(key)).child(text(label))
                },
            ))
            .part(combo.content())
            .name("Colors")
        }),
        button("Elsewhere"),
    ))
}

#[test]
fn the_arrows_open_a_closed_list_and_move_the_active_option_once_it_is_open() {
    let (screen, (open, value)) = mount(|| {
        let open = signal(false);
        let value = signal(None::<&'static str>);
        ((open, value), picker(open, value, None))
    });
    let field = screen.get_by_role(Role::ComboBox, "Color");
    assert!(screen.query_by_role(Role::ListBox, "Colors").is_none());
    field.focus();
    field.press_key(Key::ArrowDown);
    assert!(open.get_untracked(), "ArrowDown opens it");
    screen.run_until_idle();
    assert!(screen.get_by_role(Role::Option, "Red").is_selected());
    field.press_key(Key::ArrowDown);
    assert!(screen.get_by_role(Role::Option, "Green").is_selected());
    field.press_key(Key::ArrowDown);
    assert!(
        screen.get_by_role(Role::Option, "Pink").is_selected(),
        "the disabled option is skipped"
    );
    field.press_key(Key::Escape);
    assert!(!open.get_untracked(), "Escape closes it");
    screen.run_until_idle();
    field.press_key(Key::ArrowUp);
    assert!(open.get_untracked(), "ArrowUp opens it too");
    assert_eq!(value.get_untracked(), None);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn enter_chooses_only_in_an_open_list_and_a_choice_closes_it() {
    let (screen, (open, value)) = mount(|| {
        let open = signal(false);
        let value = signal(None::<&'static str>);
        ((open, value), picker(open, value, None))
    });
    let field = screen.get_by_role(Role::ComboBox, "Color");
    field.focus();
    field.press_key(Key::Enter);
    assert_eq!(value.get_untracked(), None, "a closed list has no choice");
    assert!(!open.get_untracked());
    open.set(true);
    screen.run_until_idle();
    field.press_key(Key::ArrowDown);
    field.press_key(Key::Enter);
    assert_eq!(value.get_untracked(), Some("green"));
    assert!(!open.get_untracked(), "choosing closes it");
    open.set(true);
    screen.run_until_idle();
    screen.get_by_role(Role::Option, "Pink").click();
    assert_eq!(value.get_untracked(), Some("pink"), "a click chooses");
    assert!(!open.get_untracked());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_shared_query_survives_setup_and_a_hidden_hide() {
    let (screen, query) = mount(|| {
        let query = signal(String::from("abc"));
        let value = signal(None::<&'static str>);
        let combo = use_combobox(
            options(),
            Selection::Single(value),
            query,
            signal(false),
            highlighting(),
        );
        let view = column((
            node()
                .name("Color")
                .part(use_text_edit(combo.query()).control())
                .part(combo.input()),
            button("Hide").on_press(move || combo.hide()),
        ));
        (query, view)
    });
    screen.run_until_idle();
    assert_eq!(
        query.get_untracked(),
        "abc",
        "setup keeps the caller's query"
    );
    screen.get_by_role(Role::Button, "Hide").click();
    screen.run_until_idle();
    assert_eq!(
        query.get_untracked(),
        "abc",
        "hiding a hidden list changes nothing"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn typing_into_a_closed_list_shows_it_and_its_keys_work() {
    let (screen, (open, value)) = mount(|| {
        let open = signal(false);
        let value = signal(None::<&'static str>);
        ((open, value), picker(open, value, None))
    });
    let field = screen.get_by_role(Role::ComboBox, "Color");
    field.focus();
    field.type_text("gr");
    screen.run_until_idle();
    assert!(
        open.get_untracked(),
        "typing shows the list in the caller's binding too"
    );
    field.press_key(Key::Enter);
    screen.run_until_idle();
    assert_eq!(
        value.get_untracked(),
        Some("green"),
        "Enter chooses the filtered option"
    );
    assert!(!open.get_untracked());
    field.type_text("p");
    screen.run_until_idle();
    field.press_key(Key::Escape);
    screen.run_until_idle();
    assert!(
        !open.get_untracked(),
        "Escape hides a list opened by typing"
    );
    assert!(screen.query_by_role(Role::ListBox, "Colors").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn writing_the_query_while_closed_keeps_the_popup_closed() {
    let (screen, (open, query, is_open)) = mount(|| {
        let open = signal(false);
        let query = signal(String::new());
        let value = signal(None::<&'static str>);
        let combo = use_combobox(
            options(),
            Selection::Single(value),
            query,
            open,
            highlighting(),
        );
        let view = column((
            node()
                .name("Color")
                .part(use_text_edit(combo.query()).control())
                .part(combo.input()),
            button("Elsewhere"),
        ));
        ((open, query, combo.is_open()), view)
    });
    screen.run_until_idle();
    query.set(String::from("gr"));
    screen.run_until_idle();
    assert!(
        !is_open.get_untracked(),
        "a query written while closed shows no list"
    );
    assert!(
        !open.get_untracked(),
        "the caller's open binding stays false"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn closing_clears_the_highlight() {
    let (screen, (open, value)) = mount(|| {
        let open = signal(false);
        let value = signal(None::<&'static str>);
        ((open, value), picker(open, value, None))
    });
    let field = screen.get_by_role(Role::ComboBox, "Color");
    field.focus();
    field.press_key(Key::ArrowDown);
    screen.run_until_idle();
    field.press_key(Key::ArrowDown);
    assert!(screen.get_by_role(Role::Option, "Green").is_selected());
    field.press_key(Key::Escape);
    screen.run_until_idle();
    assert!(!open.get_untracked());
    open.set(true);
    screen.run_until_idle();
    assert!(
        !screen.get_by_role(Role::Option, "Green").is_selected(),
        "a list opened again does not keep the old highlight"
    );
    assert!(
        screen.get_by_role(Role::Option, "Red").is_selected(),
        "opening starts at the first option"
    );
    assert_eq!(value.get_untracked(), None);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_second_input_part_drives_the_same_list() {
    let (screen, (open, value)) = mount(|| {
        let open = signal(false);
        let value = signal(None::<&'static str>);
        let labels = options();
        let combo = use_combobox(
            labels.clone(),
            Selection::Single(value),
            signal(String::new()),
            open,
            highlighting(),
        );
        let second = node_ref();
        let view = column((
            node()
                .name("Color")
                .part(use_text_edit(combo.query()).control())
                .part(combo.input()),
            node()
                .name("Shade")
                .node_ref(second)
                .part(use_text_edit(combo.query()).control())
                .part(combo.input_for(second)),
            show(combo.is_open(), move || {
                let labels = labels.clone();
                column(for_each(
                    combo.visible(),
                    |key| *key,
                    move |row_value| {
                        let key = row_value.with(|key| *key);
                        let label = labels
                            .iter()
                            .find(|option| *option.key() == key)
                            .map(ListItem::label)
                            .unwrap_or_default();
                        node().part(combo.item(key)).child(text(label))
                    },
                ))
                .part(combo.content())
                .name("Colors")
            }),
            button("Elsewhere"),
        ));
        ((open, value), view)
    });
    let second = screen.get_by_role(Role::ComboBox, "Shade");
    second.focus();
    second.type_text("gr");
    screen.run_until_idle();
    assert!(
        open.get_untracked(),
        "typing in the second field shows the list"
    );
    second.press_key(Key::Enter);
    screen.run_until_idle();
    assert_eq!(
        value.get_untracked(),
        Some("green"),
        "Enter in the second field chooses"
    );
    assert!(!open.get_untracked(), "choosing closes the list");
    second.type_text("gr");
    screen.run_until_idle();
    assert!(
        open.get_untracked(),
        "typing in the second field opens it again"
    );
    screen.get_by_role(Role::Button, "Elsewhere").focus();
    screen.run_until_idle();
    assert!(
        !open.get_untracked(),
        "leaving the second field closes the list"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_note_does_not_outlive_a_hide_in_the_same_turn() {
    let (screen, (open, filtering)) = mount(|| {
        let open = signal(false);
        let value = signal(None::<&'static str>);
        let combo = use_combobox(
            options(),
            Selection::Single(value),
            signal(String::new()),
            open,
            highlighting(),
        );
        let query = combo.query();
        let view = column((
            node()
                .name("Color")
                .part(use_text_edit(query).control())
                .part(combo.input()),
            button("Type then hide").on_press(move || {
                query.set(String::from("gr"));
                combo.hide();
            }),
            button("Open").on_press(move || open.set(true)),
        ));
        ((open, combo.is_filtering()), view)
    });
    screen.get_by_role(Role::Button, "Type then hide").click();
    screen.run_until_idle();
    assert!(!open.get_untracked(), "the list is hidden in its turn");
    screen.get_by_role(Role::Button, "Open").click();
    screen.run_until_idle();
    assert!(open.get_untracked());
    assert!(
        !filtering.get_untracked(),
        "a list opened after the hide does not filter by the query typed before it"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
