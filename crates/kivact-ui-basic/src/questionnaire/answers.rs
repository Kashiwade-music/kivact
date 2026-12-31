//! Role: The answer controls of a questionnaire step: choices, text box and error.

use super::data::{QuestionnaireChoice, QuestionnaireStep, TextInput};
use super::session::{Session, use_questionnaire};
use crate::color::{
    BACKGROUND, DESTRUCTIVE, FOREGROUND, INPUT, MUTED, MUTED_FOREGROUND, PRIMARY_FOREGROUND,
};
use crate::recipe_parts::{CHECK, MONO, disabled, focus_ring, mark_box, stroke_mark};
use kivact::component;
use kivact::geometry::Point;
use kivact::i18n::message;
use kivact::interaction::{ListItem, ListOptions, Selection, use_checkbox, use_list};
use kivact::state::{IntoValue, Value, binding, memo};
use kivact::style::{Align, FlexDirection, Justify, Style, Theme, pct, style, use_theme};
use kivact::ui::text_input;
use kivact::view::{
    Element, IntoView, LiveRegion, Node, Role, View, column, dynamic, node, show, text,
};
use std::rc::Rc;

/// Builds what a choice shows beside its mark.
type ChoiceContent = Rc<dyn Fn(&QuestionnaireChoice) -> View>;

/// The choices and the text box of the step shown by the
/// [`questionnaire()`](super::questionnaire()) around it, and under them the
/// message that an answer is missing.
///
/// `item` builds what a choice shows beside its mark, in place of its label
/// and description; the label stays its name. With `error(false)` the message
/// is left out: put a [`questionnaire_error`] where it belongs instead.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn plans() -> impl IntoView {
///     basic::questionnaire_choices().item(|choice| {
///         row((icon("package"), text(choice.label().to_owned())))
///             .style(style().gap(6))
///             .into_view()
///     })
/// }
/// ```
#[component]
pub fn questionnaire_choices(
    item: Option<Rc<dyn Fn(&QuestionnaireChoice) -> View>>,
    #[prop(default = true)] error: bool,
) -> impl Element {
    let session = use_questionnaire().session();
    let controls = dynamic(
        move || session.step().get(),
        move |step| controls(session, &step, item.as_ref()),
    );
    node()
        .base_style(style().min_width(0).width(pct(100)))
        .child((controls, error.then(questionnaire_error)))
}

/// The message that the step shown by the [`questionnaire()`](super::questionnaire())
/// around it still needs an answer. It takes no room until the user tries to go
/// on without one.
///
/// [`questionnaire_choices`] has one already: tell it `error(false)` before you
/// put this elsewhere.
#[component]
pub fn questionnaire_error() -> impl Element {
    let session = use_questionnaire().session();
    let missing = missing_answer(session);
    let shown = show(memo(move || session.is_invalid()), move || {
        text(missing)
            .live_region(LiveRegion::Assertive)
            .style(style().margin_top(8))
    });
    node()
        .base_style(
            style()
                .font_size(12)
                .line_height(16.0 / 12.0)
                .color(DESTRUCTIVE),
        )
        .child(shown)
}

/// What the user has to do about the step shown: choose or, without choices,
/// write an answer, or skip it.
fn missing_answer(session: Session) -> Value<String> {
    let choose = message(
        "basic.questionnaire.required",
        "Choose an answer to continue.",
    );
    let choose_or_skip = message(
        "basic.questionnaire.required_or_skip",
        "Choose an answer or skip this question.",
    );
    let write = message(
        "basic.questionnaire.required_text",
        "Enter an answer to continue.",
    );
    let write_or_skip = message(
        "basic.questionnaire.required_text_or_skip",
        "Enter an answer or skip this question.",
    );
    memo(move || {
        let has_choices = session.step().with(|step| !step.choices.is_empty());
        match (has_choices, session.is_required()) {
            (true, true) => choose.get(),
            (true, false) => choose_or_skip.get(),
            (false, true) => write.get(),
            (false, false) => write_or_skip.get(),
        }
    })
}

/// The answer controls of `step`.
fn controls(session: Session, step: &QuestionnaireStep, item: Option<&ChoiceContent>) -> View {
    let mut parts: Vec<View> = if step.multiple {
        step.choices
            .iter()
            .map(|choice| checkbox_choice(session, step, choice, item).into_view())
            .collect()
    } else {
        radio_choices(session, step, item)
    };
    if let Some(input) = &step.input {
        parts.push(text_answer(session, input));
    }
    column(parts)
        .role(if step.multiple || step.choices.is_empty() {
            Role::Group
        } else {
            Role::RadioGroup
        })
        .name(step.title.clone())
        .style(style().gap(8).min_width(0))
        .into_view()
}

