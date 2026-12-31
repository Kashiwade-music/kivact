//! Role: Build the chat thread's log, its viewport and its scroll buttons.

use crate::button::look::ButtonVariant;
use crate::chat_message::look::ChatAlign;
use crate::chat_thread::look::{
    ChatScrollDirection, ChatThreadButtonState, ChatThreadState, ChatThreadTheme,
    ChatThreadViewportState,
};
use crate::control_size::ControlSize;
use crate::layer::{with_base_recipe_style, with_recipe_style};
use kivact_core::custom::Caller;
use kivact_core::i18n::message;
use kivact_core::state::{Callback, IntoValue, Value, callback, memo, provide};
use kivact_core::style::{FlexDirection, Justify, style, use_theme};
use kivact_core::view::{
    Children, Element, IntoView, Node, Role, Scroll, ScrollAxes, Variants, View, icon, node,
    scroll, show,
};
use kivact_interaction::{ChatThreadApi, use_chat_thread};
use kivact_macros::component;

/// A scrollable message log that follows new content until the reader scrolls away.
///
/// `children` are the messages. Give those that the app scrolls to a name with
/// [`chat_thread_item`](crate::chat_thread_item()). `api` is the handle of
/// [`use_chat_thread`](kivact_interaction::use_chat_thread) that moves the log
/// from outside; parts inside read it with
/// [`use_chat_thread_context`](crate::use_chat_thread_context).
/// `history_revision` is the history generation: change it in the batch that
/// prepends earlier messages, and detached readers keep the same visible content.
///
/// `composer` is placed below the viewport. `empty` is the empty-log content,
/// shown while `empty_when` is true (default false). `loading_top` shows an
/// earlier-history loading status above the messages, `streaming` shows a typing
/// indicator after them, `gap` sets the spacing between children, and `align`
/// places short history at the start or end of its viewport.
///
/// `scroll_button` (on by default) shows a button that leads to the newest
/// message while the reader is away from it, and `start_button` one that leads to
/// the first message. `button_variant` and `button_size` are the look of both;
/// the theme gives the default.
#[component]
pub fn chat_thread(
    children: Children,
    api: Option<ChatThreadApi>,
    history_revision: Option<Value<u64>>,
    composer: Option<Children>,
    empty: Option<View>,
    #[prop(default = false)] empty_when: Value<bool>,
    #[prop(default = false)] loading_top: Value<bool>,
    #[prop(default = false)] streaming: Value<bool>,
    gap: Option<Value<f64>>,
    #[prop(default = ChatAlign::Start)] align: Value<ChatAlign>,
    #[prop(default = true)] scroll_button: Value<bool>,
    #[prop(default = false)] start_button: Value<bool>,
    button_variant: Option<ButtonVariant>,
    button_size: Option<Value<ControlSize>>,
    #[caller] caller: Caller,
) -> impl Element {
    let api = api.unwrap_or_else(use_chat_thread);
    api.follow_with(follow_slack(), history_revision);
    let own = use_theme().get_untracked().ext::<ChatThreadTheme>();
    let (to_start, to_end) = (api.can_scroll_to_start(), api.can_scroll_to_end());
    let thread = Thread {
        api,
        variants: caller.variants(),
        state: memo(move || ChatThreadState {
            can_scroll_to_start: to_start.get(),
            can_scroll_to_end: to_end.get(),
        }),
        button_variant: button_variant.unwrap_or(*own.button_variant_value()),
        button_size: button_size.unwrap_or_else(|| (*own.button_size_value()).into_value()),
    };
    let messages = (
        crate::spinner().hidden(move || !loading_top.get()),
        empty.map(|view| node().hidden(move || !empty_when.get()).child(view)),
        provide(api, move || children.into_views()),
        crate::typing_indicator().hidden(move || !streaming.get()),
    );
    let viewport = thread.viewport(thread.messages(node().child(messages), gap, align));
    let start_shown = memo(move || start_button.get() && to_start.get());
    let end_shown = memo(move || scroll_button.get() && to_end.get());
    let start = thread.button(ChatScrollDirection::Start, start_shown);
    let end = thread.button(ChatScrollDirection::End, end_shown);
    let composer = composer.map(|composer| {
        let composer = provide(api, move || composer.into_views());
        thread.part(node().child(composer), |r| r.composer_recipe())
    });
    let state = thread.state;
    with_base_recipe_style(
        node().role(Role::Log),
        |r: &ChatThreadTheme| r.root_recipe(),
        &thread.variants,
        move || state.get(),
    )
    .child((viewport, start, end, composer))
}

