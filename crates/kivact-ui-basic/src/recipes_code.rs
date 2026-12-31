//! Role: Lyra recipes of the code block and its marked lines.

use crate::color::{BACKGROUND, BORDER, DESTRUCTIVE, FOREGROUND, INPUT, MUTED, MUTED_FOREGROUND};
use crate::recipe_parts::{MONO, field_fill, focus_ring, theme_ring};
use crate::scroll_fade::fade_edges;
use crate::variants::{CodeBlockSize, CodeBlockVariant};
use kivact::style::{
    Align, Color, FlexDirection, Justify, Length, LineHeight, Position, Style, TextAlign, Theme,
    ThemeMode, pct, style,
};
use kivact::ui::theme::{
    CodeBlockState, CodeBlockTheme, CodeLineState, CodeViewportState, Look, code_block,
};
use kivact::ui::{CodeCollapse, CodeLineMark};
use kivact::view::ReadingDirection;

/// The padding of the block's size.
fn inset<S>(s: &Look<S>) -> f64 {
    match s.variant::<CodeBlockSize>().unwrap_or_default() {
        CodeBlockSize::Default => 12.0,
        CodeBlockSize::Sm => 8.0,
    }
}

fn is_destructive<S>(s: &Look<S>) -> bool {
    s.variant::<CodeBlockVariant>() == Some(CodeBlockVariant::Destructive)
}

/// `relative flex w-full min-w-0 flex-col overflow-hidden border border-input
/// dark:bg-input/30`, `border-destructive/30 text-destructive` when
/// destructive, and the focus ring while the code has the visible focus.
fn root(t: &Theme, s: &Look<CodeBlockState>, _base: Style) -> Style {
    let dark = t.mode() == ThemeMode::Dark;
    let frame = style()
        .position(Position::Relative)
        .flex_direction(FlexDirection::Column)
        .width(pct(100.0))
        .min_width(0.0)
        .clip(true);
    let frame = if is_destructive(s) {
        let alpha = if dark { 0.4 } else { 0.3 };
        frame
            .border(1.0, DESTRUCTIVE.with_alpha(alpha))
            .color(DESTRUCTIVE)
    } else {
        frame
            .border(1.0, INPUT)
            .background(field_fill(dark))
            .color(FOREGROUND)
    };
    match (s.focus_visible, is_destructive(s)) {
        (false, _) => frame,
        (true, false) => frame.merge(&focus_ring(t)),
        (true, true) => frame.merge(&theme_ring(t)),
    }
}

/// The color of the header and the footer.
fn row_color(s: &Look<CodeBlockState>) -> Color {
    if is_destructive(s) {
        DESTRUCTIVE
    } else {
        MUTED_FOREGROUND
    }
}

/// The direction of a row that follows the reading direction.
fn row_direction(s: &Look<CodeBlockState>) -> FlexDirection {
    if s.direction == ReadingDirection::Rtl {
        FlexDirection::RowReverse
    } else {
        FlexDirection::Row
    }
}

/// A row above or below the code: `flex min-w-0 shrink-0 items-center gap-2 px-3`.
fn edge_row(s: &Look<CodeBlockState>) -> Style {
    style()
        .flex_direction(row_direction(s))
        .align_items(Align::Center)
        .min_width(0.0)
        .flex_shrink(0.0)
        .gap(8.0)
        .padding_x(inset(s))
        .color(row_color(s))
}

fn header(_: &Theme, s: &Look<CodeBlockState>, _base: Style) -> Style {
    edge_row(s).padding_top(inset(s))
}

/// `min-w-0 truncate font-sans text-xs font-medium text-foreground`, its icon
/// 14 px with 6 px after it.
fn title(t: &Theme, s: &Look<CodeBlockState>, _base: Style) -> Style {
    style()
        .flex_direction(row_direction(s))
        .align_items(Align::Center)
        .min_width(0.0)
        .gap(6.0)
        .font_size(12.0)
        .line_height(LineHeight::px(16.0))
        .font_weight(500)
        .color(if is_destructive(s) {
            DESTRUCTIVE
        } else {
            FOREGROUND
        })
        .focus_visible(focus_ring(t))
}

fn icon(_: &Theme, _: &Look<CodeBlockState>, _base: Style) -> Style {
    style().size(14.0, 14.0).flex_shrink(0.0)
}

fn language(_: &Theme, _: &Look<CodeBlockState>, _base: Style) -> Style {
    style()
        .font_size(12.0)
        .line_height(LineHeight::px(16.0))
        .flex_shrink(0.0)
}

