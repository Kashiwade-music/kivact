//! Catalog page of Message Scroller: a conversation in a card, played step by step.

use std::time::Duration;

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::use_chat_thread;
use kivact::prelude::*;
use kivact::ui::{
    ChatSender, card, chat_bubble, chat_message, chat_thread, chat_thread_item, input_group,
    spinner,
};
use kivact_ui_basic as basic;
use kivact_ui_basic::ChatBubbleVariant;

pub(crate) fn page() -> Page {
    Page::new("message-scroller", "Message Scroller", "Components", include_str!("message_scroller.rs"))
        .description("A chat scroller that anchors turns, preserves reading position, and follows streaming responses.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{chat_bubble, chat_message, chat_thread, chat_thread_item};\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "chat",
            "Chat",
            "chat_thread follows new messages while the reader is at the end. Scroll up and it stays where it is; a button leads back to the end. An item with scroll_anchor begins a turn: it goes to the start of the view, and the reply grows below it.",
            chat,
        ))
        .example(Example::new(
            "handle",
            "Commands",
            "use_chat_thread makes a handle that scrolls the thread to its start, its end or a chat_thread_item, and tells what is in view. start_button adds the way back to the first message.",
            commands,
        ))
}

// example: chat
/// The turns of the conversation: what the user sends and what comes back.
const TURNS: [(&str, &str); 4] = [
    ("Hello there!", "Hey, how's it going?"),
    (
        "I'm prototyping an AI chat surface for our product docs.\n\nCan you sketch a sensible component breakdown and call out anything I'd regret baking into v1?",
        "Treat the chat as three layers so scrolling and the composer never fight each other.\n\nThe shell is the card or page frame with the title and the status. The transcript is the message list that scrolls. The composer is the input group with send and stop.\n\nKeep three things out of v1: transport logic inside the shared components, a transcript with a fixed height in a parent that does not clip, and a scroller that jumps to the end while someone is reading further up.\n\nStart with plain text to validate the spacing and the scroll behavior. Once the transcript feels right, swap in a richer renderer if you need it.",
    ),
    (
        "What about message spacing when one reply is short and the next is really long?",
        "Good question. The scroll container should own the vertical rhythm, not the individual bubbles.\n\nUse one gap on the message list, so short and long messages sit on the same grid. Keep a reply of many paragraphs in one bubble rather than splitting it at every line break.\n\nWhen a long reply streams in, keep the end in view until the reader scrolls up. Then show a button that leads back instead of moving the text under their eyes.",
    ),
    (
        "Thanks, that helps.",
        "Happy to help. Send another message when you're ready to keep stepping through the demo.",
    ),
];

/// What the assistant is doing.
#[derive(Clone, Copy, PartialEq)]
enum Status {
    Ready,
    Submitted,
    Streaming,
}

/// The conversation so far: the words of each reply that have arrived.
#[derive(Clone, PartialEq)]
struct Chat {
    replies: Vec<usize>,
    status: Status,
}

/// Send the next message, then let its reply arrive word by word.
async fn play(chat: Signal<Chat>) {
    chat.update(|chat| {
        chat.replies.push(0);
        chat.status = Status::Submitted;
    });
    let turn = chat.with_untracked(|chat| chat.replies.len() - 1);
    let words = TURNS[turn].1.split(' ').count();
    sleep(Duration::from_secs(2)).await;
    for shown in 1..=words {
        if chat.with_untracked(|chat| chat.status == Status::Ready) {
            return;
        }
        chat.update(|chat| {
            chat.replies[turn] = shown;
            chat.status = Status::Streaming;
        });
        sleep(Duration::from_millis(30)).await;
    }
    chat.update(|chat| chat.status = Status::Ready);
}

