//! Role: A labelled group of the sidebar, which may open and close.

use super::look::{SidebarTheme, themed};
use super::pressable::pressable;
use super::state::{
    SidebarGroupLabelState, SidebarGroupState, SidebarState, panel_state, text_share,
};
use kivact_core::state::{Signal, Value, callback, memo};
use kivact_core::style::style;
use kivact_core::view::{Element, Node, Role, View, icon, node, text};
use kivact_macros::component;

/// A group of the sidebar, named and headed by `label`.
///
/// `content` is its body, usually a [`sidebar_menu`](super::sidebar_menu), and
/// `description` a line under the label. `action` is a
/// [`sidebar_action`](super::sidebar_action) at the end of the label's row.
/// `hide_label` leaves the row out and keeps the name for assistive
/// technology. With `open` the label is a button with a chevron that opens and
/// closes the body.
///
/// In a column of icons only the body shows, whether or not the group is open:
/// the label that opens it is not there.
#[component]
pub fn sidebar_group(
    label: Value<String>,
    #[prop(default = false)] hide_label: Value<bool>,
    description: Option<Value<String>>,
    open: Option<Signal<bool>>,
    action: Option<View>,
    content: Option<View>,
) -> impl Element {
    let state = panel_state();
    let icon_only = memo(move || state.with(SidebarState::is_icon_only));
    let shown = move || icon_only.get() || open.is_none_or(|open| open.get());
    let description = description.map(|description| {
        themed(
            node().hidden(icon_only).child(text(description)),
            |r: &SidebarTheme| r.group_description_recipe(),
            state,
        )
    });
    let action = action.map(|action| {
        themed(
            node().hidden(icon_only).child(action),
            |r: &SidebarTheme| r.group_action_recipe(),
            state,
        )
    });
    let content = content.map(|content| {
        themed(
            node().hidden(move || !shown()).child(content),
            |r: &SidebarTheme| r.group_content_recipe(),
            state,
        )
    });
    themed(
        node().with_node(|root| root.role(Role::Group)).name(label),
        |r: &SidebarTheme| r.group_recipe(),
        state,
    )
    .child(label_row(label, hide_label, open, state))
    .child(description)
    .child(action)
    .child(content)
}

/// The label row: text, or a button that writes `open`.
fn label_row(
    label: Value<String>,
    hide_label: Value<bool>,
    open: Option<Signal<bool>>,
    panel: Value<SidebarState>,
) -> Node {
    let state = memo(move || SidebarGroupState {
        panel: panel.get(),
        expanded: open.map(|open| open.get()),
    });
    let row = match open {
        None => node(),
        Some(open) => {
            let toggle = callback(move |()| open.set(!open.get_untracked()));
            let button = node().name(label).expanded(open);
            pressable(button, Role::Button, toggle)
        }
    };
    let chevron = open.map(|_| {
        themed(
            node().child(icon("chevron-right")),
            |r: &SidebarTheme| r.group_chevron_recipe(),
            state,
        )
    });
    let text_share = text_share();
    let row = row.hidden(move || hide_label.get() || text_share.get() == 0.0);
    let label_state = memo(move || SidebarGroupLabelState {
        group: state.get(),
        text_share: text_share.get(),
    });
    themed(row, |r: &SidebarTheme| r.group_label_recipe(), label_state)
        .child(text(label).style(style().single_line()))
        .child(chevron)
}
