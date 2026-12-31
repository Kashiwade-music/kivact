//! Role: Lyra recipes of the feedback parts: toasts, skeletons, spinners, keyboard keys.
//!
//! The looks of toast.tsx (the stacked toasts), skeleton.tsx, spinner.tsx,
//! kbd.tsx, badge.tsx, empty.tsx and alert.tsx. The avatar recipes are in
//! `recipes_feedback_avatar`.

use crate::color::{
    BACKGROUND, BORDER, CARD, CARD_FOREGROUND, DESTRUCTIVE, FOREGROUND, MUTED, MUTED_FOREGROUND,
    POPOVER, POPOVER_FOREGROUND, PRIMARY, PRIMARY_FOREGROUND, SECONDARY, SECONDARY_FOREGROUND,
};
use crate::recipe_parts::{ButtonLook, part_icon_button, shadow_lg, wide_focus_ring, with_invalid};
use crate::variants::BadgeVariant;
use kivact::custom::PartState;
use kivact::geometry::Edge;
use kivact::interaction::{InteractionPolicy, ToastPolicy, ToastState, ToastSwipe, Tone};
use kivact::motion::{Easing, Transition};
use kivact::style::{
    Align, BorderStyle, Color, Cursor, Display, FlexDirection, Justify, Overflow, Position, Style,
    TextAlign, TextDecorationLine, TextWrap, Theme, ThemeMode, Track, TransitionProp, auto, color,
    pct, style,
};
use kivact::ui::ControlSize;
use kivact::ui::SkeletonShape;
use kivact::ui::theme::{
    AlertState, AlertTheme, BadgeState, BadgeTheme, EmptyStateState, EmptyStateTheme, KbdKeyState,
    KbdTheme, Look, SkeletonState, SkeletonTheme, SpinnerState, SpinnerTheme, ToastGroupState,
    ToastPlace, ToastTheme,
};

/// The gap of an open stack, and how far a toast behind the newest looks out
/// above it in a closed one (`--gap`, `--peek`).
const GAP: f64 = 12.0;
/// How much smaller each toast behind the newest is than the one before it.
const SCALE_STEP: f64 = 0.1;
/// The two borders of a card, which its content does not count.
const CARD_BORDERS: f64 = 2.0;

/// `cubic-bezier(0.22, 1, 0.36, 1)`: the motion of the stack.
const TOAST_EASE: Easing = Easing::CubicBezier(0.22, 1.0, 0.36, 1.0);

/// `fixed bottom-4 right-4 w-full max-w-sm`: the corner the stack stands on.
/// Its rows are absolute, so it covers nothing of the page itself.
fn toast_region(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .position(Position::Fixed)
        .z_index(100)
        .right(16.0)
        .bottom(16.0)
        .width(384.0)
        .max_width(pct(100.0) - 32.0)
}

/// The two live regions share one stack, so neither takes room.
fn toast_group(_: &Theme, _: &Look<ToastGroupState>, _base: Style) -> Style {
    style()
}

/// Whether a toast is behind the newest of a closed stack.
fn behind(s: &ToastState) -> bool {
    s.depth > 0 && !s.engaged
}

