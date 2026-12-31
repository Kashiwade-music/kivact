//! Catalog page of Message: sides, avatars, runs, headers, footers and attachments.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{
    Avatar, ChatMessage, ChatMessageStatus, ChatSender, avatar, chat_bubble, chat_message, spinner,
};
use kivact::view::ImageFit;
use kivact::view::{Orientation, rich_text, span};
use kivact_ui_basic as basic;
use kivact_ui_basic::ChatBubbleVariant;

pub(crate) fn page() -> Page {
    Page::new("message", "Message", "Components", include_str!("message.rs"))
        .description("Displays a message in a conversation, with support for avatar, header, footer, and alignment.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{ChatSender, chat_bubble, chat_message};\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "message",
            "Message",
            "chat_message holds bubbles. ChatSender::User puts it at the end; align overrides the side.",
            message,
        ))
        .example(Example::new(
            "avatar",
            "Avatar",
            "avatar sits beside the last line of the message.",
            with_avatar,
        ))
        .example(Example::new(
            "group",
            "Group",
            "Messages of one participant sit in a column with 6 px between them. An empty avatar keeps the others in line.",
            group,
        ))
        .example(Example::new(
            "group-chat",
            "Group Chat",
            "A conversation of several participants. author names the message.",
            group_chat,
        ))
        .example(Example::new(
            "header-footer",
            "Header and Footer",
            "author and header form the row above the bubbles; time, status and footer the row below.",
            header_footer,
        ))
        .example(Example::new(
            "actions",
            "Actions",
            "Put the actions of a message in its footer.",
            actions,
        ))
        .example(Example::new(
            "attachment",
            "Attachment",
            "Any view can stand beside the bubbles, such as an attachment.",
            attachment,
        ))
        .example(Example::new(
            "attachment-group",
            "Attachment Group",
            "attachment_group scrolls inside the message.",
            attachment_group,
        ))
}

/// Messages, `gap` px apart.
fn conversation(gap: i32, messages: impl IntoView) -> impl IntoView {
    column(messages.into_view()).style(style().width(pct(100)).gap(gap))
}

/// A muted message from the other side.
fn received(content: &'static str) -> ChatMessage {
    chat_message(chat_bubble(content)).variant(ChatBubbleVariant::Muted)
}

/// A message from the user.
fn sent(content: &'static str) -> ChatMessage {
    chat_message(chat_bubble(content)).sender(ChatSender::User)
}

/// The catalog's portrait, or the initials without a picture.
fn person(initials: &'static str) -> Avatar {
    avatar(initials).fallback_content(move || text(initials))
}

/// A person with a picture.
fn portrait(initials: &'static str) -> Avatar {
    let photo: &'static [u8] = include_bytes!("../../assets/images/avatar.png");
    person(initials).src(Some(kivact::view::Asset::from(photo)))
}

// example: message
fn message() -> impl IntoView {
    conversation(
        40,
        (
            sent("Deploying to prod real quick."),
            received("It's 4:55 PM. On a Friday."),
            sent("It's a one-line change."),
            chat_message(basic::bubble_group((
                chat_bubble(
                    "It's always a one-line change 😭. Make sure to run the tests this time.",
                ),
                chat_bubble("Alright, go for it."),
            )))
            .variant(ChatBubbleVariant::Muted),
        ),
    )
}
// end example

// example: avatar
fn with_avatar() -> impl IntoView {
    conversation(
        40,
        (
            received("Something went wrong. Any idea?").avatar(portrait("CN")),
            received("I checked the latest deployment and found the build failed during dependency installation.")
                .avatar(portrait("ER")),
            received("Something went wrong. Any idea?")
                .align(kivact::ui::ChatAlign::End)
                .avatar(portrait("ER")),
            chat_message(chat_bubble(
                column((
                    "I checked the latest deployment and found the build failed during dependency installation.",
                    "Can you share the exact error message from the logs?",
                ))
                .style(style().gap(8)),
            ))
            .variant(ChatBubbleVariant::Muted)
            .avatar(portrait("CN")),
            received("Something went wrong. Any idea?")
                .variant(ChatBubbleVariant::Destructive)
                .avatar(person("CN")),
        ),
    )
}
// end example

// example: group
fn group() -> impl IntoView {
    const FIRST: &str = "I checked the registry addresses.";
    const LAST: &str = "The component and example JSON now live under the UI registry.";
    let run = |messages: (ChatMessage, ChatMessage)| basic::message_group(messages);
    let at_end = |message: ChatMessage| message.sender(ChatSender::User);
    conversation(
        40,
        (
            run((received(FIRST), received(LAST))),
            run((at_end(received(FIRST)), at_end(received(LAST)))),
            run((
                at_end(received(FIRST)).avatar(()),
                at_end(received(LAST)).avatar(portrait("CN")),
            )),
            run((
                received(FIRST).avatar(()),
                received(LAST).avatar(portrait("CN")),
            )),
        ),
    )
}
// end example

// example: group-chat
fn group_chat() -> impl IntoView {
    let mention = rich_text(vec![span("@eve").font_weight(500), span(" can you check?")]);
    conversation(
        40,
        (
            sent("Why is the dashboard showing zero users").variant(ChatBubbleVariant::Tinted),
            basic::message_group((
                received("Define \"zero.\"").avatar(()),
                received("What do you mean?").avatar(portrait("ER")),
            )),
            chat_message(chat_bubble(mention))
                .sender(ChatSender::User)
                .variant(ChatBubbleVariant::Tinted),
            basic::marker("Checking the logs...").icon(spinner()),
            chat_message(chat_bubble(
                "I found the following error in the logs:\n\n- Error: No users found\n- Stack trace:\n  - at src/users/services/user-service.ts:123\n  - at src/users/services/get-user.ts:230\n\nCan you check if the users are being created?",
            ))
            .author("Eve")
            .variant(ChatBubbleVariant::Ghost),
        ),
    )
}
// end example

