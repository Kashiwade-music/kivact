//! Catalog page of Bubble: sizes, variants, sides, runs, folding, buttons and reactions.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::use_toaster;
use kivact::prelude::*;
use kivact::ui::{ChatAlign, ChatBubble, ChatReactionsSide, chat_bubble};
use kivact_ui_basic as basic;
use kivact_ui_basic::ChatBubbleVariant;

pub(crate) fn page() -> Page {
    Page::new("bubble", "Bubble", "Components", include_str!("bubble.rs"))
        .description("Displays conversational content in a message bubble. Supports variants, alignment, grouping, reactions, and collapsible content.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{ChatAlign, chat_bubble};\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "sizes",
            "Sizes",
            "chat_bubble takes a string or any view. A bubble is as wide as its content, up to 80% of the conversation.",
            sizes,
        ))
        .example(Example::new(
            "variants",
            "Variants",
            "ChatBubbleVariant chooses the colors. Ghost has no frame and takes the full width.",
            variants,
        ))
        .example(Example::new(
            "alignment",
            "Alignment",
            "align puts a bubble at the start or the end. Inside a chat_message the message decides.",
            alignment,
        ))
        .example(Example::new(
            "grouped",
            "Grouped",
            "Bubbles from one participant sit in a column with 8 px between them.",
            grouped,
        ))
        .example(Example::new(
            "collapsible",
            "Collapsible",
            "The content is a view, so it can hold its own controls.",
            collapsible,
        ))
        .example(Example::new(
            "buttons",
            "Button & Links",
            "on_press makes the bubble itself a button. ChatBubbleVariant::Suggestion is a dashed reply to pick.",
            buttons,
        ))
        .example(Example::new(
            "reactions",
            "Reaction Placement",
            "reactions sit over an edge of the bubble; reactions_side and reactions_align choose where.",
            reaction_placement,
        ))
        .example(Example::new(
            "reaction-buttons",
            "Reactions Buttons",
            "actions puts buttons there, extra small by default.",
            reaction_buttons,
        ))
}

/// Bubbles or runs of bubbles, 32 px apart.
fn conversation(bubbles: impl IntoView) -> impl IntoView {
    column(bubbles.into_view()).style(style().width(pct(100)).gap(32))
}

// example: sizes
fn sizes() -> impl IntoView {
    conversation((
        chat_bubble("This is a one line bubble."),
        chat_bubble(
            "This bubble has multiple lines. It should wrap to the next line and you should see a different radius on the corners.",
        ),
        chat_bubble((
            "This bubble has multiple lines.",
            "It should wrap to the next line and you should see a different radius on the corners.",
            "Here is some more text to see how it wraps.",
        )),
    ))
}
// end example

// example: variants
fn variants() -> impl IntoView {
    conversation((
        chat_bubble("Default bubbles use the primary color for the active user side of a chat."),
        chat_bubble("Secondary bubbles are the standard neutral surface for assistant and conversation content.")
            .variant(ChatBubbleVariant::Secondary),
        chat_bubble("Muted bubbles lower the emphasis for quiet system notes or for displaying supporting content.")
            .variant(ChatBubbleVariant::Muted),
        chat_bubble("Tinted bubbles use a softer primary tint when primary fill is too strong.")
            .variant(ChatBubbleVariant::Tinted)
            .align(ChatAlign::End),
        chat_bubble("Outline bubbles can be used to frame message content and give it a border.")
            .variant(ChatBubbleVariant::Outline),
        chat_bubble("Destructive bubbles flag errors or failed actions in a conversation.")
            .variant(ChatBubbleVariant::Destructive),
        chat_bubble("Ghost bubbles work for assistant text and other content that should not be framed.\n\nThis is perfect for assistant messages that should not have a frame and can take the full width of the container.\n\nGhost bubbles are full width and can take the full width of the container.")
            .variant(ChatBubbleVariant::Ghost),
    ))
}
// end example

