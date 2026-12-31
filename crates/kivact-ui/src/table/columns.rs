//! Role: The columns the rows of a table share, each as wide as its widest cell.
//!
//! A row adds up what its own cells ask for, and the table joins the rows, so
//! a change in one row reads the cells of that row and one entry per column of
//! the others.

use crate::helpers::report_shared_place;
use kivact_core::state::{Signal, Value, memo, on_cleanup, signal, try_use_context};
use kivact_core::style::{Style, style};
use kivact_core::view::{NodeRef, node_ref};
use std::collections::BTreeMap;
use std::panic::Location;
use std::rc::Rc;

/// The columns of one table, found by every row inside it.
#[derive(Clone, Copy)]
pub(super) struct TableColumns {
    rows: Signal<Rows>,
    widths: Value<Rc<Vec<f64>>>,
}

/// The size a cell asks for its column: the width it was given, or what its
/// content needs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct ColumnSize {
    fixed: Option<f64>,
    natural: f64,
}

impl ColumnSize {
    /// What both ask for: the wider of each.
    fn join(self, other: Self) -> Self {
        Self {
            fixed: match (self.fixed, other.fixed) {
                (Some(own), Some(other)) => Some(own.max(other)),
                (own, other) => own.or(other),
            },
            natural: self.natural.max(other.natural),
        }
    }
}

/// What the cells of a row ask of each column.
type RowSizes = Value<Rc<BTreeMap<usize, ColumnSize>>>;

/// The mounted rows, each at a slot it keeps until it leaves.
#[derive(Default)]
struct Rows {
    slots: Vec<Option<RowSizes>>,
    free: Vec<usize>,
}

impl Rows {
    /// Add a row and return its slot.
    fn insert(&mut self, row: RowSizes) -> usize {
        if let Some(slot) = self.free.pop() {
            self.slots[slot] = Some(row);
            slot
        } else {
            self.slots.push(Some(row));
            self.slots.len() - 1
        }
    }

    fn remove(&mut self, slot: usize) {
        self.slots[slot] = None;
        self.free.push(slot);
    }

    /// The size of each column over all rows.
    fn column_sizes(&self) -> Vec<ColumnSize> {
        let mut sizes = Vec::<ColumnSize>::new();
        for row in self.slots.iter().flatten() {
            row.with(|row| {
                for (&column, &size) in row.iter() {
                    if sizes.len() <= column {
                        sizes.resize(column + 1, ColumnSize::default());
                    }
                    sizes[column] = sizes[column].join(size);
                }
            });
        }
        sizes
    }
}

impl TableColumns {
    /// The columns of the table laid out in `room`.
    pub(super) fn new(room: NodeRef) -> Self {
        let rows = signal(Rows::default());
        let room = room.layout_rect();
        let widths = memo(move || {
            let width = room.get().map_or(0.0, |rect| rect.width);
            Rc::new(shared_widths(&rows.with(Rows::column_sizes), width))
        });
        Self { rows, widths }
    }

    /// Count `row` for as long as it is mounted.
    fn register(self, row: RowSizes) {
        let mut slot = 0;
        self.rows.update(|rows| slot = rows.insert(row));
        on_cleanup(move || self.rows.update(|rows| rows.remove(slot)));
    }

    /// The width of `span` columns from `column` on, `None` before the first
    /// layout has measured them.
    fn width(self, column: usize, span: usize) -> Option<f64> {
        let width = self
            .widths
            .with(|widths| widths.iter().skip(column).take(span).sum::<f64>());
        (width > 0.0).then_some(width)
    }
}

/// Share `room` among the columns without a width of their own, in proportion
/// to what they need and never less than that, as a browser does. The widths
/// are whole pixels: a cell then measures the same wherever its column starts,
/// so measuring again after the layout changes nothing.
fn shared_widths(sizes: &[ColumnSize], room: f64) -> Vec<f64> {
    let open = |size: &&ColumnSize| size.fixed.is_none();
    let fixed: f64 = sizes.iter().filter_map(|size| size.fixed).sum();
    let natural: f64 = sizes.iter().filter(open).map(|size| size.natural).sum();
    let grow = if natural > 0.0 {
        ((room - fixed) / natural).max(1.0)
    } else {
        1.0
    };
    let mut widths: Vec<f64> = sizes
        .iter()
        .map(|size| size.fixed.unwrap_or_else(|| (size.natural * grow).floor()))
        .collect();
    let left = room.floor() - widths.iter().sum::<f64>();
    if left > 0.0
        && let Some(last) = sizes.iter().rposition(|size| size.fixed.is_none())
    {
        widths[last] += left;
    }
    widths
}

/// What one cell asks of its columns.
#[derive(Clone, Copy, PartialEq)]
struct CellSize {
    /// The place among the children of the row.
    index: usize,
    span: Value<usize>,
    natural: Value<Option<f64>>,
    width: Option<Value<f64>>,
}

/// The cells of one row, in order.
#[derive(Clone, Copy)]
pub(super) struct RowCells {
    cells: Signal<Vec<CellSize>>,
    /// The first column of the cell at each index.
    starts: Value<Rc<BTreeMap<usize, usize>>>,
}

