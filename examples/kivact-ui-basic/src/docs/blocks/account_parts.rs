//! The parts of the login and sign-up blocks: fields, links, headings and the picture.

use kivact::prelude::*;
use kivact::style::{Filter, Track};
use kivact::ui::{LinkUnderline, link, link_span, link_text};
use kivact::view::{Asset, ImageFit, InputPurpose, Node};
use kivact_ui_basic as basic;

/// A muted, centered question with a link that answers it.
pub(crate) fn question(ask: &'static str, answer: &'static str) -> impl IntoView {
    link_text((format!("{ask} "), link_span(answer, || {}))).style(
        style()
            .text_align(TextAlign::Center)
            .line_height(1.5)
            .color(basic::MUTED_FOREGROUND),
    )
}

/// The sentence about the terms under a form.
pub(crate) fn terms() -> impl IntoView {
    link_text((
        "By clicking continue, you agree to our ",
        link_span("Terms of Service", || {}),
        " and ",
        link_span("Privacy Policy", || {}),
        ".",
    ))
    .style(
        style()
            .padding_x(24)
            .text_align(TextAlign::Center)
            .line_height(1.5)
            .color(basic::MUTED_FOREGROUND),
    )
}

/// A required field for one line of text.
pub(crate) fn line(label: &'static str, placeholder: &'static str) -> impl IntoView {
    field(
        label,
        text_input(signal(String::new())).placeholder(placeholder),
    )
}

/// The field for the e-mail address.
pub(crate) fn email() -> impl IntoView {
    line("Email", "m@example.com")
}

/// A field for a password.
pub(crate) fn password_input() -> kivact::ui::TextInput {
    text_input(signal(String::new())).purpose(InputPurpose::Password)
}

/// The password's field, with a link beside its label.
pub(crate) fn password() -> impl IntoView {
    field("Password", password_input()).label_end(
        link("Forgot your password?")
            .underline(LinkUnderline::Hover)
            .on_press(|| {})
            .style(style().margin_left(kivact::style::auto()).font_size(14)),
    )
}

/// A heading over a muted line, centered.
pub(crate) fn welcome(
    title: &'static str,
    detail: &'static str,
    size: f64,
    gap: f64,
) -> impl IntoView {
    column((
        text(title).role(Role::Heading).level(1).style(
            style()
                .font_size(24)
                .line_height(4.0 / 3.0)
                .font_weight(700),
        ),
        text(detail).style(
            style()
                .font_size(size)
                .line_height(20.0 / 14.0)
                .text_align(TextAlign::Center)
                .color(basic::MUTED_FOREGROUND),
        ),
    ))
    .style(style().align_items(Align::Center).gap(gap))
}

/// A card's header with a larger, centered title.
pub(crate) fn centered_header(title: &'static str, detail: &'static str) -> impl IntoView {
    basic::card_header(text(title).style(style().font_size(20).line_height(1.4)))
        .description(detail)
        .align(Align::Center)
}

/// The product's mark and its name.
pub(crate) fn product() -> impl IntoView {
    let mark = column(icon("gallery-vertical-end")).style(|| {
        style()
            .size(24, 24)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .border_radius(8)
            .background(basic::PRIMARY)
            .color(basic::PRIMARY_FOREGROUND)
    });
    row((mark, text("Acme Inc."))).style(
        style()
            .align_items(Align::Center)
            .gap(8)
            .font_size(16)
            .line_height(1.5)
            .font_weight(500),
    )
}

/// The product's large mark over a greeting and a question.
pub(crate) fn greeting(ask: &'static str, answer: &'static str) -> impl IntoView {
    let mark = icon("gallery-vertical-end").style(style().size(24, 24));
    column((
        column(mark).style(
            style()
                .size(32, 32)
                .align_items(Align::Center)
                .justify_content(Justify::Center),
        ),
        text("Welcome to Acme Inc.")
            .role(Role::Heading)
            .level(1)
            .style(style().font_size(20).line_height(1.4).font_weight(700)),
        question(ask, answer),
    ))
    .style(style().align_items(Align::Center).gap(8))
}

/// An outlined button of a service, as wide as its place.
pub(crate) fn service(label: &'static str, mark: impl IntoView) -> kivact::ui::Button {
    button(label).variant(ButtonVariant::Outline).icon(mark)
}

/// The picture beside a form; it is dark in the dark theme.
pub(crate) fn picture() -> impl IntoView {
    const PICTURE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 1200"><rect width="1200" height="1200" fill="#EAEAEA"/><g fill="none" stroke="#C0C0C0" stroke-width="2"><circle cx="600" cy="600" r="160"/><path d="M600 0V1200M0 600H1200"/></g></svg>"##;
    let theme = use_theme();
    image(Asset::from(PICTURE))
        .fit(ImageFit::Cover)
        .style(move || {
            let s = style()
                .position(Position::Absolute)
                .top(0)
                .left(0)
                .size(pct(100), pct(100));
            if theme.get().mode() == ThemeMode::Dark {
                s.filter(Filter::new().brightness(0.2).grayscale(1.0))
            } else {
                s
            }
        })
}

/// A page with `content` in its middle, at most `width` wide.
pub(crate) fn centered(width: f64, content: impl IntoView) -> Node {
    column(column(content).style(style().width(pct(100)).max_width(width).gap(24))).style(
        style()
            .width(pct(100))
            .height(pct(100))
            .padding(40)
            .align_items(Align::Center)
            .justify_content(Justify::Center),
    )
}

/// Two columns of the same width.
fn halves(sides: impl IntoView) -> Node {
    grid(sides).style(
        style()
            .grid_template_columns(Track::repeat(2, Track::minmax(0, Track::fr(1))))
            .grid_template_rows(vec![Track::fr(1)]),
    )
}

/// Two equal columns: a form under the product's mark, and the picture.
pub(crate) fn split_page(form: impl IntoView) -> impl IntoView {
    let left = column((
        product(),
        column(column(form).style(style().width(pct(100)).max_width(320))).style(
            style()
                .flex_grow(1)
                .align_items(Align::Center)
                .justify_content(Justify::Center),
        ),
    ));
    halves((
        left.style(style().gap(16).padding(40)),
        node().child(picture()).style(
            style()
                .position(Position::Relative)
                .background(basic::MUTED),
        ),
    ))
    .style(style().width(pct(100)).height(pct(100)))
}

/// A wide card: a form beside the picture.
pub(crate) fn split_card(form: impl IntoView) -> impl IntoView {
    let columns = halves((
        column(form).style(style().padding(32)),
        node().child(picture()).style(
            style()
                .position(Position::Relative)
                .background(basic::MUTED),
        ),
    ));
    kivact::ui::card(columns).gap(0.0).flush(true)
}

/// The buttons of three services in a row, showing their marks alone.
pub(crate) fn service_row(verb: &'static str) -> impl IntoView {
    use super::service_marks::{apple, google, meta};
    let equal = || style().flex_grow(1).flex_basis(0);
    row((
        service(verb, apple())
            .name(format!("{verb} Apple"))
            .hide_label(true)
            .style(equal()),
        service(verb, google())
            .name(format!("{verb} Google"))
            .hide_label(true)
            .style(equal()),
        service(verb, meta())
            .name(format!("{verb} Meta"))
            .hide_label(true)
            .style(equal()),
    ))
    .style(style().gap(16))
}
