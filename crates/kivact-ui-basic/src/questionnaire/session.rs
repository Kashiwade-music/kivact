//! Role: Where a questionnaire is, what its keys do and when it may go on.

use super::data::{QuestionnaireAnswer, QuestionnaireShortcuts, QuestionnaireStep};
use kivact::custom::NodeRefExt;
use kivact::i18n::message_with;
use kivact::state::{Callback, Signal, Value, memo, signal, use_context};
use kivact::view::{Handled, Key, KeyEvent, Modifiers, NodeRef, Role, node_ref};

/// The questionnaire around a view, see [`use_questionnaire`].
#[derive(Clone, Copy)]
pub struct QuestionnaireHandle {
    session: Session,
    title: Value<String>,
    description: Value<String>,
    progress: Value<String>,
    submit_label: Value<String>,
}

/// The [`questionnaire()`](super::view::questionnaire()) around the calling view, for
/// its `content`. Setup only.
///
/// # Panics
///
/// Outside a questionnaire.
#[track_caller]
pub fn use_questionnaire() -> QuestionnaireHandle {
    use_context::<QuestionnaireHandle>()
}

impl QuestionnaireHandle {
    pub(super) fn new(session: Session, submit_label: Value<String>) -> Self {
        let progress = message_with(
            "basic.questionnaire.progress",
            "Question {current} of {total}",
            move || {
                [
                    ("current", (session.index.get() + 1).to_string()),
                    ("total", session.total().to_string()),
                ]
            },
        );
        let step = session.step;
        Self {
            session,
            title: memo(move || step.with(|step| step.title.clone())),
            description: memo(move || step.with(|step| step.description.clone())),
            progress,
            submit_label,
        }
    }

    pub(super) fn session(self) -> Session {
        self.session
    }

    pub(super) fn submit_label(self) -> Value<String> {
        self.submit_label
    }

    /// The title of the step shown.
    pub fn title(self) -> Value<String> {
        self.title
    }

    /// The description of the step shown; empty without one.
    pub fn description(self) -> Value<String> {
        self.description
    }

    /// "Question 1 of 3".
    pub fn progress(self) -> Value<String> {
        self.progress
    }
}

// xtask-allow(state): independent: the caller owns the answers and the step shown; `refused` only names a step, and `is_invalid` derives from the answers whether it still counts
/// The state of one questionnaire.
#[derive(Clone, Copy)]
pub(super) struct Session {
    steps: Value<Vec<QuestionnaireStep>>,
    answers: Signal<Vec<QuestionnaireAnswer>>,
    current: Signal<usize>,
    /// The step the user tried to leave without an answer.
    refused: Signal<Option<usize>>,
    shortcuts: Option<QuestionnaireShortcuts>,
    on_submit: Option<Callback<Vec<QuestionnaireAnswer>>>,
    index: Value<usize>,
    step: Value<QuestionnaireStep>,
    answer: Value<QuestionnaireAnswer>,
    /// Next and Submit: where the focus goes when a step is replaced.
    next: NodeRef,
    submit: NodeRef,
}

impl Session {
    pub(super) fn new(
        steps: Value<Vec<QuestionnaireStep>>,
        answers: Signal<Vec<QuestionnaireAnswer>>,
        current: Signal<usize>,
        shortcuts: Option<QuestionnaireShortcuts>,
        on_submit: Option<Callback<Vec<QuestionnaireAnswer>>>,
    ) -> Self {
        let index = memo(move || current.get().min(steps.with(Vec::len).saturating_sub(1)));
        Self {
            steps,
            answers,
            current,
            refused: signal(None),
            shortcuts,
            on_submit,
            index,
            step: memo(move || {
                steps
                    .with(|steps| steps.get(index.get()).cloned())
                    .unwrap_or_else(|| QuestionnaireStep::new(""))
            }),
            answer: memo(move || {
                answers
                    .with(|answers| answers.get(index.get()).cloned())
                    .unwrap_or_default()
            }),
            next: node_ref(),
            submit: node_ref(),
        }
    }

    pub(super) fn index(self) -> Value<usize> {
        self.index
    }

    pub(super) fn step(self) -> Value<QuestionnaireStep> {
        self.step
    }

    pub(super) fn answer(self) -> Value<QuestionnaireAnswer> {
        self.answer
    }

    pub(super) fn shortcuts(self) -> Option<QuestionnaireShortcuts> {
        self.shortcuts
    }

