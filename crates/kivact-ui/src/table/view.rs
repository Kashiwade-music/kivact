//! Role: The table components: their sections, rows and cells.

use crate::layer::with_base_recipe_style;
use crate::recipe::Recipe;
use crate::table::columns::{CellNodes, CellPlace, RowCells, TableColumns, cell_style};
use crate::table::look::TableTheme;
use kivact_core::custom::{Caller, PartState, part};
use kivact_core::state::{Value, memo, provide};
use kivact_core::style::{Align, Justify, Overflow, TextAlign, pct, style};
use kivact_core::view::{Children, Node, Role, Variants, View, column, node, node_ref, row, text};
use kivact_macros::component;

/// A static table of `table_header`, `table_body` and `table_footer`; use
/// `data_table` for interactive grids.
///
/// All rows share the columns. A column is as wide as its widest cell, on one
/// line, and the columns fill the table in proportion to that. `width(..)` on
/// a cell, usually the head, fixes the width of its column; of several widths
/// the largest counts. A table wider than its room scrolls sideways.
///
/// `caption(..)` is a text under the table; it also names the table.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::style::TextAlign;
/// use kivact::ui::{table, table_body, table_cell, table_head, table_header, table_row};
///
/// fn invoices() -> impl IntoView {
///     table((
///         table_header(table_row((
///             table_head("Invoice"),
///             table_head("Amount").align(TextAlign::End),
///         ))),
///         table_body(table_row((
///             table_cell("INV001"),
///             table_cell("$250.00").align(TextAlign::End),
///         ))),
///     ))
///     .caption("A list of your recent invoices.")
/// }
/// ```
#[component]
pub fn table(
    children: Children,
    caption: Option<Value<String>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let (caption_ref, room_ref) = (node_ref(), node_ref());
    let is_named_by_caption = caption.is_some() && caller.name().is_none();
    let content = provide(TableColumns::new(room_ref), move || {
        // At least as wide as the rows need, so that a narrow table scrolls.
        column(children.into_views()).style(style().flex_grow(1).flex_shrink(1))
    });
    let part = part(|state| state);
    let state = part.state();
    let caption = caption.map(|caption| {
        with_base_recipe_style(
            node().child(text(caption).node_ref(caption_ref)),
            |r: &TableTheme| r.caption_recipe(),
            &variants,
            move || state.get(),
        )
    });
    let mut root = node().role(Role::Table);
    if is_named_by_caption {
        root = root.labelled_by(caption_ref);
    }
    with_base_recipe_style(
        root.part(part),
        |r: &TableTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    )
    .child((
        row(content).node_ref(room_ref).style(
            style()
                .width(pct(100))
                .flex_shrink(0)
                .overflow(Overflow::Scroll),
        ),
        caption,
    ))
}

/// A group of column-header rows.
#[component]
pub fn table_header(children: Children, #[caller] caller: Caller) -> impl Element {
    themed(
        node().role(Role::RowGroup).child(children.into_views()),
        |r: &TableTheme| r.header_recipe(),
        &caller.variants(),
    )
}

/// A group of data rows.
#[component]
pub fn table_body(children: Children, #[caller] caller: Caller) -> impl Element {
    section(
        children,
        |r: &TableTheme| r.body_recipe(),
        &caller.variants(),
    )
}

/// A group of summary rows.
#[component]
pub fn table_footer(children: Children, #[caller] caller: Caller) -> impl Element {
    section(
        children,
        |r: &TableTheme| r.footer_recipe(),
        &caller.variants(),
    )
}

/// A row of cells: `table_head`s in a header, `table_cell`s elsewhere, one for
/// each column. The cells are the direct children: a tuple or a `Vec`, not a
/// `for_each`, whose cells would share one column. For columns that change,
/// build the row again with [`dynamic`](kivact_core::view::dynamic).
/// `selected(v)` marks the row selected: the row is `selected` in
/// the accessibility tree, and the theme's row recipe draws its selected look.
#[component]
pub fn table_row(
    children: Children,
    selected: Option<Value<bool>>,
    #[caller] caller: Caller,
) -> impl Element {
    let row = RowCells::new();
    let cells = children
        .into_views()
        .into_iter()
        .enumerate()
        .map(|(index, cell)| provide(CellPlace { row, index }, move || cell))
        .collect::<Vec<_>>();
    let row = themed(
        node().role(Role::Row).child(cells),
        |r: &TableTheme| r.row_recipe(),
        &caller.variants(),
    );
    match selected {
        Some(selected) => row.selected(selected),
        None => row,
    }
}

/// The header cell of a column. `width(..)` fixes the width of the column,
/// `col_span(..)` covers several columns, and `align(..)` places the content.
#[component]
pub fn table_head(
    content: View,
    #[prop(default = TextAlign::Start)] align: Value<TextAlign>,
    width: Option<Value<f64>>,
    #[prop(default = 1)] col_span: Value<usize>,
    #[caller] caller: Caller,
) -> impl Element {
    cell(content, true, align, width, col_span, &caller)
}

/// A data cell. `width(..)` fixes the width of its column, `col_span(..)`
/// covers several columns, and `align(..)` places the content.
#[component]
pub fn table_cell(
    content: View,
    #[prop(default = TextAlign::Start)] align: Value<TextAlign>,
    width: Option<Value<f64>>,
    #[prop(default = 1)] col_span: Value<usize>,
    #[caller] caller: Caller,
) -> impl Element {
    cell(content, false, align, width, col_span, &caller)
}

/// A group of rows: the part `pick` names around the rows, themselves a part,
/// so that a theme can hide the rule under the last row.
fn section(
    children: Children,
    pick: fn(&TableTheme) -> &Recipe<PartState>,
    variants: &Variants,
) -> Node {
    let rows = themed(
        node().child(children.into_views()),
        |r: &TableTheme| r.rows_recipe(),
        variants,
    );
    themed(node().role(Role::RowGroup).child(rows), pick, variants)
}

/// `root` as a part styled by the recipe `pick`.
fn themed(root: Node, pick: fn(&TableTheme) -> &Recipe<PartState>, variants: &Variants) -> Node {
    let part = part(|state| state);
    let state = part.state();
    with_base_recipe_style(root.part(part), pick, variants, move || state.get())
}

/// One header or data cell node, styled by the head or the cell recipe.
fn cell(
    content: View,
    header: bool,
    align: Value<TextAlign>,
    width: Option<Value<f64>>,
    span: Value<usize>,
    caller: &Caller,
) -> Node {
    let nodes = CellNodes::new();
    let span = memo(move || span.get().max(1));
    let size = cell_style(nodes, span, width, caller.at());
    let is_fixed = width.is_some();
    // The content keeps its own width, which the column is measured by.
    let content = row(content).node_ref(nodes.content).style(
        style()
            .align_items(Align::Center)
            .flex_shrink(if is_fixed { 1 } else { 0 }),
    );
    let room = row(content).node_ref(nodes.room).style(move || {
        style()
            .flex_grow(1)
            .text_align(align.get())
            .justify_content(match align.get() {
                TextAlign::Center => Justify::Center,
                TextAlign::End => Justify::End,
                _ => Justify::Start,
            })
    });
    let role = if header {
        Role::ColumnHeader
    } else {
        Role::Cell
    };
    let pick: fn(&TableTheme) -> &Recipe<PartState> = if header {
        |r| r.head_recipe()
    } else {
        |r| r.cell_recipe()
    };
    themed(node().role(role).child(room), pick, &caller.variants())
        .node_ref(nodes.cell)
        .column_span(move || u32::try_from(span.get()).unwrap_or(u32::MAX))
        .base_style(move || size.get())
}
