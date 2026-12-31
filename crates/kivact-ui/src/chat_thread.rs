//! Role: Keep a semantic message log attached to growing content through follow-end.

mod item;
pub(crate) mod look;
mod view;

pub use item::{ChatThreadItem, chat_thread_item, use_chat_thread_context};
pub use view::{ChatThread, chat_thread};
