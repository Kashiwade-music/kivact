//! Role: Draw line numbers and marked lines on the rows of the native editor.

use crate::code_block::look::{CodeBlockState, CodeBlockTheme, CodeLineMark, CodeLineState};
use crate::layer::with_recipe_style;
use kivact_core::custom::NodeRefExt;
use kivact_core::state::{Value, memo};
use kivact_core::style::{LineHeight, Position, style};
use kivact_core::view::{Node, NodeRef, Variants, View, for_each, node, text};

/// The rows one source line takes on the editor.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SourceLine {
    first_row: usize,
    rows: usize,
}

/// The source lines as the editor laid them out. Every row is equally high.
#[derive(Clone, Debug, Default, PartialEq)]
struct SourceLines {
    lines: Vec<SourceLine>,
    /// The height of a row in logical px, 0 before the first layout.
    row_height: f64,
    /// The top of the first row inside the box around the editor.
    top: f64,
}

/// The source lines of `code` in `editor`, inside the box `around`, followed through edits and width
/// changes. Setup only (it creates memos).
fn source_lines(editor: NodeRef, around: NodeRef, code: Value<String>) -> Value<SourceLines> {
    let (rect, around) = (editor.rect(), around.rect());
    let top = memo(move || match (rect.get(), around.get()) {
        (Some(editor), Some(around)) => editor.y - around.y,
        _ => 0.0,
    });
    memo(move || {
        let height = rect.get().map_or(0.0, |rect| rect.height);
        let lines = code.with(|source| rows_of_lines(editor, source));
        let rows = lines.last().map_or(1, |line| line.first_row + line.rows);
        SourceLines {
            lines,
            row_height: height / rows as f64,
            top: top.get(),
        }
    })
}

/// The rows of each line of `source`; one each before the first layout.
fn rows_of_lines(editor: NodeRef, source: &str) -> Vec<SourceLine> {
    let Some(layout) = editor.tracked_text_layout(0..usize::MAX) else {
        return (0..source.split('\n').count())
            .map(|first_row| SourceLine { first_row, rows: 1 })
            .collect();
    };
    let mut lines: Vec<SourceLine> = Vec::new();
    let mut continues = false;
    for (first_row, row) in layout.lines.into_iter().enumerate() {
        match lines.last_mut() {
            Some(line) if continues => line.rows += 1,
            _ => lines.push(SourceLine { first_row, rows: 1 }),
        }
        continues = source
            .get(row.range)
            .is_none_or(|text| !text.ends_with('\n'));
    }
    lines
}

/// One number per source line from `start`, with an empty row for every row a
/// line wraps to.
fn numbers(lines: &[SourceLine], start: u32) -> String {
    let mut out = String::new();
    for (line, number) in lines.iter().zip(start..) {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&number.to_string());
        out.extend(std::iter::repeat_n('\n', line.rows - 1));
    }
    out
}

/// The marks of a code block, as one-based source lines.
#[derive(Clone, Copy)]
pub(super) struct Marks {
    pub highlighted: Value<Vec<u32>>,
    pub added: Value<Vec<u32>>,
    pub removed: Value<Vec<u32>>,
}

impl Marks {
    /// The mark of a source line: a change is stronger than a highlight.
    fn of(self, number: u32) -> Option<CodeLineMark> {
        let has = |lines: Value<Vec<u32>>| lines.with(|lines| lines.contains(&number));
        if has(self.added) {
            Some(CodeLineMark::Added)
        } else if has(self.removed) {
            Some(CodeLineMark::Removed)
        } else {
            has(self.highlighted).then_some(CodeLineMark::Highlighted)
        }
    }
}

/// The parts drawn beside and behind the editor.
pub(super) struct LineParts {
    /// The bands of the marked lines, behind the text.
    pub bands: View,
    /// The line numbers, shown while the block is numbered.
    pub gutter: Node,
}

/// Build the numbers and bands of `code` in `editor`, inside the box `around`.
pub(super) fn line_parts(
    editor: NodeRef,
    around: NodeRef,
    code: Value<String>,
    start_line: Value<u32>,
    marks: Marks,
    variants: &Variants,
    state: Value<CodeBlockState>,
) -> LineParts {
    let lines = source_lines(editor, around, code);
    let gutter = with_recipe_style(
        text(move || lines.with(|lines| numbers(&lines.lines, start_line.get())))
            .hidden(move || !state.get().numbered),
        |r: &CodeBlockTheme| r.gutter_recipe(),
        variants,
        move || state.get(),
    )
    .style(move || {
        // The rows of the editor, which a font may make taller than its line height.
        let height = lines.with(|lines| lines.row_height);
        if height > 0.0 {
            style().line_height(LineHeight::px(height))
        } else {
            style()
        }
    });
    let marked = memo(move || {
        lines.with(|lines| {
            lines
                .lines
                .iter()
                .zip(1..)
                .filter_map(|(line, number)| Some((number, *line, marks.of(number)?)))
                .collect::<Vec<_>>()
        })
    });
    let variants = variants.clone();
    let bands = for_each(
        marked,
        |(number, _, _)| *number,
        move |band: Value<(u32, SourceLine, CodeLineMark)>| {
            let sign = text(move || band.get().2.sign());
            with_recipe_style(
                node().child(sign),
                |r: &CodeBlockTheme| r.line_recipe(),
                &variants,
                move || CodeLineState {
                    mark: band.get().2,
                    block: state.get(),
                },
            )
            .style(move || {
                let (_, line, _) = band.get();
                let (top, height) = lines.with(|lines| (lines.top, lines.row_height));
                style()
                    .position(Position::Absolute)
                    .top(top + line.first_row as f64 * height)
                    .height(line.rows as f64 * height)
            })
        },
    );
    LineParts { bands, gutter }
}

#[cfg(test)]
mod tests {
    //! Role: Tests for the numbers of wrapped lines.

    use super::*;

    #[test]
    fn a_wrapped_line_keeps_empty_rows_under_its_number() {
        let line = |rows| SourceLine { first_row: 0, rows };
        assert_eq!(numbers(&[line(1), line(3), line(1)], 9), "9\n10\n\n\n11");
    }
}
