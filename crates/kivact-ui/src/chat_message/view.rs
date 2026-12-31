//! Role: The chat message component: one row of a conversation with its metadata.

use super::context::ChatMessageContext;
use super::look::{ChatAlign, ChatMessageState, ChatMessageStatus, ChatMessageTheme, ChatSender};
use crate::layer::{with_base_recipe_style, with_recipe_style};
use kivact_core::custom::Caller;
use kivact_core::i18n::message;
use kivact_core::state::{Value, memo, provide};
use kivact_core::view::{Children, Node, View, node, text};
use kivact_macros::component;

/// One message of a conversation around `children`: a
/// [`chat_bubble`](crate::chat_bubble()), several of them, or any other view beside
/// them (an attachment, a note).
///
/// `author`, and `header` after it, form the row above the content; `time`,
/// `status` and `footer` form the row below. `avatar` sits beside the message;
/// give the messages without one `.avatar(())` to keep them in line with their
/// neighbours. `sender` is the participant role, which also gives the side:
/// `align` overrides it. The looks given with `.variant(..)` also reach the
/// bubbles inside.
#[component]
pub fn chat_message(
    children: Children,
    author: Option<Value<String>>,
    #[prop(default = ChatSender::Assistant)] sender: Value<ChatSender>,
    align: Option<Value<ChatAlign>>,
    avatar: Option<View>,
    header: Option<View>,
    time: Option<Value<String>>,
    status: Option<Value<ChatMessageStatus>>,
    footer: Option<View>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let has_avatar = avatar.is_some();
    let has_header = author.is_some() || header.is_some();
    let has_footer = time.is_some() || status.is_some() || footer.is_some();
    let state = memo(move || ChatMessageState {
        sender: sender.get(),
        status: status.map(|status| status.get()),
        align: align.map_or_else(
            || match sender.get() {
                ChatSender::User => ChatAlign::End,
                ChatSender::Assistant | ChatSender::System => ChatAlign::Start,
            },
            |align| align.get(),
        ),
        has_header,
        has_footer,
        has_avatar,
    });
    let part = {
        let variants = variants.clone();
        move |view: Node, recipe: fn(&ChatMessageTheme) -> &crate::recipe::Recipe<_>| {
            with_recipe_style(view, recipe, &variants, move || state.get())
        }
    };
    let header = has_header.then(|| {
        let author = author.map(|author| part(text(author), |r| r.author_recipe()));
        part(node().child((author, header)), |r| r.header_recipe())
    });
    let footer = has_footer.then(|| {
        let time = time.map(|time| part(text(time), |r| r.time_recipe()));
        let status = status.map(|status| part(text(status_text(status)), |r| r.status_recipe()));
        part(node().child((time, status, footer)), |r| r.footer_recipe())
    });
    let context = ChatMessageContext {
        state,
        variants: variants.clone(),
    };
    let content = provide(context, move || children.into_views());
    let avatar = avatar.map(|avatar| part(node().child(avatar), |r| r.avatar_recipe()));
    let body = part(node().child((header, content, footer)), |r| r.body_recipe());
    with_base_recipe_style(
        node(),
        |r: &ChatMessageTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    )
    .child((avatar, body))
}

/// The localized text of `status`.
fn status_text(status: Value<ChatMessageStatus>) -> impl Fn() -> String + 'static {
    let sending = message("chat_message.sending", "Sending");
    let sent = message("chat_message.sent", "Sent");
    let delivered = message("chat_message.delivered", "Delivered");
    let read = message("chat_message.read", "Read");
    let failed = message("chat_message.error", "Failed");
    move || match status.get() {
        ChatMessageStatus::Sending => sending.get(),
        ChatMessageStatus::Sent => sent.get(),
        ChatMessageStatus::Delivered => delivered.get(),
        ChatMessageStatus::Read => read.get(),
        ChatMessageStatus::Error => failed.get(),
    }
}
