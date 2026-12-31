//! Role: Install Astryx Neutral's recipes of the link and its paragraph.
use crate::color as c;
use crate::recipe_parts::ring;
use crate::variants::LinkColor;
use kivact::style::{
    Align, Cursor, FlexDirection, Icon, Style, TextDecorationLine, Theme, pct, style,
};
use kivact::ui::LinkUnderline;
use kivact::ui::theme::{LinkState, LinkTheme, Look};
use kivact::view::{ReadingDirection, use_direction};

/// The link: the ink of its [`LinkColor`], underlined while the pointer is over it.
fn link(_theme: &Theme, look: &Look<LinkState>, _base: Style) -> Style {
    let line = style()
        .flex_direction(if use_direction() == ReadingDirection::Rtl {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        })
        .align_items(Align::Center)
        .gap(2)
        .min_width(0)
        .max_width(pct(100))
        .text_decoration(if look.is_underlined(LinkUnderline::Hover) {
            TextDecorationLine::UNDERLINE
        } else {
            TextDecorationLine::NONE
        });
    let line = match look.variant::<LinkColor>().unwrap_or_default() {
        LinkColor::Accent => line.color(c::TEXT_ACCENT),
        LinkColor::Primary => line.color(c::TEXT_PRIMARY),
        LinkColor::Secondary => line.color(c::TEXT_SECONDARY),
        LinkColor::Inherit => line,
    };
    if look.pressable {
        line.cursor(Cursor::Pointer)
            .active(style().background(c::OVERLAY_PRESSED))
            .focus_visible(ring(c::FOCUS_RING))
    } else {
        line
    }
}

/// The focus ring over each line of a link in a paragraph.
fn line(_theme: &Theme, look: &Look<LinkState>, _base: Style) -> Style {
    let line = style().cursor(Cursor::Pointer);
    if look.input.is_focus_visible() {
        line.merge(&ring(c::FOCUS_RING))
    } else {
        line
    }
}

/// Install the kit's recipes of the link.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(
        LinkTheme::default()
            .root(link)
            .line(line)
            .external_icon(Some(Icon::named("external-link"))),
    )
}
