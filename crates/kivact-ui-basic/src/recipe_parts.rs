//! Role: Helpers the basic recipes share: focus rings, popover and list surfaces.
//! The button look, the Lucide strokes and the pressable parts.

use crate::color::{
    ACCENT, ACCENT_FOREGROUND, BACKGROUND, BORDER, DESTRUCTIVE, FOREGROUND, INPUT, MUTED,
    MUTED_FOREGROUND, POPOVER, POPOVER_FOREGROUND, PRIMARY, PRIMARY_FOREGROUND, RING, SECONDARY,
    SECONDARY_FOREGROUND,
};
use kivact::custom::PartState;
use kivact::draw::{Draw, LineCap, LineJoin, Path, Stroke};
use kivact::geometry::Point;
use kivact::motion::{Easing, Transition};
use kivact::style::{
    Align, BackgroundClip, Color, FlexDirection, Justify, Paint, Shadow, Style, TextDecorationLine,
    Theme, ThemeMode, TransitionProp, color, control, pct, style,
};
use kivact::ui::ControlSize;
use kivact::view::{IntoView, Node, Placement, node};

/// A Lucide glyph as polylines in its 24-unit view box.
pub(crate) type Glyph = &'static [&'static [(f64, f64)]];

/// Lucide `check`.
pub(crate) const CHECK: Glyph = &[&[(20.0, 6.0), (9.0, 17.0), (4.0, 12.0)]];
/// Lucide `minus`.
pub(crate) const MINUS: Glyph = &[&[(5.0, 12.0), (19.0, 12.0)]];
/// Lucide `arrow-up`.
pub(crate) const ARROW_UP: Glyph = &[
    &[(5.0, 12.0), (12.0, 5.0), (19.0, 12.0)],
    &[(12.0, 19.0), (12.0, 5.0)],
];
/// Lucide `arrow-down`.
pub(crate) const ARROW_DOWN: Glyph = &[
    &[(5.0, 12.0), (12.0, 19.0), (19.0, 12.0)],
    &[(12.0, 5.0), (12.0, 19.0)],
];
/// Lucide `arrow-up-down`.
pub(crate) const ARROW_UP_DOWN: Glyph = &[
    &[(21.0, 16.0), (17.0, 20.0), (13.0, 16.0)],
    &[(17.0, 20.0), (17.0, 4.0)],
    &[(3.0, 8.0), (7.0, 4.0), (11.0, 8.0)],
    &[(7.0, 4.0), (7.0, 20.0)],
];

/// The monospace family of inline code and code blocks; the application registers the font.
pub(crate) const MONO: &str = "\"Geist Mono\", monospace";

/// `disabled:opacity-50`: the theme's disabled opacity, for the box around a
/// disabled input or label.
pub(crate) fn disabled(t: &Theme) -> Style {
    style().opacity(t.get(&control::DISABLED_OPACITY_VAR))
}

/// The theme's focus ring: the focus outline of the theme's width in
/// `--ring` at half opacity, for a part without a border of its own.
pub(crate) fn theme_ring(t: &Theme) -> Style {
    style().outline(t.focus_ring(), color::FOCUS)
}

/// `focus-visible:border-ring focus-visible:ring-1 focus-visible:ring-ring/50`:
/// the theme's focus ring with the border in `--ring`.
pub(crate) fn focus_ring(t: &Theme) -> Style {
    theme_ring(t).border_color(RING)
}

/// `focus-visible:border-ring focus-visible:ring-[3px] ring-ring/50`: the
/// wide ring of tabs, toggles and badges.
pub(crate) fn wide_focus_ring() -> Style {
    style()
        .border_color(RING)
        .outline(3.0, RING.with_alpha(0.5))
}

/// Tailwind's default transition: 150 ms, ease in and out.
pub(crate) fn tween() -> Transition {
    Transition::tween(150.0, Easing::CubicBezier(0.4, 0.0, 0.2, 1.0))
}

/// `transition-all`: every change of the look takes 150 ms.
pub(crate) fn animated(s: Style) -> Style {
    s.transition(TransitionProp::All, tween())
}

