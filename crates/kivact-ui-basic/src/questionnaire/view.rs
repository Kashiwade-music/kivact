//! Role: The questionnaire component and its parts: progress, question, actions.

use super::answers::questionnaire_choices;
use super::data::{QuestionnaireAnswer, QuestionnaireShortcuts, QuestionnaireStep};
use super::session::{QuestionnaireHandle, Session, use_questionnaire};
use crate::MUTED_FOREGROUND;
use kivact::component;
use kivact::i18n::message;
use kivact::state::{Callback, IntoValue, Signal, Value, memo, provide, signal};
use kivact::style::{Align, pct, style};
use kivact::ui::{Button, ButtonVariant, ControlSize, button};
use kivact::view::{Element, Role, ViewFn, column, node, row, show, text};

/// Several questions, asked one at a time (`Questionnaire`).
///
/// `steps` are the questions and `answers` is the answer sheet: one
/// [`QuestionnaireAnswer`] per step, written as the user answers. Read it back,
/// restore it or clear it like any other signal. `current` is the zero-based
/// step shown; leave it out unless something else needs to know or move it.
///
/// Next is always there to press. A `required` step without an answer keeps the
/// user on it and says so; any other step can be skipped. The last step shows
/// `submit_label` ("Submit") instead, and `on_submit` receives the whole sheet
/// once every required step has an answer.
///
/// `shortcuts` puts a letter or a number on every choice and makes that key
/// choose it. Control+Enter (Command+Enter) goes on from anywhere, Enter from a
/// chosen choice or a filled text box, and the left and right arrow keys go
/// back and on from the buttons.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn survey() -> impl IntoView {
///     let answers = signal(Vec::new());
///     let steps = vec![
///         basic::QuestionnaireStep::new("How did you hear about us?")
///             .choices([
///                 basic::QuestionnaireChoice::new("search", "Search"),
///                 basic::QuestionnaireChoice::new("friend", "A friend"),
///             ])
///             .required(true),
///         basic::QuestionnaireStep::new("Anything else?").input("Your answer"),
///     ];
///     basic::questionnaire(steps, answers)
///         .on_submit(|sheet: Vec<basic::QuestionnaireAnswer>| println!("{sheet:?}"))
/// }
/// ```
///
/// `content` arranges the parts in another way, for example in a card:
/// [`questionnaire_progress`], [`questionnaire_question`] (or only its
/// [`questionnaire_choices`]) and [`questionnaire_actions`], with the texts of
/// the step from [`use_questionnaire`].
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn in_a_card(
///     steps: Vec<basic::QuestionnaireStep>,
///     answers: Signal<Vec<basic::QuestionnaireAnswer>>,
/// ) -> impl IntoView {
///     basic::questionnaire(steps, answers).content(|| {
///         let question = basic::use_questionnaire();
///         kivact::ui::card(basic::questionnaire_choices())
///             .header(
///                 basic::card_header(text(question.title()))
///                     .description(question.description())
///                     .action(basic::questionnaire_progress()),
///             )
///             .footer(basic::questionnaire_actions())
///     })
/// }
/// ```
///
/// The texts are messages: `basic.questionnaire.label`, `.progress`,
/// `.previous`, `.skip`, `.next`, `.submit`, `.required`, `.required_or_skip`,
/// `.required_text` and `.required_text_or_skip` (a step without choices).
#[component]
pub fn questionnaire(
    steps: Value<Vec<QuestionnaireStep>>,
    answers: Signal<Vec<QuestionnaireAnswer>>,
    current: Option<Signal<usize>>,
    shortcuts: Option<QuestionnaireShortcuts>,
    submit_label: Option<Value<String>>,
    on_submit: Option<Callback<Vec<QuestionnaireAnswer>>>,
    content: Option<ViewFn>,
) -> impl Element {
    let current = current.unwrap_or_else(|| signal(0));
    let session = Session::new(steps, answers, current, shortcuts, on_submit);
    let submit_label = submit_label
        .unwrap_or_else(|| message("basic.questionnaire.submit", "Submit").into_value());
    let context = QuestionnaireHandle::new(session, submit_label);
    let body = provide(context, move || match content {
        Some(content) => content.call(()).into_children(),
        None => vec![
            questionnaire_progress().into_view(),
            questionnaire_question().into_view(),
            questionnaire_actions().into_view(),
        ],
    });
    node()
        .role(Role::Group)
        .name(message("basic.questionnaire.label", "Questionnaire"))
        .on_key(move |event| session.on_key(&event))
        .base_style(
            style()
                .gap(16)
                .width(pct(100))
                .min_width(0)
                .flex_shrink(0.0),
        )
        .child(body)
}

/// Where the user is in the [`questionnaire()`] around it: "Question 1 of 3".
///
/// The text is the message `basic.questionnaire.progress`, with `{current}` and
/// `{total}`.
#[component]
pub fn questionnaire_progress() -> impl Element {
    text(use_questionnaire().progress()).base_style(
        style()
            .font_size(12)
            .line_height(16.0 / 12.0)
            .font_weight(500)
            .min_width(108)
            .align_self(Align::Start)
            .tabular_nums()
            .color(MUTED_FOREGROUND),
    )
}

/// The step shown by the [`questionnaire()`] around it: title, description and
/// [`questionnaire_choices`].
#[component]
pub fn questionnaire_question() -> impl Element {
    let question = use_questionnaire();
    let described = memo(move || !question.description().with(String::is_empty));
    node().base_style(style().gap(16).min_width(0)).child((
        column((
            node().role(Role::Heading).child(
                text(question.title()).style(
                    style()
                        .font_size(14)
                        .line_height(20.0 / 14.0)
                        .font_weight(500),
                ),
            ),
            show(described, move || {
                text(question.description()).style(
                    style()
                        .font_size(12)
                        .line_height(1.625)
                        .color(MUTED_FOREGROUND),
                )
            }),
        )),
        questionnaire_choices(),
    ))
}

/// The buttons of the [`questionnaire()`] around it: [`questionnaire_previous`]
/// at the start, and [`questionnaire_skip`] and [`questionnaire_next`] or
/// [`questionnaire_submit`] at the end. Arrange those yourself for other
/// labels, looks or places.
#[component]
pub fn questionnaire_actions() -> impl Element {
    row((
        row(questionnaire_previous()).style(style().flex_grow(1.0).min_width(0)),
        questionnaire_skip(),
        questionnaire_next(),
        questionnaire_submit(),
    ))
    .base_style(
        style()
            .align_items(Align::Center)
            .gap(6)
            .min_height(32)
            .width(pct(100)),
    )
}

/// The button of a [`questionnaire()`] that goes back a step; hidden on the
/// first one.
///
/// It is an outlined button unless `.variant(..)` gives another
/// [`ButtonVariant`]. Its `label` is the message `basic.questionnaire.previous`.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn actions() -> impl IntoView {
///     row((
///         basic::questionnaire_previous()
///             .label("Back")
///             .variant(ButtonVariant::Ghost),
///         basic::questionnaire_next().size(ControlSize::Small),
///         basic::questionnaire_submit().size(ControlSize::Small),
///     ))
/// }
/// ```
#[component]
pub fn questionnaire_previous(
    label: Option<Value<String>>,
    size: Option<Value<ControlSize>>,
) -> impl Element {
    let session = use_questionnaire().session();
    let label =
        label.unwrap_or_else(|| message("basic.questionnaire.previous", "Previous").into_value());
    sized_button(label, size)
        .variant(ButtonVariant::Outline)
        .hidden(memo(move || session.index().get() == 0))
        .on_press(move || {
            session.go_back();
        })
}

/// The button of a [`questionnaire()`] that skips the step; hidden on a
/// required one.
///
/// It is an outlined button unless `.variant(..)` gives another
/// [`ButtonVariant`]. Its `label` is the message `basic.questionnaire.skip`.
#[component]
pub fn questionnaire_skip(
    label: Option<Value<String>>,
    size: Option<Value<ControlSize>>,
) -> impl Element {
    let session = use_questionnaire().session();
    let label = label.unwrap_or_else(|| message("basic.questionnaire.skip", "Skip").into_value());
    sized_button(label, size)
        .variant(ButtonVariant::Outline)
        .hidden(memo(move || session.is_required()))
        .on_press(move || session.skip())
}

/// The button of a [`questionnaire()`] that goes to the next step; hidden on
/// the last one, which has [`questionnaire_submit`].
///
/// Its `label` is the message `basic.questionnaire.next`.
#[component]
pub fn questionnaire_next(
    label: Option<Value<String>>,
    size: Option<Value<ControlSize>>,
) -> impl Element {
    let session = use_questionnaire().session();
    let label = label.unwrap_or_else(|| message("basic.questionnaire.next", "Next").into_value());
    sized_button(label, size)
        .hidden(memo(move || session.is_last()))
        .on_press(move || session.advance())
        .node_ref(session.next_button())
}

/// The button of a [`questionnaire()`] that submits the answers; hidden before
/// the last step.
///
/// Its `label` is the `submit_label` of the questionnaire.
#[component]
pub fn questionnaire_submit(
    label: Option<Value<String>>,
    size: Option<Value<ControlSize>>,
) -> impl Element {
    let question = use_questionnaire();
    let session = question.session();
    sized_button(label.unwrap_or_else(|| question.submit_label()), size)
        .hidden(memo(move || !session.is_last()))
        .on_press(move || session.advance())
        .node_ref(session.submit_button())
}

/// A button of `size`, or of the size its surroundings give.
fn sized_button(label: Value<String>, size: Option<Value<ControlSize>>) -> Button {
    match size {
        Some(size) => button(label).size(size),
        None => button(label),
    }
}
