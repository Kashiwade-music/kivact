//! Role: One bubble of a conversation: its content, and the reactions over its edge.
pub(crate) mod look;
pub use look::{BubbleVariant, ChatBubbleGroup, ChatReactionsSide};
mod view;
pub use view::{ChatBubble, chat_bubble};
