//! Role: Lyra recipes of the input group and the adornments and borderless controls.
//!
//! The looks of input-group.tsx. A canonical button and a text input or text
//! area inside a group take their looks from the helpers here, which the
//! button and field recipes call.

use crate::color::{BORDER, DESTRUCTIVE, INPUT, MUTED_FOREGROUND};
use crate::recipe_parts::{animated_colors, disabled, field_fill, focus_ring, invalid_ring};
use kivact::style::{
    Align, Color, FlexDirection, Justify, LineHeight, Position, Style, Theme, ThemeMode, pct, style,
};
use kivact::ui::ControlSize;
use kivact::ui::theme::{
    ButtonState, InputGroupMemberKind, InputGroupMemberState, InputGroupPolicy, InputGroupState,
    InputGroupTheme, Look,
};
use kivact::view::ReadingDirection;

/// The compact button of a group's adornment (input-group.tsx's `size="xs"`):
/// `h-6 px-1.5`, narrower than an extra small button elsewhere. The other
/// sizes keep their ordinary look.
pub(crate) fn button(s: &Look<ButtonState>) -> Option<Style> {
    (in_group(s) && !s.is_icon_only()).then(|| style().padding_x(6.0))
}

/// Whether a button is a compact one inside an input group.
fn in_group(s: &Look<ButtonState>) -> bool {
    s.size == ControlSize::ExtraSmall && kivact::ui::use_input_group_state().is_some()
}

/// The icon box of a compact button inside a group: `size-3.5` beside a label
/// and `size-4` alone.
pub(crate) fn button_icon(s: &Look<ButtonState>) -> Option<f64> {
    in_group(s).then_some(if s.is_icon_only() { 16.0 } else { 14.0 })
}

/// A text input or text area inside a group has no box of its own: it fills
/// the group, and its height follows the block adornments above and below.
/// Outside a group it keeps `base`.
pub(crate) fn control(base: Style, multiline: bool) -> Style {
    let Some(group) = kivact::ui::use_input_group_state().map(|state| state.get()) else {
        return base;
    };
    let (above, below) = (group.has_block_start, group.has_block_end);
    let base = base
        .flex_grow(1.0)
        .min_width(0.0)
        .border(0.0, Color::TRANSPARENT)
        .outline_none()
        .background(Color::TRANSPARENT)
        .disabled(style().background(Color::TRANSPARENT))
        .focus(style().border_color(Color::TRANSPARENT).outline_none())
        .focus_visible(style().border_color(Color::TRANSPARENT).outline_none());
    if multiline {
        base
    } else {
        // `[&>input]:pl-1.5` and `pr-1.5` beside an inline adornment.
        let (start, end) = if group.direction == ReadingDirection::Rtl {
            (group.has_end, group.has_start)
        } else {
            (group.has_start, group.has_end)
        };
        let base = base
            .height(if above || below { 31.0 } else { 30.0 })
            .padding_left(if start { 6.0 } else { 10.0 })
            .padding_right(if end { 6.0 } else { 10.0 });
        let base = if below { base.padding_top(12.0) } else { base };
        if above {
            base.padding_bottom(12.0)
        } else {
            base
        }
    }
}

/// `rounded-none border bg-input/30` (or transparent in light): the frame
/// around the group, in destructive while invalid and in the ring while
/// focused.
fn root(t: &Theme, s: &Look<InputGroupState>, _base: Style) -> Style {
    let dark = t.mode() == ThemeMode::Dark;
    let base = animated_colors(style())
        .flex_direction(FlexDirection::Column)
        .width(pct(100.0))
        .min_width(0.0)
        .border_radius(0.0)
        .background(field_fill(dark))
        .border(1.0, INPUT);
    let base = if s.input.is_disabled() {
        base.merge(&disabled(t))
            .background(INPUT.with_alpha(if dark { 0.8 } else { 0.5 }))
    } else {
        base
    };
    if s.invalid {
        base.border_color(DESTRUCTIVE)
            .outline(1.0, invalid_ring(dark))
    } else if s.focused {
        base.merge(&focus_ring(t))
    } else {
        base
    }
}

