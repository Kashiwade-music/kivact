//! Role: A row of a sidebar's menu: its button, action, badge and sub list.

use super::action::{OnHoverCx, SidebarPopup, Trigger, sidebar_action};
use super::look::{SidebarItemState, SidebarTheme, themed, themed_with};
use super::pressable::pressable;
use super::state::{
    SidebarChevron, SidebarCollapsible, SidebarMenuButtonState, panel_state, text_share,
};
use crate::control_size::{ControlSize, default_control_size};
use crate::tooltip;
use kivact_core::custom::Caller;
use kivact_core::i18n::message_with;
use kivact_core::state::{Callback, IntoValue, Signal, Value, callback, memo, provide};
use kivact_core::style::style;
use kivact_core::view::{
    CurrentItem, Element, IntoView, Node, Placement, ReadingDirection, Role, View, icon, node,
    text, use_direction,
};
use kivact_macros::component;

/// A row of a [`sidebar_menu`](super::sidebar_menu): a button named `label`.
///
/// The row, start to end: `icon`, the label over an optional `description`,
/// `end`, and a `badge`. `content` draws the row's text its own way; `label`
/// stays its name. `active` marks the current page. `action` is a
/// [`sidebar_action`](super::sidebar_action) beside the button; with
/// `action_on_hover` it shows while the row is hovered or focused.
///
/// `menu` makes the row open a menu. `sub` is a list under the row, always
/// shown unless `open` says when: the row then has a chevron, at the
/// place [`SidebarChevron`] names, that turns it on and off. An `end` view
/// takes the place of a chevron at the end.
///
/// `size` is the height of the row (32 px by default, 28 for a small one and
/// 48 for a large one, with two lines or an avatar) and
/// `.variant(SidebarMenuButtonVariant::Outline)` draws a line around it. In a
/// column of icons the icon alone shows, and the label is its tooltip.
#[component]
pub fn sidebar_menu_button(
    label: Value<String>,
    icon: Option<View>,
    description: Option<Value<String>>,
    content: Option<View>,
    end: Option<View>,
    badge: Option<Value<String>>,
    #[prop(default = false)] active: Value<bool>,
    size: Option<Value<ControlSize>>,
    on_press: Option<Callback<()>>,
    menu: Option<SidebarPopup>,
    action: Option<View>,
    #[prop(default = false)] action_on_hover: Value<bool>,
    sub: Option<View>,
    open: Option<Signal<bool>>,
    #[prop(default = SidebarChevron::End)] chevron: SidebarChevron,
    #[caller] caller: Caller,
) -> impl Element {
    let rtl = use_direction() == ReadingDirection::Rtl;
    let panel = panel_state();
    // The caller's `.disabled(..)` reaches the button, not only the list item around it.
    let disabled = caller.disabled().unwrap_or_else(|| false.into_value());
    let size = size.unwrap_or_else(default_control_size);
    let toggle_button = open.filter(|_| chevron.is_button());
    let actions = usize::from(action.is_some())
        + usize::from(toggle_button.is_some() && chevron == SidebarChevron::Action);
    let menu_open = menu.as_ref().map(SidebarPopup::is_open);
    let item = memo(move || SidebarItemState {
        active: active.get(),
        panel: panel.get(),
        actions,
        rtl,
        disabled: disabled.get(),
        size: size.get(),
        expanded: open.map(|open| open.get()),
        chevron,
        menu_open: menu_open.is_some_and(|open| open.get()),
    });
    let chevron_at = |place| open.filter(|_| chevron == place).map(|_| row_chevron(item));
    let end = match end {
        Some(end) => Some(row_end(end, item).into_view()),
        None => chevron_at(SidebarChevron::End).map(IntoView::into_view),
    };
    let text_share = text_share();
    let button = row_button(label, item, on_press, open.filter(|_| !chevron.is_button()))
        .child(chevron_at(SidebarChevron::Start))
        .child(icon.map(|icon| row_icon(icon, item)))
        .child(row_label(label, description, content, item, text_share))
        .child(end)
        .child(badge.map(|badge| row_badge(badge, item)));
    let button = themed_with(
        button,
        |r: &SidebarTheme| r.menu_button_recipe(),
        memo(move || SidebarMenuButtonState {
            item: item.get(),
            text_share: text_share.get(),
        }),
        &caller.variants(),
    );
    let button = with_popups(button, label, item, menu);
    let toggle = toggle_button.map(|open| row_toggle(label, open, item));
    let action = action.map(|action| row_action(action, action_on_hover, item));
    let sub = sub.map(|sub| row_sub(sub, item));
    themed(node(), |r: &SidebarTheme| r.menu_item_recipe(), item)
        .with_node(|root| root.role(Role::ListItem))
        .child(button)
        .child(toggle)
        .child(action)
        .child(sub)
}