// example: alignment
fn alignment() -> impl IntoView {
    conversation((
        chat_bubble("This bubble is aligned to the start.").variant(ChatBubbleVariant::Muted),
        chat_bubble("This bubble is aligned to the end.").align(ChatAlign::End),
        chat_bubble("This multiline bubble is aligned to the start. The corners should adjust when the text wraps to show the grouped side of the conversation.")
            .variant(ChatBubbleVariant::Muted),
        chat_bubble("This multiline bubble is aligned to the end. It should sit on the opposite side with the matching corner radius for wrapped text.")
            .align(ChatAlign::End),
    ))
}
// end example

// example: grouped
fn grouped() -> impl IntoView {
    let received =
        |content: &'static str| chat_bubble(content).variant(ChatBubbleVariant::Secondary);
    let sent = |content: &'static str| {
        chat_bubble(content)
            .variant(ChatBubbleVariant::Tinted)
            .align(ChatAlign::End)
    };
    conversation((
        basic::bubble_group((
            received("I finished the audit pass."),
            received("The registry output looks clean, but I found one stale route."),
            received("Want me to remove it now?"),
        )),
        basic::bubble_group((
            sent("Yes, clean that up."),
            sent("Then rerun the registry build."),
        )),
    ))
}
// end example

// example: collapsible
fn collapsible() -> impl IntoView {
    const TEXT: &str = "The accessibility review found two focus states that were visually too subtle in dark mode.\n\nI checked the dialog, menu, and drawer paths because each one renders focusable controls inside a layered surface.\n\nThe dialog and drawer are fine. The menu needs the hover and focus tokens split so keyboard focus stays visible when the pointer is not involved.\n\nI also recommend keeping the change in the style file instead of the primitive so the other themes can choose their own focus treatment later.";
    let open = signal(false);
    let shown = move || {
        if open.get() {
            TEXT.to_string()
        } else {
            format!("{}...", &TEXT[..180])
        }
    };
    let toggle = button(move || if open.get() { "Show less" } else { "Show more" })
        .variant(ButtonVariant::Link)
        .end(icon("chevron-down").style(move || style().rotate(if open.get() { 180 } else { 0 })))
        .on_press(move || open.update(|open| *open = !*open))
        .style(
            style()
                .align_self(Align::Start)
                .gap(4)
                .padding(0)
                .color(basic::MUTED_FOREGROUND),
        );
    conversation((
        chat_bubble((text(shown), toggle))
            .variant(ChatBubbleVariant::Muted),
        chat_bubble("Ghost bubbles work for assistant text and other content that should not be framed.\n\nThis is perfect for assistant messages that should not have a frame and can take the full width of the container.\n\nUse this for content that needs the whole row.")
            .variant(ChatBubbleVariant::Ghost),
    ))
}
// end example

// example: buttons
fn buttons() -> impl IntoView {
    let toaster = use_toaster();
    let reply = move |label: &'static str, message: &'static str| {
        chat_bubble(label)
            .variant(ChatBubbleVariant::Suggestion)
            .align(ChatAlign::End)
            .on_press(move || {
                toaster.push(Toast::new(message));
            })
    };
    conversation((
        chat_bubble("This bubble is a link.").on_press(|| {}),
        chat_bubble("This one is a button you can click.")
            .variant(ChatBubbleVariant::Secondary)
            .on_press(|| {}),
        chat_bubble("You can also do tinted buttons. Even ones that are multilines.")
            .variant(ChatBubbleVariant::Muted)
            .on_press(|| {}),
        basic::marker("Chat Suggestions").variant(basic::MarkerVariant::Separator),
        chat_bubble("How can I help you today?"),
        basic::bubble_group((
            reply(
                "I need help with my account.",
                "I need help with my account.",
            ),
            reply("I forgot my password.", "I forgot my password."),
            reply(
                "I have another question. I'd like to talk to a human. Can you help me?",
                "I have another question.",
            ),
        )),
    ))
}
// end example

