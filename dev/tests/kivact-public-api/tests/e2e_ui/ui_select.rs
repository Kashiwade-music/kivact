//! Role: Verify the select's clearing, groups, several choices, alignment and field.
use kivact::prelude::*;
use kivact::view::{OverlayAlign, Placement};
use kivact_public_api_tests::support::mount;

fn foods() -> Vec<ListItem<&'static str>> {
    vec![
        ListItem::new("apple", "Apple").with_group("Fruits"),
        ListItem::new("pear", "Pear").with_group("Fruits"),
        ListItem::new("leek", "Leek").with_group("Vegetables"),
    ]
}

#[test]
fn a_clearable_select_takes_the_choice_back() {
    let (screen, chosen) = mount(|| {
        let chosen = signal(Some("pear"));
        let control = select(foods(), chosen)
            .label("Food")
            .placeholder("Choose a food")
            .clearable(true);
        (chosen, control)
    });
    let trigger = screen.get_by_role(Role::ComboBox, "Food");
    assert_eq!(trigger.value().as_deref(), Some("Pear"));
    trigger.click();
    screen.get_by_role(Role::Option, "Choose a food").click();
    assert_eq!(chosen.get_untracked(), None);
    assert_eq!(trigger.value().as_deref(), Some("Choose a food"));
    trigger.click();
    assert!(
        screen
            .get_by_role(Role::Option, "Choose a food")
            .is_selected()
    );
    screen.get_by_role(Role::Option, "Leek").click();
    assert_eq!(chosen.get_untracked(), Some("leek"));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_select_without_clearable_lists_only_its_options() {
    let (screen, ()) = mount(|| {
        let control = select(foods(), signal(None::<&str>))
            .label("Food")
            .placeholder("Choose a food");
        ((), control)
    });
    screen.get_by_role(Role::ComboBox, "Food").click();
    assert!(
        screen
            .query_by_role(Role::Option, "Choose a food")
            .is_none()
    );
    assert!(screen.query_by_role(Role::Option, "Apple").is_some());
}

#[test]
fn options_are_listed_in_named_groups() {
    let (screen, ()) = mount(|| {
        let control = select(foods(), signal(None::<&str>))
            .label("Food")
            .separators(true);
        ((), control)
    });
    screen.get_by_role(Role::ComboBox, "Food").click();
    let fruits = screen.get_by_role(Role::Group, "Fruits");
    assert!(
        screen
            .within(fruits)
            .query_by_role(Role::Option, "Pear")
            .is_some()
    );
    assert!(
        screen
            .within(fruits)
            .query_by_role(Role::Option, "Leek")
            .is_none()
    );
    assert_eq!(screen.all_by_role(Role::Separator, "").len(), 1);
}

#[test]
fn a_select_of_a_vec_adds_and_removes_choices_and_stays_open() {
    let (screen, chosen) = mount(|| {
        let chosen = signal(Vec::<&str>::new());
        (chosen, select(foods(), chosen).label("Food"))
    });
    screen.get_by_role(Role::ComboBox, "Food").click();
    screen.get_by_role(Role::Option, "Pear").click();
    screen.get_by_role(Role::Option, "Leek").click();
    assert_eq!(chosen.get_untracked(), vec!["pear", "leek"]);
    screen.get_by_role(Role::Option, "Pear").click();
    assert_eq!(chosen.get_untracked(), vec!["leek"]);
    assert_eq!(
        screen.get_by_role(Role::ComboBox, "Food").is_expanded(),
        Some(true)
    );
}

#[test]
fn an_item_aligned_list_lays_the_choice_on_the_trigger_text() {
    let (screen, ()) = mount(|| {
        let control = select(foods(), signal(Some("pear")))
            .label("Food")
            .item_aligned(true);
        ((), column(control).style(style().padding(150)))
    });
    let trigger = screen.get_by_role(Role::ComboBox, "Food");
    trigger.click();
    let trigger = trigger.rect().expect("laid out").center();
    let option = screen
        .get_by_role(Role::Option, "Pear")
        .rect()
        .expect("laid out");
    assert!(
        (trigger.y - option.center().y).abs() < 1.5,
        "{trigger:?} {option:?}"
    );
}

#[test]
fn align_and_offset_move_the_list_along_the_trigger() {
    let list_x = |align: OverlayAlign, offset: f64| {
        let (screen, ()) = mount(move || {
            let control = select(foods(), signal(None::<&str>))
                .label("Food")
                .placement(Placement::Below.align(align).align_offset(offset))
                .style(style().width(300));
            (
                (),
                column(control).style(style().padding(100).align_items(Align::Start)),
            )
        });
        screen.get_by_role(Role::ComboBox, "Food").click();
        screen
            .get_by_role(Role::ListBox, "Food")
            .rect()
            .expect("laid out")
            .x
    };
    let start = list_x(OverlayAlign::Start, 0.0);
    assert!((list_x(OverlayAlign::Start, 12.0) - start - 12.0).abs() < 1.0);
}

#[test]
fn a_field_with_an_error_marks_the_select_and_the_combobox_invalid() {
    let (screen, error) = mount(|| {
        let error = signal(None::<String>);
        let fields = column((
            field("Food", select(foods(), signal(None::<&str>))).error(error),
            field(
                "Search",
                kivact::ui::combobox(foods(), signal(None::<&str>)),
            )
            .error(error),
        ));
        (error, fields)
    });
    for name in ["Food", "Search"] {
        assert!(
            !screen.get_by_role(Role::ComboBox, name).is_invalid(),
            "{name}"
        );
    }
    error.set(Some("Required".to_owned()));
    screen.run_until_idle();
    for name in ["Food", "Search"] {
        assert!(
            screen.get_by_role(Role::ComboBox, name).is_invalid(),
            "{name}"
        );
    }
}

#[test]
fn a_key_that_would_choose_opens_a_select_of_several_on_its_option() {
    for (key, option) in [
        (Key::ArrowDown, "apple"),
        (Key::Home, "apple"),
        (Key::ArrowUp, "leek"),
        (Key::End, "leek"),
        (Key::Char('p'), "pear"),
    ] {
        let (screen, chosen) = mount(|| {
            let chosen = signal(Vec::<&str>::new());
            (chosen, select(foods(), chosen).label("Food"))
        });
        let trigger = screen.get_by_role(Role::ComboBox, "Food");
        trigger.press_key(key);
        assert_eq!(trigger.is_expanded(), Some(true), "{key:?}");
        assert!(chosen.with_untracked(Vec::is_empty), "{key:?}");
        screen.press_key(Key::Enter);
        assert_eq!(chosen.get_untracked(), vec![option], "{key:?}");
        assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    }
}