/// The row's button: a press runs `on_press` and flips `opens`.
fn row_button(
    label: Value<String>,
    item: Value<SidebarItemState>,
    on_press: Option<Callback<()>>,
    opens: Option<Signal<bool>>,
) -> Node {
    let press = callback(move |()| {
        if let Some(on_press) = on_press {
            on_press.call(());
        }
        if let Some(open) = opens {
            open.set(!open.get_untracked());
        }
    });
    let root = node()
        .name(label)
        .current_item(move || item.with(|item| item.active).then_some(CurrentItem::Page))
        .disabled(move || item.with(|item| item.disabled));
    let root = match opens {
        Some(open) => root.expanded(open),
        None => root,
    };
    pressable(root, Role::Button, press)
}

/// The button with the menu it opens, and with its label as a tooltip while
/// only its icon shows.
fn with_popups(
    button: Node,
    label: Value<String>,
    item: Value<SidebarItemState>,
    menu: Option<SidebarPopup>,
) -> View {
    let narrows = item.with_untracked(|item| item.panel.collapsible == SidebarCollapsible::Icon);
    if !narrows {
        return match menu {
            Some(menu) => menu.attach(Trigger::Plain(button)),
            None => button.into_view(),
        };
    }
    let hinted = tooltip(label, button)
        .placement(Placement::End)
        .enabled(move || item.with(|item| item.is_icon_only()));
    match menu {
        Some(menu) => menu.attach(Trigger::Hinted(hinted)),
        None => hinted.into_view(),
    }
}

fn row_icon(icon: View, item: Value<SidebarItemState>) -> Node {
    themed(
        node().child(icon),
        |r: &SidebarTheme| r.menu_button_icon_recipe(),
        item,
    )
}

/// The text of a row: `content`, or the label over its description.
fn row_label(
    label: Value<String>,
    description: Option<Value<String>>,
    content: Option<View>,
    item: Value<SidebarItemState>,
    text_share: Value<f64>,
) -> Node {
    let line = |line| text(line).style(style().single_line());
    let lines = match (content, description) {
        (Some(content), _) => content,
        (None, None) => line(label).into_view(),
        (None, Some(description)) => (
            themed(
                line(label),
                |r: &SidebarTheme| r.menu_button_title_recipe(),
                item,
            ),
            themed(
                line(description),
                |r: &SidebarTheme| r.menu_button_description_recipe(),
                item,
            ),
        )
            .into_view(),
    };
    themed(
        node().hidden(move || text_share.get() == 0.0).child(lines),
        |r: &SidebarTheme| r.menu_button_label_recipe(),
        item,
    )
}

/// The view at the end of a row, before its badge.
fn row_end(end: View, item: Value<SidebarItemState>) -> Node {
    themed(
        node()
            .hidden(move || item.with(|item| item.is_icon_only()))
            .child(end),
        |r: &SidebarTheme| r.menu_button_end_recipe(),
        item,
    )
}

/// The chevron of a row with a sub list.
fn row_chevron(item: Value<SidebarItemState>) -> Node {
    themed(
        node()
            .hidden(move || item.with(|item| item.is_icon_only()))
            .child(icon("chevron-right")),
        |r: &SidebarTheme| r.menu_button_chevron_recipe(),
        item,
    )
}

/// The chevron of the row `label` that is a button of its own.
fn row_toggle(label: Value<String>, open: Signal<bool>, item: Value<SidebarItemState>) -> Node {
    let over_icon = item.with_untracked(|item| item.chevron) == SidebarChevron::Icon;
    let name = message_with("sidebar.toggle_sub", "Toggle {label}", move || {
        [("label", label.get())]
    });
    let toggle = provide(OnHoverCx(over_icon.into_value()), move || {
        sidebar_action(name)
            .icon(row_chevron(item))
            .expanded(open)
            .on_press(move || open.set(!open.get_untracked()))
    });
    themed(
        node()
            .hidden(move || item.with(|item| item.is_icon_only()))
            .child(toggle),
        |r: &SidebarTheme| r.menu_toggle_recipe(),
        item,
    )
}

/// The count at the end of a row.
fn row_badge(badge: Value<String>, item: Value<SidebarItemState>) -> Node {
    themed(
        node()
            .hidden(move || item.with(|item| item.is_icon_only()))
            .child(text(badge)),
        |r: &SidebarTheme| r.menu_badge_recipe(),
        item,
    )
}

/// The action at the end of a row.
fn row_action(action: View, on_hover: Value<bool>, item: Value<SidebarItemState>) -> Node {
    themed(
        node()
            .hidden(move || item.with(|item| item.is_icon_only()))
            .child(provide(OnHoverCx(on_hover), move || action)),
        |r: &SidebarTheme| r.menu_action_recipe(),
        item,
    )
}

/// The sub list under a row: out of the way in a column of icons and while the row is shut.
fn row_sub(sub: View, item: Value<SidebarItemState>) -> Node {
    themed(
        node()
            .with_node(|root| root.role(Role::List))
            .hidden(move || item.with(|item| item.is_icon_only() || item.expanded == Some(false)))
            .child(sub),
        |r: &SidebarTheme| r.menu_sub_recipe(),
        item,
    )
}
