//! Role: The Lyra attachment: a file chip with media, text, a status and actions.

use crate::recipe_parts::{disabled, sized_icon, tween};
use crate::scroll_fade::fade_x;
use crate::shimmer::shimmer;
use crate::variants::{AttachmentSize, AttachmentStatus};
use crate::{
    BORDER, CARD, CARD_FOREGROUND, DESTRUCTIVE, FOREGROUND, MUTED, MUTED_FOREGROUND, RING,
};
use kivact::component;
use kivact::custom::Caller;
use kivact::state::{Callback, IntoValue, Value, memo};
use kivact::style::{
    Align, BorderStyle, Cursor, FlexDirection, Justify, Overflow, Position, ScrollSnap,
    ScrollbarWidth, Style, TransitionProp, pct, style, use_theme,
};
use kivact::ui::{ControlSize, provide_control_size, spinner};
use kivact::view::{
    Children, Element, IntoView, Orientation, Role, ScrollAxes, View, dynamic, node, node_ref,
    scroll, text,
};

impl AttachmentSize {
    /// The side of the media square of a horizontal attachment.
    fn media(self) -> f64 {
        match self {
            Self::Default => 40.0,
            Self::Sm => 32.0,
            Self::Xs => 28.0,
        }
    }

    /// The gap between the media, the text and the actions.
    fn gap(self) -> f64 {
        match self {
            Self::Default => 8.0,
            Self::Sm => 10.0,
            Self::Xs => 6.0,
        }
    }

    /// The horizontal and vertical padding of the frame.
    fn padding(self, has_media: bool) -> (f64, f64) {
        match (self, has_media) {
            (Self::Default, true) => (6.0, 6.0),
            (Self::Default, false) => (8.0, 6.0),
            (Self::Sm | Self::Xs, true) => (4.0, 4.0),
            (Self::Sm | Self::Xs, false) => (6.0, 4.0),
        }
    }
}

impl AttachmentStatus {
    fn is_busy(self) -> bool {
        matches!(self, Self::Uploading | Self::Processing)
    }
}

/// What the styles of an [`Attachment`] read.
#[derive(Clone, Copy, PartialEq)]
struct Look {
    size: AttachmentSize,
    vertical: bool,
    status: AttachmentStatus,
    has_media: bool,
    has_text: bool,
}

/// A file chip (attachment.tsx): a frame around an icon or a picture, a title
/// with a description, and actions.
///
/// `title` names the file. `icon` shows a glyph on a muted square and `image` a
/// picture that fills it. `.description(..)` adds the second line. `actions` are
/// buttons, extra small by default; they stay apart from `on_press`, which makes
/// the rest of the attachment one button, or with `link` one link. With `hide_label` only the media
/// shows, and the title is its accessible name. In a row, an attachment takes the
/// width its style gives; a vertical one is 120 px wide (96 px without text).
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::icon_button;
/// use kivact_ui_basic as basic;
///
/// fn file() -> impl IntoView {
///     basic::attachment("report.pdf")
///         .icon(icon("file-text"))
///         .description("PDF · 2.4 MB")
///         .actions(icon_button("x", "Remove report.pdf"))
///         .on_press(|| println!("open"))
/// }
/// ```
#[component]
pub fn attachment(
    title: Value<String>,
    #[prop(default = AttachmentSize::Default)] size: Value<AttachmentSize>,
    #[prop(default = Orientation::Horizontal)] orientation: Value<Orientation>,
    #[prop(default = AttachmentStatus::Done)] status: Value<AttachmentStatus>,
    #[prop(default = false)] hide_label: bool,
    icon: Option<View>,
    image: Option<View>,
    actions: Option<Children>,
    on_press: Option<Callback<()>>,
    #[prop(default = false)] link: bool,
    #[caller] caller: Caller,
) -> impl Element {
    let (has_media, has_text) = (icon.is_some() || image.is_some(), !hide_label);
    let look = memo(move || Look {
        size: size.get(),
        vertical: orientation.get() == Orientation::Vertical,
        status: status.get(),
        has_media,
        has_text,
    });
    let is_disabled = caller.disabled().unwrap_or_else(|| false.into_value());
    let frame = node_ref();
    let focused = frame.focus_within();
    let content = has_text.then(|| content(title, caller.description(), look));
    let trigger = on_press.map(|press| {
        node()
            .role(if link { Role::Link } else { Role::Button })
            .name(title)
            .disabled(is_disabled)
            .focusable(true)
            .on_press(press)
            .style(
                style()
                    .position(Position::Absolute)
                    .inset(0.0)
                    .z_index(10)
                    .cursor(Cursor::Pointer),
            )
    });
    let pressable = trigger.is_some();
    node()
        .node_ref(frame)
        .role(Role::Group)
        .name(title)
        .base_style(move || {
            let s = frame_style(look.get());
            let s = if pressable {
                s.hover(style().background(MUTED.with_alpha(0.5)))
            } else {
                s
            };
            let s = if focused.get() {
                s.outline(1.0, RING.with_alpha(0.5))
            } else {
                s
            };
            if is_disabled.get() {
                s.merge(&disabled(&use_theme().get()))
            } else {
                s
            }
        })
        .child(icon.map(|icon| icon_media(icon, look)))
        .child(image.map(|image| {
            node()
                .style(move || media_style(look.get(), true))
                .child(image)
        }))
        .child(content)
        .child(actions.map(|actions| action_row(actions, look)))
        .child(trigger)
}

