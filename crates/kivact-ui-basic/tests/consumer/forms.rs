//! Role: Form tests: the questionnaire, the one-time code input and the native select.

use crate::support::{distance, pixel};
use kivact::prelude::*;
use kivact::view::Node;
use kivact_ui_basic as basic;

/// A page painted with the `background` token of the theme in effect.
fn page(child: impl IntoView) -> Node {
    column(child).style(
        style()
            .background(basic::BACKGROUND)
            .padding(16)
            .gap(12)
            .flex_grow(1)
            .align_items(Align::Start),
    )
}

/// What a questionnaire test reads back.
#[derive(Clone, Copy)]
struct Survey {
    answers: Signal<Vec<basic::QuestionnaireAnswer>>,
    submitted: Signal<usize>,
}

/// A required color with a text box, optional sizes and a required day.
fn render_survey() -> (kivact::test::Screen, Survey) {
    use basic::{QuestionnaireChoice, QuestionnaireStep};
    kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light))
            .reduced_motion(),
        || {
            let survey = Survey {
                answers: signal(Vec::new()),
                submitted: signal(0),
            };
            let steps = vec![
                QuestionnaireStep::new("Color?")
                    .choices([
                        QuestionnaireChoice::new("red", "Red"),
                        QuestionnaireChoice::new("gold", "Gold").disabled(true),
                        QuestionnaireChoice::new("blue", "Blue"),
                    ])
                    .input("Another color")
                    .required(true),
                QuestionnaireStep::new("Sizes?")
                    .choices([
                        QuestionnaireChoice::new("s", "Small"),
                        QuestionnaireChoice::new("l", "Large"),
                    ])
                    .multiple(true),
                QuestionnaireStep::new("Day?")
                    .choices([QuestionnaireChoice::new("mon", "Monday")])
                    .required(true),
            ];
            let form = basic::questionnaire(steps, survey.answers)
                .shortcuts(basic::QuestionnaireShortcuts::Letters)
                .submit_label("Save answers")
                .on_submit(move |_: Vec<basic::QuestionnaireAnswer>| {
                    survey.submitted.update(|count| *count += 1);
                });
            (survey, page(form))
        },
    )
}

#[test]
fn left_on_the_first_question_does_nothing() {
    let (screen, survey) = render_survey();
    screen.get_by_text("Red").click();
    screen.get_by_role(Role::Button, "Next").click();
    let skip = screen.get_by_role(Role::Button, "Skip");
    skip.focus();
    screen.press_key(Key::ArrowLeft);
    screen.run_until_idle();
    screen.get_by_text("Question 1 of 3");
    let next = screen.get_by_role(Role::Button, "Next");
    assert!(next.is_focused(), "a step back moves the focus to Next");
    // Forget the keys so far.
    screen.unhandled_keys();
    screen.press_key(Key::ArrowLeft);
    screen.run_until_idle();
    screen.get_by_text("Question 1 of 3");
    assert!(next.is_focused());
    assert_eq!(screen.unhandled_keys().len(), 1, "it is left to the page");
    assert_eq!(survey.answers.get_untracked(), [answered(&["red"], "")]);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

/// A questionnaire of `steps` that shows what `content` builds.
fn render_steps<V: IntoView>(
    steps: Vec<basic::QuestionnaireStep>,
    content: impl Fn() -> V + 'static,
) -> kivact::test::Screen {
    kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light))
            .reduced_motion(),
        move || {
            let form = basic::questionnaire(steps, signal(Vec::new())).content(content);
            ((), page(form))
        },
    )
    .0
}

