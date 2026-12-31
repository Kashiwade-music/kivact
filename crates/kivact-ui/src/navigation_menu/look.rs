//! Role: The navigation menu recipe state, recipe table and default looks.

use crate::recipe::Look;
use crate::recipe::recipe_table;
use kivact_core::draw::Path;
use kivact_core::geometry::Point;
use kivact_core::style::{Align, FlexDirection, Overflow, Position, Style, Theme, pct, style};
use kivact_core::style::{Length, ThemeVar};
use kivact_core::view::{OverlayAlign, Placement, SurfacePlacement};
use kivact_interaction::NavEntry;

/// The gap between the items of a navigation menu, in logical px.
pub static GAP_VAR: ThemeVar<f64> = ThemeVar::new("navigation_menu.gap", 8.0);
/// [`GAP_VAR`] as a length for a style.
pub const GAP: Length = Length::var(&GAP_VAR);

/// The padding of a navigation menu, in logical px.
pub static PADDING_VAR: ThemeVar<f64> = ThemeVar::new("navigation_menu.padding", 4.0);
/// [`PADDING_VAR`] as a length for a style.
pub const PADDING: Length = Length::var(&PADDING_VAR);

/// The padding of a navigation menu's panel, in logical px.
pub static PANEL_PADDING_VAR: ThemeVar<f64> = ThemeVar::new("navigation_menu.panel_padding", 8.0);
/// [`PANEL_PADDING_VAR`] as a length for a style.
pub const PANEL_PADDING: Length = Length::var(&PANEL_PADDING_VAR);

pub(crate) fn navigation_root(t: &Theme, _: &Look<kivact_interaction::NavOpen>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .gap(GAP)
        .padding(PADDING)
        .font_size(t.get(&kivact_core::style::font::SIZE_VAR))
        .color(kivact_core::style::color::TEXT)
}

pub(crate) fn panel(_: &Theme, _: &Look<NavigationPanelState>) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .overflow(Overflow::Hidden)
        .background(kivact_core::style::color::SURFACE)
        .border(1, kivact_core::style::color::BORDER)
}

pub(crate) fn content(_: &Theme, _: &Look<NavigationPanelState>) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .padding(PANEL_PADDING)
}

pub(crate) fn chevron(_: &Theme, s: &Look<NavigationTriggerState>) -> Style {
    style()
        .size(12, 12)
        .rotate(if s.open { 180.0 } else { 0.0 })
}

/// A triangle of 12 by 6 px under the middle of the trigger.
pub(crate) fn indicator(_: &Theme, _: &Look<NavigationTriggerState>) -> Style {
    style()
        .position(Position::Absolute)
        .left(0)
        .right(0)
        .top(pct(100))
        .height(6)
        .paint(|d, size| {
            let middle = size.width / 2.0;
            let mark = Path::new()
                .move_to(Point::new(middle - size.height, size.height))
                .line_to(Point::new(middle, 0.0))
                .line_to(Point::new(middle + size.height, size.height))
                .close();
            d.fill_path(&mark, kivact_core::style::color::BORDER);
        })
}

pub(crate) fn action(_: &Theme, s: &Look<NavigationActionState>) -> Style {
    style()
        .background(if s.current {
            kivact_core::style::color::HOVER
        } else {
            kivact_core::style::Color::TRANSPARENT
        })
        .color(kivact_core::style::color::TEXT)
        .border(0, kivact_core::style::Color::TRANSPARENT)
}

pub(crate) fn link(t: &Theme, s: &Look<NavigationLinkState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(if s.has_description {
            Align::Start
        } else {
            Align::Center
        })
        .gap(t.get(&kivact_core::style::space::SM_VAR))
        .padding(t.get(&kivact_core::style::space::SM_VAR))
        .color(kivact_core::style::color::TEXT)
        .background(if s.current {
            kivact_core::style::color::HOVER
        } else {
            kivact_core::style::Color::TRANSPARENT
        })
        .hover(style().background(kivact_core::style::color::HOVER))
        .focus_visible(style().outline(t.focus_ring(), kivact_core::style::color::FOCUS))
}

pub(crate) fn link_title(_: &Theme, _: &Look<NavigationLinkState>) -> Style {
    style().font_weight(600)
}

pub(crate) fn link_description(t: &Theme, _: &Look<NavigationLinkState>) -> Style {
    style()
        .font_size(t.get(&kivact_core::style::font::SIZE_SMALL_VAR))
        .color(kivact_core::style::color::TEXT_MUTED)
}

pub(crate) fn link_icon(_: &Theme, _: &Look<NavigationLinkState>) -> Style {
    style().flex_shrink(0)
}

/// What the recipes of a link in a panel read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavigationLinkState {
    /// The actual input of the link.
    pub input: kivact_core::custom::PartState,
    /// Whether it has a description under its title.
    pub has_description: bool,
    /// Whether it leads to the page the user is on.
    pub current: bool,
}

/// What the recipe of an entry without a panel reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavigationActionState {
    /// Whether it leads to the page the user is on.
    pub current: bool,
}

/// What the recipes of an open panel read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavigationPanelState {
    /// How the panel came: over a closed menu, or in the place of the panel
    /// of another entry, from whose side its content can slide in.
    pub entry: NavEntry,
}

/// What the recipes of an entry with a panel read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavigationTriggerState {
    /// Whether its panel is open.
    pub open: bool,
    /// Whether the page the user is on is found under it.
    pub current: bool,
}

recipe_table! {
    /// Navigation landmark, panel trigger and panel surface recipes.
    NavigationMenuTheme {
        root(root_recipe): kivact_interaction::NavOpen = navigation_root,
        trigger(trigger_recipe): NavigationTriggerState = crate::look_common::part,
        /// The chevron of a trigger.
        chevron(chevron_recipe): NavigationTriggerState = chevron,
        /// The mark under the trigger of the open panel, in the gap before
        /// the panel; its box is placed against the trigger's.
        indicator(indicator_recipe): NavigationTriggerState = indicator,
        /// An entry without a panel.
        action(action_recipe): NavigationActionState = action,
        /// The surface of a panel, which cuts off its content while it slides.
        panel(panel_recipe): NavigationPanelState = panel,
        /// The content on the surface.
        content(content_recipe): NavigationPanelState = content,
        link(link_recipe): NavigationLinkState = link,
        link_title(link_title_recipe): NavigationLinkState = link_title,
        link_description(link_description_recipe): NavigationLinkState = link_description,
        link_icon(link_icon_recipe): NavigationLinkState = link_icon,
    }
    settings {
        /// Where a panel opens, for what the caller's placement leaves out.
        placement(placement_value): SurfacePlacement =
            Placement::Below.align(OverlayAlign::Start).offset(0.0),
    }
}
