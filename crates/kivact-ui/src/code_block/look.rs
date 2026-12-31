//! Role: The code block recipe state, recipe table and default looks.
use crate::chat_thread::look::viewport;
use crate::look_common::{column, row};

use crate::recipe::Look;
use crate::recipe::recipe_table;
use kivact_core::geometry::{Edges, Size};
use kivact_core::style::{
    Align, FlexDirection, Length, LineHeight, Style, Theme, ThemeVar, pct, style,
};
use kivact_core::view::ReadingDirection;

/// The font size of a code block's code, in logical px.
pub static FONT_SIZE_VAR: ThemeVar<f64> = ThemeVar::new("code_block.font_size", 14.0);
/// [`FONT_SIZE_VAR`] as a length for a style.
pub const FONT_SIZE: Length = Length::var(&FONT_SIZE_VAR);

/// The line height of a code block's code, in logical px.
pub static LINE_HEIGHT_VAR: ThemeVar<f64> = ThemeVar::new("code_block.line_height", 22.0);
/// [`LINE_HEIGHT_VAR`] as a length for a style.
pub const LINE_HEIGHT: Length = Length::var(&LINE_HEIGHT_VAR);

/// How long a copy button shows its copied state, in milliseconds.
pub static COPY_FEEDBACK_MS_VAR: ThemeVar<f64> =
    ThemeVar::new("code_block.copy_feedback_ms", 2000.0);

pub(crate) fn code_root(t: &Theme, s: &Look<CodeBlockState>) -> Style {
    column(t, s)
        .border(1, kivact_core::style::color::BORDER)
        .border_radius(t.get(&kivact_core::style::radius::MD_VAR))
        .background(kivact_core::style::color::SURFACE)
        .color(kivact_core::style::color::TEXT)
}

pub(crate) fn code_header(t: &Theme, s: &Look<CodeBlockState>) -> Style {
    edge_row(t, s).padding(t.get(&kivact_core::style::space::SM_VAR))
}

/// A row that follows the reading direction.
pub(crate) fn edge_row(t: &Theme, s: &Look<CodeBlockState>) -> Style {
    row(t, s).flex_direction(if s.direction == ReadingDirection::Rtl {
        FlexDirection::RowReverse
    } else {
        FlexDirection::Row
    })
}

pub(crate) fn code_viewport(t: &Theme, s: &Look<CodeViewportState>) -> Style {
    viewport(t, s)
}

pub(crate) fn code_text(t: &Theme, s: &Look<CodeBlockState>) -> Style {
    style()
        .font_family("monospace")
        .font_size(FONT_SIZE)
        .line_height(LineHeight::px(t.get(&LINE_HEIGHT_VAR)))
        .text_wrap(s.wrapped)
        .flex_grow(1)
        .min_width(0)
}

pub(crate) fn code_gutter(t: &Theme, s: &Look<CodeBlockState>) -> Style {
    code_text(t, s)
        .flex_grow(0)
        .flex_shrink(0)
        .min_width(24)
        .text_wrap(false)
        .color(kivact_core::style::color::TEXT_MUTED)
        .text_align(kivact_core::style::TextAlign::End)
}

pub(crate) fn code_lines(t: &Theme, s: &Look<CodeBlockState>) -> Style {
    row(t, s)
        .align_items(Align::Start)
        .min_width(pct(100))
        .padding(t.get(&kivact_core::style::space::MD_VAR))
}

/// A band over the whole width of the code, its sign at the edge.
pub(crate) fn code_line(t: &Theme, s: &Look<CodeLineState>) -> Style {
    use kivact_core::style::color;
    let band = style()
        .left(0)
        .right(0)
        .padding_left(4)
        .font_family("monospace")
        .font_size(FONT_SIZE)
        .line_height(LineHeight::px(t.get(&LINE_HEIGHT_VAR)));
    match s.mark {
        CodeLineMark::Highlighted => band.background(color::SURFACE_ALT),
        CodeLineMark::Added => band
            .background(color::SUCCESS.with_alpha(0.15))
            .color(color::SUCCESS),
        CodeLineMark::Removed => band
            .background(color::DANGER.with_alpha(0.15))
            .color(color::DANGER),
    }
}