/// The label of a group is read by assistive technology only.
fn label(_: &Theme, _: &Look<InputGroupState>, _base: Style) -> Style {
    style()
        .position(Position::Absolute)
        .font_size(1.0)
        .line_height(LineHeight::px(1.0))
        .text_wrap(false)
        .opacity(0.0)
}

/// The row of the members, reversed in a right-to-left reading direction.
fn members(_: &Theme, s: &Look<InputGroupState>, _base: Style) -> Style {
    style()
        .flex_direction(if s.direction == ReadingDirection::Rtl {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        })
        .align_items(Align::Center)
        .width(pct(100.0))
        .min_width(0.0)
        .min_height(30.0)
}

/// `text-xs`: 12 px on a 16 px line, whatever line height the group's parent
/// sets.
fn adornment_text() -> Style {
    style().font_size(12.0).line_height(16.0 / 12.0)
}

/// A member: a control grows; an adornment is a muted run of text with 8 px
/// of room on its outer side, less beside a button or a key cap
/// (`has-[>button]:ml-[-0.3rem] has-[>kbd]:ml-[-0.15rem]`).
fn member(_: &Theme, s: &Look<InputGroupMemberState>, _base: Style) -> Style {
    if s.kind == InputGroupMemberKind::Control {
        style()
            .flex_direction(FlexDirection::Row)
            .flex_grow(1.0)
            .min_width(0.0)
    } else {
        let base = style()
            .flex_direction(FlexDirection::Row)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .gap(8.0)
            .flex_shrink(0.0)
            .merge(&adornment_text())
            .font_weight(500)
            .color(MUTED_FOREGROUND);
        let pull = if s.has_button {
            -4.8
        } else if s.has_kbd {
            -2.4
        } else {
            0.0
        };
        let start = s.kind == InputGroupMemberKind::Start;
        if start != (s.group.direction == ReadingDirection::Rtl) {
            base.padding_left(8.0).margin_left(pull)
        } else {
            base.padding_right(8.0).margin_right(pull)
        }
    }
}

/// An addon: a muted run of text and icons in a row.
fn addon(_: &Theme, _: &Look<InputGroupState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(8.0)
        .merge(&adornment_text())
        .color(MUTED_FOREGROUND)
}

/// A block adornment across the top or the bottom of the group: 8 px of room
/// on its outer side, and 6 px towards the controls, or 8 px and a line with
/// `dividers` (`border-b` in upstream).
fn block(s: &Look<InputGroupState>, top: bool) -> Style {
    let base = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Start)
        .gap(8.0)
        .width(pct(100.0))
        .padding_x(10.0)
        .merge(&adornment_text())
        .font_weight(500)
        .color(MUTED_FOREGROUND);
    let inner = if s.dividers { 8.0 } else { 6.0 };
    let base = if top {
        base.padding_top(8.0).padding_bottom(inner)
    } else {
        base.padding_top(inner).padding_bottom(8.0)
    };
    match (s.dividers, top) {
        (false, _) => base,
        (true, true) => base.border_bottom(1.0, BORDER),
        (true, false) => base.border_top(1.0, BORDER),
    }
}

fn block_start(_: &Theme, s: &Look<InputGroupState>, _base: Style) -> Style {
    block(s, true)
}

fn block_end(_: &Theme, s: &Look<InputGroupState>, _base: Style) -> Style {
    block(s, false)
}

/// Installs the input group's parts.
pub(crate) fn install(theme: Theme) -> Theme {
    let theme = theme.with(InputGroupPolicy {
        adornment_size: Some(ControlSize::ExtraSmall),
    });
    theme.with(
        InputGroupTheme::default()
            .root(root)
            .label(label)
            .members(members)
            .member(member)
            .addon(addon)
            .block_start(block_start)
            .block_end(block_end),
    )
}
