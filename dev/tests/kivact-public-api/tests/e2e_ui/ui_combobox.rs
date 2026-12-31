//! Role: Verify the standard combobox family and the touch select sheet.
use kivact::prelude::*;
use kivact::ui::combobox;
use kivact::ui::{ComboboxLayout, SelectPresentation};
use kivact::view::PointerKind;
use kivact_public_api_tests::support::mount;
use std::time::Duration;

#[test]
fn combobox_filters_options_and_selects_many_as_chips() {
    let (screen, (chosen, options)) = mount(|| {
        let chosen = signal(Vec::<&str>::new());
        let options = signal(vec![
            ListItem::new("red", "Red"),
            ListItem::new("green", "Green"),
            ListItem::new("blue", "Blue"),
        ]);
        (
            (chosen, options),
            combobox(options, chosen)
                .label("Colors")
                .layout(ComboboxLayout::chips())
                .auto_highlight(true)
                .style(style().width(300)),
        )
    });
    let input = screen.get_by_role(Role::ComboBox, "Colors");
    input.focus();
    input.type_text("re");
    assert!(screen.query_by_role(Role::Option, "Blue").is_none());
    input.press_key(Key::Enter);
    assert_eq!(chosen.get_untracked(), vec!["red"]);
    screen.get_by_role(Role::Button, "Remove Red");
    input.type_text("gr");
    input.press_key(Key::Enter);
    assert_eq!(chosen.get_untracked(), vec!["red", "green"]);
    screen.get_by_role(Role::Button, "Remove Green");
    input.press_key(Key::Backspace);
    assert_eq!(chosen.get_untracked(), vec!["red"]);
    options.set(vec![ListItem::new("pink", "Pink")]);
    screen.run_until_idle();
    assert_eq!(chosen.get_untracked(), vec!["red"]);
    screen.get_by_role(Role::Button, "Remove Red").click();
    assert!(chosen.get_untracked().is_empty());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn select_touch_opens_the_sheet() {
    let (screen, chosen) = mount(|| {
        let chosen = signal(Some("a"));
        (
            chosen,
            select(
                vec![ListItem::new("a", "Alpha"), ListItem::new("b", "Beta")],
                chosen,
            )
            .label("Team")
            .presentation(SelectPresentation::BottomSheet)
            .style(style().width(280)),
        )
    });
    let input = screen.get_by_role(Role::ComboBox, "Team");
    let rect = input.rect().unwrap();
    let contact = screen.contact_down(
        PointerKind::Touch,
        rect.x + rect.width / 2.0,
        rect.y + rect.height / 2.0,
    );
    assert!(screen.query_by_role(Role::Dialog, "Team").is_none());
    screen.contact_up(contact);
    screen.advance(Duration::from_millis(350));
    screen.get_by_role(Role::Dialog, "Team");
    screen.get_by_role(Role::Option, "Beta").click();
    assert_eq!(chosen.get_untracked(), Some("b"));
    screen.advance(Duration::from_millis(350));
    assert!(screen.query_by_role(Role::Dialog, "Team").is_none());
    input.focus();
    input.press_key(Key::ArrowDown);
    // Closed select arrows change the value; Alt+Down opens its listbox.
    input.press_key_with(
        Key::ArrowDown,
        kivact::view::Modifiers {
            alt: true,
            ..Default::default()
        },
    );
    screen.get_by_role(Role::ListBox, "Team");
    assert!(screen.query_by_role(Role::Dialog, "Team").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn combobox_touch_tap_opens_the_sheet() {
    let (screen, chosen) = mount(|| {
        let chosen = signal(None::<&str>);
        (
            chosen,
            combobox(
                vec![ListItem::new("a", "Alpha"), ListItem::new("b", "Beta")],
                chosen,
            )
            .label("Team")
            .layout(ComboboxLayout::Field {
                toggle: true,
                presentation: SelectPresentation::BottomSheet,
            })
            .style(style().width(280)),
        )
    });
    let input = screen.get_by_role(Role::ComboBox, "Team");
    let rect = input.rect().unwrap();
    let contact = screen.contact_down(
        PointerKind::Touch,
        rect.x + rect.width / 2.0,
        rect.y + rect.height / 2.0,
    );
    assert!(screen.query_by_role(Role::Dialog, "Team").is_none());
    screen.contact_up(contact);
    screen.advance(Duration::from_millis(350));
    screen.get_by_role(Role::Dialog, "Team");
    screen.get_by_role(Role::Option, "Beta").click();
    assert_eq!(chosen.get_untracked(), Some("b"));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn free_text_is_kept_when_the_list_closes() {
    let (screen, query) = mount(|| {
        let selected = signal(None::<&'static str>);
        let query = signal(String::new());
        (
            query,
            combobox(
                vec![ListItem::new("a", "Apple"), ListItem::new("b", "Banana")],
                selected,
            )
            .label("Fruit")
            .query(query)
            .free_text(true),
        )
    });
    let input = screen.get_by_role(Role::ComboBox, "Fruit");
    input.focus();
    input.type_text("Kiwi");
    screen.run_until_idle();
    input.press_key(Key::Escape);
    screen.run_until_idle();
    assert_eq!(query.get_untracked(), "Kiwi");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_combobox_that_becomes_disabled_shows_no_list_in_any_layout() {
    for searches_in_popup in [false, true] {
        let (screen, (chosen, disabled)) = mount(move || {
            let (chosen, disabled) = (signal(None::<&str>), signal(false));
            let layout = if searches_in_popup {
                ComboboxLayout::trigger()
            } else {
                ComboboxLayout::field()
            };
            let view = combobox(
                vec![ListItem::new("a", "Alpha"), ListItem::new("b", "Beta")],
                chosen,
            )
            .label("Team")
            .layout(layout)
            .open(signal(true))
            .disabled(disabled);
            ((chosen, disabled), view)
        });
        screen.run_until_idle();
        screen.get_by_role(Role::Option, "Alpha");
        disabled.set(true);
        screen.advance(Duration::from_millis(350));
        assert!(
            screen.query_by_role(Role::Option, "Alpha").is_none(),
            "searches in a popup: {searches_in_popup}"
        );
        assert_eq!(chosen.get_untracked(), None);
        assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    }
}

#[test]
fn a_combobox_field_can_leave_its_chevron_out() {
    let (screen, ()) = mount(|| {
        let team = |label: &'static str, layout: ComboboxLayout| {
            combobox(vec![ListItem::new("a", "Alpha")], signal(None::<&str>))
                .label(label)
                .layout(layout)
                .test_id(label)
        };
        let bare = ComboboxLayout::Field {
            toggle: false,
            presentation: SelectPresentation::Popover,
        };
        let view = column((team("With", ComboboxLayout::field()), team("Without", bare)));
        ((), view)
    });
    let toggles = |id: &str| {
        screen
            .within(screen.get_by_test_id(id))
            .all_by_role(Role::Button, "Toggle options")
            .len()
    };
    assert_eq!((toggles("With"), toggles("Without")), (1, 0));
    screen.get_by_role(Role::ComboBox, "Without").focus();
    screen.press_key(Key::ArrowDown);
    screen.get_by_role(Role::Option, "Alpha");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
