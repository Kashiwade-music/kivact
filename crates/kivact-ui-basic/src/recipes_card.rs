//! Role: Lyra recipes of the card and its regions (card.tsx).

use crate::color::{BORDER, CARD, CARD_FOREGROUND, FOREGROUND};
use crate::variants::CardSize;
use kivact::style::{Align, FlexDirection, Overflow, Style, Theme, style};
use kivact::ui::theme::{CardState, CardTheme, Look};

/// `--card-spacing`: the card's own, else 16 px, or 12 px in the small size.
fn spacing(s: &Look<CardState>) -> f64 {
    s.gap
        .unwrap_or_else(|| match s.variant::<CardSize>().unwrap_or_default() {
            CardSize::Default => 16.0,
            CardSize::Sm => 12.0,
        })
}

/// `bg-card text-xs/relaxed ring-1 ring-foreground/10`, padded above and
/// below except where a picture or the footer touches the edge.
fn root(_: &Theme, s: &Look<CardState>, _base: Style) -> Style {
    let spacing = spacing(s);
    style()
        .flex_direction(FlexDirection::Column)
        .gap(spacing)
        .padding_top(if s.has_media { 0.0 } else { spacing })
        .padding_bottom(if s.has_footer { 0.0 } else { spacing })
        .min_width(0.0)
        .border_radius(0.0)
        .background(CARD)
        .color(CARD_FOREGROUND)
        .font_size(12.0)
        .line_height(1.625)
        .outline(1.0, FOREGROUND.with_alpha(0.1))
        .overflow(Overflow::Hidden)
}

/// The header, with `border-b pb-(--card-spacing)` over a divider.
fn header(_: &Theme, s: &Look<CardState>, _base: Style) -> Style {
    let spacing = spacing(s);
    let base = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Start)
        .padding_x(spacing);
    if s.header_divider {
        base.padding_bottom(spacing).border_bottom(1.0, BORDER)
    } else {
        base
    }
}

fn media(_: &Theme, _: &Look<CardState>, _base: Style) -> Style {
    style().flex_direction(FlexDirection::Column)
}

/// `px-(--card-spacing)`; flush, `px-0 -mb-(--card-spacing)`.
fn content(_: &Theme, s: &Look<CardState>, _base: Style) -> Style {
    let base = style()
        .flex_direction(FlexDirection::Column)
        // A card with a height of its own gives the rest of it to the content.
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .min_height(0.0);
    if s.flush {
        base.margin_bottom(-spacing(s))
    } else {
        base.padding_x(spacing(s))
    }
}

/// `flex items-center border-t p-(--card-spacing)`.
fn footer(_: &Theme, s: &Look<CardState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .padding(spacing(s))
        .border_top(1.0, BORDER)
}

/// Installs the card.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(
        CardTheme::default()
            .root(root)
            .header(header)
            .media(media)
            .content(content)
            .footer(footer),
    )
}
