//! Role: Lyra recipes of the item list and its rows (item.tsx).

use crate::color::{BORDER, FOREGROUND, MUTED, MUTED_FOREGROUND};
use crate::recipe_parts::wide_focus_ring;
use crate::variants::{ItemMediaVariant, ItemSize, ItemVariant};
use kivact::custom::PartState;
use kivact::motion::{Easing, Transition};
use kivact::style::{
    Align, Color, Cursor, Display, FlexDirection, Justify, Overflow, Style, Theme, Track,
    TransitionProp, pct, style,
};
use kivact::ui::theme::{ItemListTheme, ItemRowState, Look};
use kivact::view::ReadingDirection;

fn size(s: &Look<ItemRowState>) -> ItemSize {
    s.variant::<ItemSize>().unwrap_or_default()
}

/// Between the parts of a row: `gap-2.5`, `gap-2` for the extra small size.
fn row_gap(size: ItemSize) -> f64 {
    match size {
        ItemSize::Default | ItemSize::Sm => 10.0,
        ItemSize::Xs => 8.0,
    }
}

/// The direction of a row: its start and its end trade places from right to left.
fn row_direction() -> FlexDirection {
    if kivact::view::use_direction() == ReadingDirection::Rtl {
        FlexDirection::RowReverse
    } else {
        FlexDirection::Row
    }
}

/// `gap-4`, `gap-2.5` around small rows and `gap-2` around extra small ones.
fn list_gap(s: &Look<PartState>) -> f64 {
    match s.variant::<ItemSize>().unwrap_or_default() {
        ItemSize::Default => 16.0,
        ItemSize::Sm => 10.0,
        ItemSize::Xs => 8.0,
    }
}

fn root(_: &Theme, s: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .width(pct(100.0))
        .gap(list_gap(s))
}

/// `my-2 h-px bg-border`: the rule between two rows.
fn separator(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .width(pct(100.0))
        .height(1.0)
        .margin_y(8.0)
        .flex_shrink(0.0)
        .background(BORDER)
}

/// `border px-3 py-2.5 text-xs`, in the fill and the border of its variant.
/// A row that acts takes the muted fill while hovered, and the wide ring.
fn item(_: &Theme, s: &Look<ItemRowState>, _base: Style) -> Style {
    let (fill, line) = match s.variant::<ItemVariant>().unwrap_or_default() {
        ItemVariant::Default => (Color::TRANSPARENT, Color::TRANSPARENT),
        ItemVariant::Outline => (Color::TRANSPARENT, BORDER),
        ItemVariant::Muted => (MUTED.with_alpha(0.5), Color::TRANSPARENT),
    };
    let size = size(s);
    let (pad_x, pad_y) = match size {
        ItemSize::Default | ItemSize::Sm => (12.0, 10.0),
        ItemSize::Xs => (10.0, 8.0),
    };
    let base = style()
        .flex_direction(FlexDirection::Column)
        .width(pct(100.0))
        .gap(row_gap(size))
        .padding_x(pad_x)
        .padding_y(pad_y)
        .border(1.0, line)
        .border_radius(0.0)
        .background(fill)
        .color(FOREGROUND)
        .font_size(12.0);
    if s.actionable {
        base.cursor(Cursor::Pointer)
            .transition(
                TransitionProp::Background,
                Transition::tween(100.0, Easing::CubicBezier(0.4, 0.0, 0.2, 1.0)),
            )
            .hover(style().background(MUTED))
            .focus_visible(wide_focus_ring())
    } else {
        base
    }
}

/// The line of the media, the text and the actions.
fn body(_: &Theme, s: &Look<ItemRowState>, _base: Style) -> Style {
    style()
        .flex_direction(row_direction())
        .align_items(Align::Center)
        .gap(row_gap(size(s)))
        .width(pct(100.0))
}

/// `flex-1 flex-col gap-1`, without a gap in the extra small size.
fn content(_: &Theme, s: &Look<ItemRowState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .flex_grow(1.0)
        .flex_basis(0.0)
        .min_width(0.0)
        .gap(if size(s) == ItemSize::Xs { 0.0 } else { 4.0 })
}

fn title(_: &Theme, _: &Look<ItemRowState>, _base: Style) -> Style {
    style()
        .flex_direction(row_direction())
        .align_items(Align::Center)
        .gap(8.0)
        .font_weight(500)
}

/// `text-xs/relaxed text-muted-foreground`.
fn description(_: &Theme, _: &Look<ItemRowState>, _base: Style) -> Style {
    style().line_height(1.625).color(MUTED_FOREGROUND)
}

/// The media: an icon beside the first line of the text, or a square picture
/// of 40, 32 or 24 px that its image fills.
fn media(_: &Theme, s: &Look<ItemRowState>, _base: Style) -> Style {
    let base = match s.variant::<ItemMediaVariant>().unwrap_or_default() {
        ItemMediaVariant::Icon => style()
            .flex_direction(row_direction())
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .gap(8.0),
        ItemMediaVariant::Image => {
            let side = match size(s) {
                ItemSize::Default => 40.0,
                ItemSize::Sm => 32.0,
                ItemSize::Xs => 24.0,
            };
            style()
                .display(Display::Grid)
                .grid_template_columns(Track::minmax(0, Track::fr(1)))
                .grid_template_rows(Track::minmax(0, Track::fr(1)))
                .size(side, side)
                .overflow(Overflow::Hidden)
        }
    }
    .flex_shrink(0.0);
    if s.has_description {
        base.align_self(Align::Start).translate(0.0, 2.0)
    } else {
        base
    }
}

fn actions(_: &Theme, _: &Look<ItemRowState>, _base: Style) -> Style {
    style()
        .flex_direction(row_direction())
        .align_items(Align::Center)
        .gap(8.0)
        .flex_shrink(0.0)
}

/// `basis-full justify-between gap-2`: the header and the footer.
fn band(_: &Theme, _: &Look<ItemRowState>, _base: Style) -> Style {
    style()
        .flex_direction(row_direction())
        .width(pct(100.0))
        .align_items(Align::Center)
        .justify_content(Justify::SpaceBetween)
        .gap(8.0)
}

/// Installs the item list. A title takes one line and a description two.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(
        ItemListTheme::default()
            .root(root)
            .separator(separator)
            .item(item)
            .body(body)
            .content(content)
            .title(title)
            .description(description)
            .media(media)
            .actions(actions)
            .header(band)
            .footer(band)
            .title_lines(Some(1))
            .description_lines(Some(2)),
    )
}
