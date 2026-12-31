//! Role: The file input recipe state, recipe table and default looks.

use crate::control_size::ControlSize;
use crate::recipe::recipe_table;
use crate::theme::Look;
use kivact_core::custom::PartState;
use kivact_core::style::{Align, FlexDirection, Style, TextOverflow, Theme, style};

/// What the recipes of a [`file_input`](crate::file_input) read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileInputState {
    /// The input of the whole control, which is one button.
    pub input: PartState,
    /// The size of the control.
    pub size: ControlSize,
    /// Whether the caller marked the value invalid.
    pub invalid: bool,
    /// Whether a file is chosen.
    pub chosen: bool,
}

/// A row inside the box of the text input.
pub(crate) fn root(t: &Theme, _: &Look<FileInputState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(t.get(&kivact_core::style::space::MD_VAR))
}

/// The words of the button, set apart by their weight.
pub(crate) fn button(_: &Theme, _: &Look<FileInputState>) -> Style {
    style().flex_shrink(0).text_wrap(false).font_weight(600)
}

/// The file's name, cut where it does not fit.
pub(crate) fn file_name(_: &Theme, state: &Look<FileInputState>) -> Style {
    let base = style()
        .flex_grow(1)
        .min_width(0)
        .text_wrap(false)
        .text_overflow(TextOverflow::Ellipsis);
    if state.chosen {
        base
    } else {
        base.color(kivact_core::style::color::TEXT_MUTED)
    }
}

recipe_table! {
    /// The recipes of a [`file_input`](crate::file_input). Its box is the one
    /// of the theme's text input, which the `root` recipe goes over.
    FileInputTheme {
        /// The control, over the look of a text input of its size and state.
        root(root_recipe): FileInputState = root,
        /// The words that ask for a file.
        button(button_recipe): FileInputState = button,
        /// The name of the chosen file, or the text shown without one.
        file_name(file_name_recipe): FileInputState = file_name,
    }
}
