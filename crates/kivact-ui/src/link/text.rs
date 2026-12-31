//! Role: A paragraph in which some pieces are links.
//!
//! The paragraph is one text, so its lines wrap through the links as they do
//! through the words around them. Over each link lies a node without a look
//! of its own: it starts at the link's first line and has a box for every
//! line, which takes the pointer and shows the focus. The text itself shows
//! the color and the underline.

use crate::layer::with_recipe_style;
use crate::link::look::{LinkState, LinkTheme, LinkUnderline};
use crate::link::parts::{LinkSpan, LinkTextParts, Piece};
use crate::link::view::pressable_link;
use crate::recipe::Look;
use kivact_core::custom::{Caller, part};
use kivact_core::geometry::Rect;
use kivact_core::state::{IntoValue, Value, memo};
use kivact_core::style::{Color, FlexDirection, Position, Style, style, use_theme};
use kivact_core::view::{
    IntoView, NodeRef, Span, Variants, View, column, dynamic, node, node_ref, rich_text,
};
use kivact_macros::component;
use std::ops::Range;

/// A paragraph with links in it: `parts` is a tuple or a `Vec` of strings,
/// [`span`](kivact_core::view::span)s and
/// [`link_span`](crate::link_span)s, joined without spaces.
///
/// The links wrap with the text. Each is a `Role::Link` that Tab reaches, and
/// a click or Enter activates it. `underline` chooses when they are
/// underlined; the theme decides without it. `.style(..)` sets the font, the
/// color and the alignment of the whole paragraph.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{link_span, link_text};
///
/// fn terms() -> impl IntoView {
///     link_text((
///         "By continuing you agree to our ",
///         link_span("Terms of Service", || println!("terms")),
///         " and ",
///         link_span("Privacy Policy", || println!("privacy")),
///         ".",
///     ))
/// }
/// ```
#[component]
pub fn link_text(
    parts: LinkTextParts,
    underline: Option<Value<LinkUnderline>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let paragraph = node_ref();
    let mut spans: Vec<TextSpan> = Vec::new();
    let mut links: Vec<View> = Vec::new();
    for piece in parts.0 {
        let link = match piece.0 {
            Piece::Plain(span) => {
                spans.push(TextSpan::Plain(span));
                continue;
            }
            Piece::Link(link) => link,
        };
        let before = spans.clone();
        let length = link.label.len();
        let range = memo(move || {
            let start = before.iter().map(TextSpan::len).sum();
            start..start + length
        });
        let label = link.label.clone();
        let (state, area) = link_area(link, underline, paragraph, range, &variants);
        spans.push(TextSpan::Link(label, state));
        links.push(area);
    }
    let theme = use_theme();
    let text = {
        let variants = variants.clone();
        rich_text(move || {
            theme.with(|theme| {
                let recipes = theme.ext::<LinkTheme>();
                let link = |state: LinkState| {
                    recipes
                        .root_recipe()
                        .style(theme, &Look::of(state, variants.clone()))
                };
                spans
                    .iter()
                    .map(|span| span.resolve(link))
                    .collect::<Vec<_>>()
            })
        })
    };
    column(column((text.node_ref(paragraph), links)).style(style().position(Position::Relative)))
}

/// A piece of the paragraph's text.
#[derive(Clone)]
enum TextSpan {
    Plain(Span),
    Link(String, Value<LinkState>),
}

impl TextSpan {
    fn len(&self) -> usize {
        match self {
            Self::Plain(span) => span.text().len(),
            Self::Link(label, _) => label.len(),
        }
    }

    fn resolve(&self, link: impl Fn(LinkState) -> Style) -> Span {
        match self {
            Self::Plain(span) => span.clone(),
            Self::Link(label, state) => Span::from(label.as_str()).style(link(state.get())),
        }
    }
}

/// The node over the link at `range` of `paragraph`, and the state its text
/// is drawn with.
fn link_area(
    link: LinkSpan,
    underline: Option<Value<LinkUnderline>>,
    paragraph: NodeRef,
    range: Value<Range<usize>>,
    variants: &Variants,
) -> (Value<LinkState>, View) {
    let part = part(|input| input);
    let input = part.state();
    let state = memo(move || LinkState {
        input: input.get(),
        underline: underline.map(|underline| underline.get()),
        pressable: true,
    });
    let rects = paragraph.text_rects(range);
    let first = memo(move || rects.with(|rects| rects.first().copied().unwrap_or_default()));
    let variants = variants.clone();
    let lines = dynamic(rects, move |rects: Vec<Rect>| {
        let origin = rects.first().copied().unwrap_or_default();
        rects
            .into_iter()
            .map(|line| {
                with_recipe_style(
                    node(),
                    |r: &LinkTheme| r.line_recipe(),
                    &variants,
                    move || state.get(),
                )
                .style(placed(Rect {
                    x: line.x - origin.x,
                    y: line.y - origin.y,
                    ..line
                }))
            })
            .collect::<Vec<_>>()
    });
    let press = link.press;
    let area = pressable_link(node().part(part), true)
        .name(link.label)
        .on_press(move || press.call(()))
        // Each line shows the focus.
        .style(move || placed(first.get()).focus_visible(style().outline(0, Color::TRANSPARENT)))
        .child(lines);
    (state.into_value(), area.into_view())
}

fn placed(at: Rect) -> Style {
    style()
        .position(Position::Absolute)
        .flex_direction(FlexDirection::Row)
        .left(at.x)
        .top(at.y)
        .size(at.width, at.height)
}
