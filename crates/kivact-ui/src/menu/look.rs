//! Role: The menu recipe state, recipe table and default looks.
use crate::look_common::{description, mark, trigger};
use crate::theme::Look;

use crate::control_size::ControlSize;
use crate::recipe::recipe_table;
use kivact_core::custom::PartState;
use kivact_core::style::{Align, FlexDirection, Style, Theme, style};
use kivact_core::view::{Placement, SurfacePlacement};
use kivact_interaction::MenuItemState;

/// A menu's own trigger, drawn like a select's; a menu bar's is a plain title.
pub(crate) fn menu_trigger(t: &Theme, state: &Look<MenuTriggerState>) -> Style {
    if state.kind != MenuKind::Menubar {
        return trigger(t).height(crate::look_common::height(t, state.size));
    }
    let lit = style().background(kivact_core::style::color::HOVER);
    let title = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .padding_x(t.get(&kivact_core::style::space::SM_VAR))
        .padding_y(t.get(&kivact_core::style::space::XS_VAR))
        .border_radius(t.get(&kivact_core::style::radius::SM_VAR))
        .hover(lit.clone())
        .focus_visible(lit.clone());
    if state.open { title.merge(&lit) } else { title }
}

pub(crate) fn menu_item(t: &Theme, state: &Look<MenuRowState>) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(8)
        .height(t.get(&kivact_core::style::control::HEIGHT_VAR))
        .padding_x(t.get(&kivact_core::style::space::MD_VAR))
        .focus(style().background(kivact_core::style::color::HOVER));
    if state.item.destructive {
        s.color(kivact_core::style::color::DANGER)
    } else {
        s
    }
}

pub(crate) fn separator(_: &Theme, _: &Look<MenuPartState>) -> Style {
    style()
        .height(1)
        .margin_y(4)
        .background(kivact_core::style::color::BORDER)
}

/// The floating surface of a menu and of its submenus.
pub(crate) fn menu_surface(t: &Theme, _: &Look<MenuSurfaceState>) -> Style {
    crate::look_common::surface_style(t)
}

/// A heading: muted small text the keys skip.
pub(crate) fn menu_label(t: &Theme, _: &Look<MenuPartState>) -> Style {
    style()
        .padding_x(t.get(&kivact_core::style::space::MD_VAR))
        .padding_y(t.get(&kivact_core::style::space::XS_VAR))
        .font_size(t.get(&kivact_core::style::font::SIZE_SMALL_VAR))
        .font_weight(t.get(&kivact_core::style::font::WEIGHT_STRONG_VAR))
        .color(kivact_core::style::color::TEXT_MUTED)
}

pub(crate) fn shortcut(_: &Theme, _: &Look<MenuRowState>) -> Style {
    style()
        .flex_grow(1)
        .color(kivact_core::style::color::TEXT_MUTED)
}

pub(crate) fn menu_description(t: &Theme, _: &Look<MenuRowState>) -> Style {
    description(t)
}

/// The check or radio mark's box: 16 px wide even while empty, so labels
/// line up.
pub(crate) fn menu_check(_: &Theme, _: &Look<MenuRowState>) -> Style {
    mark().width(16)
}

pub(crate) fn menu_submenu(_: &Theme, _: &Look<MenuRowState>) -> Style {
    mark()
}

/// The room of an inset row: as wide as the check box.
pub(crate) fn menu_inset(_: &Theme, _: &Look<MenuPartState>) -> Style {
    style().width(16).flex_shrink(0)
}

/// What a menu belongs to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuKind {
    /// A menu under its trigger.
    #[default]
    Dropdown,
    /// A menu opened by a right click.
    Context,
    /// One of the menus of a [`menubar`](crate::menubar).
    Menubar,
}

/// The state of a menu's own trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuTriggerState {
    pub input: PartState,
    pub open: bool,
    /// What the menu belongs to.
    pub kind: MenuKind,
    /// The size of a [`MenuKind::Dropdown`]'s button.
    pub size: ControlSize,
}

