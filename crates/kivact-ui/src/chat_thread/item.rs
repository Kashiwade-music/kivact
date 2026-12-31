//! Role: A message of the log that the thread's handle can find.

use kivact_core::ErrorKind;
use kivact_core::custom::raise;
use kivact_core::state::try_use_context;
use kivact_core::style::{FlexDirection, style};
use kivact_core::view::{View, node};
use kivact_interaction::ChatThreadApi;
use kivact_macros::component;

/// The handle of the thread around this component: `None` outside a
/// [`chat_thread`](crate::chat_thread()). Setup only.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::use_chat_thread_context;
///
/// /// A line at the end of the log that leads back to its first message.
/// #[component]
/// fn back_to_start() -> impl Element {
///     let thread = use_chat_thread_context();
///     button("Read from the start").on_press(move || {
///         if let Some(thread) = thread {
///             thread.scroll_to_start();
///         }
///     })
/// }
/// ```
#[track_caller]
pub fn use_chat_thread_context() -> Option<ChatThreadApi> {
    try_use_context::<ChatThreadApi>()
}

/// A message in a [`chat_thread`](crate::chat_thread()) that the thread's handle
/// can scroll to and report as visible, under the name `id`.
///
/// With `scroll_anchor` the item begins a turn: when it joins a log on screen,
/// it goes to the start of the view and the answer grows below it, instead of
/// the log following its end. Set it on what the user sends.
///
/// It finds the thread by context: give the items to `chat_thread` itself, in a
/// tuple, a `Vec` or a `for_each`. A `column` around them is built before the
/// thread is, and building an item there panics.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{chat_bubble, chat_message, chat_thread, chat_thread_item};
///
/// fn log() -> impl IntoView {
///     let questions = signal(vec!["What is a signal?".to_owned()]);
///     chat_thread(for_index(questions, |index, question| {
///         chat_thread_item(
///             format!("question-{index}"),
///             chat_message(chat_bubble(text(question))),
///         )
///         .scroll_anchor(true)
///     }))
///     .style(style().height(240))
/// }
/// ```
#[component]
pub fn chat_thread_item(
    id: String,
    children: View,
    #[prop(default = false)] scroll_anchor: bool,
) -> impl Element {
    let item = node()
        .style(
            style()
                .flex_direction(FlexDirection::Column)
                .flex_shrink(0)
                .min_width(0),
        )
        .child(children);
    let Some(thread) = use_chat_thread_context() else {
        raise(
            ErrorKind::Message,
            "chat_thread_item: no chat thread around it; give it to chat_thread itself, in a tuple, a Vec or a for_each, not in a column that is built first",
        )
    };
    item.node_ref(thread.item(id, scroll_anchor))
}
