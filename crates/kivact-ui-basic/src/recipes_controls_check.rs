//! Role: Lyra recipes of the checkbox and switch: a label beside a box or a track.
//!
//! The row leaves room for the box or track at its start; the box and the
//! track are parts of their own, so their colors and the thumb move.

use crate::color::{BACKGROUND, DESTRUCTIVE, FOREGROUND, INPUT, PRIMARY, PRIMARY_FOREGROUND};
use crate::recipe_parts::{
    CHECK, Glyph, MINUS, animated, animated_colors, focus_ring, invalid_edge, mark_box, stroke_mark,
};
use kivact::geometry::Point;
use kivact::style::{
    Align, Color, FlexDirection, Position, Style, Theme, ThemeMode, TransitionProp, pct, style,
};
use kivact::ui::ControlSize;
use kivact::ui::theme::{CheckableState, CheckboxTheme, Look, SwitchTheme};
use kivact::view::CheckedState;

/// The side of the check box and the gap before its label.
const CHECK_SIDE: f64 = 16.0;
const LABEL_GAP: f64 = 8.0;
/// The font size of a label (`text-xs`).
const FONT: f64 = 12.0;

/// The width and height of a switch's track (`h-[18.4px] w-[32px]`, `sm` and
/// extra small: `h-[14px] w-[24px]`) and the side of its thumb (`size-4`,
/// `sm`: `size-3`).
fn switch_metrics(size: ControlSize) -> (f64, f64, f64) {
    match size {
        ControlSize::ExtraSmall | ControlSize::Small => (24.0, 14.0, 12.0),
        ControlSize::Medium | ControlSize::Large => (32.0, 18.4, 16.0),
    }
}

/// A part of `width` by `height` alone, or with its label beside it. The part
/// shows the focus ring itself, so the row draws none.
fn toggle_row(width: f64, height: f64, state: &CheckableState) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .flex_shrink(if state.shows_label { 1.0 } else { 0.0 })
        .min_height(height)
        .padding_left(if state.shows_label {
            width + LABEL_GAP
        } else {
            width
        })
        .font_size(FONT)
        .line_height(1.375)
        .color(if state.invalid {
            DESTRUCTIVE
        } else {
            FOREGROUND
        })
        .focus_visible(style().outline_none())
}

/// A box of `width` by `height` at the start of the row, in the middle of its
/// height.
fn at_start(width: f64, height: f64) -> Style {
    style()
        .position(Position::Absolute)
        .left(0.0)
        .top(pct(50.0) - height / 2.0)
        .size(width, height)
}

/// The border and ring of `part` in its state: invalid over focus-visible. In
/// a choice card the card shows the focus.
fn toggle_edge(part: Style, t: &Theme, state: &CheckableState) -> Style {
    if state.invalid {
        let (border, ring) = invalid_edge(t.mode() == ThemeMode::Dark);
        part.border_color(border).outline(1.0, ring)
    } else if state.input.is_focus_visible() && !state.framed {
        part.merge(&focus_ring(t))
    } else {
        part
    }
}

/// The checkbox: a 16 px box and its label.
fn checkbox(_: &Theme, state: &Look<CheckableState>, _base: Style) -> Style {
    toggle_row(CHECK_SIDE, CHECK_SIDE, state)
}

/// `size-4 border border-input dark:bg-input/30`, `primary` while checked or
/// mixed.
fn checkbox_box(t: &Theme, state: &Look<CheckableState>, _base: Style) -> Style {
    let on = state.checked() != CheckedState::Unchecked;
    let part =
        mark_box(t.mode() == ThemeMode::Dark, on, false).merge(&at_start(CHECK_SIDE, CHECK_SIDE));
    let part = toggle_edge(animated_colors(part), t, state);
    // `aria-invalid:aria-checked:border-primary`.
    if on && state.invalid {
        part.border_color(PRIMARY)
    } else {
        part
    }
}

/// `size-3.5` in the box, shown at once (`transition-none`).
fn mark(glyph: Glyph, shown: bool) -> Style {
    let mark = style()
        .position(Position::Absolute)
        .left(0.0)
        .top(0.0)
        .size(14.0, 14.0);
    if shown {
        mark.paint(move |d, _| {
            stroke_mark(d, Point::default(), glyph);
        })
    } else {
        mark
    }
}

fn checkbox_check(_: &Theme, state: &Look<CheckableState>, _base: Style) -> Style {
    mark(CHECK, state.is_checked())
}

fn checkbox_mixed(_: &Theme, state: &Look<CheckableState>, _base: Style) -> Style {
    mark(MINUS, state.is_mixed())
}

/// The switch: a track with a thumb and its label.
fn switch(_: &Theme, state: &Look<CheckableState>, _base: Style) -> Style {
    let (width, height, _) = switch_metrics(state.size);
    // `leading-snug`, but one line is no taller than a small switch.
    toggle_row(width, height, state).line_height(f64::min(1.375, height / FONT))
}

/// `rounded-full bg-input` (`/80` in the dark), `primary` while on. The fill
/// reaches under the transparent border.
fn switch_track(t: &Theme, state: &Look<CheckableState>, _base: Style) -> Style {
    let (width, height, _) = switch_metrics(state.size);
    let fill = match (state.is_checked(), t.mode()) {
        (true, _) => PRIMARY,
        (false, ThemeMode::Dark) => INPUT.with_alpha(0.8),
        (false, _) => INPUT,
    };
    let track = animated(at_start(width, height))
        .border_radius(height / 2.0)
        .border(1.0, Color::TRANSPARENT)
        .background(fill);
    toggle_edge(track, t, state)
}

/// `rounded-full bg-background`; on, it stands at the end of the track
/// (`translate-x-[calc(100%-2px)]`).
fn switch_thumb(t: &Theme, state: &Look<CheckableState>, _base: Style) -> Style {
    let (_, height, side) = switch_metrics(state.size);
    let on = state.is_checked();
    let fill = match (on, t.mode()) {
        (true, ThemeMode::Dark) => PRIMARY_FOREGROUND,
        (false, ThemeMode::Dark) => FOREGROUND,
        _ => BACKGROUND,
    };
    style()
        .position(Position::Absolute)
        .left(0.0)
        .top((height - side) / 2.0 - 1.0)
        .size(side, side)
        .border_radius(side / 2.0)
        .background(fill)
        .translate_x(if on { side - 2.0 } else { 0.0 })
        .transition(TransitionProp::Transform, crate::recipe_parts::tween())
}

/// Installs the checkbox and the switch.
pub(crate) fn install(theme: Theme) -> Theme {
    theme
        .with(
            CheckboxTheme::default()
                .root(checkbox)
                .indicator(checkbox_box)
                .check(checkbox_check)
                .mixed(checkbox_mixed),
        )
        .with(
            SwitchTheme::default()
                .root(switch)
                .track(switch_track)
                .thumb(switch_thumb),
        )
}
