//! Role: Lyra recipes of the data table: its frame, toolbar, grid, rows and footer.

use crate::color::{BORDER, FOREGROUND, MUTED, MUTED_FOREGROUND};
use crate::recipe_parts::{
    ARROW_DOWN, ARROW_UP, ARROW_UP_DOWN, stroke_glyph, table_cell, table_head, table_row,
    wide_focus_ring,
};
use kivact::custom::PartState;
use kivact::geometry::Point;
use kivact::interaction::{HeaderSort, SortOrder, TableHeaderState};
use kivact::style::{Align, FlexDirection, Justify, Style, Theme, pct, style};
use kivact::ui::theme::{
    DataTableCellState, DataTableCheckState, DataTablePageState, DataTableRowState, DataTableTheme,
    Look,
};

/// The toolbar, the bordered grid and the footer, in 12 px text.
fn data_table_frame(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .width(pct(100.0))
        .min_width(0.0)
        // A bounded parent scrolls the rows; it does not squeeze them.
        .flex_shrink(0.0)
        .font_size(12.0)
        .line_height(16.0 / 12.0)
}

/// `overflow-hidden rounded-none border`.
fn data_table_grid(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style().flex_shrink(0.0).border(1.0, BORDER)
}

/// `[&_tr]:border-b`.
fn data_table_head(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .border_bottom(1.0, BORDER)
}

/// `[&_tr:last-child]:border-0`: the edge of the last row lies under that of
/// the grid.
fn data_table_body(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .margin_bottom(-1.0)
}

/// `h-24 text-center`.
fn data_table_empty(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .min_height(96.0)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
}

/// `flex items-center py-4`.
fn data_table_toolbar(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(8.0)
        .padding_y(16.0)
}

/// `flex items-center justify-end gap-2 py-4 text-muted-foreground`.
fn data_table_footer(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(8.0)
        .padding_y(16.0)
        .color(MUTED_FOREGROUND)
}

/// A cell takes its column's share of the row, whatever it holds.
fn share(cell: Style) -> Style {
    cell.flex_grow(1.0)
        .flex_basis(0)
        .flex_shrink(0.0)
        .min_width(0.0)
}

/// A column that sorts is a button.
fn data_table_header(_: &Theme, s: &Look<TableHeaderState>, _base: Style) -> Style {
    let cell = share(table_head());
    let cell = cell.focus_visible(wide_focus_ring());
    match s.sorting {
        HeaderSort::Unsortable => cell,
        _ => cell.hover(style().background(MUTED)),
    }
}

/// The lucide icons `arrow-up`, `arrow-down` and `arrow-up-down` (not sorted).
fn data_table_sort(_: &Theme, s: &Look<TableHeaderState>, _base: Style) -> Style {
    let glyph = match s.sorting {
        HeaderSort::Unsortable => return style().size(0, 0),
        HeaderSort::Sorted {
            direction: SortOrder::Ascending,
            ..
        } => ARROW_UP,
        HeaderSort::Sorted {
            direction: SortOrder::Descending,
            ..
        } => ARROW_DOWN,
        _ => ARROW_UP_DOWN,
    };
    style()
        .size(16, 16)
        .flex_shrink(0.0)
        .margin_left(4.0)
        .paint(move |d, size| {
            stroke_glyph(d, Point::default(), size.width, glyph, FOREGROUND);
        })
}

/// A table's row, with the height and the colored edge the rows ask for.
fn data_table_row(_: &Theme, s: &Look<DataTableRowState>, _base: Style) -> Style {
    let row = table_row();
    let row = match s.height {
        Some(height) => row.height(height),
        None => row,
    };
    match s.color {
        Some(color) => row.border_left(3.0, color),
        None => row,
    }
}

/// A table's cell, with a number at its end.
fn data_table_cell(_: &Theme, s: &Look<DataTableCellState>, _base: Style) -> Style {
    share(table_cell())
        .justify_content(if s.numeric {
            Justify::End
        } else {
            Justify::Start
        })
        .focus_visible(wide_focus_ring())
}

/// `p-2 pr-0` around a check box.
fn data_table_check(_: &Theme, _: &Look<DataTableCheckState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .flex_shrink(0.0)
        .width(32.0)
        .padding_left(8.0)
}

/// `gap-2` between the page and its buttons.
fn data_table_page(_: &Theme, _: &Look<DataTablePageState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(8.0)
}

/// Installs the data table of the kit.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(
        DataTableTheme::default()
            .frame(data_table_frame)
            .grid(data_table_grid)
            .head(data_table_head)
            .body(data_table_body)
            .empty(data_table_empty)
            .toolbar(data_table_toolbar)
            .footer(data_table_footer)
            .header(data_table_header)
            .row(data_table_row)
            .sort(data_table_sort)
            .check(data_table_check)
            .page(data_table_page)
            .cell(data_table_cell),
    )
}