impl RowCells {
    /// The cells of a row of the table around, if there is one.
    pub(super) fn new() -> Self {
        let cells = signal(Vec::<CellSize>::new());
        let starts = memo(move || {
            let mut spans: Vec<_> =
                cells.with(|cells| cells.iter().map(|cell| (cell.index, cell.span)).collect());
            spans.sort_by_key(|(index, _)| *index);
            // An index without a cell still takes one column.
            let mut covered = 0;
            let starts = spans.into_iter().map(|(index, span)| {
                let start = index + covered;
                covered += span.get() - 1;
                (index, start)
            });
            Rc::new(starts.collect::<BTreeMap<_, _>>())
        });
        if let Some(columns) = try_use_context::<TableColumns>() {
            columns.register(memo(move || Rc::new(row_sizes(cells, starts))));
        }
        Self { cells, starts }
    }

    /// Count `cell` for as long as it is mounted, and return its first column.
    fn register(self, cell: CellSize, at: &Location<'_>) -> Value<usize> {
        let index = cell.index;
        if self
            .cells
            .with_untracked(|cells| cells.iter().any(|other| other.index == index))
        {
            report_shared_place("a table cell", "table_row", at);
        }
        self.cells.update(|cells| cells.push(cell));
        on_cleanup(move || {
            self.cells
                .update(|cells| cells.retain(|other| *other != cell))
        });
        memo(move || {
            self.starts
                .with(|starts| starts.get(&index).copied().unwrap_or(index))
        })
    }
}

/// What the cells of a row ask of each column. A cell over several columns
/// asks for nothing.
fn row_sizes(
    cells: Signal<Vec<CellSize>>,
    starts: Value<Rc<BTreeMap<usize, usize>>>,
) -> BTreeMap<usize, ColumnSize> {
    let starts = starts.get();
    let mut sizes = BTreeMap::<usize, ColumnSize>::new();
    cells.with(|cells| {
        for cell in cells.iter().filter(|cell| cell.span.get() == 1) {
            let Some(&column) = starts.get(&cell.index) else {
                continue;
            };
            let asked = ColumnSize {
                fixed: cell.width.map(|width| width.get()),
                natural: cell.natural.get().unwrap_or(0.0),
            };
            let size = sizes.entry(column).or_default();
            *size = size.join(asked);
        }
    });
    sizes
}

/// The place of a cell among the children of its row.
#[derive(Clone, Copy)]
pub(super) struct CellPlace {
    pub(super) row: RowCells,
    pub(super) index: usize,
}

/// The nodes a cell is measured by.
#[derive(Clone, Copy)]
pub(super) struct CellNodes {
    /// The cell itself, with its padding.
    pub(super) cell: NodeRef,
    /// The room inside the padding.
    pub(super) room: NodeRef,
    /// The content at its own width.
    pub(super) content: NodeRef,
}

impl CellNodes {
    pub(super) fn new() -> Self {
        Self {
            cell: node_ref(),
            room: node_ref(),
            content: node_ref(),
        }
    }

    /// The width the cell needs: its content and its padding.
    fn natural(self) -> Value<Option<f64>> {
        let width = |node: NodeRef| {
            let rect = node.layout_rect();
            move || rect.get().map(|rect| rect.width)
        };
        let (cell, room, content) = (width(self.cell), width(self.room), width(self.content));
        memo(move || Some(cell()? - room()? + content()?))
    }
}

/// Join the columns of the table around, and return the style that keeps the
/// cell as wide as its columns. A cell outside a table shares its row equally.
pub(super) fn cell_style(
    nodes: CellNodes,
    span: Value<usize>,
    width: Option<Value<f64>>,
    at: &Location<'_>,
) -> Value<Style> {
    let columns = try_use_context::<TableColumns>().zip(try_use_context::<CellPlace>());
    let shared = columns.map(|(columns, place)| {
        let cell = CellSize {
            index: place.index,
            span,
            natural: nodes.natural(),
            width,
        };
        let column = place.row.register(cell, at);
        move || columns.width(column.get(), span.get())
    });
    memo(move || {
        let width = match &shared {
            Some(shared) => shared(),
            None => width.map(|width| width.get()),
        };
        match width {
            Some(width) => style().flex_shrink(0).flex_basis(width),
            None => style().flex_grow(span.get() as f64).flex_basis(0),
        }
    })
}

#[cfg(test)]
mod tests {
    //! Role: Tests for the widths the rows of a table share.

    use super::{ColumnSize, shared_widths};

    fn open(natural: f64) -> ColumnSize {
        ColumnSize {
            fixed: None,
            natural,
        }
    }

    #[test]
    fn open_columns_share_the_room_in_proportion() {
        let sizes = [
            ColumnSize {
                fixed: Some(100.0),
                natural: 60.0,
            },
            open(50.0),
            open(100.0),
        ];
        assert_eq!(shared_widths(&sizes, 400.0), [100.0, 100.0, 200.0]);
        // What rounding leaves goes to the last open column.
        assert_eq!(shared_widths(&sizes, 402.5), [100.0, 100.0, 202.0]);
    }

    #[test]
    fn columns_keep_what_they_need_in_a_narrow_table() {
        assert_eq!(
            shared_widths(&[open(50.0), open(100.0)], 90.0),
            [50.0, 100.0]
        );
        assert!(shared_widths(&[], 90.0).is_empty());
    }
}
