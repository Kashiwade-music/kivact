//! Role: The data table recipe state, recipe table and default looks.

use crate::recipe::recipe_table;
use crate::theme::Look;
use kivact_core::custom::PartState;
use kivact_core::draw::{LineCap, LineJoin, Stroke};
use kivact_core::geometry::Point;
use kivact_core::style::{Align, FlexDirection, Justify, Overflow, Style, Theme, pct, style};
use kivact_core::style::{Color, Length, ThemeVar, color};
use kivact_core::view::CheckedState;
use kivact_interaction::{HeaderSort, TableHeaderState};

/// The background of a sticky cell.
pub static STICKY_SURFACE_VAR: ThemeVar<Color> =
    ThemeVar::alias("data_table.sticky_surface", &color::SURFACE_VAR);
/// [`STICKY_SURFACE_VAR`] as a color for a style.
pub const STICKY_SURFACE: Color = Color::var(&STICKY_SURFACE_VAR);

/// The tint of a sticky cell under the pointer.
pub static STICKY_HOVER_VAR: ThemeVar<Color> =
    ThemeVar::alias("data_table.sticky_hover", &color::HOVER_VAR);
/// [`STICKY_HOVER_VAR`] as a color for a style.
pub const STICKY_HOVER: Color = Color::var(&STICKY_HOVER_VAR);

/// The background of a selected sticky cell.
pub static STICKY_SELECTED_VAR: ThemeVar<Color> =
    ThemeVar::alias("data_table.sticky_selected", &color::SURFACE_ALT_VAR);
/// [`STICKY_SELECTED_VAR`] as a color for a style.
pub const STICKY_SELECTED: Color = Color::var(&STICKY_SELECTED_VAR);

/// The shadow at a sticky column's edge.
pub static STICKY_SHADOW_VAR: ThemeVar<Color> =
    ThemeVar::new("data_table.sticky_shadow", Color::TRANSPARENT);
/// [`STICKY_SHADOW_VAR`] as a color for a style.
pub const STICKY_SHADOW: Color = Color::var(&STICKY_SHADOW_VAR);

/// The width of a sticky column's shadow, in logical px.
pub static STICKY_SHADOW_WIDTH_VAR: ThemeVar<f64> =
    ThemeVar::new("data_table.sticky_shadow_width", 0.0);
/// [`STICKY_SHADOW_WIDTH_VAR`] as a length for a style.
pub const STICKY_SHADOW_WIDTH: Length = Length::var(&STICKY_SHADOW_WIDTH_VAR);

/// The row status marker of a neutral row.
pub static ROW_STATUS_NEUTRAL_VAR: ThemeVar<Color> =
    ThemeVar::alias("data_table.row_status_neutral", &color::TEXT_MUTED_VAR);
/// [`ROW_STATUS_NEUTRAL_VAR`] as a color for a style.
pub const ROW_STATUS_NEUTRAL: Color = Color::var(&ROW_STATUS_NEUTRAL_VAR);

/// The row status marker of an informative row.
pub static ROW_STATUS_INFO_VAR: ThemeVar<Color> =
    ThemeVar::alias("data_table.row_status_info", &color::ACCENT_VAR);
/// [`ROW_STATUS_INFO_VAR`] as a color for a style.
pub const ROW_STATUS_INFO: Color = Color::var(&ROW_STATUS_INFO_VAR);

/// The row status marker of a successful row.
pub static ROW_STATUS_SUCCESS_VAR: ThemeVar<Color> =
    ThemeVar::alias("data_table.row_status_success", &color::SUCCESS_VAR);
/// [`ROW_STATUS_SUCCESS_VAR`] as a color for a style.
pub const ROW_STATUS_SUCCESS: Color = Color::var(&ROW_STATUS_SUCCESS_VAR);

/// The row status marker of a warning row.
pub static ROW_STATUS_WARNING_VAR: ThemeVar<Color> =
    ThemeVar::alias("data_table.row_status_warning", &color::WARNING_VAR);
