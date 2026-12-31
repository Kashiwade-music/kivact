//! Role: The questions of a questionnaire and the answers to them.

/// One choice of a [`QuestionnaireStep`].
#[derive(Clone, Debug, PartialEq)]
pub struct QuestionnaireChoice {
    pub(super) value: String,
    pub(super) label: String,
    pub(super) description: Option<String>,
    pub(super) disabled: bool,
}

impl QuestionnaireChoice {
    /// A choice that answers with `value` and shows `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    /// A line of helper text under the label.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// The value the choice answers with.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// The label of the choice.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The helper text that [`description`](Self::description) set.
    pub fn description_text(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Show the choice, but do not let it be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The text box of a step.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TextInput {
    pub(super) label: String,
    pub(super) placeholder: String,
}

/// One question of a [`questionnaire()`](super::questionnaire()): a title with
/// choices, a text box or both.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestionnaireStep {
    pub(super) title: String,
    pub(super) description: String,
    pub(super) choices: Vec<QuestionnaireChoice>,
    pub(super) multiple: bool,
    pub(super) input: Option<TextInput>,
    pub(super) required: bool,
}

impl QuestionnaireStep {
    /// The question `title`. Give it [`choices`](Self::choices), an
    /// [`input`](Self::input) or both.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: String::new(),
            choices: Vec::new(),
            multiple: false,
            input: None,
            required: false,
        }
    }

    /// A line of helper text under the title.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }

    /// The choices, of which one is chosen unless the step is
    /// [`multiple`](Self::multiple).
    pub fn choices(mut self, choices: impl IntoIterator<Item = QuestionnaireChoice>) -> Self {
        self.choices = choices.into_iter().collect();
        self
    }

    /// Let several choices be chosen, with checkboxes.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// A text box after the choices, named `label` for assistive technology.
    /// Text replaces the choice of a step with one answer.
    pub fn input(mut self, label: impl Into<String>) -> Self {
        self.input = Some(TextInput {
            label: label.into(),
            placeholder: self
                .input
                .map(|input| input.placeholder)
                .unwrap_or_default(),
        });
        self
    }

    /// The hint in the empty text box of [`input`](Self::input).
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.input = Some(TextInput {
            label: self.input.map(|input| input.label).unwrap_or_default(),
            placeholder: text.into(),
        });
        self
    }

    /// Ask for an answer before going on. A step that is not required has a
    /// Skip button.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// The choices that can be chosen, in order.
    fn enabled(&self) -> impl Iterator<Item = &QuestionnaireChoice> {
        self.choices.iter().filter(|choice| !choice.disabled)
    }

    /// The key that chooses the choice `value`.
    pub(super) fn key_of(&self, value: &str, keys: QuestionnaireShortcuts) -> Option<char> {
        self.enabled()
            .zip(keys.keys())
            .find_map(|(choice, key)| (choice.value == value).then_some(key))
    }

    /// The choice that `text`, a typed key, chooses.
    pub(super) fn choice_at(&self, text: &str, keys: QuestionnaireShortcuts) -> Option<String> {
        self.enabled().zip(keys.keys()).find_map(|(choice, key)| {
            text.eq_ignore_ascii_case(key.encode_utf8(&mut [0; 4]))
                .then(|| choice.value.clone())
        })
    }
}

/// The keys that choose the choices of a [`questionnaire()`](super::questionnaire()).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionnaireShortcuts {
    /// `A` to `Z`.
    Letters,
    /// `1` to `9`.
    Numbers,
}

impl QuestionnaireShortcuts {
    fn keys(self) -> std::ops::RangeInclusive<char> {
        match self {
            Self::Letters => 'A'..='Z',
            Self::Numbers => '1'..='9',
        }
    }
}

/// The answer to one step of a [`questionnaire()`](super::questionnaire()).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum QuestionnaireAnswer {
    /// The user has not answered the step.
    #[default]
    Unanswered,
    /// The user skipped the step.
    Skipped,
    /// The values of the chosen choices, in the order of the step, and the text
    /// of the text box. At least one of them is not empty.
    Answered { choices: Vec<String>, text: String },
}

impl QuestionnaireAnswer {
    /// The values of the chosen choices.
    pub fn choices(&self) -> &[String] {
        match self {
            Self::Answered { choices, .. } => choices,
            Self::Unanswered | Self::Skipped => &[],
        }
    }

    /// The text of the text box.
    pub fn text(&self) -> &str {
        match self {
            Self::Answered { text, .. } => text,
            Self::Unanswered | Self::Skipped => "",
        }
    }

    /// The answer of `choices` and `text`; without either there is none.
    pub(super) fn of(choices: Vec<String>, text: String) -> Self {
        if choices.is_empty() && text.trim().is_empty() {
            Self::Unanswered
        } else {
            Self::Answered { choices, text }
        }
    }

    /// The answer after the choice `value` of `step` is pressed.
    pub(super) fn toggled(&self, step: &QuestionnaireStep, value: &str) -> Self {
        if !step.multiple {
            return Self::of(vec![value.to_owned()], String::new());
        }
        let was = self.choices();
        let is_chosen = |choice: &str| was.iter().any(|chosen| chosen == choice);
        let choices = step
            .choices
            .iter()
            .map(|choice| choice.value.as_str())
            .filter(|choice| is_chosen(choice) != (*choice == value))
            .map(str::to_owned)
            .collect();
        Self::of(choices, self.text().to_owned())
    }

    /// The answer after the text box of `step` changes to `text`.
    pub(super) fn typed(&self, step: &QuestionnaireStep, text: String) -> Self {
        let replaces = !step.multiple && !text.trim().is_empty();
        let choices = if replaces {
            Vec::new()
        } else {
            self.choices().to_vec()
        };
        Self::of(choices, text)
    }
}
