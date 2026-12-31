//! Role: Lyra recipes of the chat: the message, its bubble colors, and the
//! thread and its scroll buttons.
//!
//! The looks of the chat parts of the kit: a bubble of each variant and its
//! reactions, the message's rows, and the thread's viewport and scroll buttons.

use crate::color::{
    BACKGROUND, BORDER, BUBBLE_TINTED, BUBBLE_TINTED_HOVER, CARD, DESTRUCTIVE, FOREGROUND, INPUT,
    MUTED, MUTED_FOREGROUND, PRIMARY, PRIMARY_FOREGROUND, SECONDARY, SECONDARY_FOREGROUND,
};
use crate::recipe_parts::with_focus;
use crate::scroll_fade::fade_bottom;
use crate::variants::ChatBubbleVariant;
use kivact::motion::{Easing, Transition};
use kivact::style::{
    Align, BorderStyle, Color, FlexDirection, Justify, Length, Overflow, Position, Style, Theme,
    ThemeMode, TransitionProp, pct, style,
};
use kivact::ui::theme::{
    ChatBubbleState, ChatBubbleTheme, ChatMessageState, ChatMessageTheme, ChatScrollDirection,
    ChatThreadButtonState, ChatThreadState, ChatThreadTheme, ChatThreadViewportState, Look,
};
use kivact::ui::{ButtonVariant, ChatAlign, ChatReactionsSide, ControlSize};

/// The cross-axis side of `align`.
fn edge(align: ChatAlign) -> Align {
    match align {
        ChatAlign::Start => Align::Start,
        ChatAlign::End => Align::End,
    }
}

/// The variant of a bubble: the kit's own, else the core's plain one as a ghost.
fn bubble_variant(s: &Look<ChatBubbleState>) -> ChatBubbleVariant {
    s.variant::<ChatBubbleVariant>().unwrap_or_else(|| {
        if s.variant::<kivact::ui::BubbleVariant>() == Some(kivact::ui::BubbleVariant::Plain) {
            ChatBubbleVariant::Ghost
        } else {
            ChatBubbleVariant::Default
        }
    })
}

/// The fill, text and border colors of a bubble body, at rest or while a
/// pressable bubble is hovered. `hovered` only applies to pressable bubbles.
fn bubble_colors(t: &Theme, variant: ChatBubbleVariant, hovered: bool) -> (Color, Color, Color) {
    let clear = Color::TRANSPARENT;
    let dark = t.mode() == ThemeMode::Dark;
    match variant {
        ChatBubbleVariant::Default => (
            PRIMARY.with_alpha(if hovered { 0.8 } else { 1.0 }),
            PRIMARY_FOREGROUND,
            clear,
        ),
        ChatBubbleVariant::Secondary => (
            if hovered {
                SECONDARY.mix(FOREGROUND, 0.05, t)
            } else {
                SECONDARY
            },
            SECONDARY_FOREGROUND,
            clear,
        ),
        ChatBubbleVariant::Muted => (
            if hovered {
                MUTED.mix(FOREGROUND, 0.05, t)
            } else {
                MUTED
            },
            FOREGROUND,
            clear,
        ),
        ChatBubbleVariant::Tinted => (
            if hovered {
                BUBBLE_TINTED_HOVER
            } else {
                BUBBLE_TINTED
            },
            FOREGROUND,
            clear,
        ),
        ChatBubbleVariant::Outline | ChatBubbleVariant::Suggestion => (
            match (hovered, dark) {
                (false, _) => BACKGROUND,
                (true, false) => MUTED,
                (true, true) => INPUT.with_alpha(0.3),
            },
            FOREGROUND,
            BORDER,
        ),
        ChatBubbleVariant::Ghost => (
            if hovered {
                MUTED.with_alpha(if dark { 0.5 } else { 1.0 })
            } else {
                clear
            },
            FOREGROUND,
            clear,
        ),
        ChatBubbleVariant::Destructive => {
            let (base, over) = if dark { (0.2, 0.3) } else { (0.1, 0.2) };
            (
                DESTRUCTIVE.with_alpha(if hovered { over } else { base }),
                DESTRUCTIVE,
                clear,
            )
        }
    }
}

