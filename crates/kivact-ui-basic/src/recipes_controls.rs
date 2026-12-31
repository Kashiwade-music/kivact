//! Role: Lyra recipes of the radio, slider and toggle.
//!
//! The looks of radio-group.tsx, slider.tsx and toggle.tsx. The button, check
//! and field recipes are in the `recipes_controls_*` modules, installed from
//! here.

use crate::color::{
    DESTRUCTIVE, FOREGROUND, MUTED, MUTED_FOREGROUND, PRIMARY, PRIMARY_FOREGROUND, RING,
    SLIDER_THUMB,
};
use crate::recipe_parts::{
    ChoiceCard, ToggleLook, choice_card, disabled, invalid_edge, mark_box, toggle_style,
    wide_focus_ring, with_invalid,
};
use crate::variants::ToggleVariant;
use kivact::geometry::Rect;
use kivact::style::{Align, FlexDirection, Justify, Position, Style, Theme, ThemeMode, pct, style};
use kivact::ui::RadioGroupVariant;
use kivact::ui::theme::{
    AxisState, CheckControl, CheckableState, Look, RadioGroupTheme, SliderTheme, ToggleButtonState,
    ToggleButtonTheme,
};
use kivact::view::Orientation;

/// `grid w-full gap-2`, or a row with `gap-4` when horizontal.
fn radio_list(_: &Theme, orientation: &Look<Orientation>, _base: Style) -> Style {
    match **orientation {
        Orientation::Horizontal => style()
            .flex_direction(FlexDirection::Row)
            .gap(16.0)
            .flex_shrink(0.0),
        _ => style()
            .flex_direction(FlexDirection::Column)
            .gap(8.0)
            .width(pct(100.0))
            .flex_shrink(0.0),
    }
}

/// A row of the indicator and the label (`text-xs/snug`), centered on a label
/// alone; the indicator shows the focus, so the row draws no ring of its own.
fn radio_item(t: &Theme, s: &Look<CheckableState>, _base: Style) -> Style {
    let row = style()
        .flex_direction(FlexDirection::Row)
        .align_items(if is_described(s) {
            Align::Start
        } else {
            Align::Center
        })
        .gap(8.0)
        .font_size(12.0)
        // `FieldTitle` in a card is `leading-relaxed`.
        .line_height(
            if s.variant::<RadioGroupVariant>() == Some(RadioGroupVariant::Card) {
                1.625
            } else {
                1.375
            },
        )
        .color(if s.invalid { DESTRUCTIVE } else { FOREGROUND })
        .disabled(disabled(t));
    if s.variant::<RadioGroupVariant>() == Some(RadioGroupVariant::Card) {
        choice_card(
            t,
            row,
            ChoiceCard {
                selected: s.is_checked(),
                disabled: s.input.is_disabled(),
                focus_visible: s.input.is_focus_visible(),
            },
        )
    } else {
        row.focus_visible(style().outline_none())
    }
}

/// Whether a radio option has a description under its label.
fn is_described(s: &CheckableState) -> bool {
    matches!(
        s.control,
        CheckControl::Radio {
            described: true,
            ..
        }
    )
}

/// `size-4 rounded-full border border-input dark:bg-input/30`, filled with
/// `primary` while checked around the theme's 8 px `dot` in
/// `primary-foreground`.
///
/// The ring is the item's focus: it is drawn on the indicator, a part
/// inside the focused item, so the recipe reads the item's state.
fn radio_indicator(t: &Theme, s: &Look<CheckableState>, _base: Style) -> Style {
    let dark = t.mode() == ThemeMode::Dark;
    let checked = s.is_checked();
    let base = mark_box(dark, checked, true)
        .position(Position::Relative)
        // `mt-px` beside a label with a description.
        .margin_top(if is_described(s) { 1.0 } else { 0.0 })
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .color(PRIMARY_FOREGROUND);
    if s.invalid {
        let (border, ring) = invalid_edge(dark);
        base.border_color(if checked { PRIMARY } else { border })
            .outline(3.0, ring)
    } else if s.input.is_focus_visible() && !s.framed {
        base.merge(&wide_focus_ring())
    } else {
        base
    }
}

