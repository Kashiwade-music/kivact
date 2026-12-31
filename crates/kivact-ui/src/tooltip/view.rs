//! Role: The tooltip builder, its surface and its arrow placement.

use crate::control_scope::leave_groups;
use crate::helpers::placement_over;
use crate::kbd::kbd;
use crate::kbd::look::OnTooltip;
use crate::layer::with_recipe_style;
use crate::tooltip::look::TooltipArrowState;
use crate::tooltip::look::{TooltipState, TooltipTheme};
use kivact_core::geometry::Edge;
use kivact_core::geometry::Rect;
use kivact_core::state::{IntoText, IntoValue};
use kivact_core::state::{Value, provide};
use kivact_core::style::use_theme;
use kivact_core::view::Variants;
use kivact_core::view::{Element, Node, node, row, text};
use kivact_core::view::{
    IntoView, NodeRef, Placement, SurfacePlacement, View, ViewFn, node_ref, overlay,
};
use kivact_interaction::PopupState;

/// What a tooltip shows; its label names it in every case.
#[derive(Clone)]
enum Body {
    Label,
    /// The label and these keys, as key caps.
    Shortcut(Value<String>),
    Content(ViewFn),
}

/// A themed hint for a trigger, created by [`tooltip`]. The builder is the
/// trigger's element: its modifiers, `.style(..)` and `.test_id(..)` among
/// them, go to the trigger's root.
pub struct Tooltip<T> {
    trigger: T,
    label: Value<String>,
    enabled: Value<bool>,
    placement: Option<SurfacePlacement>,
    body: Body,
}
/// A tooltip that says `label` for `trigger`, shown where the theme places it.
/// The trigger stays the element the caller styles: `tooltip("Save",
/// button("Save"))`.
///
/// The timing, the one-at-a-time rule and the dismissal are
/// [`use_tooltip`](kivact_interaction::use_tooltip)'s; this builder draws the
/// surface with the theme's [`TooltipTheme`](crate::theme::TooltipTheme) and
/// owns no timer.
#[track_caller]
pub fn tooltip<T: Element + IntoView>(label: impl IntoText, trigger: T) -> Tooltip<T> {
    Tooltip {
        trigger,
        label: label.into_text_value(),
        enabled: true.into_value(),
        placement: None,
        body: Body::Label,
    }
}
impl<T> Tooltip<T> {
    /// Show this view instead of the label and its shortcut, built on each
    /// opening. The label still describes the trigger.
    pub fn content<V: IntoView>(mut self, factory: impl kivact_core::view::IntoViewFn<V>) -> Self {
        self.body = Body::Content(factory.into_view_fn());
        self
    }

    /// Show these keys after the label, as key caps, written as for [`kbd`](crate::kbd):
    /// `"Ctrl+Z"`. Like `<Tooltip label="Undo" shortcut="Ctrl+Z">`.
    #[track_caller]
    pub fn shortcut(mut self, keys: impl IntoText) -> Self {
        let keys = keys.into_text_value();
        if !matches!(self.body, Body::Content(_)) {
            self.body = Body::Shortcut(keys);
        }
        self
    }

    /// Only reveal the hint while enabled.
    #[track_caller]
    pub fn enabled(mut self, enabled: impl IntoValue<bool>) -> Self {
        self.enabled = enabled.into_value();
        self
    }

    /// The side of the trigger it shows on: a [`Placement`], with an
    /// alignment and distances if they matter (`Placement::End.offset(8.0)`).
    /// What it leaves out comes from
    /// [`TooltipTheme::placement`](crate::theme::TooltipTheme::placement), by
    /// default centred above the trigger, 4 px away.
    pub fn placement(mut self, placement: impl Into<SurfacePlacement>) -> Self {
        self.placement = Some(placement.into());
        self
    }
}

impl<T: Element + IntoView> Element for Tooltip<T> {
    fn node_mut(&mut self) -> &mut Node {
        self.trigger.node_mut()
    }
}

