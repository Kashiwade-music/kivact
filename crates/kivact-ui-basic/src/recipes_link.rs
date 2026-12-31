//! Role: Lyra recipes of the link, on its own and inside a paragraph.
//!
//! The look the kit's typography, field, empty state and alert give an `a`:
//! `underline underline-offset-4 hover:text-primary` in the font and the
//! color around it.

use crate::color::PRIMARY;
use crate::recipe_parts::theme_ring;
use kivact::style::{Align, Cursor, FlexDirection, Icon, Style, TextDecorationLine, Theme, style};
use kivact::ui::LinkUnderline;
use kivact::ui::theme::{LinkState, LinkTheme, Look};

/// `underline-offset-4` counts from the baseline; the engine counts from the
/// underline of the font, 1.5 px below it.
const UNDERLINE_OFFSET: f64 = 2.5;

fn link(t: &Theme, s: &Look<LinkState>, _base: Style) -> Style {
    let line = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(4.0)
        .min_width(0.0)
        .text_underline_offset(UNDERLINE_OFFSET)
        .text_decoration(if s.is_underlined(LinkUnderline::Always) {
            TextDecorationLine::UNDERLINE
        } else {
            TextDecorationLine::NONE
        })
        .focus_visible(theme_ring(t));
    let line = if s.pressable && s.input.is_hovered() {
        line.color(PRIMARY)
    } else {
        line
    };
    if s.pressable {
        line.cursor(Cursor::Pointer)
    } else {
        line
    }
}

/// `size-3` beside 12 px text.
fn link_icon(_: &Theme, _: &Look<LinkState>, _base: Style) -> Style {
    style().size(12.0, 12.0).flex_shrink(0.0)
}

/// Installs the link of the kit.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(
        LinkTheme::default()
            .root(link)
            .icon(link_icon)
            .external_icon(Some(Icon::named("external-link"))),
    )
}
