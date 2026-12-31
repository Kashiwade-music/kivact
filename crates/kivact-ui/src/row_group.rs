//! Role: One run of rows of a list: its line, its heading and its named group.

use kivact_core::view::{IntoView, Node, Role, View};

/// The run of `rows` in a list of options or commands, which the select, the
/// combobox and the command palette draw alike.
///
/// `line` parts it from the run before it. A run with a heading is a
/// `Role::Group`: `heading` is the node of the group, which the caller names,
/// and the text over the rows.
pub(crate) fn row_group(
    line: Option<Node>,
    heading: Option<(Node, Node)>,
    rows: impl IntoView,
) -> View {
    let line = line.map(|line| line.role(Role::Separator));
    match heading {
        None => (line, rows).into_view(),
        Some((group, heading)) => {
            (line, group.role(Role::Group).child((heading, rows))).into_view()
        }
    }
}