/// `transition-colors`: a change of the colors takes 150 ms.
pub(crate) fn animated_colors(s: Style) -> Style {
    s.transition(TransitionProp::Background, tween())
        .transition(TransitionProp::BorderColor, tween())
        .transition(TransitionProp::TextColor, tween())
}

/// Apply [`focus_ring`] while the focus is visible (`focus-visible:`).
pub(crate) fn with_focus(s: Style, t: &Theme) -> Style {
    s.focus_visible(focus_ring(t))
}

/// `bg-transparent dark:bg-input/30`: the fill of fields and outline controls.
pub(crate) fn field_fill(dark: bool) -> Color {
    if dark {
        INPUT.with_alpha(0.3)
    } else {
        Color::TRANSPARENT
    }
}

/// `aria-invalid:ring-destructive/20` (`/40` in the dark): the ring of a part
/// in error.
pub(crate) fn invalid_ring(dark: bool) -> Color {
    DESTRUCTIVE.with_alpha(if dark { 0.4 } else { 0.2 })
}

/// The `aria-invalid` border and ring of a control: `border-destructive`
/// (`/50` in the dark) and [`invalid_ring`].
pub(crate) fn invalid_edge(dark: bool) -> (Color, Color) {
    let border = if dark {
        DESTRUCTIVE.with_alpha(0.5)
    } else {
        DESTRUCTIVE
    };
    (border, invalid_ring(dark))
}

/// `s` with the `aria-invalid` border and ring `width` px wide, which win over
/// the focus ring of a control in error.
pub(crate) fn with_invalid(s: Style, dark: bool, width: f64) -> Style {
    let (border, ring) = invalid_edge(dark);
    let edge = style().border_color(border).outline(width, ring);
    s.merge(&edge).focus_visible(edge)
}

/// The box of a check mark, or with `round` of a radio dot: `size-4 border
/// border-input dark:bg-input/30`, filled with `primary` while `on`.
pub(crate) fn mark_box(dark: bool, on: bool, round: bool) -> Style {
    style()
        .size(16.0, 16.0)
        .flex_shrink(0.0)
        .border_radius(if round { 8.0 } else { 0.0 })
        .border(1.0, if on { PRIMARY } else { INPUT })
        .background(if on { PRIMARY } else { field_fill(dark) })
}

/// Draw the 14 px `glyph` of a [`mark_box`] with its corner at `origin`.
pub(crate) fn stroke_mark(d: &mut Draw, origin: Point, glyph: Glyph) {
    stroke_glyph(d, origin, 14.0, glyph, PRIMARY_FOREGROUND);
}

/// The states a choice card draws.
#[derive(Clone, Copy)]
pub(crate) struct ChoiceCard {
    pub(crate) selected: bool,
    pub(crate) disabled: bool,
    pub(crate) focus_visible: bool,
}

/// The frame of a choice card (a field or a radio option that is pressed as a
/// whole): `border`, `has-data-checked:border-primary/30 bg-primary/5` (`/20`
/// and `/10` in the dark), `hover:bg-muted/50`, and the focus ring while its
/// control has the visible focus.
pub(crate) fn choice_card(t: &Theme, s: Style, card: ChoiceCard) -> Style {
    let s = s.width(pct(100.0)).padding(8.0).border_radius(0.0);
    let s = if card.selected {
        let (line, fill) = if t.mode() == ThemeMode::Dark {
            (0.2, 0.1)
        } else {
            (0.3, 0.05)
        };
        s.border(1.0, PRIMARY.with_alpha(line))
            .background(PRIMARY.with_alpha(fill))
    } else {
        s.border(1.0, BORDER)
    };
    let s = if card.disabled {
        s
    } else {
        s.hover(style().background(MUTED.with_alpha(0.5)))
    };
    if card.focus_visible {
        s.merge(&focus_ring(t))
    } else {
        s
    }
}

/// Tailwind `shadow-md`.
pub(crate) fn shadow_md(s: Style) -> Style {
    s.shadow(Shadow::new(0.0, 4.0, 6.0, color::SHADOW).spread(-1.0))
        .shadow(Shadow::new(0.0, 2.0, 4.0, color::SHADOW).spread(-2.0))
}