#[test]
fn a_question_with_only_a_text_box_asks_to_enter_an_answer() {
    let steps = [("Name?", true), ("Nickname?", false)].map(|(title, required)| {
        basic::QuestionnaireStep::new(title)
            .input(title)
            .required(required)
    });
    let screen = render_steps(steps.to_vec(), || {
        (
            basic::questionnaire_question(),
            basic::questionnaire_actions(),
        )
    });
    screen.get_by_role(Role::Button, "Next").click();
    screen.get_by_text("Enter an answer to continue.");
    screen.get_by_role(Role::TextBox, "Name?").click();
    screen.type_text("Ada");
    screen.get_by_role(Role::Button, "Next").click();
    screen.get_by_role(Role::Button, "Submit").click();
    screen.get_by_text("Enter an answer or skip this question.");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_parts_of_a_questionnaire_take_other_labels_places_and_choices() {
    let step = |title: &str| {
        basic::QuestionnaireStep::new(title)
            .choices([basic::QuestionnaireChoice::new("a", "Alpha")])
            .required(true)
    };
    let screen = render_steps(vec![step("One?"), step("Two?")], || {
        (
            basic::questionnaire_error(),
            basic::questionnaire_choices()
                .error(false)
                .item(|choice| text(format!("Pick {}", choice.label())).into_view()),
            basic::questionnaire_previous()
                .label("Back")
                .variant(ButtonVariant::Ghost),
            basic::questionnaire_next().size(ControlSize::Large),
            basic::questionnaire_submit().label("Finish"),
        )
    });
    assert!(screen.query_by_role(Role::Button, "Back").is_none());
    assert!(screen.query_by_role(Role::Button, "Finish").is_none());
    let next = screen.get_by_role(Role::Button, "Next");
    assert_eq!(next.rect().expect("laid out").height, 36.0);
    next.click();
    let message = screen.get_by_text("Choose an answer to continue.");
    let choice = screen.get_by_role(Role::RadioButton, "Alpha");
    let top = |rect: Option<Rect>| rect.expect("laid out").y;
    assert!(top(message.rect()) < top(choice.rect()));
    screen.get_by_text("Pick Alpha").click();
    screen.get_by_role(Role::Button, "Next").click();
    screen.run_until_idle();
    assert!(screen.get_by_role(Role::Button, "Finish").is_focused());
    assert!(screen.query_by_role(Role::Button, "Next").is_none());
    screen.get_by_role(Role::Button, "Back").click();
    screen.run_until_idle();
    assert!(screen.get_by_role(Role::Button, "Next").is_focused());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

fn answered(choices: &[&str], text: &str) -> basic::QuestionnaireAnswer {
    basic::QuestionnaireAnswer::Answered {
        choices: choices.iter().map(|&choice| choice.to_owned()).collect(),
        text: text.to_owned(),
    }
}

#[test]
fn questionnaire_asks_for_required_answers_and_records_skips() {
    let (screen, survey) = render_survey();
    let next = screen.get_by_role(Role::Button, "Next");
    assert!(screen.query_by_role(Role::Button, "Previous").is_none());
    assert!(screen.query_by_role(Role::Button, "Skip").is_none());
    next.click();
    screen.get_by_text("Choose an answer to continue.");
    screen.get_by_text("Red").click();
    assert!(
        screen
            .query_by_text("Choose an answer to continue.")
            .is_none(),
        "an answer takes the message away"
    );
    next.click();
    screen.get_by_text("Question 2 of 3");
    next.click();
    screen.get_by_text("Choose an answer or skip this question.");
    screen.get_by_role(Role::Button, "Skip").click();
    screen.get_by_text("Monday").click();
    screen.get_by_role(Role::Button, "Save answers").click();
    assert_eq!(survey.submitted.get_untracked(), 1);
    assert_eq!(
        survey.answers.get_untracked(),
        [
            answered(&["red"], ""),
            basic::QuestionnaireAnswer::Skipped,
            answered(&["mon"], ""),
        ]
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    screen.assert_layout();
}

#[test]
fn questionnaire_keys_choose_and_go_on() {
    let (screen, survey) = render_survey();
    screen.get_by_text("Red").click();
    screen.type_text("b");
    screen.run_until_idle();
    assert_eq!(
        survey.answers.get_untracked(),
        [answered(&["blue"], "")],
        "a disabled choice takes no letter"
    );
    screen.press_key(Key::Enter);
    screen.run_until_idle();
    screen.get_by_text("Question 2 of 3");
    screen.type_text("ba");
    screen.run_until_idle();
    assert_eq!(
        survey.answers.get_untracked()[1],
        answered(&["s", "l"], ""),
        "several choices, in the order of the step"
    );
    screen.press_key(Key::ArrowLeft);
    screen.run_until_idle();
    screen.get_by_text("Question 1 of 3");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn questionnaire_text_and_choice_replace_each_other() {
    let (screen, survey) = render_survey();
    screen.get_by_text("Red").click();
    screen.get_by_role(Role::TextBox, "Another color").click();
    screen.type_text("ab");
    screen.run_until_idle();
    assert_eq!(survey.answers.get_untracked(), [answered(&[], "ab")]);
    screen.get_by_text("Blue").click();
    assert_eq!(survey.answers.get_untracked(), [answered(&["blue"], "")]);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn input_otp_fills_slots_completes_and_backspaces() {
    let (screen, (code, done)) = kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light))
            .reduced_motion(),
        || {
            let code = signal(String::new());
            let done = signal(None::<String>);
            (
                (code, done),
                page(
                    basic::input_otp(code, 6usize)
                        .name("Code")
                        .groups([3, 3])
                        .on_complete(move |c: String| done.set(Some(c))),
                ),
            )
        },
    );
    screen.get_by_role(Role::TextBox, "Code").click();
    screen.type_text("12a3");
    screen.run_until_idle();
    assert_eq!(code.get_untracked(), "123", "letters are not digits");
    screen.get_by_text("1");
    screen.get_by_text("3");
    assert!(done.get_untracked().is_none());
    screen.type_text("456");
    screen.run_until_idle();
    assert_eq!(code.get_untracked(), "123456");
    assert_eq!(done.get_untracked().as_deref(), Some("123456"));
    screen.press_key(Key::Backspace);
    screen.run_until_idle();
    assert_eq!(code.get_untracked(), "12345");
    screen.assert_layout();
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

/// The slots of the code input `code` whose border has the color of the ring.
fn lit_slots(screen: &kivact::test::Screen, slots: usize) -> Vec<usize> {
    let code = screen.get_by_test_id("code").rect().expect("laid out");
    // Slots of 32 px touch; the middle of the top edge tells the state.
    let edge = |slot: usize| pixel(screen, code.x + 32.0 * slot as f64 + 16.0, code.y + 0.5);
    let resting = 0xe5e5e5;
    (0..slots)
        .filter(|slot| distance(edge(*slot), resting) > 30)
        .collect()
}

#[test]
fn the_lit_slot_follows_the_caret_and_the_selection() {
    let screen = kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light))
            .reduced_motion(),
        || {
            let code = basic::input_otp(signal(String::new()), 6usize)
                .name("Code")
                .test_id("code");
            ((), page(code))
        },
    )
    .0;
    assert!(lit_slots(&screen, 6).is_empty(), "no focus, no light");
    screen.get_by_role(Role::TextBox, "Code").click();
    screen.type_text("1234");
    screen.run_until_idle();
    assert_eq!(lit_slots(&screen, 6), [4], "the slot to fill");
    screen.press_key(Key::ArrowLeft);
    screen.press_key(Key::ArrowLeft);
    screen.run_until_idle();
    assert_eq!(lit_slots(&screen, 6), [2], "the slot at the caret");
    screen.press_key(Key::End);
    screen.type_text("56");
    screen.run_until_idle();
    assert_eq!(lit_slots(&screen, 6), [5], "the last slot of a full code");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_full_code_is_completed_once_until_it_is_shortened() {
    let (screen, done) = kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light))
            .reduced_motion(),
        || {
            let done = signal(0);
            let code = basic::input_otp(signal(String::new()), 4usize)
                .name("Code")
                .on_complete(move |_: String| done.update(|count| *count += 1));
            (done, page(code))
        },
    );
    screen.get_by_role(Role::TextBox, "Code").click();
    screen.type_text("1234");
    screen.run_until_idle();
    assert_eq!(done.get_untracked(), 1);
    screen.type_text("5");
    screen.run_until_idle();
    assert_eq!(done.get_untracked(), 1, "a key too many fills nothing");
    screen.press_key(Key::Backspace);
    screen.type_text("9");
    screen.run_until_idle();
    assert_eq!(done.get_untracked(), 2);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_groups_of_a_code_can_have_a_separator_of_ones_own() {
    let screen = kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light))
            .reduced_motion(),
        || {
            let code = basic::input_otp(signal(String::new()), 6usize)
                .name("Code")
                .groups([2, 2, 2])
                .separator(|| text("/"));
            ((), page(code))
        },
    )
    .0;
    assert_eq!(screen.all_by_text("/").len(), 2);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

