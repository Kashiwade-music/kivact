//! Role: The chat bubble component.

use super::look::{ChatBubbleGroup, ChatBubbleState, ChatBubbleTheme, ChatReactionsSide};
use crate::chat_message::context::message_context;
use crate::chat_message::look::{ChatAlign, ChatSender};
use crate::layer::{over_inherited, with_base_recipe_style, with_recipe_style};
use crate::{ControlSize, provide_control_size};
use kivact_core::custom::{Caller, PartState};
use kivact_core::state::{Callback, Value, memo};
use kivact_core::style::style;
use kivact_core::view::{Children, View, node};
use kivact_macros::component;

/// One bubble of a conversation around `content` (a string or any view).
///
/// Put it in a [`chat_message`](crate::chat_message()), which gives it the side
/// and the participant, or use it alone. `.on_press(..)` makes the bubble a
/// button. Choose its look with `.variant(..)`.
///
/// Setters: `align` puts the bubble on a side of its own; `group` is its place
/// in a run of bubbles from one participant; `reactions` is a small row (emoji,
/// a count) over the bubble's edge, and `actions` puts buttons there, extra
/// small by default; `reactions_side` and `reactions_align` choose the edge
/// and its end.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{chat_bubble, chat_message};
///
/// fn greeting() -> impl IntoView {
///     chat_message(chat_bubble("Lunch at noon?").reactions("👍 2")).author("Ada")
/// }
/// ```
#[component]
pub fn chat_bubble(
    content: View,
    align: Option<Value<ChatAlign>>,
    #[prop(default = ChatBubbleGroup::Single)] group: Value<ChatBubbleGroup>,
    reactions: Option<View>,
    actions: Option<Children>,
    #[prop(default = ChatReactionsSide::Bottom)] reactions_side: Value<ChatReactionsSide>,
    #[prop(default = ChatAlign::End)] reactions_align: Value<ChatAlign>,
    on_press: Option<Callback<()>>,
    #[caller] caller: Caller,
) -> impl Element {
    let message = message_context();
    let variants = match &message {
        Some(message) => over_inherited(&caller.variants(), &message.variants),
        None => caller.variants(),
    };
    let message = message.map(|message| message.state);
    let button = on_press.map(|_| kivact_interaction::use_button().control());
    let input = button.as_ref().map(kivact_core::custom::Part::state);
    let (has_reactions, has_actions) = (reactions.is_some(), actions.is_some());
    let state = memo(move || ChatBubbleState {
        sender: message.map_or(ChatSender::default(), |message| message.get().sender),
        align: align.map_or_else(
            || message.map_or(ChatAlign::default(), |message| message.get().align),
            |align| align.get(),
        ),
        group: group.get(),
        reactions_side: reactions_side.get(),
        reactions_align: reactions_align.get(),
        has_reactions,
        has_actions,
        is_pressable: input.is_some(),
        input: input.map_or_else(PartState::default, |input| input.get()),
    });
    // Prose, also when the bubble is a button.
    let body = node().style(style().text_wrap(true)).child(content);
    let body = match (button, on_press) {
        (Some(button), Some(press)) => body.part(button).on_press(press),
        _ => body,
    };
    let body = with_recipe_style(
        body,
        |r: &ChatBubbleTheme| r.content_recipe(),
        &variants,
        move || state.get(),
    );
    let edge = (has_reactions || has_actions).then(|| {
        let actions = actions.map(|actions| {
            provide_control_size(ControlSize::ExtraSmall, move || actions.into_views())
        });
        with_recipe_style(
            node().child((reactions, actions)),
            |r: &ChatBubbleTheme| r.reactions_recipe(),
            &variants,
            move || state.get(),
        )
    });
    with_base_recipe_style(
        node(),
        |r: &ChatBubbleTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    )
    .child((body, edge))
}