/// Tailwind `shadow-lg`.
pub(crate) fn shadow_lg(s: Style) -> Style {
    s.shadow(Shadow::new(0.0, 10.0, 15.0, color::SHADOW).spread(-3.0))
        .shadow(Shadow::new(0.0, 4.0, 6.0, color::SHADOW).spread(-4.0))
}

/// A floating surface: `bg-popover text-popover-foreground ring-1 ring-foreground/10`.
pub(crate) fn popover_surface() -> Style {
    style()
        .background(POPOVER)
        .color(POPOVER_FOREGROUND)
        .outline(1.0, FOREGROUND.with_alpha(0.1))
        .border_radius(0.0)
        .font_size(12.0)
}

/// A row of a popup list: `gap-2 py-2 px-2 text-xs`, `bg-accent
/// text-accent-foreground` while `lit` (pointed at, focused or active).
pub(crate) fn list_row(lit: bool) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(8.0)
        .min_height(32.0)
        .padding_y(8.0)
        .padding_x(8.0)
        .border_radius(0.0)
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .text_wrap(false)
        .color(POPOVER_FOREGROUND);
    if lit {
        s.background(ACCENT).color(ACCENT_FOREGROUND)
    } else {
        s
    }
}

/// `bg-accent text-accent-foreground`: a popup row pointed at, focused or
/// active.
pub(crate) fn lit_row() -> Style {
    style().background(ACCENT).color(ACCENT_FOREGROUND)
}

/// A menu row's shortcut: `ml-auto text-xs tracking-widest`, muted unless
/// its row is `lit`.
pub(crate) fn menu_shortcut(lit: bool) -> Style {
    style()
        .margin_left(16.0)
        .font_size(12.0)
        .letter_spacing(1.2)
        .color(if lit {
            ACCENT_FOREGROUND
        } else {
            MUTED_FOREGROUND
        })
}

/// Stroke `glyph` into the square at `origin` with side `side`, as Lucide
/// draws it (2 units wide, round caps and joins).
pub(crate) fn stroke_glyph(d: &mut Draw, origin: Point, side: f64, glyph: Glyph, color: Color) {
    let k = side / 24.0;
    let stroke = Stroke::new(2.0 * k)
        .cap(LineCap::Round)
        .join(LineJoin::Round);
    for line in glyph {
        let mut path = Path::new();
        for (i, (x, y)) in line.iter().enumerate() {
            let at = Point::new(origin.x + x * k, origin.y + y * k);
            path = if i == 0 {
                path.move_to(at)
            } else {
                path.line_to(at)
            };
        }
        d.stroke_path(&path, &stroke, color);
    }
}

/// Lucide `loader-circle` turned by `phase` (0 to 1) in the square at `origin`.
pub(crate) fn stroke_loader(d: &mut Draw, origin: Point, side: f64, phase: f64, color: Color) {
    let k = side / 24.0;
    let start = phase * 360.0;
    let path = Path::new().arc(
        Point::new(origin.x + 12.0 * k, origin.y + 12.0 * k),
        9.0 * k,
        start,
        start + 288.0,
        false,
    );
    d.stroke_path(
        &path,
        &Stroke::new(2.0 * k)
            .cap(LineCap::Round)
            .join(LineJoin::Round),
        color,
    );
}

/// The look of a button: one per core variant, the six of button.tsx.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ButtonLook {
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
    Link,
}

impl ButtonLook {
    pub(crate) fn of(variant: kivact::ui::ButtonVariant) -> Self {
        match variant {
            kivact::ui::ButtonVariant::Primary => ButtonLook::Default,
            kivact::ui::ButtonVariant::Outline => ButtonLook::Outline,
            kivact::ui::ButtonVariant::Secondary => ButtonLook::Secondary,
            kivact::ui::ButtonVariant::Ghost => ButtonLook::Ghost,
            kivact::ui::ButtonVariant::Danger => ButtonLook::Destructive,
            kivact::ui::ButtonVariant::Link => ButtonLook::Link,
        }
    }

