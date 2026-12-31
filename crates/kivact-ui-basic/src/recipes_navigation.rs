//! Role: Lyra recipes of the navigation parts: tabs (the default and the line
//! variant), breadcrumb, navigation menu, pagination and the sidebar's text field.
//!
//! The looks of tabs.tsx, breadcrumb.tsx, navigation-menu.tsx and
//! pagination.tsx. The line variant of the tabs is selected by the tabs'
//! [`TabsVariant`](crate::variants::TabsVariant).

use crate::color::{BACKGROUND, FOREGROUND, INPUT, MUTED, MUTED_FOREGROUND};
use crate::recipe_parts::{
    ButtonLook, part_button, popover_surface, shadow_md, theme_ring, wide_focus_ring,
};
use crate::variants::TabsVariant;
use kivact::geometry::Rect;
use kivact::interaction::{NavEntry, NavOpen, TabListState, TabState};
use kivact::motion::{Easing, Transition};
use kivact::style::{
    Align, Color, FlexDirection, Icon, Justify, Overflow, Position, Style, Theme, ThemeMode,
    TransitionProp, pct, style,
};
use kivact::ui::theme::{
    BreadcrumbItemState, BreadcrumbTheme, Look, NavigationActionState, NavigationLinkState,
    NavigationMenuTheme, NavigationPanelState, NavigationTriggerState, PaginationItemState,
    PaginationTheme, SidebarState, SidebarTheme, TabSpacing, TabsTheme,
};
use kivact::ui::{ControlSize, PageItem};
use kivact::view::{Orientation, OverlayAlign, Placement, ReadingDirection, use_direction};

/// Whether the tabs are the underlined ones of `variant="line"`.
fn is_line<S>(look: &Look<S>) -> bool {
    look.variant::<TabsVariant>() == Some(TabsVariant::Line)
}

/// The tab list: a `bg-muted` row of `h-8 p-[3px]`, or a column when
/// vertical. The line variant has no fill and `gap-1`.
fn tabs_list(_: &Theme, s: &Look<TabListState>, _base: Style) -> Style {
    let base = style()
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .align_self(Align::Start)
        .padding(3.0)
        .border_radius(0.0)
        .color(MUTED_FOREGROUND);
    let base = if is_line(s) {
        base.gap(4.0)
    } else {
        base.background(MUTED)
    };
    if s.orientation == Orientation::Vertical {
        // `group-data-vertical/tabs:h-fit flex-col`.
        base.flex_direction(FlexDirection::Column)
    } else {
        base.flex_direction(FlexDirection::Row).height(32.0)
    }
}

/// A tab: `px-1.5 text-xs font-medium`, on the background while selected, or
/// with a 2 px bar beside it in the line variant.
fn tab(t: &Theme, s: &Look<TabState>, _base: Style) -> Style {
    let dark = t.mode() == ThemeMode::Dark;
    let vertical = s.orientation == Orientation::Vertical;
    let rest = if dark {
        MUTED_FOREGROUND
    } else {
        FOREGROUND.with_alpha(0.6)
    };
    let base = style()
        .position(Position::Relative)
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(6.0)
        .padding_x(6.0)
        .border_radius(0.0)
        .border(1.0, Color::TRANSPARENT)
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .font_weight(500)
        .text_wrap(false)
        .color(if s.selected { FOREGROUND } else { rest })
        .hover(style().color(FOREGROUND))
        .disabled(style().opacity(0.5))
        // `focus-visible:ring-[3px] ring-ring/50 outline-1 outline-ring`.
        .focus_visible(wide_focus_ring());
    let base = if vertical {
        // `w-full justify-start py-[calc(--spacing(1.25))]`.
        base.width(pct(100.0))
            .justify_content(Justify::Start)
            .padding_y(5.0)
    } else {
        // `h-[calc(100%-1px)] flex-1 justify-center py-0.5`.
        base.flex_grow(1.0)
            .justify_content(Justify::Center)
            .height(pct(100.0) - 1.0)
            .padding_y(2.0)
    };
    if !s.selected {
        return base;
    }
    if !is_line(s) {
        return if dark {
            base.background(INPUT.with_alpha(0.3)).border_color(INPUT)
        } else {
            base.background(BACKGROUND)
        };
    }
    base.paint(move |d, size| {
        // `after:bottom-[-5px] h-0.5`, or `after:-right-1 w-0.5`, from the
        // inside of the 1 px border.
        let bar = if vertical {
            Rect::new(size.width + 1.0, 1.0, 2.0, size.height - 2.0)
        } else {
            Rect::new(1.0, size.height + 2.0, size.width - 2.0, 2.0)
        };
        d.fill_rect(bar, FOREGROUND);
    })
}

