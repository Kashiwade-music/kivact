//! Role: The Lyra card header content: a title, a description and an action.

use crate::MUTED_FOREGROUND;
use kivact::component;
use kivact::custom::Caller;
use kivact::style::{Align, FlexDirection, TextAlign, style};
use kivact::view::{View, column, node, row, text};

/// The header of a standard `kivact::ui::card`: a title, a description and
/// an action. Created by [`card_header`]; pass it to the card's `.header(..)`.
/// The card's header region draws the spacing and, with the card's
/// `.header_divider(true)`, the rule.
///
/// `title` is a string or any view; a `text(..)` with a style of its own is a
/// larger title. The text of `.description(..)` stands under it, or a view given
/// with `description_content`; `description_first` puts that over the title.
/// `align(Align::Center)` centers both.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn login() -> impl IntoView {
///     kivact::ui::card(text_input(signal(String::new())).label("Email"))
///         .header(
///             basic::card_header("Login to your account")
///                 .description("Enter your email below to login")
///                 .action(button("Sign Up")),
///         )
///         .footer(button("Login"))
/// }
///
/// fn revenue(total: Signal<String>) -> impl IntoView {
///     basic::card_header(text(total).style(style().font_size(30).line_height(1.2)))
///         .description("Total revenue")
///         .description_first(true)
/// }
/// ```
#[component]
pub fn card_header(
    title: View,
    description_content: Option<View>,
    #[prop(default = false)] description_first: bool,
    #[prop(default = Align::Start)] align: Align,
    action: Option<View>,
    #[caller] caller: Caller,
) -> impl Element {
    let title = node().child(title).style(
        style()
            .font_size(14)
            .line_height(20.0 / 14.0)
            .font_weight(500),
    );
    let described = caller
        .description()
        .map(|description| text(description).into_view());
    let description = description_content.or(described).map(|description| {
        node()
            .child(description)
            .style(style().line_height(1.625).color(MUTED_FOREGROUND))
    });
    let titles = if description_first {
        (description, title).into_view()
    } else {
        (title, description).into_view()
    };
    let titles = column(titles).style(
        style()
            .align_items(align)
            .text_align(match align {
                Align::Center => TextAlign::Center,
                Align::End => TextAlign::End,
                _ => TextAlign::Start,
            })
            .gap(4)
            .flex_grow(1.0)
            .min_width(0),
    );
    let action =
        action.map(|action| row(action).style(style().align_self(Align::Start).flex_shrink(0.0)));
    node()
        .base_style(
            style()
                .flex_direction(FlexDirection::Row)
                .align_items(Align::Start)
                .gap(4)
                .flex_grow(1.0)
                .min_width(0),
        )
        .child((titles, action))
}