/// `text-xs leading-normal text-muted-foreground` under the label.
fn radio_description(_: &Theme, _: &Look<CheckableState>, _base: Style) -> Style {
    style()
        .margin_top(2.0)
        .line_height(1.5)
        .color(MUTED_FOREGROUND)
}

/// The thumb (`size-3`) and the bar (`h-1`), which is the slider's box: the
/// thumb is taller and stands out of it.
const THUMB: f64 = 12.0;
const BAR: f64 = 4.0;

/// The bar of a track or range along its axis, centered across it.
fn bar_rect(vertical: bool, width: f64, height: f64) -> Rect {
    if vertical {
        Rect::new((width - BAR) / 2.0, 0.0, BAR, height)
    } else {
        Rect::new(0.0, (height - BAR) / 2.0, width, BAR)
    }
}

/// `w-full h-1 bg-muted` (vertical: `h-full min-h-40 w-1`); the whole slider
/// is at half opacity while disabled. In a row it shrinks beside a label.
fn slider_track(_: &Theme, s: &Look<AxisState>, _base: Style) -> Style {
    let base = style()
        .border_radius(0.0)
        .background(MUTED)
        .disabled(style().opacity(0.5));
    if s.orientation == Orientation::Vertical {
        base.width(BAR)
            .flex_shrink(0.0)
            .height(pct(100.0))
            .min_height(160.0)
    } else {
        base.width(pct(100.0)).min_width(0.0).height(BAR)
    }
}

/// The `bg-primary` part of the bar.
fn slider_range(_: &Theme, s: &Look<AxisState>, _base: Style) -> Style {
    let vertical = s.orientation == Orientation::Vertical;
    style().paint(move |d, size| {
        // The range is as tall as the thumb, which stands out of the track.
        d.fill_rect(bar_rect(vertical, size.width, size.height), PRIMARY);
    })
}

/// `size-3 rounded-none border border-ring bg-white`, with `ring-1
/// ring-ring/50` while hovered, pressed or focused. Inside the dimmed
/// track it keeps its own opacity.
fn slider_thumb(_: &Theme, _: &Look<AxisState>, _base: Style) -> Style {
    let halo = style().outline(1.0, RING.with_alpha(0.5));
    style()
        .width(THUMB)
        .height(THUMB)
        .border_radius(0.0)
        .border(1.0, RING)
        .background(SLIDER_THUMB)
        .hover(halo.clone())
        .active(halo.clone())
        .focus_visible(halo)
        .disabled(style().opacity(1.0))
}

/// toggle.tsx: the toggle button of its variant, muted while pressed.
fn toggle(t: &Theme, look: &Look<ToggleButtonState>, _base: Style) -> Style {
    let variant = look.variant::<ToggleVariant>().unwrap_or_default();
    let s = toggle_style(ToggleLook {
        outline: variant == ToggleVariant::Outline,
        size: look.size,
        pressed: look.pressed,
        joined: false,
    });
    if look.invalid {
        // `aria-invalid:border-destructive`; toggle.tsx gives the ring no width.
        with_invalid(s, t.mode() == ThemeMode::Dark, 0.0)
    } else {
        s
    }
}

/// Installs the controls: the button, the checkbox, the switch, the text
/// fields and the parts of this module.
pub(crate) fn install(theme: Theme) -> Theme {
    let theme = crate::recipes_controls_button::install(theme);
    let theme = crate::recipes_controls_check::install(theme);
    let theme = crate::recipes_controls_field::install(theme);
    theme
        .with(
            RadioGroupTheme::default()
                .group(radio_list)
                .item(radio_item)
                .indicator(radio_indicator)
                .description(radio_description),
        )
        .with(
            SliderTheme::default()
                .track(slider_track)
                .range(slider_range)
                .thumb(slider_thumb),
        )
        .with(ToggleButtonTheme::default().root(toggle))
}