/// The place of a toast in the stack. Closed, the newest is in front and each
/// older one looks out above it, smaller and as high as the newest; while the
/// stack is held it opens into a list. A toast comes from below and leaves
/// that way. The row reaches over the gap under its card, so that the pointer
/// on its way between two cards does not close the stack.
fn toast_row(_: &Theme, s: &Look<ToastPlace>, _base: Style) -> Style {
    let depth = s.toast.depth as f64;
    let (height, shift, scale) = if behind(&s.toast) {
        let scale = (1.0 - depth * SCALE_STEP).max(0.0);
        let height = s.front_height + CARD_BORDERS;
        (s.front_height, depth * GAP + (1.0 - scale) * height, scale)
    } else {
        let newer = s.newer_height + depth * (CARD_BORDERS + GAP);
        (s.height, newer, 1.0)
    };
    let row = style()
        .position(Position::Absolute)
        .right(0.0)
        .bottom(-GAP)
        .width(pct(100.0))
        .padding_bottom(GAP)
        .z_index(100 - i32::try_from(s.toast.depth).unwrap_or(i32::MAX).min(100))
        .transform_origin(pct(50.0), pct(100.0) - GAP)
        .translate_y(-shift)
        .scale_xy(scale, scale)
        .transition(
            TransitionProp::Transform,
            Transition::tween(500, TOAST_EASE),
        )
        .transition(TransitionProp::Size, Transition::tween(150, Easing::Ease))
        .enter(style().translate_y(pct(150.0)));
    // Its height is known once the first layout has measured the content.
    let row = if height > 0.0 {
        row.height(height + CARD_BORDERS + GAP)
    } else {
        row
    };
    if s.is_swiped {
        row
    } else {
        row.exit(style().translate_y(pct(150.0)))
    }
}

/// `rounded-none border bg-popover shadow-lg`.
fn toast_card(_: &Theme, _: &Look<ToastState>, _base: Style) -> Style {
    shadow_lg(
        style()
            .flex_grow(1.0)
            .min_height(0.0)
            .overflow(Overflow::Hidden)
            .border_radius(0.0)
            .border(1.0, BORDER)
            .background(POPOVER)
            .color(POPOVER_FOREGROUND)
            .font_size(14.0)
            .line_height(20.0 / 14.0),
    )
}

/// `flex items-center gap-3 p-4 data-behind:opacity-0`.
fn toast_content(_: &Theme, s: &Look<ToastState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .flex_shrink(0.0)
        .gap(12.0)
        .padding(16.0)
        .opacity(if behind(s) { 0.0 } else { 1.0 })
        .transition(TransitionProp::Opacity, Transition::tween(250, TOAST_EASE))
}

/// `flex min-w-0 flex-1 flex-col gap-1`.
fn toast_text(_: &Theme, _: &Look<ToastState>, _base: Style) -> Style {
    style()
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .flex_basis(0.0)
        .min_width(0.0)
        .gap(4.0)
}

fn toast_title(_: &Theme, _: &Look<ToastState>, _base: Style) -> Style {
    style().font_weight(500)
}

fn toast_description(_: &Theme, _: &Look<ToastState>, _base: Style) -> Style {
    style().color(MUTED_FOREGROUND)
}

/// The icon of the toast's tone: 16 px in the text color, in the destructive
/// color for a danger.
fn toast_icon(_: &Theme, s: &Look<ToastState>, _base: Style) -> Style {
    let icon = style().size(16.0, 16.0).flex_shrink(0.0);
    if s.tone == Tone::Danger {
        icon.color(DESTRUCTIVE)
    } else {
        icon
    }
}

/// A ghost `icon-sm` button in the muted color.
fn toast_close(t: &Theme, _: &Look<ToastState>, _base: Style) -> Style {
    part_icon_button(t, ButtonLook::Ghost, ControlSize::Small, 28.0).color(MUTED_FOREGROUND)
}

/// Installs the toast parts, and the swipe that sends a toast off to the right.
fn install_toast(theme: Theme) -> Theme {
    let policy = InteractionPolicy {
        toast: ToastPolicy {
            swipe: ToastSwipe::Enabled {
                edge: Edge::Right,
                transition: Transition::tween(500, TOAST_EASE),
            },
            ..ToastPolicy::default()
        },
        ..InteractionPolicy::clone(&theme.ext::<InteractionPolicy>())
    };
    theme.with(policy).with(
        ToastTheme::default()
            .stacked(true)
            .region(toast_region)
            .group(toast_group)
            .row(toast_row)
            .toast(toast_card)
            .content(toast_content)
            .text(toast_text)
            .title(toast_title)
            .description(toast_description)
            .icon(toast_icon)
            .close(toast_close),
    )
}