/// `flex-1 text-xs/relaxed outline-none`: a panel draws no focus ring; the
/// root's `gap-2` is the panel's margin before it.
fn tab_panel(_: &Theme, s: &Look<TabState>, _base: Style) -> Style {
    let base = style()
        .flex_grow(1.0)
        .min_width(0.0)
        .font_size(12.0)
        .line_height(1.625)
        .color(FOREGROUND)
        .focus_visible(style().outline_none());
    if s.orientation == Orientation::Vertical {
        base.flex_basis(0.0).padding_left(8.0)
    } else {
        base.padding_top(8.0)
    }
}

/// `text-xs`, muted; reversed in a right-to-left reading direction.
fn breadcrumb_root(_: &Theme, _: &Look<()>, _base: Style) -> Style {
    style()
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .color(MUTED_FOREGROUND)
}

/// The trail: a wrapping row of `gap-1.5`.
fn breadcrumb_list(_: &Theme, _: &Look<()>, _base: Style) -> Style {
    style()
        .flex_direction(if use_direction() == ReadingDirection::Rtl {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        })
        .flex_wrap(true)
        .align_items(Align::Center)
        .gap(6.0)
}

/// A crumb: plain text, muted unless it is the current page.
fn breadcrumb_item(_: &Theme, s: &Look<BreadcrumbItemState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .height(kivact::style::Length::Auto)
        .min_width(0.0)
        .padding(0.0)
        .gap(0.0)
        .border_radius(0.0)
        .border(0.0, Color::TRANSPARENT)
        .background(Color::TRANSPARENT)
        .font_size(12.0)
        .font_weight(400)
        .text_wrap(false)
        .color(if s.is_current() {
            FOREGROUND
        } else {
            MUTED_FOREGROUND
        })
        .hover(style().color(FOREGROUND).background(Color::TRANSPARENT))
}

/// `[&>svg]:size-3.5`: a chevron pointing at the next crumb.
fn breadcrumb_separator(_: &Theme, _: &Look<()>, _base: Style) -> Style {
    let mark = style().size(14.0, 14.0).flex_shrink(0.0);
    if use_direction() == ReadingDirection::Rtl {
        mark.rotate(180.0)
    } else {
        mark
    }
}

/// The row of the menu's triggers, centred.
fn navigation_root(_: &Theme, _: &Look<NavOpen>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .gap(0.0)
}

fn navigation_trigger(t: &Theme, s: &Look<NavigationTriggerState>, _base: Style) -> Style {
    navigation_entry(t, s.open || s.current)
}

fn navigation_action(t: &Theme, s: &Look<NavigationActionState>, _base: Style) -> Style {
    navigation_entry(t, s.current)
}

