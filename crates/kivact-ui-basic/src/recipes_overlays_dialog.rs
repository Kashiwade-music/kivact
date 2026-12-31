//! Role: Lyra recipes of the dialog: dialog, alert dialog, sheet, drawer and popover.
//!
//! One table draws every kind of `kivact::ui::dialog`: a `Modal` is
//! dialog.tsx, an `AlertModal` alert-dialog.tsx (its width class is the
//! [`AlertDialogSize`] given with `.variant(..)`), a `Sheet(edge)` sheet.tsx,
//! a `Drawer(edge)` drawer.tsx and a `Popover` popover.tsx.
//!
//! The parts of a centred dialog carry its side padding themselves, so its
//! body scrolls at the panel's edge.

use crate::color::{BORDER, DESTRUCTIVE, FOREGROUND, MUTED};
use crate::recipe_parts::{
    close_box, description_style, fade, popover_surface, popup_motion, scrim_style, shadow_lg,
    shadow_md, title_style,
};
use crate::variants::{AlertDialogMediaVariant, AlertDialogSize};
use kivact::geometry::{Edge, Rect};
use kivact::motion::{Easing, Transition};
use kivact::style::{
    Align, Color, Cursor, Display, FlexDirection, Justify, Length, Position, ScrollbarWidth, Style,
    TextAlign, Theme, Track, TransitionProp, auto, pct, style,
};
use kivact::ui::DialogKind;
use kivact::ui::theme::{DialogState, DialogTheme, DrawerState, Look};
use kivact::view::Placement;

/// `p-4 gap-4` of the centred dialogs and the sheets.
const PAD: f64 = 16.0;
/// The strip a drawer's handle takes at its free side.
const HANDLE: f64 = 12.0;

/// The width class of an alert dialog; `Default` when it has none.
fn alert_size(s: &Look<DialogState>) -> AlertDialogSize {
    s.variant::<AlertDialogSize>().unwrap_or_default()
}

/// Whether `s` is an alert dialog drawn centered (`data-size=sm`).
fn centered(s: &Look<DialogState>) -> bool {
    s.kind == DialogKind::AlertModal && alert_size(s) == AlertDialogSize::Sm
}

fn surface(_: &Theme, s: &Look<DialogState>, _base: Style) -> Style {
    let base = popover_surface()
        .flex_direction(FlexDirection::Column)
        .line_height(1.625);
    match s.kind {
        DialogKind::Popover => popover(base, s),
        DialogKind::Sheet(side) => sheet(shadow_lg(base.outline_none()), side),
        DialogKind::Drawer(side) => drawer(base.outline_none(), side, s.drawer),
        // alert-dialog.tsx: `max-w-sm` or `max-w-xs`.
        DialogKind::AlertModal if centered(s) => modal(base, 320.0, s.flush),
        DialogKind::Modal | DialogKind::AlertModal => modal(base, 384.0, s.flush),
    }
}

/// popover.tsx: `w-72 p-2.5 gap-2.5 shadow-md`; `w-auto p-0` for flush content.
fn popover(base: Style, s: &Look<DialogState>) -> Style {
    let base = shadow_md(base)
        .line_height(16.0 / 12.0)
        .max_width(pct(100.0));
    let base = if s.flush {
        base
    } else {
        base.width(288.0).padding(10.0).gap(10.0)
    };
    popup_motion(base, s.side)
}

/// dialog.tsx: `max-w-[calc(100%-2rem)] p-4 gap-4` in the middle of the window.
fn modal(base: Style, width: f64, flush: bool) -> Style {
    let edge = pct(100.0) - 32.0;
    let base = base.width(width).max_width(edge).max_height(edge);
    let base = if flush {
        base
    } else {
        base.padding_y(PAD).gap(PAD)
    };
    popup_motion(base, Placement::Center)
}

/// The border of the edge that faces the page.
fn inner_border(base: Style, side: Edge) -> Style {
    match side {
        Edge::Right => base.border_left(1.0, BORDER),
        Edge::Left => base.border_right(1.0, BORDER),
        Edge::Top => base.border_bottom(1.0, BORDER),
        Edge::Bottom => base.border_top(1.0, BORDER),
    }
}

