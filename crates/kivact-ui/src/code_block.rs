//! Role: Selectable code with syntax, line numbers, marked lines and copying.

mod copy_button;
mod diff;
pub(crate) mod editing;
mod highlighter;
mod lines;
pub(crate) mod look;
mod rust;
mod view;

pub use copy_button::{CopyButton, copy_button};
pub use diff::{DiffLines, diff_lines};
pub use highlighter::{Highlighter, highlighter, syntax_highlighter};
pub use look::{CodeCollapse, CodeLineMark};
pub use rust::rust_tokens;
pub use view::{CodeBlock, code_block};
