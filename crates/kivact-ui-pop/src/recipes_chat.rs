//! Role: The Pop looks of the conversation: bubbles, the thread, the composer and the
//! typing indicator.

use crate::color;
use kivact::geometry::Rect;
use kivact::style::{
    Align, Color, Display, FlexDirection, Length, Style, Theme, Track, pct, style,
};
use kivact::ui::theme::{
    ChatBubbleState, ChatBubbleTheme, ChatComposerState, ChatComposerTheme, ChatMessageState,
    ChatMessageTheme, ChatThreadButtonState, ChatThreadState, ChatThreadTheme, Look,
    TypingIndicatorState, TypingIndicatorTheme,
};
use kivact::ui::{BubbleVariant, ChatAlign};

/// Install the kit's recipes of the conversation.
pub(crate) fn install(theme: Theme) -> Theme {
    let theme = theme
        .with(
            ChatBubbleTheme::default()
                .root(bubble_root)
                .content(bubble_content),
        )
        .with(
            ChatMessageTheme::default()
                .root(message_root)
                .body(message_body)
                .time(message_time),
        )
        .with(
            ChatThreadTheme::default()
                .root(thread_root)
                .scroll_button(thread_scroll_button),
        )
        .with(
            ChatComposerTheme::default()
                .root(composer_root)
                .surface(composer_surface)
                .header(composer_header)
                .input(composer_input)
                .footer(composer_footer)
                .send(composer_send),
        );
    theme.with(
        TypingIndicatorTheme::default()
            .root(typing_root)
            .dots(typing_dots),
    )
}

/// The bubble's place: at most 78% of the conversation's width.
fn bubble_root(_theme: &Theme, _: &Look<ChatBubbleState>, base: Style) -> Style {
    base.max_width(pct(78))
}

/// The bubble's text: a 14 px body with the tail corner on the side of the sender.
fn bubble_content(_theme: &Theme, s: &Look<ChatBubbleState>, base: Style) -> Style {
    if s.variant::<BubbleVariant>() == Some(BubbleVariant::Plain) {
        return base;
    }
    let mine = s.align == ChatAlign::End;
    let first = !s.group.is_joined_above();
    base.font_size(14)
        .padding_x(12)
        .padding_y(8)
        .border_radius_corners(
            if !mine && first { 4 } else { 14 },
            if mine && first { 4 } else { 14 },
            14,
            14,
        )
        .background(if mine {
            color::BLUE
        } else {
            color::SURFACE_ACTIVE
        })
        .color(if mine { Color::WHITE } else { color::TEXT })
}

fn message_root(_theme: &Theme, _: &Look<ChatMessageState>, base: Style) -> Style {
    base.gap(10).align_items(Align::Start).min_width(0)
}

fn message_body(_theme: &Theme, _: &Look<ChatMessageState>, base: Style) -> Style {
    base.gap(4)
}

fn message_time(_theme: &Theme, _: &Look<ChatMessageState>, base: Style) -> Style {
    base.font_size(11).padding_x(4).color(color::TEXT_MUTED)
}

fn thread_root(_theme: &Theme, _: &Look<ChatThreadState>, base: Style) -> Style {
    base.background(color::SURFACE)
}

fn thread_scroll_button(_theme: &Theme, _: &Look<ChatThreadButtonState>, base: Style) -> Style {
    base.border_radius(8)
        .background(color::SURFACE)
        .border(1, color::LINE)
}

fn composer_root(_theme: &Theme, _: &Look<ChatComposerState>, base: Style) -> Style {
    base.border_top(1, color::LINE)
}

fn composer_surface(_theme: &Theme, _: &Look<ChatComposerState>, _base: Style) -> Style {
    style()
        .display(Display::Grid)
        .grid_template_columns((Length::Auto, Track::fr(1), Length::Auto))
        .gap(8)
        .padding(12)
        .background(color::SURFACE)
}

fn composer_header(_theme: &Theme, _: &Look<ChatComposerState>, _base: Style) -> Style {
    style()
        .grid_column(1)
        .grid_row(1)
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
}

fn composer_input(_theme: &Theme, _: &Look<ChatComposerState>, base: Style) -> Style {
    base.grid_column(2)
        .grid_row(1)
        .height(36)
        .min_height(0)
        .flex_grow(1)
}

fn composer_footer(_theme: &Theme, _: &Look<ChatComposerState>, _base: Style) -> Style {
    style()
        .grid_column(3)
        .grid_row(1)
        .flex_direction(FlexDirection::Row)
        .gap(8)
        .align_items(Align::Center)
}

fn composer_send(_theme: &Theme, _: &Look<ChatComposerState>, base: Style) -> Style {
    base.background(color::PINK)
        .color(Color::WHITE)
        .border_radius(8)
}

fn typing_root(_theme: &Theme, _: &Look<TypingIndicatorState>, base: Style) -> Style {
    base.gap(10).align_items(Align::Start).max_width(pct(78))
}

/// The three dots of the typing indicator, bouncing in turn.
fn typing_dots(_theme: &Theme, s: &Look<TypingIndicatorState>, _base: Style) -> Style {
    let (phase, color) = (s.phase, color::TEXT_FAINT);
    style()
        .size(54, 30)
        .border_radius_corners(4, 14, 14, 14)
        .background(color::SURFACE_ACTIVE)
        .paint(move |d, _| {
            for index in 0..3 {
                let bounce = (phase - index as f64 * 0.95).sin().max(0.0) * 3.0;
                d.rounded_rect(
                    Rect::new(14.0 + index as f64 * 10.0, 12.0 - bounce, 6.0, 6.0),
                    3.0,
                    color,
                );
            }
        })
}