// example: reactions
fn reaction_placement() -> impl IntoView {
    const LONG: &str =
        "A longer message that wraps across lines so the reaction offset is easier to inspect.";
    let heading =
        |label: &'static str| basic::marker(label).variant(basic::MarkerVariant::Separator);
    let bubble = |content: &'static str, variant, emoji: Vec<&'static str>| -> ChatBubble {
        let emoji: Vec<_> = emoji.into_iter().map(text).collect();
        chat_bubble(content).variant(variant).reactions(emoji)
    };
    column((
        heading("side=bottom align=end"),
        bubble(
            "This is a one line message.",
            ChatBubbleVariant::Default,
            vec!["👍"],
        ),
        bubble(LONG, ChatBubbleVariant::Secondary, vec!["👍", "😮"])
            .align(ChatAlign::End)
            .reactions_align(ChatAlign::Start),
        bubble(
            LONG,
            ChatBubbleVariant::Tinted,
            vec!["👍", "😮", "🔥", "👀", "+8"],
        ),
        heading("side=bottom align=start"),
        bubble(
            "This is a one line message.",
            ChatBubbleVariant::Secondary,
            vec!["🔥"],
        )
        .reactions_align(ChatAlign::Start),
        bubble(
            LONG,
            ChatBubbleVariant::Secondary,
            vec!["👍", "😮", "🔥", "👀"],
        )
        .reactions_align(ChatAlign::Start),
        heading("side=top align=start"),
        bubble(
            "This is a one line message.",
            ChatBubbleVariant::Secondary,
            vec!["🔥"],
        )
        .reactions_side(ChatReactionsSide::Top)
        .reactions_align(ChatAlign::Start),
        bubble(
            LONG,
            ChatBubbleVariant::Secondary,
            vec!["👍", "😮", "🔥", "👀"],
        )
        .reactions_side(ChatReactionsSide::Top)
        .reactions_align(ChatAlign::Start),
        heading("side=bottom align=end"),
        bubble(
            "This is a one line message.",
            ChatBubbleVariant::Muted,
            vec!["👍"],
        )
        .reactions_side(ChatReactionsSide::Top),
        bubble(
            "A longer message that wraps across lines so the reaction offset.",
            ChatBubbleVariant::Muted,
            vec!["👍", "😮", "🔥", "👀"],
        )
        .reactions_side(ChatReactionsSide::Top),
    ))
    .style(style().width(pct(100)).gap(48))
}
// end example

// example: reaction-buttons
fn reaction_buttons() -> impl IntoView {
    let toaster = use_toaster();
    let say = move |message: &'static str| {
        move || {
            toaster.push(Toast::new(message));
        }
    };
    conversation((
        chat_bubble("This is a one line message.").actions(
            button("Button")
                .variant(ButtonVariant::Outline)
                .on_press(say("You clicked the button in the bubble reaction")),
        ),
        chat_bubble("This is a one line message.")
            .align(ChatAlign::End)
            .actions(
                button("Celebrate")
                    .hide_label(true)
                    .icon("🎉")
                    .variant(ButtonVariant::Ghost)
                    .on_press(say("Confetti!")),
            )
            .reactions_align(ChatAlign::Start),
        chat_bubble("We are going to the movies first then dinner. Are you in?")
            .variant(ChatBubbleVariant::Tinted)
            .actions((
                button("Thumbs up")
                    .hide_label(true)
                    .icon(icon("thumbs-up"))
                    .variant(ButtonVariant::Secondary)
                    .on_press(say("You agree!")),
                button("Thumbs down")
                    .hide_label(true)
                    .icon(icon("thumbs-down"))
                    .variant(ButtonVariant::Secondary)
                    .on_press(say("You disagree!")),
            )),
    ))
}
// end example