/// A skeleton: a `bg-muted` block that pulses, a circle when it is one.
fn skeleton(_: &Theme, s: &Look<SkeletonState>, _base: Style) -> Style {
    let base = style()
        .flex_grow(1.0)
        .min_height(16.0)
        .width(pct(100.0))
        .background(MUTED)
        .opacity(s.pulse);
    match s.shape {
        // As large as the caller makes it, an avatar otherwise.
        SkeletonShape::Circle => base.min_width(32.0).min_height(32.0).border_radius(999.0),
        _ => base.border_radius(0.0),
    }
}

/// `size-4 animate-spin`: the icon in the text color, turning. It shrinks
/// with the box it is in.
fn spinner(_: &Theme, s: &Look<SpinnerState>, _base: Style) -> Style {
    let side = match s.size {
        ControlSize::ExtraSmall => 12.0,
        ControlSize::Small | ControlSize::Medium => 16.0,
        ControlSize::Large => 24.0,
    };
    style()
        .size(side, side)
        .max_width(pct(100.0))
        .min_height(0.0)
        .flex_shrink(1.0)
        .rotate(s.turn)
}

/// A keyboard key: a small `bg-muted` chip with its label.
fn kbd_key(t: &Theme, s: &Look<KbdKeyState>, _base: Style) -> Style {
    let (fill, text) = if s.on_tooltip {
        let alpha = if t.mode() == ThemeMode::Dark {
            0.1
        } else {
            0.2
        };
        (BACKGROUND.with_alpha(alpha), BACKGROUND)
    } else {
        (MUTED, MUTED_FOREGROUND)
    };
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .gap(4.0)
        .height(20.0)
        .min_width(20.0)
        .padding_x(4.0)
        .border_radius(0.0)
        .background(fill)
        .color(text)
        .font_size(12.0)
        .font_weight(500)
        .text_wrap(false)
}

/// The 12 px box of the icon in a key or a badge.
fn small_icon() -> Style {
    style().size(12.0, 12.0).flex_shrink(0.0)
}

/// The colors of a badge's `variant`, at rest or while a pressable badge is
/// hovered: the fill, the text and the border.
fn badge_colors(dark: bool, variant: BadgeVariant, hovered: bool) -> (Color, Color, Color) {
    let clear = Color::TRANSPARENT;
    match variant {
        BadgeVariant::Default => (
            PRIMARY.with_alpha(if hovered { 0.8 } else { 1.0 }),
            PRIMARY_FOREGROUND,
            clear,
        ),
        BadgeVariant::Secondary => (
            SECONDARY.with_alpha(if hovered { 0.8 } else { 1.0 }),
            SECONDARY_FOREGROUND,
            clear,
        ),
        BadgeVariant::Destructive => {
            let (base, over) = if dark { (0.2, 0.3) } else { (0.1, 0.2) };
            let alpha = if hovered { over } else { base };
            (DESTRUCTIVE.with_alpha(alpha), DESTRUCTIVE, clear)
        }
        BadgeVariant::Outline => {
            if hovered {
                (MUTED, MUTED_FOREGROUND, BORDER)
            } else {
                (clear, FOREGROUND, BORDER)
            }
        }
        BadgeVariant::Ghost => {
            if hovered {
                (
                    MUTED.with_alpha(if dark { 0.5 } else { 1.0 }),
                    MUTED_FOREGROUND,
                    clear,
                )
            } else {
                (clear, FOREGROUND, clear)
            }
        }
        BadgeVariant::Link => (clear, PRIMARY, clear),
    }
}

