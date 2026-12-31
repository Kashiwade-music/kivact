//! The sign-up blocks.

use super::account_parts::{
    centered, centered_header, email, greeting, line, password_input, product, question, service,
    service_row, split_card, split_page, terms, welcome,
};
use super::service_marks::{apple, github, google};
use kivact::prelude::*;
use kivact_ui_basic as basic;

const EMAIL_USE: &str =
    "We'll use this to contact you. We will not share your email with anyone else.";
const PASSWORD_RULE: &str = "Must be at least 8 characters long.";

/// The e-mail address, with what it is used for.
fn email_with_use() -> impl IntoView {
    field(
        "Email",
        text_input(signal(String::new())).placeholder("m@example.com"),
    )
    .hint(EMAIL_USE)
}

/// The password and its confirmation side by side, over the rule for both.
fn password_pair() -> impl IntoView {
    let half = || style().flex_grow(1).flex_basis(0).min_width(0);
    let pair = row((
        field("Password", password_input()).style(half()),
        field("Confirm Password", password_input()).style(half()),
    ));
    column((
        pair.style(style().gap(16)),
        text(PASSWORD_RULE).style(style().line_height(1.5).color(basic::MUTED_FOREGROUND)),
    ))
    .style(style().gap(8))
}

// example: signup-01
pub(super) fn signup_01() -> impl IntoView {
    let buttons = column((
        button("Create Account"),
        button("Sign up with Google").variant(ButtonVariant::Outline),
        question("Already have an account?", "Sign in"),
    ));
    let form = basic::field_group((
        line("Full Name", "John Doe"),
        email_with_use(),
        field("Password", password_input()).hint(PASSWORD_RULE),
        field("Confirm Password", password_input()).hint("Please confirm your password."),
        buttons.style(style().gap(8)),
    ));
    centered(
        384.0,
        kivact::ui::card(form).header(
            basic::card_header("Create an account")
                .description("Enter your information below to create your account"),
        ),
    )
}
// end example

// example: signup-02
pub(super) fn signup_02() -> impl IntoView {
    let other = column((
        service("Sign up with GitHub", github()),
        question("Already have an account?", "Sign in"),
    ));
    split_page(basic::field_group((
        welcome(
            "Create your account",
            "Fill in the form below to create your account",
            14.0,
            4.0,
        ),
        line("Full Name", "John Doe"),
        email_with_use(),
        field("Password", password_input()).hint(PASSWORD_RULE),
        field("Confirm Password", password_input()).hint("Please confirm your password."),
        button("Create Account"),
        basic::field_separator().text("Or continue with"),
        other.style(style().gap(8)),
    )))
}
// end example

// example: signup-03
pub(super) fn signup_03() -> impl IntoView {
    let submit = column((
        button("Create Account"),
        question("Already have an account?", "Sign in"),
    ));
    let form = basic::field_group((
        line("Full Name", "John Doe"),
        email(),
        password_pair(),
        submit.style(style().gap(8)),
    ));
    let card = kivact::ui::card(form).header(centered_header(
        "Create your account",
        "Enter your email below to create your account",
    ));
    let page = (
        row(product()).style(style().justify_content(Justify::Center)),
        card,
        terms(),
    );
    centered(384.0, page).style(style().background(basic::MUTED))
}
// end example

// example: signup-04
pub(super) fn signup_04() -> impl IntoView {
    let form = basic::field_group((
        welcome(
            "Create your account",
            "Enter your email below to create your account",
            14.0,
            8.0,
        ),
        email_with_use(),
        password_pair(),
        button("Create Account"),
        basic::field_separator().text("Or continue with"),
        service_row("Sign up with"),
        question("Already have an account?", "Sign in"),
    ));
    centered(896.0, (split_card(form), terms())).style(style().background(basic::MUTED))
}
// end example

// example: signup-05
pub(super) fn signup_05() -> impl IntoView {
    let services = row((
        service("Continue with Apple", apple()).style(style().flex_grow(1).flex_basis(0)),
        service("Continue with Google", google()).style(style().flex_grow(1).flex_basis(0)),
    ));
    let form = basic::field_group((
        greeting("Already have an account?", "Sign in"),
        email(),
        button("Create Account"),
        basic::field_separator().text("Or"),
        services.style(style().gap(16)),
    ));
    centered(384.0, (form, terms()))
}
// end example
