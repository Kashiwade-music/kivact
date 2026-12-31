//! Role: The chat bubble recipe state, recipe table and default looks.

use crate::chat_message::look::{ChatAlign, ChatSender};
use crate::look_common::column;
use crate::recipe::Look;
use crate::recipe::recipe_table;
use kivact_core::custom::PartState;
use kivact_core::style::{Align, Position, Style, Theme, color, pct, radius, space, style};
use kivact_core::view::Variant;
use kivact_macros::Prop;

/// The facts a bubble's recipes read.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatBubbleState {
    /// The participant of the message around the bubble.
    pub sender: ChatSender,
    /// The side of the conversation the bubble sits on.
    pub align: ChatAlign,
    /// Its place in a run of bubbles from one participant.
    pub group: ChatBubbleGroup,
    /// The edge the reactions sit over.
    pub reactions_side: ChatReactionsSide,
    /// The end of that edge the reactions sit at.
    pub reactions_align: ChatAlign,
    /// Whether the bubble has a row of reactions.
    pub has_reactions: bool,
    /// Whether that row holds controls (`.actions(..)`), which bring their own padding.
    pub has_actions: bool,
    /// Whether the bubble is a button (`.on_press(..)`).
    pub is_pressable: bool,
    /// The pointer and focus state of a pressable bubble.
    pub input: PartState,
}

impl ChatBubbleState {
    /// Whether something sits over the bubble's edge.
    pub fn has_edge_row(&self) -> bool {
        self.has_reactions || self.has_actions
    }
}

recipe_table! {
    /// Styles for the persistent parts of ChatBubble.
    ChatBubbleTheme {
        root(root_recipe): ChatBubbleState = root,
        content(content_recipe): ChatBubbleState = content,
        reactions(reactions_recipe): ChatBubbleState = reactions,
    }
}

/// A built-in bubble appearance, interpreted by recipes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Prop)]
pub enum BubbleVariant {
    /// A filled, padded bubble.
    #[default]
    Filled,
    /// The content alone, without a fill or padding.
    Plain,
}

impl Variant for BubbleVariant {}

/// The place of a bubble in a run of bubbles from the same participant, which
/// a theme may join by their corners.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Prop)]
pub enum ChatBubbleGroup {
    /// A bubble on its own.
    #[default]
    Single,
    /// The first of a run.
    First,
    /// Neither the first nor the last of a run.
    Middle,
    /// The last of a run.
    Last,
}

impl ChatBubbleGroup {
    /// The place of item `index` in a run of `count` bubbles.
    pub fn of(index: usize, count: usize) -> Self {
        match (index == 0, index + 1 >= count) {
            (true, true) => Self::Single,
            (true, false) => Self::First,
            (false, true) => Self::Last,
            (false, false) => Self::Middle,
        }
    }

    /// Whether a bubble of the same participant sits above.
    pub fn is_joined_above(self) -> bool {
        matches!(self, Self::Middle | Self::Last)
    }

    /// Whether a bubble of the same participant sits below.
    pub fn is_joined_below(self) -> bool {
        matches!(self, Self::First | Self::Middle)
    }
}

/// The edge a bubble's reactions overlap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Prop)]
pub enum ChatReactionsSide {
    /// Over the top edge.
    Top,
    /// Over the bottom edge.
    #[default]
    Bottom,
}

fn root(_: &Theme, s: &Look<ChatBubbleState>) -> Style {
    let base = style()
        .position(Position::Relative)
        .align_self(match s.align {
            ChatAlign::Start => Align::Start,
            ChatAlign::End => Align::End,
        })
        .min_width(0)
        .max_width(pct(85));
    match s.reactions_side {
        _ if !s.has_edge_row() => base,
        ChatReactionsSide::Top => base.margin_top(18),
        ChatReactionsSide::Bottom => base.margin_bottom(18),
    }
}

fn content(t: &Theme, s: &Look<ChatBubbleState>) -> Style {
    let base = column(t, s).color(color::TEXT);
    let base = if s.is_pressable {
        base.cursor(kivact_core::style::Cursor::Pointer)
            .focus_visible(style().outline(t.focus_ring(), color::ACCENT))
    } else {
        base
    };
    if s.variant::<BubbleVariant>() == Some(BubbleVariant::Plain) {
        return base;
    }
    let corner = |joined: bool| {
        if joined { 0.0 } else { t.get(&radius::MD_VAR) }
    };
    let (above, below) = (
        corner(s.group.is_joined_above()),
        corner(s.group.is_joined_below()),
    );
    base.padding(t.get(&space::MD_VAR))
        .border_radius_corners(above, above, below, below)
        .background(color::SURFACE)
}

fn reactions(_: &Theme, s: &Look<ChatBubbleState>) -> Style {
    let base = style()
        .flex_direction(kivact_core::style::FlexDirection::Row)
        .align_items(Align::Center)
        .gap(4)
        .position(Position::Absolute)
        .background(color::SURFACE_ALT)
        .border_radius(999);
    let base = if s.has_actions {
        base
    } else {
        base.padding_x(6).padding_y(2)
    };
    let base = match s.reactions_align {
        ChatAlign::Start => base.left(12),
        ChatAlign::End => base.right(12),
    };
    match s.reactions_side {
        ChatReactionsSide::Top => base.top(0).translate(0, pct(-75)),
        ChatReactionsSide::Bottom => base.bottom(0).translate(0, pct(75)),
    }
}
