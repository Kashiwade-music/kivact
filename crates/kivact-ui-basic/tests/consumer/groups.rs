//! Role: Tests of grouped controls: button groups, input groups and the controls in them.

use kivact::prelude::*;
use kivact::test::{RenderOptions, Screen, render_with_handle};
use kivact::ui::{DialogKind, button_group, input_group};
use kivact::view::Node;
use kivact_ui_basic as basic;

fn show(view: impl FnOnce() -> Node + 'static) -> Screen {
    show_with(move || ((), view())).0
}

/// [`show`] with something the view hands to the test.
fn show_with<H: 'static>(view: impl FnOnce() -> (H, Node) + 'static) -> (Screen, H) {
    render_with_handle(
        RenderOptions::with_theme(basic::theme(ThemeMode::Light)).reduced_motion(),
        move || {
            let (handle, view) = view();
            let page = column(view.style(style().width(400))).style(
                style()
                    .padding(16)
                    .background(basic::BACKGROUND)
                    .align_items(Align::Start),
            );
            (handle, page)
        },
    )
}

fn rect(screen: &Screen, role: Role, name: &str) -> Rect {
    screen.get_by_role(role, name).rect().expect("laid out")
}

fn check(screen: &Screen) {
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    screen.assert_layout();
}

fn empty() -> impl Element {
    text_input(signal(String::new()))
}

#[test]
fn a_field_in_a_button_group_takes_the_width_the_buttons_leave() {
    let screen = show(|| {
        column(
            button_group(
                "Amount",
                (
                    button("Add").variant(ButtonVariant::Outline),
                    text_input(signal(String::new())).label("Sum"),
                    button("Send").variant(ButtonVariant::Outline),
                ),
            )
            .style(style().width(pct(100))),
        )
    });
    let (add, sum, send) = (
        rect(&screen, Role::Button, "Add"),
        rect(&screen, Role::TextBox, "Sum"),
        rect(&screen, Role::Button, "Send"),
    );
    assert_eq!(sum.x, add.x + add.width, "the members touch");
    assert_eq!(send.x, sum.x + sum.width);
    assert_eq!(send.x + send.width, 416.0, "the row is filled");
    check(&screen);
}

#[test]
fn groups_in_a_button_group_stand_apart() {
    let one =
        |label: &'static str| button_group(label, button(label).variant(ButtonVariant::Outline));
    let screen = show(move || column(button_group("Pages", (one("1"), one("2")))));
    let (first, second) = (
        rect(&screen, Role::Button, "1"),
        rect(&screen, Role::Button, "2"),
    );
    assert_eq!(second.x, first.x + first.width + 8.0);
    check(&screen);
}

#[test]
fn an_input_group_names_its_field_and_a_press_on_an_adornment_focuses_it() {
    let screen = show(|| {
        column(
            input_group(empty())
                .label("Search")
                .start("Find")
                .end(button("Clear").variant(ButtonVariant::Ghost)),
        )
    });
    let field = screen.get_by_role(Role::TextBox, "Search");
    assert!(!field.is_focused());
    screen.get_by_text("Find").click();
    assert!(field.is_focused());
    assert_eq!(rect(&screen, Role::Group, "Search").height, 32.0);
    assert_eq!(
        rect(&screen, Role::Button, "Clear").height,
        24.0,
        "a button in an adornment is extra small"
    );
    check(&screen);
}

#[test]
fn a_popup_opened_from_an_input_group_is_not_part_of_it() {
    let screen = show(|| {
        column(
            input_group(empty()).label("Address").start(
                dialog("Details", signal(false))
                    .kind(DialogKind::Popover)
                    .content(|| {
                        (
                            button("Apply"),
                            text_input(signal(String::new())).label("Note"),
                        )
                    })
                    .attach(button("More")),
            ),
        )
    });
    assert_eq!(rect(&screen, Role::Button, "More").height, 24.0);
    screen.get_by_role(Role::Button, "More").click();
    screen.run_until_idle();
    assert_eq!(rect(&screen, Role::Button, "Apply").height, 32.0);
    screen.get_by_role(Role::TextBox, "Note");
    check(&screen);
}

