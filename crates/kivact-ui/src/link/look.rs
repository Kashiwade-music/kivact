//! Role: The link recipe state, recipe table and default looks.

use crate::recipe::{Look, recipe_table};
use kivact_core::custom::PartState;
use kivact_core::style::{
    Align, Cursor, FlexDirection, Icon, Style, TextDecorationLine, Theme, color, style,
};
use kivact_macros::Prop;

/// When a link is underlined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Prop)]
pub enum LinkUnderline {
    /// All the time, so that it stands out from the text around it.
    Always,
    /// While the pointer is over it.
    Hover,
    /// Never.
    Never,
}

/// What the recipes of a link read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkState {
    /// The actual input of the link.
    pub input: PartState,
    /// When the caller wants it underlined; `None` leaves it to the theme.
    pub underline: Option<LinkUnderline>,
    /// Whether pressing it does something.
    pub pressable: bool,
}

impl LinkState {
    /// Whether the link is underlined now, with the theme's `default`.
    pub fn is_underlined(&self, default: LinkUnderline) -> bool {
        match self.underline.unwrap_or(default) {
            LinkUnderline::Always => true,
            LinkUnderline::Hover => {
                self.pressable && self.input.is_hovered() && !self.input.is_disabled()
            }
            LinkUnderline::Never => false,
        }
    }
}

fn root(_: &Theme, s: &Look<LinkState>) -> Style {
    let line = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(2)
        .min_width(0)
        .color(color::ACCENT)
        .text_underline_offset(2);
    let line = if s.is_underlined(LinkUnderline::Always) {
        line.text_decoration(TextDecorationLine::UNDERLINE)
    } else {
        line.text_decoration(TextDecorationLine::NONE)
    };
    if s.pressable && !s.input.is_disabled() {
        line.cursor(Cursor::Pointer)
    } else {
        line
    }
}

fn icon(_: &Theme, _: &Look<LinkState>) -> Style {
    style().size(12, 12).flex_shrink(0)
}

fn line(t: &Theme, s: &Look<LinkState>) -> Style {
    let line = style().cursor(Cursor::Pointer);
    if s.input.is_focus_visible() {
        line.outline(t.focus_ring(), color::FOCUS)
    } else {
        line
    }
}

recipe_table! {
    /// The recipes of a link, on its own and inside a paragraph.
    LinkTheme {
        /// The link. A link inside a paragraph takes the text properties of
        /// this style: its color, weight and underline.
        root(root_recipe): LinkState = root,
        /// The box over each line of a link inside a paragraph, which shows
        /// its focus. The text under it is not in it.
        line(line_recipe): LinkState = line,
        /// The box of the mark of an external link.
        icon(icon_recipe): LinkState = icon,
    }
    settings {
        /// The mark after the label of an external link; without one there is none.
        external_icon(external_icon_value): Option<Icon> = None,
    }
}
