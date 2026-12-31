//! Role: The sidebar's recipe states and recipe table.

pub use super::state::{
    SidebarActionState, SidebarFrameState, SidebarGroupLabelState, SidebarGroupState,
    SidebarItemState, SidebarMenuButtonState, SidebarPlace, SidebarState,
};
use super::{recipes, recipes_menu};
use crate::layer::with_base_recipe_style;
use crate::recipe::{Recipe, recipe_table};
use kivact_core::state::Value;
use kivact_core::view::{Element, Variants};

recipe_table! {
    /// The recipes of the sidebar components.
    SidebarTheme {
        /// The provider: the header over the sidebar and the page.
        root(root_recipe): SidebarFrameState = recipes::provider,
        /// The room a sidebar takes beside the page.
        sidebar(sidebar_recipe): SidebarFrameState = recipes::sidebar,
        /// The box that slides in that room, with the edge towards the page.
        container(container_recipe): SidebarFrameState = recipes::container,
        /// The surface of the panel, inside its frame.
        panel(panel_recipe): SidebarState = recipes::panel,
        /// The sheet that holds the panel in a narrow window.
        sheet(sheet_recipe): SidebarState = recipes::sheet,
        /// The top section of the panel.
        header(header_recipe): SidebarState = recipes::header,
        /// The scrolling middle section of the panel.
        content(content_recipe): SidebarState = recipes::content,
        /// The bottom section of the panel.
        footer(footer_recipe): SidebarState = recipes::section,
        /// The strip on the inner edge that toggles the sidebar.
        rail(rail_recipe): SidebarState = recipes::rail,
        /// The line the strip shows while it is hovered.
        rail_line(rail_line_recipe): SidebarState = recipes::rail_line,
        /// The page beside the sidebar.
        inset(inset_recipe): SidebarState = recipes::inset,
        /// The button that toggles the sidebar.
        trigger(trigger_recipe): SidebarState = recipes::trigger,
        /// The strip on the inner edge that drags a resizable sidebar's width.
        resize_handle(resize_handle_recipe): SidebarState = recipes::resize_handle,
        /// A labelled group of the sidebar.
        group(group_recipe): SidebarState = recipes::group,
        /// The label row of a group; a button when the group can close.
        group_label(group_label_recipe): SidebarGroupLabelState = recipes::group_label,
        /// The chevron at the end of the label row of a group that can close.
        group_chevron(group_chevron_recipe): SidebarGroupState = recipes::group_chevron,
        /// The line under a group's label.
        group_description(group_description_recipe): SidebarState = recipes::group_description,
        /// The place of the action in a group's label row.
        group_action(group_action_recipe): SidebarState = recipes::group_action,
        /// The body of a group.
        group_content(group_content_recipe): SidebarState = recipes::group_content,
        /// A menu: a list of rows.
        menu(menu_recipe): SidebarState = recipes_menu::menu,
        /// A horizontal rule.
        separator(separator_recipe): SidebarState = recipes::separator,
        /// A text field in the sidebar.
        input(input_recipe): SidebarState = recipes::input,
        /// The icon inside a text field, before its text.
        input_icon(input_icon_recipe): SidebarState = recipes::input_icon,
        /// A loading placeholder row.
        skeleton(skeleton_recipe): SidebarState = recipes::skeleton,
        /// A small icon button in a group's label row or at the end of a menu row.
        action(action_recipe): SidebarActionState = recipes_menu::action,
        /// The box of a menu row, its action and its sub list.
        menu_item(menu_item_recipe): SidebarItemState = recipes_menu::menu_item,
        /// The button of a menu row.
        menu_button(menu_button_recipe): SidebarMenuButtonState = recipes_menu::menu_button,
        /// The icon of a menu row.
        menu_button_icon(menu_button_icon_recipe): SidebarItemState = crate::look_common::part,
        /// The label of a menu row, with its description under it.
        menu_button_label(menu_button_label_recipe): SidebarItemState = recipes_menu::menu_button_label,
        /// The label's text while the row has a description.
        menu_button_title(menu_button_title_recipe): SidebarItemState = recipes_menu::menu_button_title,
        /// The second line of a menu row.
        menu_button_description(menu_button_description_recipe): SidebarItemState = recipes_menu::menu_button_description,
        /// The view at the end of a menu row, before its badge.
        menu_button_end(menu_button_end_recipe): SidebarItemState = recipes_menu::menu_button_end,
        /// The chevron of a menu row with a sub list: turned down while the list is open.
        menu_button_chevron(menu_button_chevron_recipe): SidebarItemState = recipes_menu::menu_button_chevron,
        /// The count at the end of a menu row.
        menu_badge(menu_badge_recipe): SidebarItemState = recipes_menu::menu_badge,
        /// The place of the action at the end of a menu row.
        menu_action(menu_action_recipe): SidebarItemState = recipes_menu::menu_action,
        /// The place of a chevron that is a button of its own.
        menu_toggle(menu_toggle_recipe): SidebarItemState = recipes_menu::menu_toggle,
        /// The sub list under a menu row.
        menu_sub(menu_sub_recipe): SidebarItemState = recipes_menu::menu_sub,
        /// A link in a sub list.
        sub_button(sub_button_recipe): SidebarItemState = recipes_menu::sub_button,
    }
}

/// The part `node` with the recipe `pick` chooses, for `state`, under the caller's styles.
pub(super) fn themed<N: Element, S: Clone + PartialEq + 'static>(
    node: N,
    pick: fn(&SidebarTheme) -> &Recipe<S>,
    state: Value<S>,
) -> N {
    themed_with(node, pick, state, &Variants::default())
}

/// [`themed`] with the variants the caller gave the component.
pub(super) fn themed_with<N: Element, S: Clone + PartialEq + 'static>(
    node: N,
    pick: fn(&SidebarTheme) -> &Recipe<S>,
    state: Value<S>,
    variants: &Variants,
) -> N {
    with_base_recipe_style(node, pick, variants, move || state.get())
}
