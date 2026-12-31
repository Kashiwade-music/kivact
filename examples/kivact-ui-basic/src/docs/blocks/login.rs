//! The login blocks.

use super::account_parts::{
    centered, centered_header, email, greeting, password, product, question, service, service_row,
    split_card, split_page, terms, welcome,
};
use super::service_marks::{apple, github, google};
use kivact::prelude::*;
use kivact_ui_basic as basic;

// example: login-01
pub(super) fn login_01() -> impl IntoView {
    let buttons = column((
        button("Login"),
        button("Login with Google").variant(ButtonVariant::Outline),
        question("Don't have an account?", "Sign up"),
    ));
    let form = basic::field_group((email(), password(), buttons.style(style().gap(8))));
    centered(
        384.0,
        kivact::ui::card(form).header(
            basic::card_header("Login to your account")
                .description("Enter your email below to login to your account"),
        ),
    )
}
// end example

// example: login-02
pub(super) fn login_02() -> impl IntoView {
    let other = column((
        service("Login with GitHub", github()),
        question("Don't have an account?", "Sign up"),
    ));
    split_page(basic::field_group((
        welcome(
            "Login to your account",
            "Enter your email below to login to your account",
            14.0,
            4.0,
        ),
        email(),
        password(),
        button("Login"),
        basic::field_separator().text("Or continue with"),
        other.style(style().gap(8)),
    )))
}
// end example

// example: login-03
pub(super) fn login_03() -> impl IntoView {
    let services = column((
        service("Login with Apple", apple()),
        service("Login with Google", google()),
    ));
    let submit = column((
        button("Login"),
        question("Don't have an account?", "Sign up"),
    ));
    let form = basic::field_group((
        services.style(style().gap(8)),
        basic::field_separator().text("Or continue with"),
        email(),
        password(),
        submit.style(style().gap(8)),
    ));
    let card = kivact::ui::card(form).header(centered_header(
        "Welcome back",
        "Login with your Apple or Google account",
    ));
    let page = (
        row(product()).style(style().justify_content(Justify::Center)),
        card,
        terms(),
    );
    centered(384.0, page).style(style().background(basic::MUTED))
}
// end example

// example: login-04
pub(super) fn login_04() -> impl IntoView {
    let form = basic::field_group((
        welcome("Welcome back", "Login to your Acme Inc account", 12.0, 8.0),
        email(),
        password(),
        button("Login"),
        basic::field_separator().text("Or continue with"),
        service_row("Login with"),
        question("Don't have an account?", "Sign up"),
    ));
    centered(896.0, (split_card(form), terms())).style(style().background(basic::MUTED))
}
// end example

// example: login-05
pub(super) fn login_05() -> impl IntoView {
    let services = row((
        service("Continue with Apple", apple()).style(style().flex_grow(1).flex_basis(0)),
        service("Continue with Google", google()).style(style().flex_grow(1).flex_basis(0)),
    ));
    let form = basic::field_group((
        greeting("Don't have an account?", "Sign up"),
        email(),
        button("Login"),
        basic::field_separator().text("Or"),
        services.style(style().gap(16)),
    ));
    centered(384.0, (form, terms()))
}
// end example
