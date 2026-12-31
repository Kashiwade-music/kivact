//! Role: What a message tells the bubbles and other parts inside it.

use crate::chat_message::look::ChatMessageState;
use kivact_core::state::{Value, try_use_context};
use kivact_core::view::Variants;

#[derive(Clone)]
pub(crate) struct ChatMessageContext {
    pub(crate) state: Value<ChatMessageState>,
    /// The looks given to the message, which its bubbles inherit.
    pub(crate) variants: Variants,
}

/// The facts of the closest message: `None` outside a
/// [`chat_message`](crate::chat_message()). A part inside a message (a bubble, an
/// attachment) reads the side it belongs on.
pub fn use_chat_message_state() -> Option<Value<ChatMessageState>> {
    message_context().map(|context| context.state)
}

pub(crate) fn message_context() -> Option<ChatMessageContext> {
    try_use_context::<ChatMessageContext>()
}
