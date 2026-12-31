//! Role: Default themed recipes for the combobox family.

use crate::control_size::ControlSize;
use crate::recipe::recipe_table;
use crate::theme::Look;
use kivact_core::custom::PartState;
use kivact_core::style::{Align, Color, Style, Theme, style};
use kivact_core::style::{Length, ThemeVar, color, control, font, radius};
use kivact_core::view::{Placement, SurfacePlacement};

/// The text color of the combobox.
pub static FOREGROUND_VAR: ThemeVar<Color> =
    ThemeVar::alias("combobox.foreground", &color::TEXT_VAR);
/// [`FOREGROUND_VAR`] as a color for a style.
pub const FOREGROUND: Color = Color::var(&FOREGROUND_VAR);
/// The muted text color of the combobox (placeholders and hints).
pub static MUTED_VAR: ThemeVar<Color> = ThemeVar::alias("combobox.muted", &color::TEXT_MUTED_VAR);
/// [`MUTED_VAR`] as a color for a style.
pub const MUTED: Color = Color::var(&MUTED_VAR);
/// The background of the combobox field and its list.
pub static BACKGROUND_VAR: ThemeVar<Color> =
    ThemeVar::alias("combobox.background", &color::SURFACE_VAR);
/// [`BACKGROUND_VAR`] as a color for a style.
pub const BACKGROUND: Color = Color::var(&BACKGROUND_VAR);
/// The border of the combobox field.
pub static BORDER_VAR: ThemeVar<Color> = ThemeVar::alias("combobox.border", &color::BORDER_VAR);
/// [`BORDER_VAR`] as a color for a style.
pub const BORDER: Color = Color::var(&BORDER_VAR);
/// The background of a selected chip.
pub static CHIP_BACKGROUND_VAR: ThemeVar<Color> =
    ThemeVar::alias("combobox.chip_background", &color::SELECTION_VAR);
/// [`CHIP_BACKGROUND_VAR`] as a color for a style.
pub const CHIP_BACKGROUND: Color = Color::var(&CHIP_BACKGROUND_VAR);
/// The focus color of the combobox.
pub static FOCUS_VAR: ThemeVar<Color> = ThemeVar::alias("combobox.focus", &color::FOCUS_VAR);
/// [`FOCUS_VAR`] as a color for a style.
pub const FOCUS: Color = Color::var(&FOCUS_VAR);
/// The corner radius of the field and the list, in logical px.
pub static FIELD_RADIUS_VAR: ThemeVar<f64> =
    ThemeVar::alias("combobox.field_radius", &radius::MD_VAR);
/// [`FIELD_RADIUS_VAR`] as a length for a style.
pub const FIELD_RADIUS: Length = Length::var(&FIELD_RADIUS_VAR);
/// The width of the focus ring, in logical px.
pub static FOCUS_RING_VAR: ThemeVar<f64> = ThemeVar::new("combobox.focus_ring", 2.0);
/// [`FOCUS_RING_VAR`] as a length for a style.
pub const FOCUS_RING: Length = Length::var(&FOCUS_RING_VAR);
/// The opacity of a disabled combobox.
pub static DISABLED_OPACITY_VAR: ThemeVar<f64> =
    ThemeVar::alias("combobox.disabled_opacity", &control::DISABLED_OPACITY_VAR);
/// The font size of the empty message, in logical px.
pub static EMPTY_FONT_SIZE_VAR: ThemeVar<f64> =
    ThemeVar::alias("combobox.empty_font_size", &font::SIZE_SMALL_VAR);
/// [`EMPTY_FONT_SIZE_VAR`] as a length for a style.
pub const EMPTY_FONT_SIZE: Length = Length::var(&EMPTY_FONT_SIZE_VAR);
/// The height of the field, in logical px.
pub static FIELD_HEIGHT_VAR: ThemeVar<f64> = ThemeVar::new("combobox.field_height", 32.0);
/// [`FIELD_HEIGHT_VAR`] as a length for a style.
pub const FIELD_HEIGHT: Length = Length::var(&FIELD_HEIGHT_VAR);
/// The padding of the field, in logical px.
pub static FIELD_PADDING_VAR: ThemeVar<f64> = ThemeVar::new("combobox.field_padding", 4.0);
/// [`FIELD_PADDING_VAR`] as a length for a style.
pub const FIELD_PADDING: Length = Length::var(&FIELD_PADDING_VAR);
/// The height of a chip, in logical px.
pub static CHIP_HEIGHT_VAR: ThemeVar<f64> = ThemeVar::new("combobox.chip_height", 24.0);
/// [`CHIP_HEIGHT_VAR`] as a length for a style.
pub const CHIP_HEIGHT: Length = Length::var(&CHIP_HEIGHT_VAR);
/// The corner radius of a chip, in logical px.
pub static CHIP_RADIUS_VAR: ThemeVar<f64> = ThemeVar::new("combobox.chip_radius", 4.0);
/// [`CHIP_RADIUS_VAR`] as a length for a style.
pub const CHIP_RADIUS: Length = Length::var(&CHIP_RADIUS_VAR);
/// The maximum height of the list, in logical px.
pub static LIST_HEIGHT_VAR: ThemeVar<f64> = ThemeVar::new("combobox.list_height", 292.0);
/// [`LIST_HEIGHT_VAR`] as a length for a style.
pub const LIST_HEIGHT: Length = Length::var(&LIST_HEIGHT_VAR);
/// The state of the field's frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComboboxFrameState {
    /// Whether the focus is within the frame.
    pub focused: bool,
    pub disabled: bool,
    /// Whether the caller, or the field around the combobox, marks it invalid.
    pub invalid: bool,
    pub size: ControlSize,
    /// How many chips the frame shows; `None` when it draws none.
    pub chips: Option<usize>,
    /// Whether an icon stands before the text.
    pub has_icon: bool,
    /// Whether the frame stands at the top of the popup.
    pub in_popup: bool,
}