pub(crate) fn code_icon(_: &Theme, _: &Look<CodeBlockState>) -> Style {
    style().size(16, 16).flex_shrink(0)
}

/// The actions at the end of the header, or over the corner of a block without one.
pub(crate) fn code_actions(t: &Theme, s: &Look<CodeBlockState>) -> Style {
    let actions = edge_row(t, s).flex_shrink(0);
    let is_rtl = s.direction == ReadingDirection::Rtl;
    if !s.floating_actions {
        return if is_rtl {
            actions.margin_right(Length::Auto)
        } else {
            actions.margin_left(Length::Auto)
        };
    }
    let actions = if is_rtl {
        actions.left(8)
    } else {
        actions.right(8)
    };
    actions
        .position(kivact_core::style::Position::Absolute)
        .top(8)
        .opacity(if s.engaged { 1.0 } else { 0.0 })
}

/// The facts of a code block its recipes read.
#[derive(Clone, Debug, PartialEq)]
pub struct CodeBlockState {
    /// The reading direction around the block; the code itself reads left to right.
    pub direction: ReadingDirection,
    /// Whether the lines have numbers.
    pub numbered: bool,
    /// Whether long lines wrap.
    pub wrapped: bool,
    /// Whether the block can collapse, and whether it is.
    pub collapse: CodeCollapse,
    /// Whether the block has a header row.
    pub has_header: bool,
    /// Whether the block has a footer row.
    pub has_footer: bool,
    /// The block has actions and no header: they float over the code.
    pub floating_actions: bool,
    /// The pointer or the focus is inside the block.
    pub engaged: bool,
    /// The code itself has the keyboard focus.
    pub focus_visible: bool,
}

/// The facts the viewport's recipe reads, which change with every scroll step.
#[derive(Clone, Debug, PartialEq)]
pub struct CodeViewportState {
    /// The block around it.
    pub block: CodeBlockState,
    /// The code hidden past each edge of the viewport, in logical px.
    pub hidden: Edges<f64>,
    /// The size of the viewport, in logical px.
    pub size: Size,
}

/// The facts of a marked line.
#[derive(Clone, Debug, PartialEq)]
pub struct CodeLineState {
    /// Why the line is marked.
    pub mark: CodeLineMark,
    /// The block around it.
    pub block: CodeBlockState,
}

/// Why a line of a code block is marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeLineMark {
    /// Emphasized, by `.highlight_lines(..)`.
    Highlighted,
    /// Added, by `.added_lines(..)`.
    Added,
    /// Removed, by `.removed_lines(..)`.
    Removed,
}

impl CodeLineMark {
    /// The sign at the start of the line.
    pub fn sign(self) -> &'static str {
        match self {
            Self::Highlighted => "",
            Self::Added => "+",
            Self::Removed => "\u{2212}",
        }
    }
}

recipe_table! {
    /// Styles for the persistent parts of CodeBlock.
    CodeBlockTheme {
        root(root_recipe): CodeBlockState = code_root,
        header(header_recipe): CodeBlockState = code_header,
        title(title_recipe): CodeBlockState = edge_row,
        icon(icon_recipe): CodeBlockState = code_icon,
        language(language_recipe): CodeBlockState = crate::look_common::muted,
        actions(actions_recipe): CodeBlockState = code_actions,
        viewport(viewport_recipe): CodeViewportState = code_viewport,
        lines(lines_recipe): CodeBlockState = code_lines,
        line(line_recipe): CodeLineState = code_line,
        code(code_recipe): CodeBlockState = code_text,
        gutter(gutter_recipe): CodeBlockState = code_gutter,
        footer(footer_recipe): CodeBlockState = crate::look_common::row,
    }
}

/// Whether a code block can collapse and, if so, whether it shows all its code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeCollapse {
    /// The block cannot collapse.
    Fixed,
    /// The block can collapse and shows all its code.
    Expanded,
    /// The block is collapsed: to its header, or to its `.collapsed_height(..)`.
    Collapsed,
}