/// A move out over `side` by `percent` of the panel and `px` more.
fn out_over(side: Edge, percent: f64, px: f64) -> Style {
    let none = Length::Px(0.0);
    let (x, y) = match side {
        Edge::Left => (pct(-percent) - px, none),
        Edge::Right => (pct(percent) + px, none),
        Edge::Top => (none, pct(-percent) - px),
        Edge::Bottom => (none, pct(percent) + px),
    };
    style().translate(x, y)
}

/// sheet.tsx: a side one is `w-3/4 sm:max-w-sm`, a top or bottom one as high
/// as its content. It fades in over the last 40 px of its way.
fn sheet(base: Style, side: Edge) -> Style {
    let base = match side {
        Edge::Left | Edge::Right => base.width(pct(75.0)).max_width(384.0),
        Edge::Top | Edge::Bottom => base.max_height(pct(100.0)),
    };
    let away = out_over(side, 0.0, 40.0).opacity(0.0);
    inner_border(base, side)
        .enter(away.clone())
        .exit(away)
        .transition(
            TransitionProp::All,
            Transition::tween(200.0, Easing::EaseInOut),
        )
}

/// drawer.tsx: a side one is `w-[24rem]`, a top or bottom one keeps 6rem of
/// the page in view. It slides in whole. Behind another one it is darkened
/// (`brightness-95`).
fn drawer(base: Style, side: Edge, state: DrawerState) -> Style {
    let base = match side {
        Edge::Left | Edge::Right => base.width(384.0).max_width(pct(75.0)),
        Edge::Top | Edge::Bottom => {
            let base = base.max_height(pct(100.0) - 96.0);
            if state.snaps {
                base.height(pct(100.0))
            } else {
                base
            }
        }
    };
    let base = match (state.handle, side) {
        (false, _) => base,
        (true, Edge::Top) => base.padding_bottom(HANDLE),
        (true, Edge::Bottom) => base.padding_top(HANDLE),
        (true, Edge::Left) => base.padding_right(HANDLE),
        (true, Edge::Right) => base.padding_left(HANDLE),
    };
    let away = out_over(side, 100.0, 2.0);
    let base = inner_border(base, side).enter(away.clone()).exit(away);
    let shade = Color::BLACK.with_alpha(0.05 * state.nested.min(1.0));
    let base = base.paint(move |d, size| {
        d.fill_rect(Rect::new(0.0, 0.0, size.width, size.height), shade);
    });
    // A panel that is dragged follows the contact; one that was let go has
    // less of its way left.
    let duration = match (state.swiping, state.progress) {
        (true, _) => return base,
        (false, 0.0) => 450.0,
        (false, progress) => 400.0 * (1.0 - progress).max(0.1),
    };
    base.transition(
        TransitionProp::All,
        Transition::tween(duration, Easing::CubicBezier(0.22, 1.0, 0.36, 1.0)),
    )
}

/// The content of a drawer fades while another one is open in front of it.
fn behind(base: Style, s: &Look<DialogState>) -> Style {
    if !matches!(s.kind, DialogKind::Drawer(_)) {
        return base;
    }
    base.opacity((1.0 - s.drawer.nested).max(0.0)).transition(
        TransitionProp::Opacity,
        Transition::tween(300.0, Easing::CubicBezier(0.45, 1.005, 0.0, 1.005)),
    )
}

fn title(_: &Theme, s: &Look<DialogState>, _base: Style) -> Style {
    in_header(title_style(), s)
}

fn description(_: &Theme, s: &Look<DialogState>, _base: Style) -> Style {
    in_header(description_style(), s)
}

