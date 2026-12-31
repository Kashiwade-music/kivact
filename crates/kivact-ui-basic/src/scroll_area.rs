//! Role: The Lyra scroll area: a scroll container with a slim border-colored bar.

use crate::{BORDER, RING};
use kivact::component;
use kivact::style::{Color, pct, style};
use kivact::view::{Element, ScrollAxes, View, scroll};

/// A scrolling region (scroll-area.tsx). Created by [`scroll_area`].
///
/// Give the area a height (or a maximum height) with `.style(..)`; content
/// taller than that scrolls. The modifiers apply to the scroll container
/// itself; one made `.focusable(true)` shows a ring while the keyboard focus is
/// on it. The axes that scroll default to [`ScrollAxes::Vertical`].
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn tags() -> impl IntoView {
///     basic::scroll_area(column((0..50).map(|n| text(format!("v1.2.0-beta.{n}"))).collect::<Vec<_>>()))
///         .style(style().height(200).width(192))
/// }
/// ```
#[component]
pub fn scroll_area(
    child: View,
    #[prop(default = ScrollAxes::Vertical)] axes: kivact::state::Value<ScrollAxes>,
) -> impl Element {
    scroll(child).axes(axes).style(
        style()
            .flex_shrink(1.0)
            .min_height(0)
            .min_width(0)
            .width(pct(100))
            // `w-2.5 p-px border-l`: a thumb of 7 px, a pixel from the edge.
            .scrollbar_width(8)
            .scrollbar_color(BORDER, Color::TRANSPARENT)
            // `focus-visible:ring-[3px] focus-visible:ring-ring/50`.
            .focus_visible(style().outline(3.0, RING.with_alpha(0.5))),
    )
}