/// `relative w-fit max-w-[80%]`: the bubble's box, on its side of the
/// conversation (a ghost bubble may take the full width). Its text wraps at
/// the largest width, which the box then keeps.
fn chat_bubble_root(_: &Theme, s: &Look<ChatBubbleState>, _base: Style) -> Style {
    style()
        .position(Position::Relative)
        .align_self(edge(s.align))
        .width(Length::MaxContent)
        .min_width(0.0)
        .max_width(if bubble_variant(s) == ChatBubbleVariant::Ghost {
            pct(100.0)
        } else {
            pct(80.0)
        })
}

/// `border px-2.5 py-2 text-xs leading-relaxed`: the filled box in its
/// variant's colors; a pressable one has hover colors and the focus ring.
fn chat_bubble_content(t: &Theme, s: &Look<ChatBubbleState>, _base: Style) -> Style {
    let variant = bubble_variant(s);
    let (fill, fg, line) = bubble_colors(t, variant, false);
    let base = style()
        .flex_direction(FlexDirection::Column)
        .max_width(pct(100.0))
        .min_width(0.0)
        .border(1.0, line)
        .border_style(if variant == ChatBubbleVariant::Suggestion {
            BorderStyle::Dashed
        } else {
            BorderStyle::Solid
        })
        .border_radius(0.0)
        .background(fill)
        .color(fg)
        .font_size(12.0)
        .line_height(1.625)
        .overflow(Overflow::Hidden);
    let base = if variant == ChatBubbleVariant::Ghost {
        base
    } else {
        base.padding_x(10.0).padding_y(8.0)
    };
    if s.is_pressable {
        let (fill, fg, line) = bubble_colors(t, variant, true);
        with_focus(
            base.hover(style().background(fill).color(fg).border_color(line)),
            t,
        )
    } else {
        base
    }
}

/// `absolute z-10 gap-1 bg-muted px-1.5 py-0.5 ring-2 ring-card`: the row
/// three quarters outside the bubble's edge; buttons bring their own padding.
fn chat_bubble_reactions(_: &Theme, s: &Look<ChatBubbleState>, _base: Style) -> Style {
    let base = style()
        .flex_direction(FlexDirection::Row)
        .position(Position::Absolute)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .gap(4.0)
        .background(MUTED)
        .color(FOREGROUND)
        .font_size(12.0)
        .outline(2.0, CARD)
        .z_index(10);
    let base = if s.has_actions {
        base
    } else {
        base.padding_x(6.0).padding_y(2.0)
    };
    let base = match s.reactions_side {
        ChatReactionsSide::Top => base.top(0.0).translate(0.0, pct(-75.0)),
        ChatReactionsSide::Bottom => base.bottom(0.0).translate(0.0, pct(75.0)),
    };
    match s.reactions_align {
        ChatAlign::Start => base.left(12.0),
        ChatAlign::End => base.right(12.0),
    }
}

/// `flex w-full min-w-0 gap-1.5 text-xs`: the message's row, reversed at the end.
fn chat_message_root(_: &Theme, s: &Look<ChatMessageState>, _base: Style) -> Style {
    style()
        .flex_direction(match s.align {
            ChatAlign::Start => FlexDirection::Row,
            ChatAlign::End => FlexDirection::RowReverse,
        })
        .width(pct(100.0))
        .min_width(0.0)
        .gap(6.0)
        .font_size(12.0)
}

/// `flex w-full min-w-0 flex-col gap-2`: the header, the content and the footer.
fn chat_message_body(_: &Theme, s: &Look<ChatMessageState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .flex_grow(1.0)
        .min_width(0.0)
        .gap(8.0)
        .align_items(edge(s.align))
}

/// `px-2.5 text-xs font-medium text-muted-foreground`: the row above or below
/// the content. It fills the message at the start and hugs its content at the end.
fn chat_message_band(_: &Theme, s: &Look<ChatMessageState>, _base: Style) -> Style {
    let ghost = s.variant::<ChatBubbleVariant>() == Some(ChatBubbleVariant::Ghost);
    let base = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(8.0)
        .max_width(pct(100.0))
        .min_width(0.0)
        .padding_x(if ghost { 0.0 } else { 10.0 })
        .font_size(12.0)
        .font_weight(500)
        .color(MUTED_FOREGROUND);
    match s.align {
        ChatAlign::Start => base.align_self(Align::Stretch),
        ChatAlign::End => base.align_self(Align::End),
    }
}

