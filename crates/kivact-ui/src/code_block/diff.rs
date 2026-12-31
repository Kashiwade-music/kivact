//! Role: Split the body of a unified diff into its code and its changed lines.

/// The code of a unified diff and the lines it adds and removes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiffLines {
    /// The lines without their `+`, `-` or space.
    pub code: String,
    /// The added lines, counted from one.
    pub added: Vec<u32>,
    /// The removed lines, counted from one.
    pub removed: Vec<u32>,
}

/// Read the body of a unified diff: a line that starts with `+` is added, one
/// that starts with `-` is removed, and a leading space is dropped. Any other
/// line is kept as it is.
///
/// ```
/// use kivact_ui::diff_lines;
///
/// let diff = diff_lines(" fn main() {\n-    old();\n+    new();\n }");
/// assert_eq!(diff.code, "fn main() {\n    old();\n    new();\n}");
/// assert_eq!((diff.added, diff.removed), (vec![3], vec![2]));
/// ```
pub fn diff_lines(diff: &str) -> DiffLines {
    let mut result = DiffLines::default();
    for (line, number) in diff.split('\n').zip(1..) {
        if number > 1 {
            result.code.push('\n');
        }
        let code = if let Some(code) = line.strip_prefix('+') {
            result.added.push(number);
            code
        } else if let Some(code) = line.strip_prefix('-') {
            result.removed.push(number);
            code
        } else {
            line.strip_prefix(' ').unwrap_or(line)
        };
        result.code.push_str(code);
    }
    result
}