/// [`ROW_STATUS_WARNING_VAR`] as a color for a style.
pub const ROW_STATUS_WARNING: Color = Color::var(&ROW_STATUS_WARNING_VAR);

/// The row status marker of a dangerous row.
pub static ROW_STATUS_DANGER_VAR: ThemeVar<Color> =
    ThemeVar::alias("data_table.row_status_danger", &color::DANGER_VAR);
/// [`ROW_STATUS_DANGER_VAR`] as a color for a style.
pub const ROW_STATUS_DANGER: Color = Color::var(&ROW_STATUS_DANGER_VAR);

/// The row status marker of an accented row.
pub static ROW_STATUS_ACCENT_VAR: ThemeVar<Color> =
    ThemeVar::alias("data_table.row_status_accent", &color::ACCENT_VAR);
/// [`ROW_STATUS_ACCENT_VAR`] as a color for a style.
pub const ROW_STATUS_ACCENT: Color = Color::var(&ROW_STATUS_ACCENT_VAR);

pub(crate) fn group_header(_: &Theme, _: &Look<DataTableGroupState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .background(kivact_core::style::color::SURFACE_ALT)
        .border_bottom(1, kivact_core::style::color::BORDER)
}

/// The frame around the toolbar, the grid and the footer.
pub(crate) fn frame(t: &Theme, _: &Look<PartState>) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .width(pct(100))
        .min_width(0)
        // The table keeps the height of its rows in a bounded parent; the
        // parent's own scroll view carries them.
        .flex_shrink(0)
        .border(1, kivact_core::style::color::BORDER)
        .border_radius(t.get(&kivact_core::style::radius::MD_VAR))
        .overflow(Overflow::Hidden)
}

/// The scrolled box around the header and the rows; the frame draws its edge.
pub(crate) fn grid(_: &Theme, _: &Look<PartState>) -> Style {
    style().flex_shrink(0)
}

/// The header row; its cells draw their own edges.
pub(crate) fn head(_: &Theme, _: &Look<PartState>) -> Style {
    style().flex_direction(FlexDirection::Row)
}

/// The column of the rows.
pub(crate) fn body(_: &Theme, _: &Look<PartState>) -> Style {
    style().flex_direction(FlexDirection::Column)
}

/// The place of the rows when there are none.
pub(crate) fn empty(_: &Theme, _: &Look<PartState>) -> Style {
    style()
        .padding(24)
        .color(kivact_core::style::color::TEXT_MUTED)
}

/// The row above the grid.
pub(crate) fn toolbar(t: &Theme, _: &Look<PartState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(t.get(&kivact_core::style::space::MD_VAR))
        .padding(t.get(&kivact_core::style::space::MD_VAR))
}

/// The row under the grid.
pub(crate) fn footer(t: &Theme, _: &Look<PartState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(t.get(&kivact_core::style::space::MD_VAR))
        .padding(t.get(&kivact_core::style::space::MD_VAR))
}

/// A column header: its title and sort mark, sharing the width with the
/// column's cells.
pub(crate) fn header(t: &Theme, state: &Look<TableHeaderState>) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Row)
        .flex_grow(1)
        .flex_basis(0)
        .flex_shrink(0)
        .min_width(0)
        .min_height(t.get(&kivact_core::style::control::HEIGHT_VAR))
        .padding_x(t.get(&kivact_core::style::space::MD_VAR))
        .align_items(Align::Center)
        .gap(t.get(&kivact_core::style::space::SM_VAR))
        .font_weight(t.get(&kivact_core::style::font::WEIGHT_STRONG_VAR))
        .color(kivact_core::style::color::TEXT_MUTED)
        .border_bottom(1, kivact_core::style::color::BORDER);
    if matches!(state.sorting, HeaderSort::Unsortable) {
        s
    } else {
        s.hover(style().background(kivact_core::style::color::HOVER))
    }
}