#[test]
fn dividers_part_the_block_adornments_from_the_text() {
    let (screen, divided) = show_with(|| {
        let divided = signal(false);
        let group = input_group(text_area(signal(String::new())))
            .label("Code")
            .block_start("script.js")
            .dividers(divided);
        (divided, column(group))
    });
    let before = rect(&screen, Role::Group, "Code").height;
    divided.set(true);
    screen.run_until_idle();
    // 2 px more room and the line itself.
    assert_eq!(rect(&screen, Role::Group, "Code").height, before + 3.0);
    check(&screen);
}

#[test]
fn a_one_time_code_takes_its_label_and_its_invalid_state() {
    let (screen, invalid) = show_with(|| {
        let invalid = signal(false);
        let codes = (
            basic::input_otp(signal(String::new()), 6)
                .label("Code")
                .invalid(invalid),
            field("Backup code", basic::input_otp(signal(String::new()), 6)),
        );
        (invalid, column(codes))
    });
    let code = screen.get_by_role(Role::TextBox, "Code");
    assert!(!code.is_invalid());
    invalid.set(true);
    screen.run_until_idle();
    assert!(code.is_invalid());
    screen.get_by_role(Role::TextBox, "Backup code");
    check(&screen);
}

/// The distance from the bottom of the check box `above` to the top of `below`.
fn distance_between(screen: &Screen, above: &str, below: &str) -> f64 {
    let (above, below) = (
        rect(screen, Role::CheckBox, above),
        rect(screen, Role::CheckBox, below),
    );
    (below.y - (above.y + above.height)).round()
}

#[test]
fn a_choice_group_brings_the_choices_and_the_set_around_it_closer_together() {
    let pets = || {
        (
            checkbox("Cats", signal(false)),
            checkbox("Dogs", signal(false)),
        )
    };
    let fields = show(move || column(basic::field_set(pets()).legend("Pets").description("All.")));
    let choices = show(move || {
        column(
            basic::field_set((basic::choice_group(pets()), checkbox("None", signal(false))))
                .legend("Pets")
                .description("All."),
        )
    });
    check(&fields);
    check(&choices);
    let (loose, close) = (
        distance_between(&fields, "Cats", "Dogs"),
        distance_between(&choices, "Cats", "Dogs"),
    );
    assert_eq!(loose - close, 4.0, "16 px and 12 px");
    let around = distance_between(&choices, "Dogs", "None");
    assert_eq!(around, close, "the set around the group is closer too");
}

#[test]
fn a_choice_group_in_a_field_group_leaves_the_set_as_it_is() {
    let screen = show(|| {
        column(basic::field_set((
            basic::field_group(basic::choice_group((
                checkbox("Cats", signal(false)),
                checkbox("Dogs", signal(false)),
            ))),
            checkbox("None", signal(false)),
        )))
    });
    check(&screen);
    let inside = distance_between(&screen, "Cats", "Dogs");
    let around = distance_between(&screen, "Dogs", "None");
    assert_eq!(around - inside, 4.0, "16 px and 12 px");
}

#[test]
fn the_legend_of_a_field_set_can_be_as_small_as_a_label() {
    let height = |variant: basic::FieldLegendVariant| {
        let screen = show(move || {
            column(
                basic::field_set(checkbox("Cats", signal(false)))
                    .legend("Pets")
                    .variant(variant),
            )
        });
        check(&screen);
        screen.get_by_text("Pets").rect().expect("laid out").height
    };
    assert_eq!(height(basic::FieldLegendVariant::Legend), 20.0);
    assert_eq!(height(basic::FieldLegendVariant::Label), 16.0);
}
