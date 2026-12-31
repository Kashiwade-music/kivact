//! Catalog page of Input OTP: a form, groups, patterns, disabled and invalid.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{card, link, link_span, link_text};
use kivact::view::{rich_text, span};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("input-otp", "Input OTP", "Components", include_str!("input_otp.rs"))
        .description("Enters a short code, such as a verification code, with one box for each character. One text field behind the boxes takes the typing, so paste, selection and the keyboard work as in any input.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "form",
            "Form",
            "label_end puts a button at the end of the label's line.",
            form,
        ).centered())
        .example(Example::new(
            "simple",
            "Simple",
            "Pass a signal and the number of characters. groups splits the boxes, with a line between the groups.",
            simple,
        ))
        .example(Example::new(
            "digits",
            "Digits Only",
            "OtpPattern::Digits, the default, accepts 0 to 9.",
            digits,
        ))
        .example(Example::new(
            "separator",
            "With Separator",
            "The groups can have any sizes.",
            with_separator,
        ))
        .example(Example::new(
            "alphanumeric",
            "Alphanumeric",
            "OtpPattern::Alphanumeric accepts letters too.",
            alphanumeric,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled code is drawn faint and cannot be typed in.",
            disabled,
        ))
        .example(Example::new(
            "four-digits",
            "4 Digits",
            "The number of characters is the number of boxes.",
            four_digits,
        ))
        .example(Example::new(
            "invalid",
            "Invalid State",
            "An error on the field marks the code invalid until the message is gone.",
            invalid,
        ))
        .example(Example::new(
            "complete",
            "On Complete",
            "on_complete receives the code when its last character is typed.",
            complete,
        ))
}

// example: form
fn form() -> impl IntoView {
    let resend = button("Resend Code")
        .icon(icon("refresh-cw"))
        .variant(ButtonVariant::Outline)
        .size(ControlSize::ExtraSmall);
    card(
        field(
            "Verification code",
            basic::input_otp(signal(String::new()), 6).groups([3, 3]),
        )
        .label_end(resend)
        .hint(link("I no longer have access to this email address.")),
    )
    .header(
        basic::card_header("Verify your login").description_content(rich_text(vec![
            span("Enter the verification code we sent to your email address: "),
            span("m@example.com").font_weight(500),
            span("."),
        ])),
    )
    .footer(
        column((
            button("Verify").style(style().width(pct(100))),
            link_text((
                "Having trouble signing in? ",
                link_span("Contact support", || {}),
            ))
            .style(style().font_size(14).color(basic::MUTED_FOREGROUND)),
        ))
        .style(style().gap(8).width(pct(100))),
    )
    .style(style().width(316))
}
// end example

// example: simple
fn simple() -> impl IntoView {
    field(
        "Simple",
        basic::input_otp(signal(String::new()), 6).groups([3, 3]),
    )
}
// end example

// example: digits
fn digits() -> impl IntoView {
    field(
        "Digits Only",
        basic::input_otp(signal(String::new()), 6).pattern(basic::OtpPattern::Digits),
    )
}
// end example

// example: separator
fn with_separator() -> impl IntoView {
    field(
        "With Separator",
        basic::input_otp(signal("123456".to_string()), 6).groups([2, 2, 2]),
    )
}
// end example

// example: alphanumeric
fn alphanumeric() -> impl IntoView {
    field(
        "Alphanumeric",
        basic::input_otp(signal(String::new()), 6)
            .pattern(basic::OtpPattern::Alphanumeric)
            .groups([3, 3]),
    )
    .hint("Accepts both letters and numbers.")
    .hint_above(true)
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    field(
        "Disabled",
        basic::input_otp(signal("123456".to_string()), 6)
            .groups([3, 3])
            .disabled(true),
    )
}
// end example

// example: four-digits
fn four_digits() -> impl IntoView {
    field("4 Digits", basic::input_otp(signal(String::new()), 4))
        .hint("Common pattern for PIN codes.")
        .hint_above(true)
}
// end example

// example: invalid
fn invalid() -> impl IntoView {
    let code = signal("000000".to_string());
    let error = memo(move || {
        (code.get() == "000000").then(|| "Invalid code. Please try again.".to_string())
    });
    field("Invalid State", basic::input_otp(code, 6).groups([2, 2, 2]))
        .hint("Example showing the invalid error state.")
        .hint_above(true)
        .error(error)
}
// end example

// example: complete
fn complete() -> impl IntoView {
    let done = signal(String::new());
    column((
        basic::input_otp(signal(String::new()), 4)
            .label("Access code")
            .on_complete(move |code: String| done.set(code)),
        basic::muted(move || format!("Completed with: {}", done.get())),
    ))
    .style(style().gap(8))
}
// end example