// example: header-footer
fn header_footer() -> impl IntoView {
    let small =
        |label: &'static str, variant| button(label).size(ControlSize::ExtraSmall).variant(variant);
    conversation(
        48,
        (
            sent("Can we keep this style quiet and send the update today?")
                .author("You")
                .status(ChatMessageStatus::Delivered)
                .footer(small("Undo", ButtonVariant::Ghost)),
            chat_message(
                chat_bubble("I checked the logs. The retry finished and the missing invoices are included now.")
                    .actions(button("Thanks").variant(ButtonVariant::Ghost)),
            )
            .variant(ChatBubbleVariant::Muted)
            .author("Olivia")
            .header((spacer(), text("1m ago").style(style().font_weight(400))))
            .footer(("From Support queue", small("Copy", ButtonVariant::Ghost))),
            sent("I drafted the reply with the exact filter path and a link to the export history.")
                .variant(ChatBubbleVariant::Outline)
                .author("Marina")
                .footer((
                    "Draft ready",
                    small("Review", ButtonVariant::Outline),
                    small("Send", ButtonVariant::Primary),
                )),
            received("Ghost messages keep long-form assistant notes aligned with the surrounding text instead of adding a frame.")
                .variant(ChatBubbleVariant::Ghost)
                .author("Assistant note")
                .footer(("Internal only", small("Pin", ButtonVariant::Ghost))),
            sent("The old export link expires in 10 minutes. Regenerate before sending this transcript externally.")
                .variant(ChatBubbleVariant::Destructive)
                .author("Automation warning")
                .footer(("Needs action", small("Regenerate", ButtonVariant::Danger))),
        ),
    )
}
// end example

// example: actions
fn actions() -> impl IntoView {
    let toolbar = |actions: Vec<(&'static str, &'static str)>| {
        let actions: Vec<_> = actions
            .into_iter()
            .map(|(glyph, label)| icon_button(glyph, label))
            .collect();
        row(actions)
    };
    conversation(
        40,
        (
            sent("What is the status of the deployment?")
                .footer(toolbar(vec![("copy", "Copy"), ("refresh-ccw", "Retry")])),
            received("The install failure is coming from the workspace package. I can open the exact log line or retry the deployment.")
                .avatar(portrait("ER"))
                .footer(toolbar(vec![
                    ("copy", "Copy"),
                    ("thumbs-up", "Like: thumbs up"),
                    ("thumbs-down", "Like: thumbs down"),
                ])),
            sent("Okay drop me a link. I'll check it out.").footer((
                text("Failed to send").style(
                    style()
                        .font_weight(400)
                        .color(basic::DESTRUCTIVE),
                ),
                button("Retry")
                    .size(ControlSize::ExtraSmall)
                    .variant(ButtonVariant::Secondary),
            )),
        ),
    )
}
// end example

/// A picture attachment without text.
fn photo(name: &'static str) -> basic::Attachment {
    let picture: &'static [u8] = include_bytes!("../../assets/images/landscape.png");
    basic::attachment(name)
        .hide_label(true)
        .orientation(Orientation::Vertical)
        .image(
            image(picture)
                .name(name)
                .fit(ImageFit::Cover)
                .style(style().size(pct(100), pct(100))),
        )
}

/// A file with a download button.
fn download(name: &'static str, details: &'static str, glyph: &'static str) -> basic::Attachment {
    basic::attachment(name)
        .icon(icon(glyph))
        .description(details)
        .actions(
            button(format!("Download {name}"))
                .hide_label(true)
                .icon(icon("download"))
                .size(ControlSize::Small)
                .variant(ButtonVariant::Secondary),
        )
}

// example: attachment
fn attachment() -> impl IntoView {
    conversation(
        32,
        (
            chat_message((
                photo("Workspace"),
                chat_bubble(
                    "Here's the image. Can you add it to the PDF? Use it for the cover page.",
                ),
            ))
            .sender(ChatSender::User),
            chat_message((
                chat_bubble("Done. Here's the PDF with the image added as the cover page."),
                download("sales-dashboard.pdf", "PDF · 2.4 MB", "file-text"),
            ))
            .variant(ChatBubbleVariant::Muted),
            sent("Thanks. Looks good."),
        ),
    )
}
// end example

// example: attachment-group
fn attachment_group() -> impl IntoView {
    let wide = |file: basic::Attachment| file.style(style().width(256));
    conversation(
        32,
        (
            chat_message((
                basic::attachment_group((photo("Workspace"), photo("Desk"), photo("Office")))
                    .style(style().width(pct(80))),
                chat_bubble("Here are the brand photos. Can you add them to the deck?"),
            ))
            .sender(ChatSender::User),
            chat_message((
                chat_bubble("Done. Here's the draft deck and the exported assets."),
                basic::attachment_group((
                    wide(download("brand-deck.pdf", "PDF · 3.1 MB", "file-text")),
                    wide(download("brand-deck.key", "Keynote · 9 MB", "presentation")),
                    wide(download("brand-assets.zip", "ZIP · 4.2 MB", "file-archive")),
                ))
                .style(style().width(pct(100))),
            ))
            .variant(ChatBubbleVariant::Muted),
        ),
    )
}
// end example
