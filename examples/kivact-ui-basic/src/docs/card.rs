//! Catalog page of Card: sizes, spacing, edges, rules, pictures and two complete cards.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::style::Filter;
use kivact::ui::{Button, avatar, avatar_group, card, link_span, link_text, toggle_group};
use kivact::view::{Asset, InputPurpose};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    let page = Page::new("card", "Card", "Components", include_str!("card.rs"))
        .description("A surface with a header, a picture, content and a footer. Each region is a slot; the card owns the padding and the gaps.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::card;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "default",
            "Default Size",
            "The argument is the content. card_header makes the title and the description of the header.",
            default,
        ).centered())
        .example(Example::new(
            "small",
            "Small Size",
            "CardSize::Sm has 12 px of padding instead of 16 px.",
            small,
        ).centered())
        .example(Example::new(
            "edge-to-edge",
            "Content Edge to Edge",
            "flush takes the padding away from the content, which then touches the sides and the footer.",
            edge_to_edge,
        ).centered())
        .example(Example::new(
            "spacing",
            "Custom Spacing",
            "gap sets the padding and the gaps of the whole card. It can follow a value.",
            custom_spacing,
        ).centered())
        .example(Example::new(
            "header-border",
            "Header with Border",
            "header_divider draws a rule under the header.",
            header_border,
        ).centered())
        .example(Example::new(
            "footer-border",
            "Footer with Border",
            "The footer always stands under a rule.",
            footer_border,
        ).centered());
    more_examples(page)
}

fn more_examples(page: Page) -> Page {
    page.example(
        Example::new(
            "header-border-small",
            "Header with Border (Small)",
            "The rule keeps the spacing of the small size.",
            header_border_small,
        )
        .centered(),
    )
    .example(
        Example::new(
            "footer-border-small",
            "Footer with Border (Small)",
            "A small card with a small button.",
            footer_border_small,
        )
        .centered(),
    )
    .example(
        Example::new(
            "image",
            "With Image",
            "media is drawn first and touches the card's edges.",
            with_image,
        )
        .centered(),
    )
    .example(
        Example::new(
            "image-small",
            "With Image (Small)",
            "The same card in the small size.",
            with_image_small,
        )
        .centered(),
    )
    .example(
        Example::new(
            "login",
            "Login",
            "A form in the content and its buttons in the footer.",
            login,
        )
        .centered(),
    )
    .example(
        Example::new(
            "meeting-notes",
            "Meeting Notes",
            "action puts a control at the end of the header.",
            meeting_notes,
        )
        .centered(),
    )
}

// example: default
fn default() -> impl IntoView {
    card("The card component supports a size prop that defaults to \"default\" for standard spacing and sizing.")
        .header(basic::card_header("Default Card").description("This card uses the default size variant."))
        .footer(wide_button("Action").variant(ButtonVariant::Outline))
        .style(card_width())
}

/// 384 px at most.
fn card_width() -> Style {
    style().width(pct(100)).max_width(384)
}

fn wide_button(label: &'static str) -> Button {
    button(label).style(style().width(pct(100)))
}
// end example

// example: small
fn small() -> impl IntoView {
    card("The card component supports a size prop that can be set to \"sm\" for a more compact appearance.")
        .variant(basic::CardSize::Sm)
        .header(basic::card_header("Small Card").description("This card uses the small size variant."))
        .footer(wide_button("Action").variant(ButtonVariant::Outline).size(ControlSize::Small))
        .style(card_width())
}
// end example

// example: edge-to-edge
fn edge_to_edge() -> impl IntoView {
    let terms = [
        "These terms govern your use of the workspace, including access to shared documents, project files, and collaboration tools.",
        "You are responsible for the content you upload and for ensuring that your team has the appropriate permissions to view or edit it.",
        "We may update features or limits as the service evolves. When those changes materially affect your workflow, we will notify your workspace administrators.",
        "By continuing, you agree to keep your account credentials secure and to follow your organization's acceptable use policies.",
    ];
    card(
        column(terms.into_iter().map(text).collect::<Vec<_>>()).style(
            style()
                .max_height(192)
                .gap(16)
                .padding(16)
                .overflow(Overflow::Scroll)
                .border_top(1, basic::BORDER)
                .background(basic::MUTED.with_alpha(0.5))
                .font_size(14),
        ),
    )
    .flush(true)
    .header(
        basic::card_header("Terms of Service")
            .description("Review the terms before accepting the agreement."),
    )
    .footer(
        row((
            button("Decline").variant(ButtonVariant::Outline),
            button("Accept"),
        ))
        .style(style().width(pct(100)).justify_content(Justify::End).gap(8)),
    )
    .style(card_width())
}
// end example

// example: spacing
fn custom_spacing() -> impl IntoView {
    let spacing = signal(Some(16));
    let line = |label, value| {
        row((
            text(label).style(style().color(basic::MUTED_FOREGROUND)),
            text(value).style(style().font_weight(500)),
        ))
        .style(style().justify_content(Justify::SpaceBetween).gap(8))
    };
    column((
        toggle_group(
            "Spacing",
            vec![
                ListItem::new(16, "16px"),
                ListItem::new(20, "20px"),
                ListItem::new(24, "24px"),
                ListItem::new(32, "32px"),
            ],
            spacing,
        )
        .variant(basic::ToggleVariant::Outline)
        .size(ControlSize::Small),
        card(
            column((line("Checks passed", "24 / 26"), line("Open blockers", "2"))).style(
                style()
                    .gap(8)
                    .padding(12)
                    .border_radius(10)
                    .background(basic::MUTED.with_alpha(0.5))
                    .font_size(14)
                    .line_height(20.0 / 14.0),
            ),
        )
        .gap(move || spacing.get().map_or(16.0, f64::from))
        .header(
            basic::card_header("Release Health")
                .description("Track readiness across launch signals."),
        ),
    ))
    .style(card_width().gap(16))
}
// end example

