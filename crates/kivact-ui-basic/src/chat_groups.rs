//! Role: The Lyra stacks of chat messages and of chat bubbles.

use kivact::component;
use kivact::style::{pct, style};
use kivact::view::{View, column};

/// Messages of one sender in a row, 6 px apart (`MessageGroup`): several
/// `kivact::ui::chat_message`s of a conversation that belong together.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{chat_bubble, chat_message};
/// use kivact_ui_basic as basic;
///
/// fn run() -> impl IntoView {
///     basic::message_group((
///         chat_message(chat_bubble("Define \"zero.\"")),
///         chat_message(chat_bubble("What do you mean?")),
///     ))
/// }
/// ```
#[component]
pub fn message_group(children: View) -> impl Element {
    column(children).style(style().width(pct(100)).min_width(0).gap(6))
}

/// Bubbles that belong together, 8 px apart (`BubbleGroup`): in one
/// `kivact::ui::chat_message`, or in a conversation without messages.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{chat_bubble, chat_message};
/// use kivact_ui_basic as basic;
///
/// fn answer() -> impl IntoView {
///     chat_message(basic::bubble_group((
///         chat_bubble("It is always a one-line change."),
///         chat_bubble("Alright, go for it."),
///     )))
/// }
/// ```
#[component]
pub fn bubble_group(children: View) -> impl Element {
    column(children).style(style().width(pct(100)).min_width(0).gap(8))
}