fn chat() -> impl IntoView {
    let chat = signal(Chat {
        replies: Vec::new(),
        status: Status::Ready,
    });
    let status = memo(move || chat.with(|chat| chat.status));
    let thread = chat_thread((
        for_each(
            move || chat.with(|chat| (0..chat.replies.len()).collect::<Vec<_>>()),
            |turn| *turn,
            move |index| {
                let index = index.get();
                chat_thread_item(format!("turn-{index}"), turn(chat, index)).scroll_anchor(true)
            },
        ),
        show(
            move || status.get() == Status::Submitted,
            || basic::marker("Thinking...").icon(spinner()),
        ),
    ))
    .style(style().flex_grow(1).flex_basis(0));
    let status_text = move || match status.get() {
        Status::Ready => "Status: ready",
        Status::Submitted => "Status: submitted",
        Status::Streaming => "Status: streaming",
    };
    card(thread)
        .header(basic::card_header("How can I help you today?").description(status_text))
        .footer(composer(chat))
        .style(style().width(pct(100)).height(560))
}

/// What the user sent in turn `turn`, and what has arrived of the reply.
fn turn(chat: Signal<Chat>, turn: usize) -> impl IntoView {
    let reply = memo(move || {
        let shown = chat.with(|chat| chat.replies.get(turn).copied().unwrap_or(0));
        let words: Vec<_> = TURNS[turn].1.split(' ').take(shown).collect();
        words.join(" ")
    });
    column((
        chat_message(chat_bubble(TURNS[turn].0)).sender(ChatSender::User),
        show(
            move || reply.with(|reply| !reply.is_empty()),
            move || chat_message(chat_bubble(text(reply))).variant(ChatBubbleVariant::Muted),
        ),
    ))
    .style(style().gap(24))
}

/// The next message, with a button that sends it or stops the reply.
fn composer(chat: Signal<Chat>) -> impl IntoView {
    let ready = memo(move || chat.with(|chat| chat.status == Status::Ready));
    let next = memo(move || TURNS.get(chat.with(|chat| chat.replies.len())));
    let draft = memo(move || match next.get() {
        Some((message, _)) if ready.get() => (*message).to_owned(),
        _ => String::new(),
    });
    let send = move || {
        button("Send")
            .hide_label(true)
            .icon(icon("arrow-up"))
            .size(ControlSize::Small)
            .disabled(move || next.get().is_none())
            .on_press(move || {
                spawn(play(chat));
            })
    };
    let stop = move || {
        button("Stop")
            .hide_label(true)
            .icon(icon("circle-stop"))
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Small)
            .on_press(move || chat.update(|chat| chat.status = Status::Ready))
    };
    input_group(
        text_area(binding(move || draft.get(), |_| {}))
            .placeholder("Ask me anything...")
            .read_only(true)
            .style(style().height(40).min_height(40)),
    )
    .label("Message")
    .block_end(
        row(show(ready, send).fallback(stop))
            .style(style().width(pct(100)).justify_content(Justify::End)),
    )
}
// end example

// example: handle
fn commands() -> impl IntoView {
    let thread = use_chat_thread();
    let (at_start, at_end) = (thread.can_scroll_to_start(), thread.can_scroll_to_end());
    let visible = thread.visible_items();
    let messages: Vec<_> = (1..=12)
        .map(|number| {
            let sender = if number % 2 == 1 {
                ChatSender::User
            } else {
                ChatSender::Assistant
            };
            let bubble = chat_bubble(format!("Message {number}"));
            chat_thread_item(number.to_string(), chat_message(bubble).sender(sender))
        })
        .collect();
    let command = |label: &'static str| {
        button(label)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Small)
    };
    column((
        row((
            command("Start")
                .disabled(move || !at_start.get())
                .on_press(move || thread.scroll_to_start()),
            command("Message 6").on_press(move || {
                thread.scroll_to_item("6");
            }),
            command("End")
                .disabled(move || !at_end.get())
                .on_press(move || thread.scroll_to_end()),
        ))
        .style(style().gap(8)),
        chat_thread(messages)
            .api(thread)
            .start_button(true)
            .style(style().height(280)),
        text(move || format!("In view: {}", visible.get().join(", "))),
    ))
    .style(style().width(pct(100)).max_width(384).gap(12))
}
// end example
