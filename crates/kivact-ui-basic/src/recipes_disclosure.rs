//! Role: Lyra recipes of the disclosure, the progress bar and the split panes.
//!
//! The looks of accordion.tsx, progress.tsx and resizable.tsx.

use crate::color::{BORDER, FOREGROUND, MUTED, MUTED_FOREGROUND, PRIMARY, RING};
use crate::recipe_parts::with_focus;
use kivact::geometry::Rect;
use kivact::motion::{Easing, Transition};
use kivact::style::{
    Align, Cursor, FlexDirection, Justify, Position, Style, TextDecorationLine, Theme, pct, style,
};
use kivact::ui::theme::{
    AxisState, DisclosureMotion, DisclosureRecipeState, DisclosureTheme, Look, ProgressState,
    ProgressTheme, SplitTheme, SplitterTheme,
};
use kivact::ui::{ProgressMotion, ProgressVariant};
use kivact::view::Orientation;

/// resizable.tsx's handle: a 1 px `bg-border` line in a 4 px hit area, with
/// `ring-1 ring-ring` around it while the focus is visible.
///
/// The line is local paint, which a state style cannot carry, so the
/// recipe reads the handle's focus.
fn splitter_handle(_: &Theme, s: &Look<AxisState>, _base: Style) -> Style {
    /// The footprint of a handle in the flow (its 1 px line) and the hit
    /// area around it (the handle's `after:` strip).
    const LINE: f64 = 1.0;
    const HIT: f64 = 4.0;
    // Panes in a row are split by a vertical line.
    let stacked = s.orientation == Orientation::Vertical;
    let is_focused = s.input.is_focus_visible();
    let base = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .flex_shrink(0.0)
        .position(Position::Relative)
        .z_index(10)
        .focus_visible(style().outline_none())
        .paint(move |d, size| {
            let bar = |thickness: f64| {
                if stacked {
                    Rect::new(0.0, (size.height - thickness) / 2.0, size.width, thickness)
                } else {
                    Rect::new((size.width - thickness) / 2.0, 0.0, thickness, size.height)
                }
            };
            if is_focused {
                d.fill_rect(bar(LINE + 2.0), RING);
            }
            d.fill_rect(bar(LINE), BORDER);
        });
    if stacked {
        base.width(pct(100.0))
            .height(HIT)
            .margin_y(-(HIT - LINE) / 2.0)
            .cursor(Cursor::NsResize)
    } else {
        base.height(pct(100.0))
            .width(HIT)
            .margin_x(-(HIT - LINE) / 2.0)
            .cursor(Cursor::EwResize)
    }
}

/// A grip on a split handle (`withHandle`): a 4 x 24 bar across the line.
fn split_grip(_: &Theme, s: &Look<AxisState>, _base: Style) -> Style {
    let base = style()
        .flex_shrink(0.0)
        .border_radius(0.0)
        .background(BORDER);
    if s.orientation == Orientation::Vertical {
        base.width(24.0).height(4.0)
    } else {
        base.width(4.0).height(24.0)
    }
}

/// progress.tsx: `flex flex-wrap gap-3`, the label row over the track.
fn progress_root(_: &Theme, _: &Look<ProgressState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .gap(12.0)
        .width(pct(100.0))
        .min_width(0.0)
}

/// `h-1 bg-muted`, clipping the fill. A ring or a gauge draws its own track.
fn progress_track(t: &Theme, state: &Look<ProgressState>, base: Style) -> Style {
    if is_drawn_metric(state) {
        return crate::recipes_metrics::track(t, state, base);
    }
    style()
        .width(pct(100.0))
        .height(4.0)
        .min_width(0.0)
        .background(MUTED)
        .clip(true)
}

/// `bg-primary`, as wide as the shown value; an indeterminate bar's segment
/// moves. A ring or a gauge draws its own fill.
fn progress_fill(t: &Theme, look: &Look<ProgressState>, base: Style) -> Style {
    if is_drawn_metric(look) {
        return crate::recipes_metrics::fill(t, look, base);
    }
    let state = **look;
    style()
        .width(pct(100.0))
        .height(pct(100.0))
        .paint(move |d, size| {
            let (start, length) = if state.value.is_some() {
                (0.0, state.shown.get().clamp(0.0, 1.0))
            } else {
                state.sweep()
            };
            d.fill_rect(
                Rect::new(size.width * start, 0.0, size.width * length, size.height),
                PRIMARY,
            );
        })
}

