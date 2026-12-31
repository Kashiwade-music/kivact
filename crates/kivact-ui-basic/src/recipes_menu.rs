//! Role: Lyra recipes of the menus: dropdown, context menu and menu bar.
//!
//! The looks of dropdown-menu.tsx, context-menu.tsx and menubar.tsx. They
//! share one table; the state of each part says which of the three it is in.

use crate::color::{
    ACCENT_FOREGROUND, BORDER, DESTRUCTIVE, FOREGROUND, MUTED, MUTED_FOREGROUND, POPOVER_FOREGROUND,
};
use crate::recipe_parts::{
    ButtonLook, group_label_style, list_row, list_separator, lit_row, popover_surface,
    popup_motion, shadow_lg, shadow_md, trigger_style,
};
use kivact::custom::PartState;
use kivact::style::{Align, FlexDirection, Position, Style, Theme, ThemeMode, pct, style};
use kivact::ui::theme::{
    Look, MenuKind, MenuLayout, MenuLayouts, MenuPartState, MenuRowState, MenuSurfaceState,
    MenuTheme, MenuTriggerState, MenubarTheme,
};
use kivact::view::Placement;

/// menubar.tsx: `flex h-8 items-center gap-0.5 border p-1`.
fn menubar_root(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(2.0)
        .height(32.0)
        .padding(4.0)
        .border(1.0, BORDER)
        .border_radius(0.0)
}

/// menubar.tsx's trigger: `px-1.5 py-[calc(--spacing(0.8))] text-xs
/// font-medium`, `bg-muted` while hovered, focused or open.
fn menubar_trigger(s: &Look<MenuTriggerState>) -> Style {
    let lit = style().background(MUTED);
    let title = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .padding_x(6.0)
        .padding_y(3.2)
        .border_radius(0.0)
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .font_weight(500)
        .text_wrap(false)
        .color(FOREGROUND)
        .hover(lit.clone())
        .focus_visible(lit.clone().outline_none())
        .disabled(style().opacity(0.5));
    if s.open { title.merge(&lit) } else { title }
}

/// An outline button; a title in a menu bar.
fn menu_trigger(t: &Theme, s: &Look<MenuTriggerState>, _base: Style) -> Style {
    if s.kind == MenuKind::Menubar {
        return menubar_trigger(s);
    }
    trigger_style(t, ButtonLook::Outline, s.size, &s.input, Some(s.open))
}

/// `bg-popover text-popover-foreground ring-1 ring-foreground/10`, in a
/// column, with the motion of every popup.
fn level(side: Placement) -> Style {
    popup_motion(
        popover_surface().flex_direction(FlexDirection::Column),
        side,
    )
}

/// `min-w-32 shadow-md`; `min-w-36` in a context menu and a menu bar.
fn menu_surface(_: &Theme, s: &Look<MenuSurfaceState>, _base: Style) -> Style {
    shadow_md(level(s.side)).min_width(match s.kind {
        MenuKind::Dropdown => 128.0,
        MenuKind::Context | MenuKind::Menubar => 144.0,
    })
}

/// `min-w-[96px] shadow-lg`; `min-w-36` in a context menu and `min-w-32` in
/// a menu bar.
fn menu_sub_surface(_: &Theme, s: &Look<MenuSurfaceState>, _base: Style) -> Style {
    shadow_lg(level(s.side)).min_width(match s.kind {
        MenuKind::Dropdown => 96.0,
        MenuKind::Context => 144.0,
        MenuKind::Menubar => 128.0,
    })
}

/// Where each kind of menu opens, from the `align`, `alignOffset` and
/// `sideOffset` of dropdown-menu.tsx, context-menu.tsx and menubar.tsx.
fn menu_layouts() -> MenuLayouts {
    let submenu = Placement::End.offset(0.0).align_offset(-3.0);
    MenuLayouts {
        dropdown: MenuLayout {
            top: Placement::Below.offset(4.0),
            submenu,
            // `w-(--anchor-width)`.
            fits_anchor: true,
            leading_marks: false,
        },
        context: MenuLayout {
            top: Placement::End.offset(0.0).align_offset(4.0),
            submenu: Placement::End.offset(0.0).align_offset(4.0),
            fits_anchor: false,
            leading_marks: false,
        },
        menubar: MenuLayout {
            top: Placement::Below.offset(8.0).align_offset(-4.0),
            submenu,
            fits_anchor: false,
            leading_marks: true,
        },
    }
}