// example: header-border
fn header_border() -> impl IntoView {
    card("The header has a border-b class applied, creating a visual separation between the header and content sections.")
        .header(
            basic::card_header("Header with Border")
                .description("This is a card with a header that has a bottom border."),
        )
        .header_divider(true)
        .style(card_width())
}
// end example

// example: footer-border
fn footer_border() -> impl IntoView {
    card("The footer has a border-t class applied, creating a visual separation between the content and footer sections.")
        .footer(wide_button("Footer with Border").variant(ButtonVariant::Outline))
        .style(card_width())
}
// end example

// example: header-border-small
fn header_border_small() -> impl IntoView {
    card("The header has a border-b class applied, creating a visual separation between the header and content sections.")
        .variant(basic::CardSize::Sm)
        .header(
            basic::card_header("Header with Border")
                .description("This is a small card with a header that has a bottom border."),
        )
        .header_divider(true)
        .style(card_width())
}
// end example

// example: footer-border-small
fn footer_border_small() -> impl IntoView {
    card("The footer has a border-t class applied, creating a visual separation between the content and footer sections.")
        .variant(basic::CardSize::Sm)
        .footer(
            wide_button("Footer with Border")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Small),
        )
        .style(card_width())
}
// end example

// example: image
fn with_image() -> impl IntoView {
    card(())
        .media(landscape())
        .header(
            basic::card_header("Beautiful Landscape")
                .description("A stunning view that captures the essence of natural beauty."),
        )
        .footer(wide_button("Button").icon(icon("plus")))
        .style(card_width())
}

fn landscape() -> impl IntoView {
    const LANDSCAPE: &[u8] = include_bytes!("../../assets/images/landscape.png");
    image(Asset::from(LANDSCAPE))
        .name("Hills under a low sun")
        .style(
            style()
                .width(pct(100))
                .aspect_ratio(16.0 / 9.0)
                .filter(Filter::new().brightness(0.6).grayscale(1)),
        )
}
// end example

// example: image-small
fn with_image_small() -> impl IntoView {
    card(())
        .variant(basic::CardSize::Sm)
        .media(landscape())
        .header(
            basic::card_header("Beautiful Landscape")
                .description("A stunning view that captures the essence of natural beauty."),
        )
        .footer(
            wide_button("Button")
                .icon(icon("plus"))
                .size(ControlSize::Small),
        )
        .style(card_width())
}
// end example

// example: login
fn login() -> impl IntoView {
    card(basic::field_group((
        field(
            "Email",
            text_input(signal(String::new())).placeholder("m@example.com"),
        ),
        field(
            "Password",
            text_input(signal(String::new())).purpose(InputPurpose::Password),
        )
        .label_end(text("Forgot your password?").style(style().line_height(1.625))),
    )))
    .header(
        basic::card_header("Login to your account")
            .description("Enter your email below to login to your account"),
    )
    .footer(
        column((
            wide_button("Login"),
            wide_button("Login with Google").variant(ButtonVariant::Outline),
            link_text(("Don't have an account? ", link_span("Sign up", || {})))
                .style(style().margin_top(16)),
        ))
        .style(style().width(pct(100)).align_items(Align::Center).gap(8)),
    )
    .style(card_width())
}
// end example

// example: meeting-notes
fn meeting_notes() -> impl IntoView {
    const FACE: &[u8] = include_bytes!("../../assets/images/avatar.png");
    let face = |initials| avatar(initials).src(Some(Asset::from(FACE)));
    let notes = [
        "New analytics widgets for daily/weekly metrics",
        "Simplified navigation menu",
        "Dark mode support",
        "Timeline: 6 weeks",
        "Follow-up meeting scheduled for next Tuesday",
    ];
    card((
        text("Client requested dashboard redesign with focus on mobile responsiveness."),
        column(
            notes
                .into_iter()
                .enumerate()
                .map(|(index, note)| numbered(index + 1, note))
                .collect::<Vec<_>>(),
        )
        .role(Role::List)
        .style(style().margin_top(16).gap(8)),
    ))
    .header(
        basic::card_header("Meeting Notes")
            .description("Transcript from the meeting with the client.")
            .action(
                button("Transcribe")
                    .icon(icon("captions"))
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Small),
            ),
    )
    .footer(avatar_group((face("CN"), face("LR"), face("ER"))).total(11usize))
    .style(card_width())
}

fn numbered(number: usize, note: &'static str) -> impl IntoView {
    row((
        text(format!("{number}.")).style(
            style()
                .width(24)
                .padding_right(4)
                .flex_shrink(0)
                .text_align(TextAlign::End),
        ),
        text(note).style(style().flex_grow(1).min_width(0)),
    ))
    .role(Role::ListItem)
    .name(note)
}
// end example