/// badge.tsx: the variant's colors, and while pressable the hover colors,
/// the underline of a hovered link (a text decoration, which a state style
/// cannot change, so it follows `input`) and the wide focus ring.
fn badge_style(
    dark: bool,
    variant: BadgeVariant,
    pressable: bool,
    input: &PartState,
    padding: (f64, f64),
) -> Style {
    let (fill, fg, line) = badge_colors(dark, variant, false);
    let mut s = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .flex_shrink(0.0)
        .gap(4.0)
        .height(20.0)
        .padding_left(padding.0)
        .padding_right(padding.1)
        .border_radius(0.0)
        .border(1.0, line)
        .background(fill)
        .color(fg)
        .font_size(12.0)
        .font_weight(500)
        .text_wrap(false)
        .clip(true);
    if variant == BadgeVariant::Link && input.is_hovered() {
        s = s
            .text_decoration(TextDecorationLine::UNDERLINE)
            .text_underline_offset(4.0);
    }
    if !pressable {
        return s;
    }
    let (fill, fg, line) = badge_colors(dark, variant, true);
    let focus = if variant == BadgeVariant::Destructive {
        style()
            .border_color(DESTRUCTIVE.with_alpha(0.4))
            .outline(3.0, DESTRUCTIVE.with_alpha(if dark { 0.4 } else { 0.2 }))
    } else {
        wide_focus_ring()
    };
    s.cursor(Cursor::Pointer)
        .hover(style().background(fill).color(fg).border_color(line))
        .focus_visible(focus)
}

/// The badge's root, with room for a leading or a trailing icon.
fn badge_root(t: &Theme, s: &Look<BadgeState>, _base: Style) -> Style {
    let dark = t.mode() == ThemeMode::Dark;
    let badge = badge_style(
        dark,
        s.variant::<BadgeVariant>().unwrap_or_default(),
        s.actionable,
        &s.input,
        (
            if s.has_icon { 6.0 } else { 8.0 },
            if s.has_end { 6.0 } else { 8.0 },
        ),
    );
    if s.invalid {
        // `aria-invalid:border-destructive`; badge.tsx gives the ring no width.
        with_invalid(badge, dark, 0.0)
    } else {
        badge
    }
}

/// `flex-1 flex-col` centred in its region, with 24 px of room around it. A
/// border the caller adds is dashed.
fn empty_state_root(_: &Theme, _: &Look<EmptyStateState>, _base: Style) -> Style {
    style()
        .flex_grow(1.0)
        .border_style(BorderStyle::Dashed)
        .flex_direction(FlexDirection::Column)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .gap(8.0)
        .width(pct(100.0))
        .min_width(0.0)
        .padding(24.0)
        .border_radius(0.0)
        .color(FOREGROUND)
        .font_size(12.0)
        .text_align(TextAlign::Center)
        .text_wrap(TextWrap::Balance)
}

/// `text-sm font-medium`, 384 px at most.
fn empty_state_title(_: &Theme, _: &Look<EmptyStateState>, _base: Style) -> Style {
    style()
        .font_size(14.0)
        .line_height(20.0 / 14.0)
        .font_weight(500)
        .max_width(384.0)
}

/// `text-sm`, muted, 384 px at most.
fn empty_state_description(_: &Theme, _: &Look<EmptyStateState>, _base: Style) -> Style {
    style()
        .line_height(1.625)
        .color(MUTED_FOREGROUND)
        .max_width(384.0)
}

/// `EmptyMedia` with its default variant: the view as it is.
fn empty_state_media(_: &Theme, _: &Look<EmptyStateState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .flex_shrink(0.0)
        .margin_bottom(8.0)
}

/// `EmptyMedia` with the variant `icon`: a muted box of 32 px.
fn empty_state_icon(t: &Theme, s: &Look<EmptyStateState>, base: Style) -> Style {
    empty_state_media(t, s, base)
        .size(32.0, 32.0)
        .background(MUTED)
        .color(FOREGROUND)
}

/// The actions under the message: a column of `gap-2.5`, 384 px at most.
fn empty_state_actions(_: &Theme, _: &Look<EmptyStateState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .align_items(Align::Center)
        .gap(10.0)
        .width(pct(100.0))
        .max_width(384.0)
        .min_width(0.0)
        .font_size(12.0)
        .margin_top(8.0)
}