impl<T: Element + IntoView> IntoView for Tooltip<T> {
    /// Show the hint for the trigger and return the trigger with it. A trigger
    /// without a description of its own is described by the label while the
    /// tooltip is enabled; one that has a description keeps it, and a disabled
    /// tooltip adds no description. The surface is mounted in a fresh owner
    /// while the tooltip is shown. Moving the pointer onto the hint keeps it
    /// shown until the pointer leaves both the trigger and the hint.
    fn into_view(mut self) -> View {
        let variants = self.node_mut().authored().variants();
        let behavior = kivact_interaction::use_tooltip(self.enabled);
        let part = behavior.trigger();
        let anchor = node_ref();
        let enabled = self.enabled;
        let description = match &self.body {
            Body::Shortcut(keys) => {
                let keys = *keys;
                let label = self.label;
                kivact_core::state::memo(move || format!("{}, {}", label.get(), keys.get()))
            }
            Body::Label | Body::Content(_) => self.label,
        };
        let fallback = kivact_core::custom::Part::new(part.state(), move |mut node| {
            // Earlier parts publish their semantics when the node is resolved.
            if node.has_description() {
                return node;
            }
            // An empty description is none.
            node.description(move || {
                if enabled.get() {
                    description.get()
                } else {
                    String::new()
                }
            })
        });
        let trigger = self
            .trigger
            .node_ref(anchor)
            .with_node(|node| node.part(part).part(fallback));
        let surface = kivact_core::view::show(behavior.is_open(), move || {
            let theme = *use_theme().get().ext::<TooltipTheme>().placement_value();
            let placement = placement_over(self.placement, theme);
            let part = behavior.content();
            let state = tooltip_state(part.state(), placement.side, &self.body);
            let placed = node_ref();
            let (body, label) = (self.body.clone(), self.label);
            let content_variants = variants.clone();
            // Key caps in the hint take the colors of a cap on a tooltip and
            // not those of a group around the trigger.
            let content = provide(OnTooltip, move || {
                leave_groups(move || match body {
                    Body::Content(factory) => factory.call(()),
                    Body::Shortcut(keys) => with_recipe_style(
                        row((text(label), kbd(keys))),
                        |r: &TooltipTheme| r.shortcut_row_recipe(),
                        &content_variants,
                        move || state.get(),
                    )
                    .into_view(),
                    Body::Label => text(label).into_view(),
                })
            });
            let layer = overlay(
                anchor,
                placement.side,
                with_recipe_style(
                    node().node_ref(placed).child(content).child(arrow(
                        anchor,
                        placed,
                        placement.side,
                        &variants,
                    )),
                    |r: &TooltipTheme| r.surface_recipe(),
                    &variants,
                    move || state.get(),
                ),
            )
            .with_node(|node| node.part(part))
            .name(self.label)
            .keep_anchor_clear();
            layer.placed(placement)
        });
        (trigger, surface).into_view()
    }
}

/// The surface's state with what the tooltip shows and where.
fn tooltip_state(part: Value<PopupState>, side: Placement, body: &Body) -> Value<TooltipState> {
    let shortcut = matches!(body, Body::Shortcut(_));
    kivact_core::state::memo(move || {
        let state = part.get();
        TooltipState {
            input: state.input,
            open: state.open,
            side,
            shortcut,
        }
    })
}

/// The arrow box of the surface bound to `placed`, styled by the theme's
/// [`TooltipTheme::arrow`](crate::theme::TooltipTheme) (by default an empty
/// box out of the layout).
fn arrow(
    anchor: NodeRef,
    placed: NodeRef,
    requested: Placement,
    variants: &Variants,
) -> kivact_core::view::Node {
    let (anchor, placed) = (anchor.rect(), placed.rect());
    let state =
        kivact_core::state::memo(move || arrow_state(anchor.get(), placed.get(), requested));
    with_recipe_style(
        node(),
        |r: &TooltipTheme| r.arrow_recipe(),
        variants,
        move || state.get(),
    )
}

/// The side the surface shows on and the anchor's centre along its edge,
/// from where the host placed both; the requested side until then.
fn arrow_state(
    anchor: Option<Rect>,
    placed: Option<Rect>,
    requested: Placement,
) -> TooltipArrowState {
    let asked = match requested {
        Placement::Below => Edge::Bottom,
        Placement::Start => Edge::Left,
        Placement::End => Edge::Right,
        Placement::Above | Placement::Center => Edge::Top,
    };
    let (Some(a), Some(s)) = (anchor, placed) else {
        return TooltipArrowState {
            side: asked,
            offset: 0.0,
        };
    };
    // Half a pixel of slack for rounded positions.
    let side = if s.y + s.height <= a.y + 0.5 {
        Edge::Top
    } else if s.y >= a.y + a.height - 0.5 {
        Edge::Bottom
    } else if s.x + s.width <= a.x + 0.5 {
        Edge::Left
    } else if s.x >= a.x + a.width - 0.5 {
        Edge::Right
    } else {
        asked
    };
    let offset = match side {
        Edge::Top | Edge::Bottom => (a.x + a.width / 2.0 - s.x).clamp(0.0, s.width),
        Edge::Left | Edge::Right => (a.y + a.height / 2.0 - s.y).clamp(0.0, s.height),
    };
    TooltipArrowState { side, offset }
}
