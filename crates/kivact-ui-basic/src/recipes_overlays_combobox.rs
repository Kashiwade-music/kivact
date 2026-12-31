//! Role: Lyra frame, chip and list box recipes of the combobox; its options
//! and the trigger of one that searches in its popup are the select's.

use crate::color::{FOREGROUND, INPUT, MUTED, MUTED_FOREGROUND};
use crate::recipe_parts::{field_fill, focus_ring, popup_motion, surface_style, with_invalid};
use kivact::custom::PartState;
use kivact::style::{
    Align, Color, FlexDirection, Justify, ScrollbarWidth, Style, TextAlign, Theme, ThemeMode, pct,
    style,
};
use kivact::ui::ControlSize;
use kivact::ui::theme::{
    ComboboxChipState, ComboboxFrameState, ComboboxSurfaceState, ComboboxTheme, Look, combobox,
};

/// combobox.tsx's `InputGroup`, or its `ComboboxChips` (`min-h-8 gap-1 px-2.5
/// py-1`, `px-1` with chips), or the group at the top of the popup (`m-1 mb-0
/// h-8 border-input/30 bg-input/30`).
fn frame(t: &Theme, s: &Look<ComboboxFrameState>, _base: Style) -> Style {
    let dark = t.mode() == ThemeMode::Dark;
    let base = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .min_width(0.0)
        .flex_shrink(0.0)
        .border_radius(combobox::FIELD_RADIUS);
    if s.in_popup {
        let base = base
            .height(32.0)
            .margin(4.0)
            .margin_bottom(0.0)
            .border(1.0, INPUT.with_alpha(0.3))
            .background(INPUT.with_alpha(0.3));
        return if s.focused {
            base.merge(&focus_ring(t))
        } else {
            base
        };
    }
    let height = match s.size {
        ControlSize::ExtraSmall => 24.0,
        ControlSize::Small => 28.0,
        ControlSize::Medium => 32.0,
        ControlSize::Large => 36.0,
    };
    let base = base.border(1.0, INPUT).background(field_fill(dark));
    let base = match s.chips {
        Some(count) => base
            .flex_wrap(true)
            .gap(4.0)
            .min_height(height)
            .padding_y(4.0)
            .padding_x(if count > 0 { 4.0 } else { 10.0 }),
        // `pr-2` of the addon less the `mr-[-0.3rem]` of its button.
        None => base.height(height).padding_right(3.2),
    };
    let base = if s.disabled && s.chips.is_none() {
        base.opacity(0.5)
            .background(INPUT.with_alpha(if dark { 0.8 } else { 0.5 }))
    } else {
        base
    };
    if s.invalid {
        with_invalid(base, dark, 1.0)
    } else if s.focused {
        base.merge(&focus_ring(t))
    } else {
        base
    }
}

/// An `InputGroupAddon` before the text: `pl-2 gap-2`.
fn field_icon(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .flex_shrink(0.0)
        .gap(8.0)
        .padding_left(8.0)
        .font_size(12.0)
        .font_weight(500)
        .color(MUTED_FOREGROUND)
}

/// The text without a box of its own. Beside chips it is at least 64 px wide;
/// alone it is as wide as a browser's text field, unless the frame has a width.
fn input(_: &Theme, s: &Look<ComboboxFrameState>, _base: Style) -> Style {
    /// The width of 20 characters, the browser's default.
    const TEXT_WIDTH: f64 = 166.0;
    let base = style()
        .flex_grow(1.0)
        .padding_y(0.0)
        .border(0.0, Color::TRANSPARENT)
        .border_radius(0.0)
        .background(Color::TRANSPARENT)
        .outline_none()
        .font_size(12.0)
        .color(FOREGROUND)
        .hover(style().outline_none())
        .focus(style().outline_none())
        .focus_visible(style().outline_none())
        .disabled(style().opacity(1.0).background(Color::TRANSPARENT));
    if s.chips.is_some() {
        return base
            .min_width(64.0)
            .flex_basis(0.0)
            .height(22.0)
            .padding_x(0.0);
    }
    let left = if s.has_icon { 6.0 } else { 10.0 };
    let right = if s.in_popup { 10.0 } else { 6.0 };
    base.min_width(0.0)
        .flex_basis(left + TEXT_WIDTH + right)
        .height(pct(100.0))
        .padding_left(left)
        .padding_right(right)
}

/// `InputGroupButton size="icon-xs"`: `size-6`, its icon 16 px.
fn action(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .size(24.0, 24.0)
        .padding(0.0)
        .color(MUTED_FOREGROUND)
        .disabled(style().opacity(1.0))
}

/// The popup: [`surface_style`] with the popup's motion.
fn surface(_: &Theme, s: &Look<ComboboxSurfaceState>, _base: Style) -> Style {
    match s.side {
        Some(side) => popup_motion(surface_style(), side),
        None => style()
            .flex_direction(FlexDirection::Column)
            .padding_top(4.0),
    }
}

/// `max-h-[calc(--spacing(72)---spacing(9))]`, the theme's `combobox` height.
fn list(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .max_height(combobox::LIST_HEIGHT)
        .min_height(0.0)
        .scrollbar_width(ScrollbarWidth::None)
}

/// A chip of the selected values: `h-[21px] px-1.5 bg-muted`, `pr-0` with a
/// remove button.
fn chip(_: &Theme, s: &Look<ComboboxChipState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .gap(4.0)
        .height(21.0)
        .padding_left(6.0)
        .padding_right(if s.removable { 0.0 } else { 6.0 })
        .border_radius(combobox::CHIP_RADIUS)
        .background(MUTED)
        .color(FOREGROUND)
        .font_size(12.0)
        .font_weight(500)
        .text_wrap(false)
}

/// A chip's remove button: `size-6 -ml-1 opacity-50 hover:opacity-100`.
fn remove(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .size(24.0, 24.0)
        .margin_left(-4.0)
        .padding(0.0)
        .opacity(0.5)
        .hover(style().opacity(1.0))
        .disabled(style().opacity(0.5))
}

fn empty(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .width(pct(100.0))
        .padding_y(8.0)
        .font_size(12.0)
        .text_align(TextAlign::Center)
        .color(MUTED_FOREGROUND)
}

/// The combobox recipes.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(
        ComboboxTheme::default()
            .frame(frame)
            .icon(field_icon)
            .input(input)
            .action(action)
            .surface(surface)
            .list(list)
            .chip(chip)
            .remove(remove)
            .empty(empty)
            // `min-w-[calc(var(--anchor-width)+--spacing(7))]`.
            .popup_overhang(28.0),
    )
}