/// A text of the header, beside the media of a wide alert dialog
/// (`col-start-2`) and centred in a small one and in a drawer that spans the
/// window.
fn in_header(base: Style, s: &Look<DialogState>) -> Style {
    let spans = matches!(s.kind, DialogKind::Drawer(Edge::Top | Edge::Bottom));
    if centered(s) || spans {
        base.text_align(TextAlign::Center)
    } else if s.kind == DialogKind::AlertModal && s.has_media {
        base.grid_column(2)
    } else {
        base
    }
}

fn header(_: &Theme, s: &Look<DialogState>, _base: Style) -> Style {
    let column = style()
        .flex_direction(FlexDirection::Column)
        .flex_shrink(0.0);
    let column = match s.kind {
        // sheet.tsx: `flex flex-col gap-0.5 p-4`, `pb-0` in drawer.tsx.
        DialogKind::Sheet(_) => return column.gap(2.0).padding(PAD),
        DialogKind::Drawer(_) => {
            return behind(column.gap(2.0).padding(PAD).padding_bottom(0.0), s);
        }
        // popover.tsx and dialog.tsx: `flex flex-col gap-1`.
        DialogKind::Popover => return column.gap(4.0),
        DialogKind::Modal => column.gap(4.0),
        DialogKind::AlertModal if centered(s) => column.gap(6.0).align_items(Align::Center),
        // `grid-rows-[auto_1fr] gap-x-4`: the media spans both rows.
        DialogKind::AlertModal if s.has_media => style()
            .display(Display::Grid)
            .flex_shrink(0.0)
            .grid_template_columns((40.0, Track::fr(1.0)))
            .grid_template_rows((auto(), Track::fr(1.0)))
            .column_gap(16.0)
            .row_gap(6.0)
            .align_items(Align::Start),
        DialogKind::AlertModal => column.gap(6.0),
    };
    if s.flush {
        column.padding(PAD)
    } else {
        column.padding_x(PAD)
    }
}

/// alert-dialog.tsx's media: a 40 px `bg-muted` square around its icon, or
/// `bg-destructive/10 text-destructive`.
fn media(_: &Theme, s: &Look<DialogState>, _base: Style) -> Style {
    let (fill, ink) = match s.variant::<AlertDialogMediaVariant>().unwrap_or_default() {
        AlertDialogMediaVariant::Default => (MUTED, FOREGROUND),
        AlertDialogMediaVariant::Destructive => (DESTRUCTIVE.with_alpha(0.1), DESTRUCTIVE),
    };
    let base = style()
        .size(40.0, 40.0)
        .flex_shrink(0.0)
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .margin_bottom(8.0)
        .background(fill)
        .color(ink);
    if s.kind == DialogKind::AlertModal && !centered(s) {
        base.grid_column(1).grid_row((1, 3))
    } else {
        base
    }
}

/// The body: what is between the header and the footer has no box upstream,
/// so its views are as far apart as the panel's parts.
fn body(_: &Theme, s: &Look<DialogState>, _base: Style) -> Style {
    let base = style().flex_direction(FlexDirection::Column);
    let base = match s.kind {
        DialogKind::Popover => base.gap(10.0),
        DialogKind::Modal | DialogKind::AlertModal => base.gap(PAD),
        DialogKind::Sheet(_) | DialogKind::Drawer(_) => base,
    };
    if s.flush {
        return behind(base, s);
    }
    match s.kind {
        DialogKind::Popover => base,
        DialogKind::Modal | DialogKind::AlertModal | DialogKind::Sheet(_) => base.padding_x(PAD),
        DialogKind::Drawer(_) => behind(base.padding(PAD), s),
    }
}

/// The body scrolls without a scrollbar, as in every official example.
fn body_scroll(_: &Theme, _: &Look<DialogState>, _base: Style) -> Style {
    style().scrollbar_width(ScrollbarWidth::None)
}