/// What the parts of a thread are built from.
struct Thread {
    api: ChatThreadApi,
    variants: Variants,
    state: Value<ChatThreadState>,
    button_variant: ButtonVariant,
    button_size: Value<ControlSize>,
}

impl Thread {
    fn part(
        &self,
        view: Node,
        recipe: fn(&ChatThreadTheme) -> &crate::recipe::Recipe<ChatThreadState>,
    ) -> Node {
        let state = self.state;
        with_recipe_style(view, recipe, &self.variants, move || state.get())
    }

    /// The column of the messages. It fills a short log, but not beside the
    /// room under a new turn, which is measured from its end.
    fn messages(&self, column: Node, gap: Option<Value<f64>>, align: Value<ChatAlign>) -> Node {
        let new_turn = self.api.has_new_turn();
        self.part(column, |r| r.content_recipe())
            .node_ref(self.api.messages_ref())
            .style(move || {
                let s = style()
                    .flex_direction(FlexDirection::Column)
                    .flex_shrink(0)
                    .justify_content(match align.get() {
                        ChatAlign::End => Justify::End,
                        ChatAlign::Start => Justify::Start,
                    });
                let s = if new_turn.get() {
                    s.flex_grow(0).min_height(0)
                } else {
                    s.flex_grow(1)
                };
                match gap {
                    Some(gap) => s.gap(gap.get()),
                    None => s,
                }
            })
    }

    fn viewport(&self, messages: Node) -> Scroll {
        let space = self.api.turn_space();
        let content = node()
            .node_ref(self.api.content_ref())
            .style(move || {
                style()
                    .flex_direction(FlexDirection::Column)
                    .flex_grow(1)
                    .flex_shrink(0)
                    .min_width(0)
                    .padding_bottom(space.get())
            })
            .child(messages);
        let viewport = self.api.viewport_ref();
        let (distance, rect) = (self.api.distance_to_end(), viewport.rect());
        with_recipe_style(
            scroll(content)
                .axes(ScrollAxes::Vertical)
                .node_ref(viewport),
            |r: &ChatThreadTheme| r.viewport_recipe(),
            &self.variants,
            move || ChatThreadViewportState {
                distance_to_end: distance.get(),
                height: rect.get().map_or(0.0, |rect| rect.height),
            },
        )
    }

    fn button(&self, direction: ChatScrollDirection, shown: Value<bool>) -> View {
        let api = self.api;
        let (label, glyph, press): (_, _, Callback<()>) = match direction {
            ChatScrollDirection::Start => (
                message("chat_thread.jump_start", "Jump to start"),
                "arrow-up",
                callback(move |()| api.scroll_to_start()),
            ),
            ChatScrollDirection::End => (
                message("chat_thread.jump", "Jump to latest"),
                "arrow-down",
                callback(move |()| api.scroll_to_end()),
            ),
        };
        let (variant, size) = (self.button_variant, self.button_size);
        let looks = self.variants.clone().with(variant);
        show(shown, move || {
            with_recipe_style(
                crate::button(label)
                    .variant(variant)
                    .size(size)
                    .icon(icon(glyph))
                    .hide_label(true)
                    .on_press(press),
                |r: &ChatThreadTheme| r.scroll_button_recipe(),
                &looks,
                move || ChatThreadButtonState { direction },
            )
        })
        .into_view()
    }
}

/// The chat thread's follow slack in the theme in effect (tracked).
fn follow_slack() -> f64 {
    use_theme().with(|t| t.get(&crate::chat_thread::look::FOLLOW_SLACK_VAR))
}
