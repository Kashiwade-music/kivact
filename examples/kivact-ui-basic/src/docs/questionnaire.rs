//! Catalog page of Questionnaire: standalone, in a card and in a dialog.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::use_toaster;
use kivact::prelude::*;
use kivact_ui_basic as basic;
use kivact_ui_basic::{QuestionnaireAnswer, QuestionnaireChoice, QuestionnaireStep};

pub(crate) fn page() -> Page {
    Page::new("questionnaire", "Questionnaire", "Components", include_str!("questionnaire.rs"))
        .description("Several questions, asked one at a time, with choices, free text and optional steps.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "standalone",
            "Standalone",
            "Pass the steps and the signal of the answers. shortcuts puts a letter on every choice, and pressing it chooses the choice.",
            standalone,
        ).centered().wide())
        .example(Example::new(
            "card",
            "Card",
            "content(..) arranges the parts in another way. use_questionnaire() gives the texts of the step shown.",
            card_layout,
        ).centered().wide())
        .example(Example::new(
            "dialog",
            "Dialog",
            "The questionnaire is the content of a dialog.",
            dialog_layout,
        ).centered().wide())
        .example(Example::new(
            "no-description",
            "No description",
            "A step needs only a title and its choices.",
            no_description,
        ).centered().wide())
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled choice is shown but cannot be chosen, and gets no shortcut.",
            disabled,
        ).centered().wide())
        .example(Example::new(
            "answers",
            "Answers",
            "The answers are a signal: read them while the user answers, or reset them. current moves the questionnaire from outside.",
            answers,
        ).centered().wide())
}

// example: standalone
fn standalone() -> impl IntoView {
    basic::questionnaire(prototype_steps(), signal(Vec::new()))
        .shortcuts(basic::QuestionnaireShortcuts::Letters)
        .submit_label("Save answers")
        .on_submit(show_answers)
        .style(style().max_width(512))
}
// end example

// example: card
fn card_layout() -> impl IntoView {
    basic::questionnaire(prototype_steps(), signal(Vec::new()))
        .shortcuts(basic::QuestionnaireShortcuts::Numbers)
        .submit_label("Save answers")
        .on_submit(show_answers)
        .style(style().max_width(512))
        .content(|| {
            let question = basic::use_questionnaire();
            kivact::ui::card(basic::questionnaire_choices())
                .header(
                    basic::card_header(text(question.title()))
                        .description(question.description())
                        .action(basic::questionnaire_progress()),
                )
                .footer(basic::questionnaire_actions())
                .style(style().width(pct(100)))
        })
}
// end example

// example: dialog
fn dialog_layout() -> impl IntoView {
    let open = signal(false);
    let answers = signal(Vec::new());
    let trigger = button("Open questionnaire").variant(ButtonVariant::Outline);
    let dialog = dialog("Plan an agent interface", open)
        .hide_title(true)
        .description("Answer three questions to shape the next prototype.")
        .content(move || {
            basic::questionnaire(prototype_steps(), answers)
                .submit_label("Save answers")
                .on_submit(show_answers)
        })
        .attach(trigger);
    row(dialog)
}
// end example

// example: no-description
fn no_description() -> impl IntoView {
    let steps = vec![
        QuestionnaireStep::new("What should the agent do next?")
            .choices([
                QuestionnaireChoice::new("inspect", "Inspect the codebase"),
                QuestionnaireChoice::new("implement", "Implement the change"),
                QuestionnaireChoice::new("review", "Review the result"),
            ])
            .required(true),
    ];
    basic::questionnaire(steps, signal(Vec::new()))
        .shortcuts(basic::QuestionnaireShortcuts::Letters)
        .submit_label("Save answers")
        .on_submit(show_answers)
        .style(style().max_width(512))
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    let steps = vec![
        QuestionnaireStep::new("Choose a plan")
            .description("Enterprise is not available on your account.")
            .choices([
                QuestionnaireChoice::new("plus", "Plus")
                    .description("For individuals and small teams"),
                QuestionnaireChoice::new("pro", "Pro").description("For growing businesses"),
                QuestionnaireChoice::new("enterprise", "Enterprise")
                    .description("For large teams and enterprises")
                    .disabled(true),
            ])
            .required(true),
    ];
    basic::questionnaire(steps, signal(Vec::new()))
        .submit_label("Save answers")
        .on_submit(show_answers)
        .content(|| {
            (
                basic::questionnaire_question(),
                basic::questionnaire_actions(),
            )
        })
        .style(style().max_width(512))
}
// end example

// example: answers
fn answers() -> impl IntoView {
    let current = signal(0usize);
    let answers = signal(Vec::<QuestionnaireAnswer>::new());
    column((
        basic::questionnaire(prototype_steps(), answers).current(current),
        basic::separator(),
        basic::muted(move || summary(&answers.get())),
        button("Start again")
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                answers.set(Vec::new());
                current.set(0);
            })
            .style(style().align_self(Align::Start)),
    ))
    .style(style().width(pct(100)).max_width(512).gap(16))
}
// end example

/// The questions of the standalone, card and dialog examples.
fn prototype_steps() -> Vec<QuestionnaireStep> {
    vec![
        QuestionnaireStep::new("What should we prototype next?")
            .description("Choose one direction or write another answer.")
            .choices([
                QuestionnaireChoice::new("delegation", "Sub-agent delegation")
                    .description("Show when work is delegated and what comes back."),
                QuestionnaireChoice::new("questions", "Question prompts")
                    .description("Show choices while the agent waits for input."),
                QuestionnaireChoice::new("both", "Both together")
                    .description("Explore one unified interaction pattern."),
            ])
            .input("Another direction")
            .placeholder("Type another direction…")
            .required(true),
        QuestionnaireStep::new("What should every progress update include?")
            .description("Select all that apply, or skip this question.")
            .choices([
                QuestionnaireChoice::new("progress", "Progress"),
                QuestionnaireChoice::new("decisions", "Decisions"),
                QuestionnaireChoice::new("risks", "Risks"),
            ])
            .multiple(true),
        QuestionnaireStep::new("When should this be revisited?")
            .description("Choose when this should be revisited.")
            .choices([
                QuestionnaireChoice::new("week", "This week"),
                QuestionnaireChoice::new("cycle", "Next cycle"),
                QuestionnaireChoice::new("later", "Revisit later"),
            ])
            .required(true),
    ]
}

/// The answers as "Direction: both · Progress signals: None · Timing: week".
fn summary(answers: &[QuestionnaireAnswer]) -> String {
    ["Direction", "Progress signals", "Timing"]
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let answer = answers.get(index).cloned().unwrap_or_default();
            let mut values = answer.choices().to_vec();
            values.extend(Some(answer.text().to_owned()).filter(|text| !text.is_empty()));
            if values.is_empty() {
                values.push("None".to_owned());
            }
            format!("{name}: {}", values.join(", "))
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

fn show_answers(answers: Vec<QuestionnaireAnswer>) {
    use_toaster().push(Toast::new("Questionnaire submitted").description(summary(&answers)));
}
