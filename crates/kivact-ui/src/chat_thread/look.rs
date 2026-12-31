//! Role: The chat thread recipe state, recipe table and default looks.
use crate::button::look::ButtonVariant;
use crate::control_size::ControlSize;
use crate::look_common::column;

use crate::recipe::Look;
use crate::recipe::recipe_table;
use kivact_core::style::{Length, ThemeVar};
use kivact_core::style::{Style, Theme, style};

/// The distance from the end that still follows the newest message, in logical px.
pub static FOLLOW_SLACK_VAR: ThemeVar<f64> = ThemeVar::new("chat_thread.follow_slack", 24.0);
/// [`FOLLOW_SLACK_VAR`] as a length for a style.
pub const FOLLOW_SLACK: Length = Length::var(&FOLLOW_SLACK_VAR);

pub(crate) fn thread_root<S>(t: &Theme, s: &Look<S>) -> Style {
    column(t, s)
        .min_height(0)
        .position(kivact_core::style::Position::Relative)
}

pub(crate) fn viewport<S>(_: &Theme, _: &Look<S>) -> Style {
    style().flex_grow(1).min_height(0).min_width(0)
}

pub(crate) fn jump(_: &Theme, s: &Look<ChatThreadButtonState>) -> Style {
    let place = style()
        .position(kivact_core::style::Position::Absolute)
        .right(12);
    match s.direction {
        ChatScrollDirection::Start => place.top(12),
        ChatScrollDirection::End => place.bottom(12),
    }
}

/// Where the reader is in the log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChatThreadState {
    /// Whether earlier messages are above the view.
    pub can_scroll_to_start: bool,
    /// Whether newer messages are below the view.
    pub can_scroll_to_end: bool,
}

/// The measured view of the log, for a look that follows the scroll, such as a
/// fade over the end. It changes on every frame of a scroll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChatThreadViewportState {
    /// The distance from the end of the log, in logical px (0 while it follows).
    pub distance_to_end: f64,
    /// The height of the visible part of the log.
    pub height: f64,
}

/// Where a scroll button of the log leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatScrollDirection {
    /// To the first message.
    Start,
    /// To the newest message.
    End,
}

/// The state of a scroll button. Its variant is in the looks: read it with
/// `state.variant::<ButtonVariant>()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChatThreadButtonState {
    /// Where the button leads.
    pub direction: ChatScrollDirection,
}

recipe_table! {
    /// Styles for the persistent parts of ChatThread.
    ChatThreadTheme {
        root(root_recipe): ChatThreadState = thread_root,
        viewport(viewport_recipe): ChatThreadViewportState = viewport,
        content(content_recipe): ChatThreadState = crate::look_common::column,
        scroll_button(scroll_button_recipe): ChatThreadButtonState = jump,
        composer(composer_recipe): ChatThreadState = crate::look_common::slot,
    }
    settings {
        /// The variant of the scroll buttons, for a thread without
        /// [`button_variant`](crate::ChatThread::button_variant).
        button_variant(button_variant_value): ButtonVariant = ButtonVariant::Outline,
        /// The size of the scroll buttons, for a thread without
        /// [`button_size`](crate::ChatThread::button_size).
        button_size(button_size_value): ControlSize = ControlSize::Medium,
    }
}
