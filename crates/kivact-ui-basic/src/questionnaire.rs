//! Role: Questions asked one at a time: progress, answers, navigation and submit.

mod answers;
mod data;
mod session;
mod view;

pub use answers::{
    QuestionnaireChoices, QuestionnaireError, questionnaire_choices, questionnaire_error,
};
pub use data::{
    QuestionnaireAnswer, QuestionnaireChoice, QuestionnaireShortcuts, QuestionnaireStep,
};
pub use session::{QuestionnaireHandle, use_questionnaire};
pub use view::{
    Questionnaire, QuestionnaireActions, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireQuestion, QuestionnaireSkip, QuestionnaireSubmit,
    questionnaire, questionnaire_actions, questionnaire_next, questionnaire_previous,
    questionnaire_progress, questionnaire_question, questionnaire_skip, questionnaire_submit,
};
