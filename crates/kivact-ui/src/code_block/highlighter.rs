//! Role: The line highlighters a code block takes, over the editor's line styles.

use crate::syntax::{SyntaxKind, Tokenizer, syntax_ranges};
use kivact_core::custom::TextEditing;
use kivact_core::state::{IntoValue, Value, memo};
use kivact_core::style::StyledRange;
use std::ops::Range;
use std::rc::Rc;

/// What colors a code block, for [`CodeBlock::highlight`](crate::CodeBlock::highlight):
/// [`syntax_highlighter`] from a tokenizer, or [`highlighter`] line by line.
pub struct Highlighter {
    run: Box<dyn Fn(TextEditing, Value<String>) -> TextEditing>,
}

impl Highlighter {
    /// Style the lines of `editing`, which shows `code`.
    pub(super) fn apply(&self, editing: TextEditing, code: Value<String>) -> TextEditing {
        (self.run)(editing, code)
    }
}

/// Color code from its tokens, in the theme's syntax colors.
///
/// `tokenize` reads the whole code at once, again after each change, so a
/// comment or a string may span lines.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{code_block, rust_tokens, syntax_highlighter};
///
/// fn snippet() -> impl IntoView {
///     code_block("fn main() {}").highlight(syntax_highlighter(rust_tokens))
/// }
/// ```
pub fn syntax_highlighter(tokenize: Tokenizer) -> Highlighter {
    Highlighter {
        run: Box::new(move |editing, code| {
            let lines = memo(move || Rc::new(code.with(|code| tokens_by_line(code, tokenize))));
            editing.line_styles(
                move || lines.get(),
                |lines, line, index: &usize| {
                    let tokens = lines.get(*index).map_or(&[][..], Vec::as_slice);
                    (syntax_ranges(line, tokens), index + 1)
                },
            )
        }),
    }
}

/// Style each line of a code block.
///
/// `f` gets `content` (what the colors depend on besides the line: a palette,
/// or `()`), one line without its break, and the state the previous line
/// returned. It returns the styled byte ranges and the state for the next
/// line; the first line gets the default state. `f` must be pure.
#[track_caller]
pub fn highlighter<T, S, F>(content: impl IntoValue<T>, f: F) -> Highlighter
where
    T: Clone + PartialEq + 'static,
    S: PartialEq + Default + 'static,
    F: Fn(&T, &str, &S) -> (Vec<StyledRange>, S) + 'static,
{
    let content = content.into_value();
    let f = Rc::new(f);
    Highlighter {
        run: Box::new(move |editing, _| {
            let f = f.clone();
            editing.line_styles(
                move || content.get(),
                move |content, line, state: &S| f(content, line, state),
            )
        }),
    }
}

/// The tokens of each line of `source`, a token over several lines cut at the
/// breaks. The ranges are inside their line.
fn tokens_by_line(source: &str, tokenize: Tokenizer) -> Vec<Vec<(Range<usize>, SyntaxKind)>> {
    let mut starts = vec![0];
    starts.extend(source.match_indices('\n').map(|(at, _)| at + 1));
    let mut lines = vec![Vec::new(); starts.len()];
    for (range, kind) in tokenize(source) {
        let mut at = range.start;
        while at < range.end {
            let line = starts.partition_point(|&start| start <= at) - 1;
            let line_end = starts.get(line + 1).map_or(source.len(), |next| next - 1);
            let end = range.end.min(line_end);
            if end > at {
                lines[line].push((at - starts[line]..end - starts[line], kind));
            }
            at = end + 1;
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    //! Role: Tests for the split of a source's tokens into lines.

    use super::*;
    use crate::rust_tokens;

    #[test]
    fn a_block_comment_keeps_its_kind_on_each_line() {
        let lines = tokens_by_line("/* one\ntwo */ fn x() {}", rust_tokens);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], [(0..6, SyntaxKind::Comment)]);
        assert_eq!(lines[1][0], (0..6, SyntaxKind::Comment));
        assert_eq!(lines[1][1], (7..9, SyntaxKind::Keyword));
    }

    #[test]
    fn a_string_keeps_its_kind_across_a_line_break() {
        let lines = tokens_by_line("let s = \"a\nb\";", rust_tokens);
        assert_eq!(
            lines[0],
            [
                (0..3, SyntaxKind::Keyword),
                (6..7, SyntaxKind::Punctuation),
                (8..10, SyntaxKind::String),
            ]
        );
        assert_eq!(
            lines[1],
            [(0..2, SyntaxKind::String), (2..3, SyntaxKind::Punctuation)]
        );
    }
}