    /// The text (and icon) color of the look; `None` keeps the color of the
    /// text around the button, such as the muted one of an input group's
    /// adornment, until the button is hovered or its popup is open.
    pub(crate) fn foreground(self) -> Option<Color> {
        match self {
            ButtonLook::Default => Some(PRIMARY_FOREGROUND),
            ButtonLook::Outline | ButtonLook::Ghost => None,
            ButtonLook::Secondary => Some(SECONDARY_FOREGROUND),
            ButtonLook::Destructive => Some(DESTRUCTIVE),
            ButtonLook::Link => Some(PRIMARY),
        }
    }
}

/// Height, horizontal padding, gap and icon side of a button size.
pub(crate) fn metrics(size: ControlSize) -> (f64, f64, f64, f64) {
    match size {
        ControlSize::ExtraSmall => (24.0, 8.0, 4.0, 12.0),
        ControlSize::Small => (28.0, 10.0, 4.0, 14.0),
        ControlSize::Medium => (32.0, 10.0, 6.0, 16.0),
        ControlSize::Large => (36.0, 10.0, 6.0, 16.0),
    }
}

/// The look of a button that a component draws for itself (a close, a page, a
/// jump button): its recipe gets the component's state, not the button's
/// input, so it draws every look but the underline of a hovered link.
pub(crate) fn part_button(t: &Theme, look: ButtonLook, size: ControlSize) -> Style {
    button_look(t, look, size, None)
}

/// [`part_button`] as a square of `side` px around its icon.
pub(crate) fn part_icon_button(t: &Theme, look: ButtonLook, size: ControlSize, side: f64) -> Style {
    part_button(t, look, size)
        .size(side, side)
        .min_width(side)
        .padding(0.0)
}

/// [`trigger_style`] for a plain button (not a popup trigger).
pub(crate) fn button_style(
    t: &Theme,
    look: ButtonLook,
    size: ControlSize,
    input: &PartState,
) -> Style {
    trigger_style(t, look, size, input, None)
}

/// A fill that stops inside the border (`bg-clip-padding`), so that a
/// transparent border shows what is behind the button.
fn inner_fill(color: Color) -> Paint {
    Paint::from(color).clip(BackgroundClip::PaddingBox)
}

/// The complete button style of `look` at `size` for the actual input state.
/// `expanded` is `Some(open)` for a popup or disclosure trigger, which does not
/// move while pressed and, open, takes the muted fill of an outline or ghost
/// button (`aria-expanded:bg-muted`).
pub(crate) fn trigger_style(
    t: &Theme,
    look: ButtonLook,
    size: ControlSize,
    input: &PartState,
    expanded: Option<bool>,
) -> Style {
    let s = button_look(t, look, size, expanded);
    if look == ButtonLook::Link && input.is_hovered() && !input.is_disabled() {
        s.text_decoration(TextDecorationLine::UNDERLINE)
    } else {
        s
    }
}