/// The state of the surface of a menu or a submenu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuSurfaceState {
    pub input: PartState,
    pub open: bool,
    /// What the menu belongs to.
    pub kind: MenuKind,
    /// The side of its anchor it was asked to open on.
    pub side: Placement,
}

/// The state of an item row and of what it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuRowState {
    pub item: MenuItemState,
    /// What the menu belongs to.
    pub kind: MenuKind,
}

/// The state of a heading, a separator and an inset box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuPartState {
    pub input: PartState,
    /// What the menu belongs to.
    pub kind: MenuKind,
}

/// Where the menus of one kind open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuLayout {
    /// The top level, at its trigger or at the pointer.
    pub top: SurfacePlacement,
    /// A submenu, at its item.
    pub submenu: SurfacePlacement,
    /// Whether the top level is at least as wide as its trigger.
    pub fits_anchor: bool,
    /// Whether the mark of a check or radio item stands before its label.
    /// Such a row is as far in as an inset row, so `inset` adds nothing to it.
    pub leading_marks: bool,
}

/// The [`MenuLayout`] of each [`MenuKind`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuLayouts {
    /// A menu under its trigger.
    pub dropdown: MenuLayout,
    /// A context menu.
    pub context: MenuLayout,
    /// A menu bar's menu.
    pub menubar: MenuLayout,
}

impl MenuLayouts {
    /// The layout of the menus of this kind.
    pub fn of(&self, kind: MenuKind) -> MenuLayout {
        match kind {
            MenuKind::Dropdown => self.dropdown,
            MenuKind::Context => self.context,
            MenuKind::Menubar => self.menubar,
        }
    }
}

impl Default for MenuLayouts {
    fn default() -> Self {
        let layout = |offset: f64| MenuLayout {
            top: Placement::Below.offset(offset),
            submenu: Placement::End.into(),
            fits_anchor: false,
            leading_marks: true,
        };
        Self {
            dropdown: layout(4.0),
            context: layout(0.0),
            menubar: layout(4.0),
        }
    }
}

recipe_table! {
    /// The recipes of a [`menu`](super::menu). The state of each says what the
    /// menu belongs to, and that of a surface the side it opens on.
    MenuTheme {
        /// The menu's own trigger: its button (without `Menu::attach`), or its
        /// title in a menu bar.
        trigger(trigger_recipe): MenuTriggerState = menu_trigger,
        /// The top level's floating surface.
        surface(surface_recipe): MenuSurfaceState = menu_surface,
        /// A submenu's floating surface (by default the top level's look).
        sub_surface(sub_surface_recipe): MenuSurfaceState = menu_surface,
        /// An item row: its marks, icon, label, shortcut and chevron.
        item(item_recipe): MenuRowState = menu_item,
        separator(separator_recipe): MenuPartState = separator,
        /// A heading: a [`MenuEntry::label`](kivact_interaction::MenuEntry::label)
        /// or the label of a group.
        label(label_recipe): MenuPartState = menu_label,
        shortcut(shortcut_recipe): MenuRowState = shortcut,
        /// The secondary line of an item with a description.
        description(description_recipe): MenuRowState = menu_description,
        /// The leading box of a check or radio item, holding the theme's
        /// `check` or `menu-radio` icon while it is checked.
        check(check_recipe): MenuRowState = menu_check,
        /// The trailing box of a submenu item, holding the theme's
        /// `chevron-right` icon.
        submenu(submenu_recipe): MenuRowState = menu_submenu,
        /// The empty box before the content of an
        /// [`inset`](kivact_interaction::MenuEntry::inset) item or heading:
        /// by default the width of the check box, so it lines up with the
        /// check and radio items.
        inset(inset_recipe): MenuPartState = menu_inset,
    }
    settings {
        /// Where the menus of each kind open; see [`MenuLayouts`].
        layout(layout_value): MenuLayouts = MenuLayouts::default(),
    }
}