fn fruits() -> Vec<ListItem<&'static str>> {
    vec![
        ListItem::new("apple", "Apple"),
        ListItem::new("banana", "Banana"),
        ListItem::new("pear", "Pear").disabled(true),
        ListItem::new("fig", "Fig"),
    ]
}

#[test]
fn native_select_chooses_by_keyboard_and_list() {
    let (screen, value) = kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light))
            .reduced_motion(),
        || {
            let value = signal(None::<&'static str>);
            (
                value,
                page(
                    basic::native_select(fruits(), value)
                        .placeholder("Select fruit")
                        .name("Fruit"),
                ),
            )
        },
    );
    screen.get_by_text("Select fruit");
    let trigger = screen.get_by_role(Role::ComboBox, "Fruit");
    trigger.focus();
    screen.press_key(Key::ArrowDown);
    screen.run_until_idle();
    assert_eq!(value.get_untracked(), Some("apple"));
    screen.press_key(Key::ArrowDown);
    screen.press_key(Key::ArrowDown);
    screen.run_until_idle();
    assert_eq!(
        value.get_untracked(),
        Some("fig"),
        "the disabled option is skipped"
    );
    trigger.click();
    screen.run_until_idle();
    assert!(trigger.is_expanded() == Some(true));
    screen.get_by_role(Role::Option, "Banana").click();
    screen.run_until_idle();
    assert_eq!(value.get_untracked(), Some("banana"));
    screen.assert_layout();
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_pointer_resting_on_the_arrow_of_a_long_select_scrolls_its_list() {
    let screen = kivact::test::render_with(
        kivact::test::RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light))
            .reduced_motion()
            .window_size(400.0, 300.0),
        || {
            let rows = (0..60).map(|n| ListItem::new(n, format!("Row {n}")));
            page(select(rows.collect::<Vec<_>>(), signal(Some(0))).label("Row"))
        },
    );
    screen.get_by_role(Role::ComboBox, "Row").click();
    let top = || {
        let row = screen.get_by_role(Role::Option, "Row 0");
        row.rect().expect("laid out").y
    };
    let list = screen.get_by_role(Role::ListBox, "Row");
    let list = list.rect().expect("laid out");
    let start = top();
    screen.mouse_move(list.center().x, list.bottom() - 6.0);
    screen.advance(std::time::Duration::from_millis(200));
    let scrolled = top();
    assert!(scrolled < start - 40.0, "{start} -> {scrolled}");
    // It stops when the pointer leaves the arrow.
    screen.mouse_move(list.center().x, list.center().y);
    screen.advance(std::time::Duration::from_millis(200));
    let rested = top();
    screen.advance(std::time::Duration::from_millis(200));
    assert_eq!(top(), rested);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