/// A body row, marked while it is hovered or selected; its main row
/// height and accent are the caller's when given.
pub(crate) fn row(t: &Theme, state: &Look<DataTableRowState>) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .min_height(
            state
                .height
                .unwrap_or(t.get(&kivact_core::style::control::HEIGHT_VAR)),
        )
        .border_bottom(1, kivact_core::style::color::BORDER)
        .hover(style().background(kivact_core::style::color::HOVER))
        .selected(style().background(kivact_core::style::color::SELECTION));
    let s = match state.height {
        Some(height) => s.height(height),
        None => s,
    };
    match state.color {
        Some(color) => s.border_left(3, color),
        None => s,
    }
}

/// A body cell, sharing the width with the column's header.
pub(crate) fn cell(t: &Theme, state: &Look<DataTableCellState>) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Row)
        .flex_grow(1)
        .flex_basis(0)
        .flex_shrink(0)
        .min_width(0)
        .padding_x(t.get(&kivact_core::style::space::MD_VAR))
        .align_items(Align::Center);
    if state.numeric {
        s.justify_content(Justify::End)
    } else {
        s
    }
}

/// The box around a check box, as wide as the check column.
pub(crate) fn check(t: &Theme, _: &Look<DataTableCheckState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .flex_shrink(0)
        .width(40)
        .padding_x(t.get(&kivact_core::style::space::MD_VAR))
}

/// The sort mark, drawn in the box: an arrow up or down by the direction
/// the column is sorted in, and nothing for a column that is not sorted or
/// does not sort.
pub(crate) fn sort(_: &Theme, state: &Look<TableHeaderState>) -> Style {
    let order = match state.sorting {
        HeaderSort::Sorted { direction, .. } => Some(direction),
        _ => None,
    };
    let s = style().size(12, 12).flex_shrink(0);
    if matches!(state.sorting, HeaderSort::Unsortable) {
        return style().size(0, 0).flex_shrink(0);
    }
    s.paint(move |d, size| {
        use kivact_interaction::SortOrder;
        let (w, h) = (size.width, size.height);
        let at = |x: f64, y: f64| Point::new(w * x, h * y);
        let stroke = Stroke::new(1.5).cap(LineCap::Round).join(LineJoin::Round);
        let up = [at(0.2, 0.62), at(0.5, 0.3), at(0.8, 0.62)];
        let down = [at(0.2, 0.38), at(0.5, 0.7), at(0.8, 0.38)];
        match order {
            Some(SortOrder::Ascending) => d.polyline(up, &stroke, kivact_core::style::color::TEXT),
            Some(SortOrder::Descending) => {
                d.polyline(down, &stroke, kivact_core::style::color::TEXT)
            }
            _ => {
                let faint = kivact_core::style::color::TEXT_MUTED.with_alpha(0.6);
                d.polyline(
                    [at(0.2, 0.42), at(0.5, 0.15), at(0.8, 0.42)],
                    &stroke,
                    faint,
                );
                d.polyline(
                    [at(0.2, 0.58), at(0.5, 0.85), at(0.8, 0.58)],
                    &stroke,
                    faint,
                );
            }
        }
    })
}

/// The pager: its summary and buttons in a row.
pub(crate) fn page(t: &Theme, _: &Look<DataTablePageState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(t.get(&kivact_core::style::space::SM_VAR))
}

/// The state of a main row of a [`data_table`](super::data_table) for its
/// recipe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DataTableRowState {
    /// The actual state of the row's attached table part: its input state,
    /// whether it is selected and whether it holds the tab stop.
    pub interaction: kivact_interaction::TableRowState,
    /// The accent the caller gave the row with
    /// [`DataTable::row_color`](super::DataTable::row_color); the recipe
    /// resolves it in the theme in effect.
    pub color: Option<kivact_core::style::Color>,
    /// The height the caller gave the rows with
    /// [`DataTable::row_height`](super::DataTable::row_height), at least 18.
    pub height: Option<f64>,
}