/// `h-9 px-2.5 py-1.5 text-xs font-medium`: `bg-muted` while hovered or
/// focused, `bg-muted/50` while its panel is open or it is the current page.
fn navigation_entry(t: &Theme, marked: bool) -> Style {
    let hot = style().background(MUTED);
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .flex_shrink(0.0)
        .height(36.0)
        .padding_x(10.0)
        .padding_y(6.0)
        .border(0.0, Color::TRANSPARENT)
        .border_radius(0.0)
        .font_size(12.0)
        .font_weight(500)
        .text_wrap(false)
        .color(FOREGROUND)
        .background(if marked {
            MUTED.with_alpha(0.5)
        } else {
            Color::TRANSPARENT
        })
        .hover(hot.clone())
        .focus(hot)
        .focus_visible(theme_ring(t))
        .disabled(style().opacity(0.5))
}

/// `size-3 top-px duration-300 rotate-180`: the chevron of a trigger.
fn navigation_chevron(_: &Theme, s: &Look<NavigationTriggerState>, _base: Style) -> Style {
    style()
        .size(12.0, 12.0)
        .flex_shrink(0.0)
        // `ml-1` in place of the 6 px gap of a button.
        .margin_left(-2.0)
        .translate(0.0, 1.0)
        .rotate(if s.open { 180.0 } else { 0.0 })
        .transition(
            TransitionProp::All,
            Transition::tween(300.0, Easing::CubicBezier(0.4, 0.0, 0.2, 1.0)),
        )
}

/// `top-full h-1.5` with a `bg-border` tip, which fades in and out.
fn navigation_indicator(_: &Theme, _: &Look<NavigationTriggerState>, base: Style) -> Style {
    let away = style().opacity(0.0);
    base.enter(away.clone())
        .exit(away)
        .transition(TransitionProp::All, navigation_motion())
}

/// `duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)]`.
fn navigation_motion() -> Transition {
    Transition::tween(350.0, Easing::CubicBezier(0.22, 1.0, 0.36, 1.0))
}

/// `bg-popover ring-1 ring-foreground/10 shadow`, which grows from 90 % over
/// the closed menu and only fades in the place of another panel.
fn navigation_panel(_: &Theme, s: &Look<NavigationPanelState>, _base: Style) -> Style {
    let away = style().opacity(0.0);
    let away = match s.entry {
        NavEntry::Opened => away.scale(0.9),
        NavEntry::Forward | NavEntry::Backward => away,
    };
    shadow_md(popover_surface())
        .flex_direction(FlexDirection::Column)
        .overflow(Overflow::Hidden)
        .enter(away.clone())
        .exit(away)
        .transition(TransitionProp::All, navigation_motion())
}

/// `p-1`: the content of a panel. In the place of another panel it slides in
/// by half its width, from the side of its entry.
fn navigation_content(_: &Theme, s: &Look<NavigationPanelState>, _base: Style) -> Style {
    let base = style()
        .flex_direction(FlexDirection::Column)
        .padding(4.0)
        .transition(TransitionProp::All, navigation_motion());
    let from = match s.entry {
        NavEntry::Opened => return base,
        NavEntry::Forward => 50.0,
        NavEntry::Backward => -50.0,
    };
    base.enter(style().opacity(0.0).translate_x(pct(from)))
}

/// `flex gap-2 p-2 text-xs`: a link of a panel, `bg-muted/50` for the current page.
fn navigation_link(t: &Theme, s: &Look<NavigationLinkState>, _base: Style) -> Style {
    let hot = style().background(MUTED);
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(if s.has_description {
            Align::Start
        } else {
            Align::Center
        })
        .gap(8.0)
        .padding(8.0)
        .border_radius(0.0)
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .color(FOREGROUND)
        .background(if s.current {
            MUTED.with_alpha(0.5)
        } else {
            Color::TRANSPARENT
        })
        .hover(hot.clone())
        .focus(hot)
        .focus_visible(theme_ring(t))
}

/// `font-medium leading-none` over a description, 4 px apart.
fn navigation_link_title(_: &Theme, s: &Look<NavigationLinkState>, _base: Style) -> Style {
    if s.has_description {
        style().font_weight(500).line_height(1.0)
    } else {
        style()
    }
}

