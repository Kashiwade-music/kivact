//! Role: One message of a conversation: its bubbles, its author and its metadata.
pub(crate) mod context;
pub(crate) mod look;
pub use context::use_chat_message_state;
pub use look::{ChatAlign, ChatMessageStatus, ChatSender};
mod view;
pub use view::{ChatMessage, chat_message};
