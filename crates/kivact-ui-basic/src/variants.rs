//! Role: The look, size and status types of the basic kit's components.
//!
//! One rule names them. The look of a part is given with `.variant(..)`. The
//! size and the status of a part of this kit are properties of their own,
//! `.size(..)` and `.status(..)`. A standard component of `kivact::ui` has
//! no property for what only this kit draws, so a size of the kit for it,
//! such as [`CardSize`], goes through `.variant(..)` too; a type of its own
//! keeps it apart from the look.

use kivact::Prop;

/// The width class of a standard alert dialog. Chosen with
/// `kivact::ui::dialog(..).variant(AlertDialogSize::Sm)`; other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum AlertDialogSize {
    /// 384 px wide; the media sits beside the text and the footer is right-aligned.
    #[default]
    Default,
    /// 320 px wide; everything is centered and the two buttons share the footer.
    Sm,
}

/// The tone of the media box of a standard alert dialog, which holds an
/// [`alert_dialog_media`](crate::alert_dialog_media()). Chosen with
/// `kivact::ui::dialog(..).variant(AlertDialogMediaVariant::Destructive)`; other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum AlertDialogMediaVariant {
    /// Muted.
    #[default]
    Default,
    /// Tinted destructive, for a question about something that is lost.
    Destructive,
}

/// The trigger of a standard `kivact::ui::select`. Chosen with
/// `kivact::ui::select(..).variant(SelectVariant::Native)`, or with
/// [`native_select`](crate::native_select); other themes ignore it and draw
/// the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum SelectVariant {
    /// select.tsx: the placeholder is muted.
    #[default]
    Default,
    /// native-select.tsx: the text keeps clear of the chevron, and the
    /// placeholder is an option like the others.
    Native,
}

/// The look of a standard `kivact::ui::badge` (badge.tsx `variant`). Chosen with
/// `kivact::ui::badge(..).variant(BadgeVariant::Outline)`; other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum BadgeVariant {
    /// Solid primary.
    #[default]
    Default,
    /// Secondary fill.
    Secondary,
    /// Tinted destructive.
    Destructive,
    /// Bordered, no fill.
    Outline,
    /// No fill; muted on hover.
    Ghost,
    /// Primary text, underlined on hover.
    Link,
}

/// Spacing of a standard card. Chosen with `kivact::ui::card(..).variant(CardSize::Sm)`;
/// other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum CardSize {
    /// 16 px of padding and between the regions.
    #[default]
    Default,
    /// 12 px.
    Sm,
}

/// The colors of a standard chat bubble (bubble.tsx `variant`). Chosen with
/// `kivact::ui::chat_bubble(..).variant(ChatBubbleVariant::Secondary)`; other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ChatBubbleVariant {
    /// Solid primary: the sender's own text.
    #[default]
    Default,
    /// Secondary fill.
    Secondary,
    /// Muted fill.
    Muted,
    /// A faint gray derived from the primary color.
    Tinted,
    /// Bordered on the background.
    Outline,
    /// A dashed outline: a reply offered to be picked with `on_press`.
    Suggestion,
    /// No fill, border or padding.
    Ghost,
    /// Tinted destructive.
    Destructive,
}

/// The two looks of a toggle: the variant of a `kivact::ui::toggle_button` and of
/// a standard `kivact::ui::toggle_group`. Chosen with `.variant(ToggleVariant::Outline)`;
/// other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ToggleVariant {
    /// Transparent.
    #[default]
    Default,
    /// With a 1 px `input` border.
    Outline,
}

/// The size of a standard code block. Chosen with `kivact::ui::code_block(..).variant(CodeBlockSize::Sm)`;
/// other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum CodeBlockSize {
    /// 14 px code.
    #[default]
    Default,
    /// 12 px code with less padding.
    Sm,
}

/// The tone of a standard code block. Chosen with
/// `kivact::ui::code_block(..).variant(CodeBlockVariant::Destructive)`;
/// other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum CodeBlockVariant {
    #[default]
    Default,
    /// A failure: the text and the border in the destructive color.
    Destructive,
}

/// The look of the legend of a [`field_set`](crate::field_set()). Chosen with
/// `basic::field_set(..).variant(FieldLegendVariant::Label)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum FieldLegendVariant {
    /// `text-sm`.
    #[default]
    Legend,
    /// `text-xs`, like a label.
    Label,
}

