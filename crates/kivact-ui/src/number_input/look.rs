//! Role: The number input recipe state, recipe table and default looks.
use crate::control_size::ControlSize;
use crate::look_common::flat;
use crate::look_common::height;
use crate::theme::Look;

use crate::recipe::recipe_table;
use kivact_core::custom::PartState;
use kivact_core::style::{Align, FlexDirection, Style, TextAlign, Theme, style};
/// The decrease button, the input and the increase button in one box.
pub(crate) fn number_root(t: &Theme, s: &Look<NumberInputState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .height(height(t, s.size))
        .border(1, kivact_core::style::color::BORDER)
        .border_radius(t.get(&kivact_core::style::radius::MD_VAR))
        .background(kivact_core::style::color::SURFACE)
        .color(kivact_core::style::color::TEXT)
        .clip(true)
}

/// The number, centered, without a box of its own.
pub(crate) fn number_input(t: &Theme, s: &Look<NumberInputState>) -> Style {
    flat(t)
        .flex_grow(1)
        .min_width(40)
        .width(56)
        .height(height(t, s.size) - 2.0)
        .text_align(TextAlign::Center)
}

/// The state of a number input for its recipes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberInputState {
    /// The state of the box around the input and its buttons.
    pub input: PartState,
    pub size: ControlSize,
}

recipe_table! {
    /// The recipes of a [`number_input`](super::number_input).
    NumberInputTheme {
        /// The box of the decrease button, the input and the increase button.
        root(root_recipe): NumberInputState = number_root,
        /// The input, over the text input recipe.
        input(input_recipe): NumberInputState = number_input,
    }
}