/// The title and the description.
fn content(
    title: Value<String>,
    description: Option<Value<String>>,
    look: Value<Look>,
) -> impl Element {
    let description = description.map(|description| {
        text(description).style(move || {
            // `text-xs` brings its own line height of 16 px.
            style()
                .margin_top(2.0)
                .line_height(16.0 / 12.0)
                .single_line()
                .color(if look.get().status == AttachmentStatus::Error {
                    DESTRUCTIVE.with_alpha(0.8)
                } else {
                    MUTED_FOREGROUND
                })
        })
    });
    node()
        .style(move || {
            style()
                .flex_direction(FlexDirection::Column)
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .min_width(0.0)
                .line_height(1.25)
                .padding_x(if look.get().vertical { 4.0 } else { 0.0 })
        })
        .child(
            shimmer(title)
                .active(move || look.get().status.is_busy())
                .style(style().font_weight(500)),
        )
        .child(description)
}

/// The buttons: after the text, or over the corner of a vertical attachment.
fn action_row(actions: Children, look: Value<Look>) -> impl Element {
    node()
        .style(move || {
            let s = style()
                .flex_direction(FlexDirection::Row)
                .align_items(Align::Center)
                .flex_shrink(0.0)
                .z_index(20);
            if look.get().vertical {
                s.position(Position::Absolute)
                    .top(12.0)
                    .right(12.0)
                    .gap(4.0)
            } else {
                s.position(Position::Relative)
            }
        })
        .child(provide_control_size(ControlSize::ExtraSmall, move || {
            actions.into_views()
        }))
}

/// `flex w-fit max-w-full border bg-card`: the frame in its state's border.
fn frame_style(look: Look) -> Style {
    let (pad_x, pad_y) = look.size.padding(look.has_media);
    let s = style()
        .position(Position::Relative)
        .flex_shrink(0.0)
        .max_width(pct(100.0))
        .gap(look.size.gap())
        .padding_x(pad_x)
        .padding_y(pad_y)
        .border(
            1.0,
            if look.status == AttachmentStatus::Error {
                DESTRUCTIVE.with_alpha(0.3)
            } else {
                BORDER
            },
        )
        .border_style(if look.status == AttachmentStatus::Idle {
            BorderStyle::Dashed
        } else {
            BorderStyle::Solid
        })
        .border_radius(0.0)
        .background(CARD)
        .color(CARD_FOREGROUND)
        .font_size(12.0)
        .transition(TransitionProp::Background, tween());
    if look.vertical {
        s.flex_direction(FlexDirection::Column)
            .width(if look.has_text { 120.0 } else { 96.0 })
    } else {
        s.flex_direction(FlexDirection::Row)
            .align_items(Align::Center)
            .min_width(160.0)
    }
}

/// `aspect-square bg-muted`: the square of the icon or the picture.
fn media_style(look: Look, is_image: bool) -> Style {
    let failed = look.status == AttachmentStatus::Error;
    let s = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .flex_shrink(0.0)
        .overflow(Overflow::Hidden)
        .background(if failed {
            DESTRUCTIVE.with_alpha(0.1)
        } else {
            MUTED
        })
        .color(if failed { DESTRUCTIVE } else { FOREGROUND });
    let s = if look.vertical {
        s.width(pct(100.0)).aspect_ratio(1.0)
    } else {
        s.size(look.size.media(), look.size.media())
    };
    if is_image && (failed || look.status.is_busy()) {
        s.opacity(0.6)
    } else {
        s
    }
}

/// The icon on its square; a spinner stands in for it while the file is sent.
fn icon_media(icon: View, look: Value<Look>) -> impl Element {
    let glyph = memo(move || match look.get() {
        Look { vertical: true, .. } => 24.0,
        Look {
            size: AttachmentSize::Xs,
            ..
        } => 14.0,
        _ => 16.0,
    });
    let uploading = memo(move || look.get().status == AttachmentStatus::Uploading);
    node()
        .style(move || media_style(look.get(), false))
        .child(sized_icon(icon, glyph).hidden(uploading))
        .child(dynamic(
            move || uploading.get(),
            move |uploading| uploading.then(|| sized_icon(spinner(), glyph)).into_view(),
        ))
}

/// Attachments in one row that scrolls sideways (`AttachmentGroup`), 12 px
/// apart. The row rests at the start of an attachment, and its edges fade while
/// more attachments are hidden past them.
#[component]
pub fn attachment_group(children: View) -> impl Element {
    let scroller = node_ref();
    let fade = fade_x(scroller);
    scroll(children)
        .axes(ScrollAxes::Horizontal)
        .node_ref(scroller)
        .style(move || {
            fade()
                .flex_direction(FlexDirection::Row)
                .gap(12.0)
                .min_width(0.0)
                .padding_y(4.0)
                .scroll_snap(ScrollSnap::Start)
                .scrollbar_width(ScrollbarWidth::None)
        })
}
