//! Role: The arrows of a select's list, which scroll it under a resting pointer.

use crate::layer::with_recipe_style;
use crate::select::look::{ScrollArrowState, SelectTheme};
use kivact_core::geometry::{Edge, Point};
use kivact_core::motion::{FrameRate, frame_loop};
use kivact_core::state::{effect_on, memo};
use kivact_core::view::{
    IntoView, Node, NodeRef, ScrollBehavior, ScrollState, Variants, View, icon, node, node_ref,
    show,
};

/// How fast a rested pointer scrolls the list, in logical px a second.
const SPEED: f64 = 500.0;

/// The arrow at the `edge` (top or bottom) of `list`, shown while there is
/// more to see beyond it.
pub(super) fn scroll_arrow(list: NodeRef, edge: Edge, variants: Variants) -> View {
    let scrolled = list.scroll_state();
    let end = if edge == Edge::Top {
        ScrollState::AtStart
    } else {
        ScrollState::AtEnd
    };
    let more = memo(move || {
        !matches!(scrolled.get(), ScrollState::NotScrollable) && scrolled.get() != end
    });
    show(more, move || arrow(list, edge, &variants)).into_view()
}

fn arrow(list: NodeRef, edge: Edge, variants: &Variants) -> Node {
    let (name, speed) = match edge {
        Edge::Top => ("chevron-up", -SPEED),
        _ => ("chevron-down", SPEED),
    };
    let place = node_ref();
    // It runs under reduced motion too: the arrow is how the list is scrolled.
    let clock = frame_loop(move |frame| {
        let y = speed * frame.delta.as_secs_f64();
        list.scroll_by(Point { x: 0.0, y }, ScrollBehavior::Instant);
    })
    .essential();
    // The clock runs while the pointer rests here, and ends with the arrow.
    effect_on(place.hovered(), move |rested| {
        if *rested {
            clock.start(FrameRate::Display);
        } else {
            clock.stop();
        }
    });
    with_recipe_style(
        node().node_ref(place),
        |r: &SelectTheme| r.scroll_arrow_recipe(),
        variants,
        move || ScrollArrowState { edge },
    )
    .child(icon(name))
}