/// [`trigger_style`] without the underline of a hovered link.
fn button_look(t: &Theme, look: ButtonLook, size: ControlSize, expanded: Option<bool>) -> Style {
    let (height, pad, gap, _) = metrics(size);
    let dark = t.mode() == ThemeMode::Dark;
    let s = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .flex_shrink(0.0)
        .gap(gap)
        .height(height)
        .padding_x(pad)
        .border_radius(0.0)
        .border(1.0, Color::TRANSPARENT)
        // `text-xs`: 12 px on a 16 px line, whatever line height the
        // button's parent sets (a card body's `text-xs/relaxed`).
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .font_weight(500)
        .text_wrap(false);
    let s = animated(s);
    let open = expanded == Some(true);
    let s = match look.foreground() {
        Some(color) => s.color(color),
        None if open => s.color(FOREGROUND),
        None => s,
    };
    let s = if expanded.is_none() {
        s.active(style().translate_y(1.0))
    } else {
        s
    };
    let s = match look {
        ButtonLook::Default => s
            .background(inner_fill(PRIMARY))
            .hover(style().background(inner_fill(PRIMARY.with_alpha(0.8)))),
        ButtonLook::Outline => {
            let (fill, hover) = if dark {
                (INPUT.with_alpha(0.3), INPUT.with_alpha(0.5))
            } else {
                (BACKGROUND, MUTED)
            };
            s.background(inner_fill(if open { MUTED } else { fill }))
                .border_color(if dark { INPUT } else { BORDER })
                .hover(style().background(inner_fill(hover)).color(FOREGROUND))
        }
        ButtonLook::Secondary => s
            .background(inner_fill(SECONDARY))
            .hover(style().background(inner_fill(SECONDARY.mix(FOREGROUND, 0.05, t)))),
        ButtonLook::Ghost => {
            let hover = if dark { MUTED.with_alpha(0.5) } else { MUTED };
            s.background(inner_fill(if open { MUTED } else { Color::TRANSPARENT }))
                .hover(style().background(inner_fill(hover)).color(FOREGROUND))
        }
        ButtonLook::Destructive => {
            let (fill, hover) = if dark { (0.2, 0.3) } else { (0.1, 0.2) };
            s.background(inner_fill(DESTRUCTIVE.with_alpha(fill)))
                .hover(style().background(inner_fill(DESTRUCTIVE.with_alpha(hover))))
        }
        ButtonLook::Link => s
            .background(inner_fill(Color::TRANSPARENT))
            .text_underline_offset(4.0),
    };
    if look == ButtonLook::Destructive {
        let ring = DESTRUCTIVE.with_alpha(if dark { 0.4 } else { 0.2 });
        s.focus_visible(
            style()
                .border_color(DESTRUCTIVE.with_alpha(0.4))
                .outline(1.0, ring),
        )
    } else {
        with_focus(s, t)
    }
}

/// The layer behind a modal: `fixed inset-0 bg-black/10 backdrop-blur-xs`.
pub(crate) fn scrim_style() -> Style {
    style()
        .position(kivact::style::Position::Fixed)
        .inset(0.0)
        .background(color::OVERLAY)
        .backdrop_blur(4.0)
}

/// `animate-in fade-in-0` and out again over `ms`.
pub(crate) fn fade(s: Style, ms: f64, easing: Easing) -> Style {
    let gone = style().opacity(0.0);
    s.enter(gone.clone())
        .exit(gone)
        .transition(TransitionProp::Opacity, Transition::tween(ms, easing))
}

/// A title: `text-sm font-medium` in the popover foreground.
pub(crate) fn title_style() -> Style {
    style()
        .font_size(14.0)
        .font_weight(500)
        .line_height(20.0 / 14.0)
        .color(POPOVER_FOREGROUND)
}

/// A description: `text-xs/relaxed text-muted-foreground`.
pub(crate) fn description_style() -> Style {
    style()
        .font_size(12.0)
        .line_height(1.625)
        .color(MUTED_FOREGROUND)
}

/// The ghost `icon-sm` close button's box, `top` and `right` px inside the
/// corner of its panel, for the input state `input`.
pub(crate) fn close_box(t: &Theme, input: &PartState, top: f64, right: f64) -> Style {
    button_style(t, ButtonLook::Ghost, ControlSize::Small, input)
        .position(kivact::style::Position::Absolute)
        .top(top)
        .right(right)
        .size(28.0, 28.0)
        .padding(0.0)
}

/// What the look of a toggle depends on.
#[derive(Clone, Copy)]
pub(crate) struct ToggleLook {
    pub(crate) outline: bool,
    pub(crate) size: ControlSize,
    pub(crate) pressed: bool,
    /// It stands in a group without spacing.
    pub(crate) joined: bool,
}

/// toggle.tsx: `inline-flex center gap-1 text-xs font-medium`, muted when on,
/// with the wide ring while the focus is visible.
pub(crate) fn toggle_style(look: ToggleLook) -> Style {
    let height = match look.size {
        ControlSize::ExtraSmall | ControlSize::Small => 28.0,
        ControlSize::Medium => 32.0,
        ControlSize::Large => 36.0,
    };
    // `px-2.5`, and `px-2` in a group with no spacing.
    let side = if look.joined { 8.0 } else { 10.0 };
    animated(style())
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .gap(4.0)
        .flex_shrink(0.0)
        .min_height(height)
        .min_width(height)
        .padding_x(side)
        .border_radius(0.0)
        .border(if look.outline { 1.0 } else { 0.0 }, INPUT)
        .font_size(12.0)
        .font_weight(500)
        .text_wrap(false)
        .background(if look.pressed {
            MUTED
        } else {
            Color::TRANSPARENT
        })
        .hover(style().background(MUTED).color(FOREGROUND))
        // The focused item of a group draws its ring over its neighbours.
        .focus_visible(wide_focus_ring().z_index(1))
}