fn radio_choices(
    session: Session,
    step: &QuestionnaireStep,
    item: Option<&ChoiceContent>,
) -> Vec<View> {
    let items: Vec<ListItem<String>> = step
        .choices
        .iter()
        .map(|choice| {
            ListItem::new(choice.value.clone(), choice.label.clone()).disabled(choice.disabled)
        })
        .collect();
    let chosen = binding(
        move || {
            session
                .answer()
                .with(|answer| answer.choices().first().cloned())
        },
        move |value: Option<String>| {
            if let Some(value) = value {
                session.press(&value);
            }
        },
    );
    let group = use_list(
        items.into_value(),
        Selection::Single(chosen),
        ListOptions::radio(),
    );
    step.choices
        .iter()
        .map(|choice| {
            let part = group.item(choice.value.clone());
            let state = part.state();
            let checked = memo(move || state.get().selected);
            choice_row(
                session,
                step,
                choice,
                node().part(part).role(Role::RadioButton),
                (checked, item),
            )
            .into_view()
        })
        .collect()
}

fn checkbox_choice(
    session: Session,
    step: &QuestionnaireStep,
    choice: &QuestionnaireChoice,
    item: Option<&ChoiceContent>,
) -> Node {
    let (value, pressed) = (choice.value.clone(), choice.value.clone());
    let checked = binding(
        move || {
            session
                .answer()
                .with(|answer| answer.choices().contains(&value))
        },
        move |_: bool| session.press(&pressed),
    );
    let part = use_checkbox(checked).disabled(choice.disabled).control();
    choice_row(
        session,
        step,
        choice,
        node().part(part),
        (checked.into_value(), item),
    )
}

/// What a choice draws.
#[derive(Clone, Copy, PartialEq)]
struct ChoiceLook {
    checked: bool,
    disabled: bool,
    invalid: bool,
    multiple: bool,
}

/// One choice: `min-h-11 items-start gap-2.5 border px-3 py-2.5`. It is given
/// whether it is chosen and what builds its content.
fn choice_row(
    session: Session,
    step: &QuestionnaireStep,
    choice: &QuestionnaireChoice,
    root: Node,
    (checked, item): (Value<bool>, Option<&ChoiceContent>),
) -> Node {
    let (multiple, disabled) = (step.multiple, choice.disabled);
    let described = choice.description.is_some();
    // `translate-y-[--spacing(0.45)]`, `translate-y-0.5` with a description.
    let drop = if described { 2.0 } else { 1.8 };
    let look = memo(move || ChoiceLook {
        checked: checked.get(),
        disabled,
        invalid: session.is_invalid(),
        multiple,
    });
    let content = match item {
        Some(item) => item(choice),
        None => choice_texts(choice),
    };
    let key = session
        .shortcuts()
        .and_then(|keys| step.key_of(&choice.value, keys));
    let theme = use_theme();
    root.name(choice.label.clone())
        .child((
            node().style(move || indicator_style(look.get()).margin_top(drop)),
            column(content).style(style().gap(2).flex_grow(1.0).min_width(0)),
            key.map(|key| {
                node()
                    .child(text(key.to_string()))
                    .style(shortcut_style().margin_top(drop))
            }),
        ))
        .style(move || theme.with(|theme| choice_style(theme, look.get())))
}

/// The label of a choice and its description.
fn choice_texts(choice: &QuestionnaireChoice) -> View {
    let description = choice
        .description
        .clone()
        .map(|description| text(description).style(style().color(MUTED_FOREGROUND)));
    let label = text(choice.label.clone()).style(if description.is_some() {
        style().font_weight(500)
    } else {
        style()
    });
    (label, description).into_view()
}

fn choice_style(t: &Theme, look: ChoiceLook) -> Style {
    let edge = if look.invalid {
        DESTRUCTIVE
    } else if look.checked {
        FOREGROUND.with_alpha(0.3)
    } else {
        INPUT
    };
    let row = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Start)
        .gap(10)
        .min_height(44)
        .padding_x(12)
        .padding_y(10)
        .font_size(12)
        .line_height(1.375)
        .color(FOREGROUND)
        .border(1, edge)
        .focus_visible(focus_ring(t));
    if look.disabled {
        return row.merge(&disabled(t));
    }
    if look.checked {
        row.background(MUTED)
    } else {
        row.hover(style().background(MUTED.with_alpha(0.5)))
    }
}

/// The radio dot or the check box of a choice; an open one has no fill in
/// either scheme.
fn indicator_style(look: ChoiceLook) -> Style {
    let mark = mark_box(false, look.checked, !look.multiple);
    if !look.checked {
        return mark;
    }
    mark.paint(move |d, size| {
        if look.multiple {
            stroke_mark(d, Point::new(1.0, 1.0), CHECK);
        } else {
            let center = Point::new(size.width / 2.0, size.height / 2.0);
            d.circle(center, 4.0, PRIMARY_FOREGROUND);
        }
    })
}

/// The key of a choice: `size-4 border bg-background font-mono text-[0.625rem]`.
fn shortcut_style() -> Style {
    style()
        .size(16, 16)
        .flex_shrink(0.0)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .border(1, INPUT)
        .background(BACKGROUND)
        .font_family(MONO)
        .font_size(10)
        .line_height(1.0)
        .font_weight(500)
        .color(MUTED_FOREGROUND)
}

fn text_answer(session: Session, input: &TextInput) -> View {
    let value = binding(
        move || session.answer().with(|answer| answer.text().to_owned()),
        move |text: String| session.type_text(text),
    );
    text_input(value)
        .label(input.label.clone())
        .placeholder(input.placeholder.clone())
        .invalid(memo(move || session.is_invalid()))
        .style(style().width(pct(100)))
        .into_view()
}
