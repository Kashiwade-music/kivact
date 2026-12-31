//! Role: The sidebar's menu list, sub list links, separator, input and skeleton.

use super::look::{SidebarItemState, SidebarTheme, themed};
use super::pressable::pressable;
use super::state::{SidebarChevron, SidebarState, panel_state};
use crate::ControlSize;
use crate::skeleton::skeleton;
use crate::text_input;
use kivact_core::custom::Caller;
use kivact_core::state::{Callback, IntoValue, Signal, Value, callback, memo};
use kivact_core::style::{Position, pct, style};
use kivact_core::view::{
    CurrentItem, Element, Orientation, ReadingDirection, Role, View, column, node, row, text,
    use_direction,
};
use kivact_macros::component;

/// The room of an icon before a field's text.
const ICON_ROOM: f64 = 32.0;

/// A list of [`sidebar_menu_button`](super::sidebar_menu_button)s, one or a tuple of them.
#[component]
pub fn sidebar_menu(children: View) -> impl Element {
    themed(
        column(children).with_node(|root| root.role(Role::List)),
        |r: &SidebarTheme| r.menu_recipe(),
        panel_state(),
    )
}

/// A link in the `sub` list of a [`sidebar_menu_button`](super::sidebar_menu_button).
#[component]
pub fn sidebar_menu_sub_button(
    label: Value<String>,
    icon: Option<View>,
    #[prop(default = false)] active: Value<bool>,
    on_press: Option<Callback<()>>,
    #[caller] caller: Caller,
) -> impl Element {
    let rtl = use_direction() == ReadingDirection::Rtl;
    let disabled = caller.disabled().unwrap_or_else(|| false.into_value());
    let item = memo(move || SidebarItemState {
        active: active.get(),
        panel: SidebarState::OPEN,
        actions: 0,
        rtl,
        disabled: disabled.get(),
        size: ControlSize::Medium,
        expanded: None,
        chevron: SidebarChevron::End,
        menu_open: false,
    });
    let press = on_press.unwrap_or_else(|| callback(|()| {}));
    let link = node()
        .name(label)
        .current_item(move || active.get().then_some(CurrentItem::Page));
    let link = pressable(link, Role::Link, press);
    let icon = icon.map(|icon| {
        themed(
            node().child(icon),
            |r: &SidebarTheme| r.menu_button_icon_recipe(),
            item,
        )
    });
    themed(link, |r: &SidebarTheme| r.sub_button_recipe(), item)
        .child(icon)
        .child(text(label).style(style().single_line()))
}

/// A horizontal rule in the sidebar's border color.
#[component]
pub fn sidebar_separator() -> impl Element {
    themed(
        node()
            .with_node(|root| root.role(Role::Separator))
            .orientation(Orientation::Horizontal),
        |r: &SidebarTheme| r.separator_recipe(),
        panel_state(),
    )
}

/// A text field for the sidebar: the standard input on the page color, named `label`.
///
/// `icon` stands inside the field, before its text.
#[component]
pub fn sidebar_input(
    value: Signal<String>,
    label: Option<Value<String>>,
    placeholder: Option<Value<String>>,
    icon: Option<View>,
) -> impl Element {
    let field = text_input(value);
    let field = match label {
        Some(label) => field.label(label),
        None => field,
    };
    let field = match placeholder {
        Some(placeholder) => field.placeholder(placeholder),
        None => field,
    };
    let field = if icon.is_some() {
        field.style(style().padding_left(ICON_ROOM))
    } else {
        field
    };
    let icon = icon.map(|icon| {
        themed(
            node().hit_testable(false).child(icon),
            |r: &SidebarTheme| r.input_icon_recipe(),
            panel_state(),
        )
    });
    let field = themed(field, |r: &SidebarTheme| r.input_recipe(), panel_state());
    node()
        .style(style().position(Position::Relative).width(pct(100)))
        .child((field, icon))
}

/// A placeholder for a menu row that is loading: a bar 50 % to 90 % wide that
/// depends on where it was written, after a square with `show_icon`.
#[component]
pub fn sidebar_menu_skeleton(
    #[prop(default = false)] show_icon: bool,
    #[caller] caller: Caller,
) -> impl Element {
    let at = caller.at();
    let width = 50.0 + ((at.line() * 7 + at.column()) % 41) as f64;
    let square = show_icon.then(|| skeleton().style(style().size(16, 16).flex_shrink(0)));
    themed(
        row((
            square,
            skeleton().style(style().height(16).flex_grow(1).max_width(pct(width))),
        )),
        |r: &SidebarTheme| r.skeleton_recipe(),
        panel_state(),
    )
}