/// The state of a cell of a [`data_table`](super::data_table) for its
/// recipe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DataTableCellState {
    /// The actual state of the cell's attached table part.
    pub interaction: kivact_interaction::TableCellState,
    /// Whether the column is [`numeric`](crate::DataColumn::numeric).
    pub numeric: bool,
}

/// The state of the box around a check box of a
/// [`data_table`](super::data_table), for its recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataTableCheckState {
    /// The header's box, which checks the page's rows; Indeterminate while
    /// some of them are checked.
    Header(CheckedState),
    /// A row's box.
    Row { checked: bool },
}

impl DataTableCheckState {
    /// Whether this is the header's box, which checks the page's rows.
    pub fn is_header(&self) -> bool {
        matches!(self, Self::Header(_))
    }
    /// The box's checked state; only the header's is ever Indeterminate.
    pub fn checked(&self) -> CheckedState {
        match *self {
            Self::Header(checked) => checked,
            Self::Row { checked } => CheckedState::from_bool(checked),
        }
    }
}

/// The page a [`data_table`](super::data_table) shows, for the recipe of its
/// pager.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataTablePageState {
    /// The page shown, from 0.
    pub index: usize,
    /// How many pages the filtered rows fill. Zero for a remote page with unknown total.
    pub pages: usize,
}

/// The state a group-header recipe draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataTableGroupState {
    /// Matching rows in this group on the current page, including collapsed rows.
    pub count: usize,
    /// Whether the group is collapsed.
    pub collapsed: bool,
}

recipe_table! {
    /// The recipes of a [`data_table`](super::data_table). What a header, a
    /// cell or the toolbar shows is the table's own or a slot the caller
    /// fills ([`DataTable::toolbar`](super::DataTable::toolbar),
    /// [`footer`](super::DataTable::footer),
    /// [`cell_controls`](super::DataTable::cell_controls)).
    DataTableTheme {
        /// The frame around the toolbar, the grid and the footer.
        frame(frame_recipe): PartState = frame,
        /// The scrolled box around the header row and the rows.
        grid(grid_recipe): PartState = grid,
        /// The row of the column headers.
        head(head_recipe): PartState = head,
        /// The column of the rows.
        body(body_recipe): PartState = body,
        /// The message or view shown when there are no rows.
        empty(empty_recipe): PartState = empty,
        /// The row above the grid, holding the filter field or the
        /// toolbar slot.
        toolbar(toolbar_recipe): PartState = toolbar,
        /// The row under the grid, holding the summary and the pager or the
        /// footer slot.
        footer(footer_recipe): PartState = footer,
        /// A column header; it knows whether its column sorts and in which
        /// direction. The column's width is the table's.
        header(header_recipe): TableHeaderState = header,
        /// A body row; it knows whether it is selected and the caller's row
        /// height and accent.
        row(row_recipe): DataTableRowState = row,
        /// A group header spanning the visible columns.
        group_header(group_header_recipe): DataTableGroupState = group_header,
        /// A body cell.
        cell(cell_recipe): DataTableCellState = cell,
        /// The box around a check box, in a header or a row.
        check(check_recipe): DataTableCheckState = check,
        /// The sort mark of a header, drawn by the recipe in its own box. A
        /// look that gives the box no size shows no mark.
        sort(sort_recipe): TableHeaderState = sort,
        /// The pager under the grid: Previous, Next and the page shown.
        page(page_recipe): DataTablePageState = page,
    }
    settings {
        /// The transition of a sticky column's shadow; `None` leaves it unanimated.
        sticky_shadow_transition(sticky_shadow_transition_value): Option<kivact_core::motion::Transition> = None,
        /// The transition of a sticky column's overlay; `None` leaves it unanimated.
        sticky_overlay_transition(sticky_overlay_transition_value): Option<kivact_core::motion::Transition> = None,
        /// The column header of the row status column, as a message key.
        row_status_header_key(row_status_header_key_value): &'static str = "data_table.row_status.column_header",
    }
}