fn footer(_: &Theme, s: &Look<DialogState>, _base: Style) -> Style {
    // sheet.tsx: `mt-auto flex flex-col gap-2 p-4`, `pt-0` in drawer.tsx.
    let stacked = style()
        .flex_direction(FlexDirection::Column)
        .flex_shrink(0.0)
        .margin_top(auto())
        .gap(8.0)
        .padding(PAD);
    let line = match s.kind {
        DialogKind::Sheet(_) => return stacked,
        DialogKind::Drawer(_) => return behind(stacked.padding_top(0.0), s),
        // `data-size=sm`: `grid grid-cols-2`.
        DialogKind::AlertModal if centered(s) => style()
            .display(Display::Grid)
            .grid_template_columns(Track::repeat(2, Track::fr(1.0))),
        _ => style()
            .flex_direction(FlexDirection::Row)
            .justify_content(Justify::End),
    };
    let line = line.flex_shrink(0.0).gap(8.0);
    match (s.kind, s.flush) {
        (DialogKind::Popover, _) => line,
        (_, false) => line.padding_x(PAD),
        (_, true) => line.padding(PAD),
    }
}

/// The page's cover, which goes with the panel; a drawer's follows its swipe.
fn scrim(_: &Theme, s: &Look<DialogState>, _base: Style) -> Style {
    match s.kind {
        DialogKind::Drawer(_) => {
            let least = if s.drawer.snaps { 0.5 } else { 0.0 };
            let base = scrim_style().opacity((1.0 - s.drawer.progress).max(least));
            if s.drawer.swiping {
                base
            } else {
                fade(base, 450.0, Easing::CubicBezier(0.32, 0.72, 0.0, 1.0))
            }
        }
        DialogKind::Sheet(_) => fade(scrim_style(), 150.0, Easing::Ease),
        _ => fade(scrim_style(), 100.0, Easing::Ease),
    }
}

fn close(t: &Theme, s: &Look<DialogState>, _base: Style) -> Style {
    // `top-3 right-3` on a sheet, `top-2 right-2` on a dialog.
    let inset = match s.kind {
        DialogKind::Sheet(_) | DialogKind::Drawer(_) => 12.0,
        _ => 8.0,
    };
    close_box(t, &s.input, inset, inset).color(FOREGROUND)
}

/// drawer.tsx's handle: a `bg-muted` bar of 48 by 4 px against the panel, in
/// a strip along its free side.
fn drag_handle(_: &Theme, s: &Look<DialogState>, _base: Style) -> Style {
    let DialogKind::Drawer(edge) = s.kind else {
        return style();
    };
    let base = style()
        .position(Position::Absolute)
        .cursor(if s.input.is_pressed() {
            Cursor::Grabbing
        } else {
            Cursor::Grab
        })
        .opacity((1.0 - s.drawer.nested).max(0.0))
        .transition(
            TransitionProp::Opacity,
            Transition::tween(200.0, Easing::Ease),
        )
        .paint(move |d, size| {
            let (middle_x, middle_y) = (size.width / 2.0 - 24.0, size.height / 2.0 - 24.0);
            let bar = match edge {
                Edge::Bottom => Rect::new(middle_x, size.height - 4.0, 48.0, 4.0),
                Edge::Top => Rect::new(middle_x, 0.0, 48.0, 4.0),
                Edge::Left => Rect::new(0.0, middle_y, 4.0, 48.0),
                Edge::Right => Rect::new(size.width - 4.0, middle_y, 4.0, 48.0),
            };
            d.fill_rect(bar, MUTED);
        });
    match edge {
        Edge::Bottom => base.top(0.0).left(0.0).right(0.0).height(HANDLE),
        Edge::Top => base.bottom(0.0).left(0.0).right(0.0).height(HANDLE),
        Edge::Left => base.right(0.0).top(0.0).bottom(0.0).width(HANDLE),
        Edge::Right => base.left(0.0).top(0.0).bottom(0.0).width(HANDLE),
    }
}

/// The dialog recipes: the surface, the parts of the header, body and footer,
/// the scrim, the close box and the drag handle of a drawer.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(
        DialogTheme::default()
            .surface(surface)
            .title(title)
            .description(description)
            .header(header)
            .media(media)
            .body(body)
            .body_scroll(body_scroll)
            .footer(footer)
            .scrim(scrim)
            .close(close)
            .drag_handle(drag_handle),
    )
}