/// `relative grid` with the icon in its own column, and the tone's color.
fn alert_root(_: &Theme, s: &Look<AlertState>, _base: Style) -> Style {
    let columns = if s.has_icon {
        vec![Track::from(auto()), Track::minmax(0, Track::fr(1))]
    } else {
        vec![Track::minmax(0, Track::fr(1))]
    };
    let tint = match s.tone {
        Tone::Neutral => CARD_FOREGROUND,
        Tone::Info | Tone::Accent => color::ACCENT,
        Tone::Success => color::SUCCESS,
        Tone::Warning => color::WARNING,
        Tone::Danger => DESTRUCTIVE,
    };
    style()
        .display(Display::Grid)
        .grid_template_columns(columns)
        .align_items(Align::Start)
        .position(Position::Relative)
        .width(pct(100.0))
        .column_gap(8.0)
        .row_gap(2.0)
        .padding_left(10.0)
        .padding_y(8.0)
        .padding_right(if s.has_actions { 72.0 } else { 10.0 })
        .border(1.0, BORDER)
        .border_radius(0.0)
        .background(CARD)
        .font_size(12.0)
        .color(tint)
}

fn alert_title(_: &Theme, s: &Look<AlertState>, _base: Style) -> Style {
    style()
        .font_weight(500)
        .grid_row(1)
        .grid_column(if s.has_icon { 2 } else { 1 })
}

fn alert_description(_: &Theme, s: &Look<AlertState>, _base: Style) -> Style {
    style()
        .line_height(1.625)
        .color(if s.tone == Tone::Danger {
            DESTRUCTIVE.with_alpha(0.9)
        } else {
            MUTED_FOREGROUND
        })
        .grid_row(if s.has_title { 2 } else { 1 })
        .grid_column(if s.has_icon { 2 } else { 1 })
}

fn alert_icon(_: &Theme, _: &Look<AlertState>, _base: Style) -> Style {
    style()
        .flex_shrink(0.0)
        .grid_column(1)
        // `row-span-2`, whether or not both texts are there.
        .grid_row((1, 3))
}

/// `absolute top-[5px] right-[5px]`: the actions at the top right.
fn alert_actions(_: &Theme, _: &Look<AlertState>, _base: Style) -> Style {
    style()
        .position(Position::Absolute)
        .top(5.0)
        .right(5.0)
        .gap(4.0)
}

fn alert_content(_: &Theme, _: &Look<AlertState>, _base: Style) -> Style {
    style().grid_column((1, -1)).grid_row(4)
}

/// Installs the feedback parts of this module, and the avatar parts.
pub(crate) fn install(theme: Theme) -> Theme {
    let theme = install_toast(theme);
    // The reduced period of the busy spinner stays with its recipe (`with`
    // replaces the whole table).
    let theme = theme
        .with(SkeletonTheme::default().root(skeleton))
        .with(
            SpinnerTheme::default()
                .root(spinner)
                .glyph(Some("loader-circle".into()))
                .reduced_period(Some(1000.0)),
        )
        .with(
            KbdTheme::default()
                .key(kbd_key)
                .icon(|_, _, _| small_icon()),
        )
        .with(
            BadgeTheme::default()
                .root(badge_root)
                .icon(|_, _, _| small_icon()),
        )
        .with(
            EmptyStateTheme::default()
                .root(empty_state_root)
                .title(empty_state_title)
                .description(empty_state_description)
                .icon(empty_state_icon)
                .media(empty_state_media)
                .actions(empty_state_actions),
        )
        .with(
            AlertTheme::default()
                .root(alert_root)
                .title(alert_title)
                .description(alert_description)
                .icon(alert_icon)
                .actions(alert_actions)
                .content(alert_content),
        );
    crate::recipes_feedback_avatar::install(theme)
}
