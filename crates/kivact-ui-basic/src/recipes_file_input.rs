//! Role: Lyra recipes of the file input (input.tsx with type="file").

use crate::color::FOREGROUND;
use kivact::style::{Style, Theme, style};
use kivact::ui::theme::{FileInputState, FileInputTheme, Look};

/// The button and the name 4 px apart in the box of an input.
fn root(_: &Theme, _: &Look<FileInputState>, base: Style) -> Style {
    base.gap(4.0)
}

/// `file:text-xs file:font-medium file:text-foreground`, without a box.
fn button(_: &Theme, _: &Look<FileInputState>, _base: Style) -> Style {
    style()
        .flex_shrink(0.0)
        .text_wrap(false)
        .font_weight(500)
        .color(FOREGROUND)
}

/// The name in the color of the input's text, also without a file.
fn file_name(_: &Theme, _: &Look<FileInputState>, base: Style) -> Style {
    base.color(FOREGROUND)
}

/// The file input recipes.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(
        FileInputTheme::default()
            .root(root)
            .button(button)
            .file_name(file_name),
    )
}
