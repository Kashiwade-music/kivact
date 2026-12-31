//! Role: Lyra recipes of the text input, text area and a field's label, hint and error.
//!
//! The look of input.tsx, textarea.tsx and the field's text beside them.

use crate::color::{DESTRUCTIVE, FOREGROUND, INPUT, MUTED_FOREGROUND, PRIMARY};
use crate::recipe_parts::{
    ChoiceCard, animated_colors, choice_card, disabled, field_fill, focus_ring, invalid_edge,
};
use kivact::style::{FlexDirection, Style, Theme, ThemeMode, color, pct, style};
use kivact::ui::theme::{
    FieldState, FieldTheme, Look, TextAreaTheme, TextInputState, TextInputTheme,
};
use kivact::ui::{ControlSize, FieldVariant};

/// The field look of input.tsx and textarea.tsx.
fn field(t: &Theme, state: &Look<TextInputState>) -> Style {
    let dark = t.mode() == ThemeMode::Dark;
    let s = animated_colors(style())
        .width(pct(100.0))
        .min_width(0.0)
        .padding_x(10.0)
        .border_radius(0.0)
        .border(1.0, INPUT)
        .background(field_fill(dark))
        .color(FOREGROUND)
        .font_size(12.0)
        .placeholder_color(MUTED_FOREGROUND)
        .caret_color(FOREGROUND)
        .selection_color(PRIMARY.with_alpha(0.2))
        .disabled(style().background(INPUT.with_alpha(if dark { 0.8 } else { 0.5 })));
    if state.invalid {
        let (border, ring) = invalid_edge(dark);
        s.border_color(border).outline(1.0, ring)
    } else {
        // A field shows its focus however it got it.
        s.focus(focus_ring(t))
    }
}

/// The single-line input: 24 to 36 px high by size.
fn text_input(t: &Theme, state: &Look<TextInputState>, _base: Style) -> Style {
    let base = field(t, state)
        .height(match state.size {
            ControlSize::ExtraSmall => 24.0,
            ControlSize::Small => 28.0,
            ControlSize::Medium => 32.0,
            ControlSize::Large => 36.0,
        })
        .padding_y(4.0);
    crate::recipes_input::control(base, false)
}

/// `min-h-16 field-sizing-content`: at least 64 px, growing with the lines
/// of the value.
fn text_area(t: &Theme, state: &Look<TextInputState>, _base: Style) -> Style {
    let base = field(t, state)
        .min_height(64.0)
        .padding_y(8.0)
        .line_height(16.0 / 12.0);
    crate::recipes_input::control(base, true)
}

/// field.tsx: `flex w-full gap-2`, and the frame of a choice card around a
/// `FieldVariant::Card`.
fn field_root(t: &Theme, state: &Look<FieldState>, _base: Style) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Column)
        .width(pct(100.0))
        .min_width(0.0)
        .gap(8.0);
    if state.variant::<FieldVariant>() == Some(FieldVariant::Card) {
        choice_card(
            t,
            s,
            ChoiceCard {
                selected: state.selected,
                disabled: state.disabled,
                focus_visible: state.focus_visible,
            },
        )
    } else {
        s
    }
}

/// `FieldContent`: `gap-0.5 leading-snug`.
fn field_content(_: &Theme, state: &Look<FieldState>, _base: Style) -> Style {
    let s = style().gap(2.0);
    if state.horizontal && state.described && state.variant::<FieldVariant>().is_none() {
        // The text keeps a readable width beside a control that fills the row.
        s.min_width(192.0)
    } else {
        s
    }
}

/// The line of `FieldLabel`: `flex gap-2`, at half opacity while disabled.
fn field_header(t: &Theme, state: &Look<FieldState>, _base: Style) -> Style {
    let s = style().gap(8.0).font_size(12.0).line_height(1.375);
    if state.disabled {
        s.merge(&disabled(t))
    } else {
        s
    }
}

/// A field's label: `text-xs leading-snug`, or `FieldTitle`'s `leading-relaxed`
/// in a choice card, in destructive while invalid.
fn field_label(_: &Theme, state: &Look<FieldState>, _base: Style) -> Style {
    style()
        .font_size(12.0)
        .line_height(
            if state.variant::<FieldVariant>() == Some(FieldVariant::Card) {
                1.625
            } else {
                1.375
            },
        )
        .color(if state.invalid {
            DESTRUCTIVE
        } else {
            color::TEXT
        })
}

/// The `*` after the label of a required field.
fn field_required(_: &Theme, _: &Look<FieldState>, _base: Style) -> Style {
    style().color(DESTRUCTIVE)
}

/// `FieldDescription`: `text-xs leading-normal text-muted-foreground`, 4 px
/// closer to the text above when only the control follows it.
fn field_hint(_: &Theme, state: &Look<FieldState>, _base: Style) -> Style {
    let s = style()
        .font_size(12.0)
        .line_height(1.5)
        .color(MUTED_FOREGROUND);
    // `nth-last-2:-mt-1`: right before the control or the error.
    if (state.hint_above || state.has_error) && !state.horizontal {
        s.margin_top(-4.0)
    } else {
        s
    }
}

/// `FieldError`: `text-xs text-destructive`.
fn field_error(_: &Theme, _: &Look<FieldState>, _base: Style) -> Style {
    style()
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .color(DESTRUCTIVE)
}

/// Installs the text input, the text area and the field parts.
pub(crate) fn install(theme: Theme) -> Theme {
    theme
        .with(
            FieldTheme::default()
                .root(field_root)
                .content(field_content)
                .header(field_header)
                .required(field_required)
                .label(field_label)
                .hint(field_hint)
                .error(field_error),
        )
        .with(TextInputTheme::default().root(text_input))
        .with(TextAreaTheme::default().root(text_area).min_rows(1))
}