/// Whether the variant is one `recipes_metrics` draws.
fn is_drawn_metric(look: &Look<ProgressState>) -> bool {
    look.variant::<ProgressVariant>()
        .is_some_and(|variant| variant != ProgressVariant::Bar)
}

/// `text-xs`.
fn progress_label(_: &Theme, _: &Look<ProgressState>, _base: Style) -> Style {
    style()
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .color(FOREGROUND)
}

/// `text-xs text-muted-foreground tabular-nums`; in the text color and
/// heavier in the centre of a ring.
fn progress_value(_: &Theme, look: &Look<ProgressState>, _base: Style) -> Style {
    let text = style()
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .tabular_nums();
    if look.variant::<ProgressVariant>() == Some(ProgressVariant::Ring) {
        text.font_weight(500).color(FOREGROUND)
    } else {
        text.color(MUTED_FOREGROUND)
    }
}

/// `transition-all`: a change moves over 150 ms, the first value is there at once.
fn progress_motion() -> ProgressMotion {
    ProgressMotion {
        animate_initial: false,
        determinate_ms: 150,
        determinate_easing: Easing::CubicBezier(0.4, 0.0, 0.2, 1.0),
        ..ProgressMotion::default()
    }
}

/// accordion.tsx `not-last:border-b`: a rule between two sections of a group.
fn disclosure_root(_: &Theme, state: &Look<DisclosureRecipeState>, _base: Style) -> Style {
    let root = style()
        .flex_direction(FlexDirection::Column)
        .width(pct(100.0));
    let is_followed = state
        .group
        .is_some_and(|group| group.index + 1 < group.count);
    if is_followed {
        root.border_bottom(1.0, BORDER)
    } else {
        root
    }
}

/// `flex items-start justify-between border border-transparent py-2.5
/// text-xs font-medium hover:underline`.
fn disclosure_trigger(t: &Theme, state: &Look<DisclosureRecipeState>, _base: Style) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Start)
        .justify_content(Justify::SpaceBetween)
        .padding_y(10.0)
        .border(1.0, kivact::style::Color::TRANSPARENT)
        .border_radius(0.0)
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .font_weight(500)
        .color(FOREGROUND)
        .disabled(style().opacity(0.5));
    // `hover:underline`: a text decoration, which a state style cannot
    // change, so it follows the trigger's state.
    let s = if state.input.is_hovered() && !state.input.is_disabled() {
        s.text_decoration(TextDecorationLine::UNDERLINE)
    } else {
        s
    };
    with_focus(s, t)
}

/// `size-4 text-muted-foreground`: a chevron pointing down, up while open.
fn disclosure_indicator(_: &Theme, state: &Look<DisclosureRecipeState>, _base: Style) -> Style {
    style()
        .size(16.0, 16.0)
        .flex_shrink(0.0)
        .color(MUTED_FOREGROUND)
        .rotate(if state.open { 180.0 } else { 0.0 })
}

/// `pt-0 pb-2.5 text-xs [&_p:not(:last-child)]:mb-4`.
fn disclosure_content(_: &Theme, _: &Look<DisclosureRecipeState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .color(FOREGROUND)
        .gap(16.0)
        .padding_bottom(10.0)
}

/// `animate-accordion-down` and `-up`: the height over 200 ms, ease-out.
fn disclosure_motion() -> DisclosureMotion {
    DisclosureMotion {
        animate: true,
        transition: Some(Transition::tween(
            200.0,
            Easing::CubicBezier(0.0, 0.0, 0.58, 1.0),
        )),
        ..DisclosureMotion::default()
    }
}

/// Installs the recipes of this module.
pub(crate) fn install(theme: Theme) -> Theme {
    theme
        .with(SplitterTheme::default().handle(splitter_handle))
        .with(SplitTheme::default().grip(split_grip))
        .with(
            ProgressTheme::default()
                .root(progress_root)
                .track(progress_track)
                .fill(progress_fill)
                .label(progress_label)
                .value(progress_value)
                .motion(progress_motion()),
        )
        .with(
            DisclosureTheme::default()
                .root(disclosure_root)
                .trigger(disclosure_trigger)
                .indicator(disclosure_indicator)
                .content(disclosure_content)
                .motion(disclosure_motion()),
        )
}