/// The frame of a standard item row (item.tsx `variant`). Chosen with
/// `kivact::ui::item_row(..).variant(ItemVariant::Outline)`, or on the item list for all its rows; other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ItemVariant {
    /// Transparent border.
    #[default]
    Default,
    /// Bordered.
    Outline,
    /// Muted fill.
    Muted,
}

/// The density of a standard item row (item.tsx `size`). Chosen with
/// `kivact::ui::item_row(..).variant(ItemSize::Sm)`, or on the item list for all its rows and the
/// gap between them; other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ItemSize {
    /// 12 px / 10 px padding and a 40 px image.
    #[default]
    Default,
    /// The same padding with a 32 px image.
    Sm,
    /// 10 px / 8 px padding, no gap under the title and a 24 px image.
    Xs,
}

/// What the media slot of a standard item row holds (item.tsx media `variant`). Chosen with
/// `kivact::ui::item_row(..).variant(ItemMediaVariant::Image)`; other themes ignore it and draw the standard look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ItemMediaVariant {
    /// An icon, or any view of its own size.
    #[default]
    Icon,
    /// A picture that fills the square of the row's [`ItemSize`].
    Image,
}

/// The look of a standard `kivact::ui::tabs` (tabs.tsx `variant`), given with
/// `.variant(..)`; other themes ignore it and draw the standard look.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn reports() -> impl IntoView {
///     let current = signal("overview");
///     tabs(
///         "Report sections",
///         vec![ListItem::new("overview", "Overview"), ListItem::new("reports", "Reports")],
///         current,
///     )
///     .variant(basic::TabsVariant::Line)
///     .content(|key| text(key))
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum TabsVariant {
    /// The selected tab stands out from a filled row (`variant="default"`).
    #[default]
    Default,
    /// No filled row, and a 2 px bar under the selected tab, or beside it
    /// when the tabs are vertical (`variant="line"`).
    Line,
}

/// The decoration of a [`marker`](crate::marker()) (marker.tsx `variant`), chosen
/// with `.variant(MarkerVariant::Separator)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum MarkerVariant {
    /// Plain muted text.
    #[default]
    Default,
    /// Rules fill the space on both sides of the content.
    Separator,
    /// A rule under the content.
    Border,
    /// Underlined text: with `on_press`, a link instead of a button.
    Link,
}

/// The size of an [`attachment`](crate::attachment()) (attachment.tsx `size`),
/// given with `.size(..)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum AttachmentSize {
    /// 40 px media.
    #[default]
    Default,
    /// 32 px media.
    Sm,
    /// 28 px media.
    Xs,
}

/// The progress of an [`attachment`](crate::attachment()) (attachment.tsx
/// `state`), given with `.status(..)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum AttachmentStatus {
    /// Added and complete.
    #[default]
    Done,
    /// Selected and not sent yet: a dashed border.
    Idle,
    /// Being sent: a spinner replaces the icon, a picture is dimmed and the
    /// title shimmers.
    Uploading,
    /// Received and being read: a picture is dimmed and the title shimmers.
    Processing,
    /// Failed: destructive colors.
    Error,
}

/// How the work a [`trace_line`](crate::trace_line()) stands for is going, given
/// with `.status(..)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum TraceStatus {
    /// It is done.
    #[default]
    Done,
    /// It is running: a band of light crosses the title.
    Running,
    /// It failed: the line is in the destructive color.
    Error,
    /// It has not started: the line is fainter.
    Pending,
}

impl kivact::ui::theme::Variant for AlertDialogSize {}
impl kivact::ui::theme::Variant for AlertDialogMediaVariant {}
impl kivact::ui::theme::Variant for SelectVariant {}
impl kivact::ui::theme::Variant for BadgeVariant {}
impl kivact::ui::theme::Variant for CardSize {}
impl kivact::ui::theme::Variant for ChatBubbleVariant {}
impl kivact::ui::theme::Variant for ToggleVariant {}
impl kivact::ui::theme::Variant for CodeBlockSize {}
impl kivact::ui::theme::Variant for CodeBlockVariant {}
impl kivact::ui::theme::Variant for FieldLegendVariant {}
impl kivact::ui::theme::Variant for ItemVariant {}
impl kivact::ui::theme::Variant for ItemSize {}
impl kivact::ui::theme::Variant for ItemMediaVariant {}
impl kivact::ui::theme::Variant for TabsVariant {}
impl kivact::ui::theme::Variant for MarkerVariant {}