/// `line-clamp-2 text-muted-foreground`.
fn navigation_link_description(_: &Theme, _: &Look<NavigationLinkState>, _base: Style) -> Style {
    style()
        .margin_top(4.0)
        .line_clamp(2)
        .color(MUTED_FOREGROUND)
}

/// `size-4`.
fn navigation_link_icon(_: &Theme, _: &Look<NavigationLinkState>, _base: Style) -> Style {
    style().size(16.0, 16.0).flex_shrink(0.0)
}

/// The row of the pages, centred and reversed in a right-to-left reading direction.
fn pagination_root(_: &Theme, _: &Look<()>, _base: Style) -> Style {
    style()
        .flex_direction(if use_direction() == ReadingDirection::Rtl {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        })
        .width(pct(100.0))
        .justify_content(Justify::Center)
        .align_items(Align::Center)
        .gap(2.0)
}

/// A page cell: an outline button when it is the current page, else a ghost
/// one; a square around a number (`size="icon"`).
fn pagination_item(t: &Theme, s: &Look<PaginationItemState>, _base: Style) -> Style {
    let look = if s.current {
        ButtonLook::Outline
    } else {
        ButtonLook::Ghost
    };
    let base = part_button(t, look, ControlSize::Medium)
        .min_width(32.0)
        .color(FOREGROUND);
    match s.item {
        PageItem::Page(_) => base.padding_x(0.0),
        PageItem::Previous => base.padding_left(6.0),
        PageItem::Next => base.padding_right(6.0),
        _ => base,
    }
}

/// `size-4`.
fn pagination_arrow(_: &Theme, _: &Look<PaginationItemState>, _base: Style) -> Style {
    style().size(16.0, 16.0).flex_shrink(0.0)
}

/// The ellipsis of a page run: a 32 px box with its mark centred.
fn pagination_ellipsis(_: &Theme, _: &Look<()>, _base: Style) -> Style {
    style()
        .size(32.0, 32.0)
        .flex_shrink(0.0)
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
}

/// `h-8 w-full bg-background dark:bg-input/30`: the text field of a sidebar.
/// The sidebar's other parts are the core's look with the kit's variables.
fn sidebar_input(t: &Theme, _: &Look<SidebarState>, _base: Style) -> Style {
    let fill = if t.mode() == ThemeMode::Dark {
        INPUT.with_alpha(0.3)
    } else {
        BACKGROUND
    };
    style()
        .width(pct(100.0))
        .min_width(0)
        .height(32.0)
        .background(fill)
}

/// Installs the navigation parts of the kit.
pub(crate) fn install(theme: Theme) -> Theme {
    theme
        .with(SidebarTheme::default().input(sidebar_input))
        .with(
            TabsTheme::default()
                .list(tabs_list)
                .tab(tab)
                .panel(tab_panel)
                .spacing(TabSpacing {
                    gap: 4.0,
                    inset: 3.0,
                }),
        )
        .with(
            BreadcrumbTheme::default()
                .root(breadcrumb_root)
                .list(breadcrumb_list)
                .item(breadcrumb_item)
                .separator(breadcrumb_separator)
                .separator_icon(Some(Icon::named("chevron-right"))),
        )
        .with(
            NavigationMenuTheme::default()
                .root(navigation_root)
                .trigger(navigation_trigger)
                .chevron(navigation_chevron)
                .indicator(navigation_indicator)
                .action(navigation_action)
                .panel(navigation_panel)
                .content(navigation_content)
                .link(navigation_link)
                .link_title(navigation_link_title)
                .link_description(navigation_link_description)
                .link_icon(navigation_link_icon)
                .placement(Placement::Below.align(OverlayAlign::Start).offset(8.0)),
        )
        .with(
            PaginationTheme::default()
                .root(pagination_root)
                .item(pagination_item)
                .arrow(pagination_arrow)
                .ellipsis(pagination_ellipsis),
        )
}