/// Whether the row is drawn lit: `data-highlighted` or `data-popup-open`.
fn is_lit(s: &Look<MenuRowState>) -> bool {
    s.item.is_expanded() || s.item.is_highlighted()
}

/// `gap-2 py-2 px-2 text-xs`, `bg-accent text-accent-foreground` while
/// pointed at, focused or open; `text-destructive` with `bg-destructive/10`
/// for a destructive item. A check or radio item keeps room for its mark
/// at the end (`pr-8`), or at the start in the menu bar (`pl-8`).
fn menu_item(t: &Theme, s: &Look<MenuRowState>, _base: Style) -> Style {
    let dark = t.mode() == ThemeMode::Dark;
    let (left, right) = match (s.item.check().is_some(), s.kind == MenuKind::Menubar) {
        (true, true) => (32.0, 8.0),
        (true, false) => (8.0, 32.0),
        (false, _) => (8.0, 8.0),
    };
    let lit_style = if s.item.destructive {
        style()
            .background(DESTRUCTIVE.with_alpha(if dark { 0.2 } else { 0.1 }))
            .color(DESTRUCTIVE)
    } else {
        lit_row()
    };
    let base = list_row(false)
        .padding_left(left)
        .padding_right(right)
        .color(if s.item.destructive {
            DESTRUCTIVE
        } else {
            POPOVER_FOREGROUND
        });
    if is_lit(s) {
        base.merge(&lit_style)
    } else {
        base
    }
}

fn menu_separator(_: &Theme, s: &Look<MenuPartState>, _base: Style) -> Style {
    let line = list_separator();
    if s.kind == MenuKind::Menubar {
        line.margin_y(4.0)
    } else {
        line
    }
}

/// A heading: `px-2 py-2 text-xs text-muted-foreground`, with the inset box
/// before its text.
fn menu_label(_: &Theme, _: &Look<MenuPartState>, _base: Style) -> Style {
    group_label_style()
        .flex_direction(FlexDirection::Row)
        .gap(8.0)
}

/// `ml-auto text-xs tracking-widest`, muted unless its row is lit.
fn menu_shortcut(_: &Theme, s: &Look<MenuRowState>, _base: Style) -> Style {
    let shortcut = crate::recipe_parts::menu_shortcut(is_lit(s));
    if s.item.destructive && is_lit(s) {
        shortcut.color(DESTRUCTIVE)
    } else {
        shortcut
    }
}

fn menu_description(_: &Theme, _: &Look<MenuRowState>, _base: Style) -> Style {
    style().color(MUTED_FOREGROUND)
}

/// The 16 px box of a check or radio item's `check`, at the row's end (at
/// its start in the menu bar), in the row's color.
fn menu_check(_: &Theme, s: &Look<MenuRowState>, _base: Style) -> Style {
    let at = style()
        .position(Position::Absolute)
        .top(pct(50.0) - 8.0)
        .size(16.0, 16.0)
        .color(mark_color(s));
    if s.kind == MenuKind::Menubar {
        at.left(6.0)
    } else {
        at.right(8.0)
    }
}

/// The submenu's 16 px `chevron-right`, in the row's color.
fn menu_submenu(_: &Theme, s: &Look<MenuRowState>, _base: Style) -> Style {
    style()
        .size(16.0, 16.0)
        .flex_shrink(0.0)
        .color(mark_color(s))
}

fn mark_color(s: &Look<MenuRowState>) -> kivact::style::Color {
    if is_lit(s) && !s.item.destructive {
        ACCENT_FOREGROUND
    } else {
        POPOVER_FOREGROUND
    }
}

/// `pl-7` (`pl-8` in the menu bar): the inset box, then the row's gap.
fn menu_inset(_: &Theme, s: &Look<MenuPartState>, _base: Style) -> Style {
    style()
        .width(if s.kind == MenuKind::Menubar {
            16.0
        } else {
            12.0
        })
        .flex_shrink(0.0)
}

/// Installs the recipes of the menus and the menu bar.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(MenubarTheme::default().root(menubar_root)).with(
        MenuTheme::default()
            .trigger(menu_trigger)
            .surface(menu_surface)
            .sub_surface(menu_sub_surface)
            .item(menu_item)
            .separator(menu_separator)
            .label(menu_label)
            .shortcut(menu_shortcut)
            .description(menu_description)
            .check(menu_check)
            .submenu(menu_submenu)
            .inset(menu_inset)
            .layout(menu_layouts()),
    )
}
