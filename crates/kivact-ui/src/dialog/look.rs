//! Role: The dialog recipe state, recipe table and default looks.
use crate::look_common::mark;
use crate::theme::Look;

use crate::recipe::recipe_table;
use kivact_core::custom::PartState;
use kivact_core::geometry::Edge;
use kivact_core::style::{Position, Style, Theme, pct, style};
use kivact_core::view::{OverlayAlign, Placement, SurfacePlacement};

/// What a dialog is: where it stands, whether it is modal and how it closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogKind {
    /// A modal dialog in the middle of the window.
    Modal,
    /// A modal question in the middle of the window: a press outside does not
    /// close it.
    AlertModal,
    /// A modal panel along an edge of the window.
    Sheet(Edge),
    /// A sheet that is swiped away toward its edge, may rest at snap points
    /// and stacks on the drawer it was opened from.
    Drawer(Edge),
    /// A panel at the control that opened it; the page stays in use.
    Popover,
}

pub(crate) fn dialog_surface(t: &Theme, _: &Look<DialogState>) -> Style {
    style()
        .width(480)
        .max_width(pct(100))
        .max_height(pct(100))
        .background(kivact_core::style::color::SURFACE)
        .border(1, kivact_core::style::color::BORDER)
        .border_radius(t.get(&kivact_core::style::radius::MD_VAR))
}

pub(crate) fn dialog_title(t: &Theme, _: &Look<DialogState>) -> Style {
    style()
        .font_size(t.get(&kivact_core::style::font::SIZE_VAR) + 4.0)
        .font_weight(t.get(&kivact_core::style::font::WEIGHT_STRONG_VAR))
}

pub(crate) fn dialog_description(_: &Theme, _: &Look<DialogState>) -> Style {
    style().color(kivact_core::style::color::TEXT_MUTED)
}

/// The title over the description, clear of the close button.
pub(crate) fn dialog_header(t: &Theme, _: &Look<DialogState>) -> Style {
    style()
        .padding(t.get(&kivact_core::style::space::LG_VAR))
        .padding_right(
            t.get(&kivact_core::style::space::LG_VAR)
                + 24.0
                + t.get(&kivact_core::style::space::SM_VAR),
        )
        .gap(t.get(&kivact_core::style::space::SM_VAR))
}

/// The media view's box, above the title.
pub(crate) fn dialog_media(_: &Theme, _: &Look<DialogState>) -> Style {
    style().flex_shrink(0)
}

pub(crate) fn dialog_body(t: &Theme, state: &Look<DialogState>) -> Style {
    if state.flush {
        return style();
    }
    style().padding(t.get(&kivact_core::style::space::LG_VAR))
}

pub(crate) fn dialog_body_scroll(_: &Theme, _: &Look<DialogState>) -> Style {
    style()
}

pub(crate) fn dialog_footer(t: &Theme, _: &Look<DialogState>) -> Style {
    style()
        .padding(t.get(&kivact_core::style::space::LG_VAR))
        .gap(t.get(&kivact_core::style::space::SM_VAR))
}

pub(crate) fn dialog_scrim(_: &Theme, _: &Look<DialogState>) -> Style {
    style()
        .position(Position::Fixed)
        .inset(0)
        .background(kivact_core::style::Color::BLACK.with_alpha(0.35))
}

/// The close button at the surface's top right, around its `x` icon.
pub(crate) fn dialog_close(t: &Theme, _: &Look<DialogState>) -> Style {
    let inset = t.get(&kivact_core::style::space::LG_VAR) - 4.0;
    mark()
        .position(Position::Absolute)
        .top(inset)
        .right(inset)
        .size(24, 24)
        .border_radius(t.get(&kivact_core::style::radius::SM_VAR))
        .color(kivact_core::style::color::TEXT_MUTED)
        .hover(style().background(kivact_core::style::color::HOVER))
}

/// Pointer target for pulling a drawer toward its edge.
pub(crate) fn drawer_handle(_: &Theme, state: &Look<DialogState>) -> Style {
    if matches!(
        state.kind,
        DialogKind::Drawer(kivact_core::geometry::Edge::Left | kivact_core::geometry::Edge::Right)
    ) {
        style().width(24).height(48).flex_shrink(0)
    } else {
        style().height(24).width(48).flex_shrink(0)
    }
}

/// The state of a dialog's surface and of every part of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogState {
    pub input: PartState,
    pub open: bool,
    pub kind: DialogKind,
    /// The side of its trigger a popover was asked to open on.
    pub side: Placement,
    /// The dialog has a [`media`](crate::Dialog::media) view in its header,
    /// which the header recipe lays out beside or above the title.
    pub has_media: bool,
    /// The content brings its own padding and reaches the surface's edges.
    pub flush: bool,
    /// The motion of a [`DialogKind::Drawer`]; at rest for the other kinds.
    /// `swiping` and `progress` change with every move of the pointer, so only
    /// the surface, the scrim and the drag handle get them; the other parts
    /// see a panel at rest.
    pub drawer: DrawerState,
}

/// What a drawer's recipes follow besides its open state. The panel's own
/// movement is not theirs: the dialog places it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawerState {
    /// A contact drags the panel, which follows it without a transition.
    pub swiping: bool,
    /// How much of the panel the swipe has pulled away, from 0 to 1.
    pub progress: f64,
    /// How many drawers are open in front of it, less the swipe of the first.
    pub nested: f64,
    /// It rests at snap points, so its panel is as long as the window.
    pub snaps: bool,
    /// It shows its drag handle.
    pub handle: bool,
}

recipe_table! {
    /// The recipes of a [`dialog`](super::dialog).
    DialogTheme {
        surface(surface_recipe): DialogState = dialog_surface,
        title(title_recipe): DialogState = dialog_title,
        description(description_recipe): DialogState = dialog_description,
        header(header_recipe): DialogState = dialog_header,
        /// The box around the header's [`media`](crate::Dialog::media) view.
        media(media_recipe): DialogState = dialog_media,
        body(body_recipe): DialogState = dialog_body,
        /// The area the body scrolls in when the dialog does not fit the
        /// window; a popover has none.
        body_scroll(body_scroll_recipe): DialogState = dialog_body_scroll,
        footer(footer_recipe): DialogState = dialog_footer,
        scrim(scrim_recipe): DialogState = dialog_scrim,
        /// The header's close button, holding the theme's `x` icon.
        close(close_recipe): DialogState = dialog_close,
        drag_handle(drag_handle_recipe): DialogState = drawer_handle,
    }
    settings {
        /// Where a popover opens at its trigger, as far as the caller's
        /// `placement` leaves it open.
        placement(placement_value): SurfacePlacement =
            Placement::Below.align(OverlayAlign::Center).offset(4.0),
    }
}