    pub(super) fn next_button(self) -> NodeRef {
        self.next
    }

    pub(super) fn submit_button(self) -> NodeRef {
        self.submit
    }

    pub(super) fn total(self) -> usize {
        self.steps.with(Vec::len)
    }

    pub(super) fn is_last(self) -> bool {
        self.index.get() + 1 >= self.total()
    }

    pub(super) fn is_required(self) -> bool {
        self.step.with(|step| step.required)
    }

    /// Whether the step shown was refused and still has no answer.
    pub(super) fn is_invalid(self) -> bool {
        let index = self.index.get();
        self.refused.get() == Some(index) && self.is_open(index)
    }

    /// Whether the step at `index` has neither an answer nor a permitted skip.
    fn is_open(self, index: usize) -> bool {
        let required = self
            .steps
            .with(|steps| steps.get(index).is_some_and(|step| step.required));
        self.answers.with(|answers| match answers.get(index) {
            None | Some(QuestionnaireAnswer::Unanswered) => true,
            Some(QuestionnaireAnswer::Skipped) => required,
            Some(QuestionnaireAnswer::Answered { .. }) => false,
        })
    }

    fn write(self, answer: QuestionnaireAnswer) {
        let index = self.index.get_untracked();
        self.answers.update(|answers| {
            if answers.len() <= index {
                answers.resize(index + 1, QuestionnaireAnswer::Unanswered);
            }
            answers[index] = answer;
        });
    }

    pub(super) fn press(self, value: &str) {
        let next = self
            .step
            .with_untracked(|step| self.answer.get_untracked().toggled(step, value));
        self.write(next);
    }

    pub(super) fn type_text(self, text: String) {
        let next = self
            .step
            .with_untracked(|step| self.answer.get_untracked().typed(step, text));
        self.write(next);
    }

    /// Go to the next step or submit, unless the step shown has no answer.
    pub(super) fn advance(self) {
        let index = self.index.get_untracked();
        if self.is_open(index) {
            self.refused.set(Some(index));
        } else if self.is_last() {
            self.submit();
        } else {
            self.show(index + 1);
        }
    }

    /// Go to the step before; `false` on the first one.
    pub(super) fn go_back(self) -> bool {
        let Some(index) = self.index.get_untracked().checked_sub(1) else {
            return false;
        };
        self.show(index);
        true
    }

    pub(super) fn skip(self) {
        self.write(QuestionnaireAnswer::Skipped);
        self.advance();
    }

    fn show(self, index: usize) {
        self.current.set(index);
        let is_last = index + 1 >= self.steps.with_untracked(Vec::len);
        let forward = if is_last { self.submit } else { self.next };
        // A layout of the caller's can leave the button out.
        if forward.mounted_node().is_some() {
            forward.focus();
        }
    }

    /// Report the answers, or show the first step that still needs one.
    fn submit(self) {
        if let Some(open) = (0..self.total()).find(|index| self.is_open(*index)) {
            self.refused.set(Some(open));
            self.show(open);
        } else if let Some(on_submit) = self.on_submit {
            on_submit.call(self.answers.get_untracked());
        }
    }

    pub(super) fn on_key(self, event: &KeyEvent) -> Handled {
        let modifiers = event.modifiers();
        let plain = modifiers == Modifiers::default();
        let in_text = event.target_role() == Some(Role::TextBox);
        let on_choice = matches!(
            event.target_role(),
            Some(Role::RadioButton | Role::CheckBox)
        );
        let answered = matches!(
            self.answer.get_untracked(),
            QuestionnaireAnswer::Answered { .. }
        );
        match event.key() {
            _ if event.repeat() => return Handled::No,
            Key::Enter if modifiers.ctrl || modifiers.meta => self.advance(),
            Key::Enter if plain && answered && (in_text || on_choice) => self.advance(),
            _ if !plain && !modifiers.shift || in_text => return Handled::No,
            Key::ArrowLeft if !on_choice => {
                if !self.go_back() {
                    return Handled::No;
                }
            }
            Key::ArrowRight if !on_choice && !self.is_open(self.index.get_untracked()) => {
                if !self.is_last() {
                    self.advance();
                }
            }
            _ => {
                let choice = self.shortcuts.zip(event.text()).and_then(|(keys, text)| {
                    self.step.with_untracked(|step| step.choice_at(text, keys))
                });
                let Some(choice) = choice else {
                    return Handled::No;
                };
                self.press(&choice);
            }
        }
        Handled::Yes
    }
}