/// Show `view` (a 16 px icon) at `to` pixels: the layout box is `to` wide and the glyph is scaled.
#[track_caller]
pub(crate) fn sized_icon(view: impl IntoView, to: impl kivact::state::IntoValue<f64>) -> Node {
    let to = to.into_value();
    let from = 16.0;
    node()
        .style(move || {
            style()
                .size(from, from)
                .margin((to.get() - from) / 2.0)
                .flex_shrink(0.0)
                .scale(to.get() / from)
        })
        .child(view)
}

/// `animate-in fade-in-0 zoom-in-95 slide-in-from-<side>-2 duration-100`: how a
/// popup on `side` of its trigger opens, and closes with the slide left out.
/// `Placement::Center` (a dialog) has no slide at all.
pub(crate) fn popup_motion(s: Style, side: Placement) -> Style {
    const FAR: f64 = 8.0;
    let closed = style().opacity(0.0).scale(0.95);
    let (x, y) = match side {
        Placement::Below => (0.0, -FAR),
        Placement::Above => (0.0, FAR),
        Placement::Start => (FAR, 0.0),
        Placement::End => (-FAR, 0.0),
        Placement::Center => (0.0, 0.0),
    };
    // It grows from the edge that touches the trigger.
    let (origin_x, origin_y) = match side {
        Placement::Below => (50.0, 0.0),
        Placement::Above => (50.0, 100.0),
        Placement::Start => (100.0, 50.0),
        Placement::End => (0.0, 50.0),
        Placement::Center => (50.0, 50.0),
    };
    s.transform_origin(pct(origin_x), pct(origin_y))
        .enter(closed.clone().translate(x, y))
        .exit(closed)
        .transition(TransitionProp::All, Transition::tween(100.0, Easing::Ease))
}

/// The heading over a group of options: `px-2 py-2 text-xs text-muted-foreground`.
pub(crate) fn group_label_style() -> Style {
    style()
        .padding(8.0)
        .font_size(12.0)
        .text_wrap(false)
        .color(MUTED_FOREGROUND)
}

/// The line between two groups of a list: `h-px bg-border`.
pub(crate) fn list_separator() -> Style {
    style().height(1.0).flex_shrink(0.0).background(BORDER)
}

/// A row of a table: `border-b transition-colors hover:bg-muted/50
/// data-[state=selected]:bg-muted`.
pub(crate) fn table_row() -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .border_bottom(1.0, BORDER)
        .transition(TransitionProp::Background, tween())
        .hover(style().background(MUTED.with_alpha(0.5)))
        .selected(style().background(MUTED))
}

/// The header cell of a table: `h-10 px-2 font-medium text-foreground`.
pub(crate) fn table_head() -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .height(40.0)
        .padding_x(8.0)
        .text_wrap(false)
        .font_weight(500)
        .color(FOREGROUND)
}

/// A cell of a table: `p-2 align-middle whitespace-nowrap`.
pub(crate) fn table_cell() -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .padding(8.0)
        .text_wrap(false)
}

/// The popup list of select, menus, comboboxes and native selects:
/// [`popover_surface`] with `shadow-md` and no padding.
pub(crate) fn surface_style() -> Style {
    shadow_md(popover_surface()).flex_direction(FlexDirection::Column)
}

/// An option row of a list popup: [`list_row`] with `pr-8`, leaving room
/// for the `check` at the right, lit while active, pointed at or focused.
pub(crate) fn option_row(active: bool) -> Style {
    list_row(active)
        .padding_right(32.0)
        .hover(lit_row())
        .focus(lit_row())
}