/// The state of the box around the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComboboxSurfaceState {
    /// The side of the frame its popup was asked to open on; `None` for a
    /// list in the layout.
    pub side: Option<Placement>,
}

/// The state of the chip of a chosen option.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComboboxChipState {
    /// Whether the chip has a button that removes it.
    pub removable: bool,
    pub disabled: bool,
}

pub(crate) fn frame(t: &Theme, state: &Look<ComboboxFrameState>) -> Style {
    let s = style()
        .flex_wrap(state.chips.is_some())
        .align_items(Align::Center)
        .gap(4)
        .min_height(FIELD_HEIGHT)
        .padding(FIELD_PADDING)
        .border(1, BORDER)
        .border_radius(FIELD_RADIUS)
        .background(BACKGROUND)
        .color(FOREGROUND);
    let s = if state.disabled {
        s.opacity(t.get(&DISABLED_OPACITY_VAR))
    } else {
        s
    };
    if state.invalid {
        s.border_color(color::DANGER)
    } else if state.focused {
        s.border_color(FOCUS).outline(t.get(&FOCUS_RING_VAR), FOCUS)
    } else {
        s
    }
}
pub(crate) fn icon(_: &Theme, _: &Look<PartState>) -> Style {
    style()
        .align_items(Align::Center)
        .padding_left(4)
        .flex_shrink(0)
        .color(MUTED)
}
pub(crate) fn input(_: &Theme, _: &Look<ComboboxFrameState>) -> Style {
    style()
        .flex_grow(1)
        .min_width(64)
        .height(24)
        .padding(0)
        .border(0, Color::TRANSPARENT)
        .background(Color::TRANSPARENT)
        .outline_none()
        .hover(style().outline_none())
        .focus(style().outline_none())
        .disabled(style().opacity(1.0))
}
pub(crate) fn action(_: &Theme, _: &Look<PartState>) -> Style {
    style()
        .size(24, 24)
        .padding(0)
        .disabled(style().opacity(1.0))
}
pub(crate) fn surface(_: &Theme, _: &Look<ComboboxSurfaceState>) -> Style {
    style()
        .padding(4)
        .border(1, BORDER)
        .border_radius(FIELD_RADIUS)
        .background(BACKGROUND)
        .max_height(LIST_HEIGHT)
}
pub(crate) fn list(_: &Theme, _: &Look<PartState>) -> Style {
    style().min_height(0)
}
pub(crate) fn chip(t: &Theme, state: &Look<ComboboxChipState>) -> Style {
    let s = style()
        .height(CHIP_HEIGHT)
        .padding_left(8)
        .padding_right(if state.removable { 4 } else { 8 })
        .gap(4)
        .align_items(Align::Center)
        .border_radius(CHIP_RADIUS)
        .background(CHIP_BACKGROUND)
        .color(FOREGROUND);
    if state.disabled {
        s.opacity(t.get(&DISABLED_OPACITY_VAR))
    } else {
        s
    }
}
pub(crate) fn remove(_: &Theme, _: &Look<PartState>) -> Style {
    style().size(16, 16).padding(0)
}
pub(crate) fn empty(_: &Theme, _: &Look<PartState>) -> Style {
    style().padding(8).font_size(EMPTY_FONT_SIZE).color(MUTED)
}

recipe_table! {
    /// Recipes of the standard combobox family. The options are drawn with
    /// those of [`SelectTheme`](crate::theme::SelectTheme), and so is the
    /// trigger of one that searches in its popup.
    ComboboxTheme {
        /// The box around the chips, the text and the buttons.
        frame(frame_recipe): ComboboxFrameState = frame,
        /// The icon before the text.
        icon(icon_recipe): PartState = icon,
        /// The text input, without a box of its own.
        input(input_recipe): ComboboxFrameState = input,
        /// The buttons that clear the choice and open the list.
        action(action_recipe): PartState = action,
        /// The box around the list.
        surface(surface_recipe): ComboboxSurfaceState = surface,
        /// The options, which scroll.
        list(list_recipe): PartState = list,
        /// A chosen option.
        chip(chip_recipe): ComboboxChipState = chip,
        /// The button that removes a chip.
        remove(remove_recipe): PartState = remove,
        /// The message shown instead of options.
        empty(empty_recipe): PartState = empty,
    }
    settings {
        /// Where the list opens, as far as the caller's `placement` leaves it
        /// open.
        placement(placement_value): SurfacePlacement = Placement::Below.offset(6.0),
        /// How much wider than the trigger a popup with the search field is at
        /// least, in logical px. A popup under a text field is as wide as
        /// the field.
        popup_overhang(popup_overhang_value): f64 = 0.0,
    }
}