/// `-my-1 ms-auto -me-1.5 gap-1` in the header; over the code
/// `absolute end-2 top-2`, shown while the pointer or the focus is in the block.
fn actions(_: &Theme, s: &Look<CodeBlockState>, _base: Style) -> Style {
    let is_rtl = s.direction == ReadingDirection::Rtl;
    let row = style()
        .flex_direction(row_direction(s))
        .align_items(Align::Center)
        .flex_shrink(0.0)
        .gap(4.0)
        .color(row_color(s));
    if !s.floating_actions {
        let row = row.margin_y(-4.0);
        return if is_rtl {
            row.margin_left(-6.0).margin_right(Length::Auto)
        } else {
            row.margin_right(-6.0).margin_left(Length::Auto)
        };
    }
    let inset = if inset(s) < 12.0 { 6.0 } else { 8.0 };
    let row = if is_rtl {
        row.left(inset)
    } else {
        row.right(inset)
    };
    row.position(Position::Absolute)
        .top(inset)
        .background(BACKGROUND)
        .outline(1.0, FOREGROUND.with_alpha(0.1))
        .opacity(if s.engaged { 1.0 } else { 0.0 })
        .transition(
            kivact::style::TransitionProp::Opacity,
            kivact::motion::Transition::tween(150.0, kivact::motion::Easing::EaseInOut),
        )
}

/// The scroller of the code, with a fade at the edges with more code.
fn viewport(_: &Theme, s: &Look<CodeViewportState>, _base: Style) -> Style {
    let is_tall = s.block.wrapped || s.hidden.top + s.hidden.bottom > 0.0;
    fade_edges(s.hidden, s.size, !is_tall)
        .min_height(0.0)
        .min_width(0.0)
        .scrollbar_width(if s.block.collapse == CodeCollapse::Collapsed {
            0.0
        } else {
            10.0
        })
        .scrollbar_color(BORDER, Color::TRANSPARENT)
}

/// The numbers and the code, `gap-x-3` apart, over the bands of marked lines:
/// `px-3 py-3`, 8 px next to a header or a footer (6 under the header of a
/// small block).
fn lines(_: &Theme, s: &Look<CodeBlockState>, _base: Style) -> Style {
    let pad = inset(s);
    let under_header = if pad < 12.0 { 6.0 } else { 8.0 };
    style()
        .padding_x(pad)
        .padding_top(if s.has_header { under_header } else { pad })
        .padding_bottom(if s.has_footer { 8.0 } else { pad })
        .position(Position::Relative)
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Start)
        .gap(12.0)
        .min_width(pct(100.0))
}

/// The monospace text of a block, `font-mono leading-relaxed`: in the theme's
/// `code_block` size, or in 12 px in the small size.
fn code_text<S>(t: &Theme, s: &Look<S>) -> Style {
    let (font, line) = match s.variant::<CodeBlockSize>().unwrap_or_default() {
        CodeBlockSize::Default => (
            t.get(&code_block::FONT_SIZE_VAR),
            t.get(&code_block::LINE_HEIGHT_VAR),
        ),
        CodeBlockSize::Sm => (12.0, 12.0 * 1.625),
    };
    style()
        .font_family(MONO)
        .font_size(font)
        .line_height(LineHeight::px(line))
}

/// The band of a marked line, from edge to edge, with its sign 4 px from the
/// edge.
fn line(t: &Theme, s: &Look<CodeLineState>, _base: Style) -> Style {
    let (fill, sign) = match s.mark {
        CodeLineMark::Highlighted | CodeLineMark::Added => (MUTED, MUTED_FOREGROUND),
        CodeLineMark::Removed => (DESTRUCTIVE.with_alpha(0.1), DESTRUCTIVE),
    };
    code_text(t, s)
        .left(0.0)
        .right(0.0)
        .padding_left(4.0)
        .background(fill)
        .color(sign)
}

fn code(t: &Theme, s: &Look<CodeBlockState>, _base: Style) -> Style {
    code_text(t, s)
        .flex_grow(1.0)
        .min_width(0.0)
        .flex_shrink(if s.wrapped { 1.0 } else { 0.0 })
        .text_wrap(s.wrapped)
}

/// The line numbers: `min-w-6 text-end text-muted-foreground`.
fn gutter(t: &Theme, s: &Look<CodeBlockState>, _base: Style) -> Style {
    code_text(t, s)
        .flex_shrink(0.0)
        .min_width(24.0)
        .text_align(TextAlign::End)
        .text_wrap(false)
        .color(MUTED_FOREGROUND)
}

fn footer(_: &Theme, s: &Look<CodeBlockState>, _base: Style) -> Style {
    let row = edge_row(s).padding_bottom(inset(s));
    if s.collapse == CodeCollapse::Fixed {
        row
    } else {
        row.justify_content(Justify::Center)
    }
}

/// Installs the code block's parts.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(
        CodeBlockTheme::default()
            .root(root)
            .header(header)
            .title(title)
            .icon(icon)
            .language(language)
            .actions(actions)
            .viewport(viewport)
            .lines(lines)
            .line(line)
            .code(code)
            .gutter(gutter)
            .footer(footer),
    )
}
