//! Role: The chat message recipe state, recipe table and default looks.

use crate::look_common::{column, muted, row, slot};
use crate::recipe::Look;
use crate::recipe::recipe_table;
use kivact_core::style::{Align, FlexDirection, Style, Theme, color, font, space, style};
use kivact_macros::Prop;

/// Message facts passed to every message recipe.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatMessageState {
    /// The participant role.
    pub sender: ChatSender,
    /// The delivery state, when the message shows one.
    pub status: Option<ChatMessageStatus>,
    /// The side of the conversation the message sits on.
    pub align: ChatAlign,
    /// Whether a row above the content shows the author or a header.
    pub has_header: bool,
    /// Whether a row below the content shows the time, the status or a footer.
    pub has_footer: bool,
    /// Whether the message has an avatar slot.
    pub has_avatar: bool,
}

recipe_table! {
    /// Styles for the persistent parts of ChatMessage.
    ChatMessageTheme {
        root(root_recipe): ChatMessageState = root,
        avatar(avatar_recipe): ChatMessageState = slot,
        body(body_recipe): ChatMessageState = body,
        header(header_recipe): ChatMessageState = band,
        author(author_recipe): ChatMessageState = author,
        footer(footer_recipe): ChatMessageState = band,
        time(time_recipe): ChatMessageState = muted,
        status(status_recipe): ChatMessageState = muted,
    }
}

/// The participant role; the author name remains caller supplied text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Prop)]
pub enum ChatSender {
    /// The person using the application: its messages sit at the end.
    User,
    /// Anyone who answers.
    #[default]
    Assistant,
    /// The application itself.
    System,
}

/// Delivery state of a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Prop)]
pub enum ChatMessageStatus {
    /// On its way.
    Sending,
    /// Accepted by the server.
    Sent,
    /// Arrived at the recipient.
    Delivered,
    /// Seen by the recipient.
    Read,
    /// Not sent.
    Error,
}

/// The side of the conversation chat content sits on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Prop)]
pub enum ChatAlign {
    /// The start side.
    #[default]
    Start,
    /// The end side.
    End,
}

fn root(t: &Theme, s: &Look<ChatMessageState>) -> Style {
    row(t, s)
        .align_items(Align::Start)
        .flex_direction(match s.align {
            ChatAlign::Start => FlexDirection::Row,
            ChatAlign::End => FlexDirection::RowReverse,
        })
}

fn body(t: &Theme, s: &Look<ChatMessageState>) -> Style {
    column(t, s)
        .flex_grow(1)
        .min_width(0)
        .align_items(match s.align {
            ChatAlign::Start => Align::Start,
            ChatAlign::End => Align::End,
        })
}

fn band(t: &Theme, _: &Look<ChatMessageState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(t.get(&space::SM_VAR))
}

fn author(t: &Theme, _: &Look<ChatMessageState>) -> Style {
    style()
        .font_size(t.get(&font::SIZE_VAR))
        .font_weight(t.get(&font::WEIGHT_STRONG_VAR))
        .color(color::TEXT)
}