/// The text of the author, the time and the status takes the look of its row.
fn chat_message_text(_: &Theme, _: &Look<ChatMessageState>, _base: Style) -> Style {
    style().min_width(0.0)
}

/// `min-w-8 self-end rounded-full bg-muted`: the avatar beside the last
/// bubble, lifted over the footer when there is one.
fn chat_message_avatar(_: &Theme, s: &Look<ChatMessageState>, _base: Style) -> Style {
    let base = style()
        .min_width(32.0)
        .flex_shrink(0.0)
        .align_self(Align::End)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .overflow(Overflow::Hidden)
        .border_radius(999.0)
        .background(MUTED);
    if s.has_footer {
        base.translate(0.0, -32.0)
    } else {
        base
    }
}

/// The thread: a column filling its place, clipped at its edges.
fn chat_thread_root(_: &Theme, _: &Look<ChatThreadState>, _base: Style) -> Style {
    style()
        .position(Position::Relative)
        .flex_direction(FlexDirection::Column)
        .min_height(0.0)
        .min_width(0.0)
}

/// The scrolling viewport: a thin scrollbar in the border color, and a fade
/// over the bottom while newer messages are below it.
fn chat_thread_viewport(_: &Theme, s: &Look<ChatThreadViewportState>, _base: Style) -> Style {
    fade_bottom(s.distance_to_end, s.height)
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .min_height(0.0)
        .min_width(0.0)
        .width(pct(100.0))
        .scrollbar_width(10.0)
        .scrollbar_color(BORDER, Color::TRANSPARENT)
}

/// The messages of the thread: a column with 24 px between them.
fn chat_thread_content(_: &Theme, _: &Look<ChatThreadState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .gap(24.0)
        .flex_shrink(0.0)
        .min_height(pct(100.0))
        .min_width(0.0)
}

/// A scroll button: centred at the start or the end of the thread, in from
/// that side and out to it. An outlined one covers the messages with the page
/// color, as `border-border bg-background` does.
fn chat_thread_jump(_: &Theme, s: &Look<ChatThreadButtonState>, _base: Style) -> Style {
    let (place, outside) = match s.direction {
        ChatScrollDirection::Start => (style().top(16.0), pct(-100.0)),
        ChatScrollDirection::End => (style().bottom(16.0), pct(100.0)),
    };
    let away = style()
        .opacity(0.0)
        .scale(0.95)
        .translate(pct(-50.0), outside);
    let place = place
        .position(Position::Absolute)
        .left(pct(50.0))
        .translate(pct(-50.0), 0.0)
        .enter(away.clone())
        .exit(away)
        .transition(
            TransitionProp::All,
            Transition::tween(200.0, Easing::CubicBezier(0.23, 1.0, 0.32, 1.0)),
        );
    if s.variant::<ButtonVariant>() != Some(ButtonVariant::Outline) {
        return place;
    }
    place
        .border(1.0, BORDER)
        .background(BACKGROUND)
        .color(FOREGROUND)
        .hover(style().background(MUTED).color(FOREGROUND))
}

/// Installs the chat parts of the kit.
pub(crate) fn install(theme: Theme) -> Theme {
    theme
        .with(
            ChatBubbleTheme::default()
                .root(chat_bubble_root)
                .content(chat_bubble_content)
                .reactions(chat_bubble_reactions),
        )
        .with(
            ChatMessageTheme::default()
                .root(chat_message_root)
                .avatar(chat_message_avatar)
                .body(chat_message_body)
                .header(chat_message_band)
                .author(chat_message_text)
                .footer(chat_message_band)
                .time(chat_message_text)
                .status(chat_message_text),
        )
        .with(
            ChatThreadTheme::default()
                .root(chat_thread_root)
                .viewport(chat_thread_viewport)
                .content(chat_thread_content)
                .scroll_button(chat_thread_jump)
                .button_variant(ButtonVariant::Outline)
                .button_size(ControlSize::Small),
        )
}
