//! Role: The slider component, its track geometry and thumb rendering.

use crate::control_scope::control_disabled;
use crate::control_semantics::ControlSemantics;
use crate::control_size::{ControlSize, default_control_size};
use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::slider::look::{AxisState, SliderTheme};
use crate::slider::values::{SliderSetup, SliderValues, Span};
use kivact_core::ErrorKind;
use kivact_core::custom::{Caller, Part, PartState, raise};
use kivact_core::geometry::Rect;
use kivact_core::motion::Transition;
use kivact_core::state::{Callback, IntoValue, Value, memo};
use kivact_core::style::{Position, Style, TransitionProp, style, use_theme};
use kivact_core::view::{EditPhase, Node, NodeRef, Variants, node};
use kivact_core::view::{
    IntoView, Orientation, ReadingDirection, Role, View, node_ref, use_direction,
};
use kivact_interaction::{ScalarApi, ScalarRange, SliderTouchMotion};
use kivact_macros::component;
use std::rc::Rc;

/// A themed slider that edits `values` in 0 to 100 unless `range` says
/// otherwise: `slider(volume)` has one thumb, and `slider([low, high])` one
/// for each value of the array, in ascending order.
///
/// Each thumb is a `Role::Slider` with its value and bounds. The arrow
/// keys step it (ArrowLeft increases in a right-to-left subtree, where the
/// track runs from the right), PageUp and PageDown take ten steps, Home and
/// End go to the bounds, and assistive technology increments, decrements
/// and sets it. A press on the track moves the value to the pointer and a
/// drag follows it; Escape or a canceled pointer during the drag writes the
/// value from before the press back. Each key press, action and drag is one
/// edit (`on_edit`). `step` snaps the value to multiples of the step from the
/// range's minimum and the keys step by it too; a step that is not a
/// positive finite number is a usage error. `orientation` (default
/// horizontal) is the direction of the track, fixed when the slider is
/// built, and `size` (by default the size of the group around it) is the
/// control size of its recipes.
///
/// `label` is the accessible name. A single thumb carries it; several thumbs
/// are a group of that name, and the thumbs are named by the messages
/// `slider.minimum` and `slider.maximum` ("Minimum", "Maximum") when there are
/// two, else `slider.value` ("Value 1", "Value 2", ..). Several thumbs never
/// cross: each stops at its neighbors. A press on the track moves the nearest
/// one; between two thumbs a drag of the filled range moves both instead
/// ([`RangeScalarApi::body`](kivact_interaction::RangeScalarApi::body)).
///
/// ```no_run
/// use kivact::prelude::*;
///
/// fn filters() -> impl IntoView {
///     let volume = signal(40.0);
///     let (low, high) = (signal(20.0), signal(80.0));
///     column((
///         slider(volume).label("Volume"),
///         slider([low, high]).label("Price").step(5.0),
///     ))
/// }
/// ```
#[component]
pub fn slider<V: SliderValues>(
    values: V,
    label: Option<Value<String>>,
    range: Option<Value<ScalarRange>>,
    step: Option<f64>,
    #[prop(default = Orientation::Horizontal)] orientation: Orientation,
    size: Option<Value<ControlSize>>,
    on_edit: Option<Callback<EditPhase>>,
    #[caller] caller: Caller,
) -> impl Element {
    let range = configured_range(range, step);
    let variants = caller.variants();
    let size = size.unwrap_or_else(default_control_size);
    // A single thumb is the control, so it takes what names and describes the
    // slider; several are named by messages in a group.
    let own = ControlSemantics::of(&caller, label);
    let semantics = if V::SINGLE {
        own.with_groups("slider", &caller)
    } else {
        ControlSemantics {
            disabled: control_disabled(&caller),
            ..own
        }
    };
    // `.disabled(..)` on the slider ends a drag in progress and ignores
    // input and assistive technology; the track is disabled with its
    // thumbs, so its recipe's disabled state style dims the whole slider.
    let disabled = semantics.disabled;
    let touch = use_theme()
        .get()
        .ext::<kivact_interaction::InteractionPolicy>()
        .slider
        .touch;
    let parts = values.parts(SliderSetup {
        label: semantics.text(),
        range,
        orientation,
        on_edit,
        touch,
    });
    let track_state = parts.track.state();
    let (track_ref, thumb_ref) = (node_ref(), node_ref());
    let geometry = Rc::new(Geometry {
        track: track_ref.rect(),
        thumb: thumb_ref.rect(),
        flow: TrackFlow::new(orientation == Orientation::Vertical),
    });
    let state = move |input: PartState| AxisState {
        input,
        orientation,
        size: size.get(),
    };
    let reach = geometry.clone();
    let filled = filled_span(
        geometry.clone(),
        parts.span,
        parts.body,
        track_state,
        state,
        &variants,
        disabled,
    );
    let thumbs = thumb_views(
        thumb_marks(parts.thumbs, &semantics, V::SINGLE),
        thumb_ref,
        geometry,
        state,
        touch,
        &variants,
    );
    // The recipe is the base style, so the caller's styles win.
    let root = with_base_recipe_style(
        node().style(style().position(Position::Relative)),
        |r: &SliderTheme| r.track_recipe(),
        &variants,
        move || state(track_state.get()),
    )
    .node_ref(track_ref)
    .part(parts.track);
    let root = match (V::SINGLE, label) {
        (true, _) => root,
        // A name the caller gives the slider is set on the same node later,
        // and it wins.
        (false, Some(label)) => root.role(Role::Group).name(label),
        (false, None) => root.role(Role::Group),
    };
    root.child(node().style(move || reach.reach_style()))
        .child(filled)
        .child(thumbs)
}

/// The direction a slider's value grows along its track.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TrackFlow {
    /// A horizontal track in left-to-right text.
    LeftToRight,
    /// A horizontal track in right-to-left text.
    RightToLeft,
    /// A vertical track: the value grows upwards.
    BottomToTop,
}

impl TrackFlow {
    /// The flow of a track with this axis, reading the inherited
    /// direction at setup.
    fn new(vertical: bool) -> Self {
        if vertical {
            Self::BottomToTop
        } else if use_direction() == ReadingDirection::Rtl {
            Self::RightToLeft
        } else {
            Self::LeftToRight
        }
    }
}

/// Where the thumbs and the filled range go on the track, in the
/// track's own pixels, once both are laid out.
struct Geometry {
    track: Value<Option<Rect>>,
    thumb: Value<Option<Rect>>,
    flow: TrackFlow,
}

impl Geometry {
    fn vertical(&self) -> bool {
        self.flow == TrackFlow::BottomToTop
    }

    /// The offset of a thumb at `fraction` from the track's start edge
    /// (left, or top when vertical), and the thumb's offset across.
    fn thumb_at(&self, fraction: f64) -> Option<(f64, f64)> {
        let (track, thumb) = (self.track.get()?, self.thumb.get()?);
        let f = fraction.clamp(0.0, 1.0);
        Some(if self.vertical() {
            (
                (1.0 - f) * (track.height - thumb.height),
                (track.width - thumb.width) / 2.0,
            )
        } else if self.flow == TrackFlow::RightToLeft {
            (
                (1.0 - f) * (track.width - thumb.width),
                (track.height - thumb.height) / 2.0,
            )
        } else {
            (
                f * (track.width - thumb.width),
                (track.height - thumb.height) / 2.0,
            )
        })
    }

    /// The thumb at `fraction`, placed absolutely.
    fn thumb_style(&self, fraction: f64) -> Style {
        let (along, across) = self.thumb_at(fraction).unwrap_or((0.0, 0.0));
        let s = style().position(Position::Absolute);
        if self.vertical() {
            s.top(along).left(across)
        } else {
            s.left(along).top(across)
        }
    }

    /// The offset and the extent across the track of what takes the pointer: a
    /// track thinner than its thumb is pressed as easily as the thumb.
    fn across(&self, track: Rect, thumb: Rect) -> (f64, f64) {
        let (track, thumb) = if self.vertical() {
            (track.width, thumb.width)
        } else {
            (track.height, thumb.height)
        };
        let extent = track.max(thumb);
        ((track - extent) / 2.0, extent)
    }

    /// The area around the track that takes a press for it.
    fn reach_style(&self) -> Style {
        let s = style().position(Position::Absolute);
        let (Some(track), Some(thumb)) = (self.track.get(), self.thumb.get()) else {
            return s.size(0, 0);
        };
        let (offset, extent) = self.across(track, thumb);
        if self.vertical() {
            s.top(0).bottom(0).left(offset).width(extent)
        } else {
            s.left(0).right(0).top(offset).height(extent)
        }
    }

    /// The range between the thumbs' centres at `from` and `to`; a single
    /// thumb's range starts at the track's start (its value's minimum).
    fn range_style(&self, from: Option<f64>, to: f64) -> Style {
        let s = style().position(Position::Absolute);
        let (Some(track), Some(thumb)) = (self.track.get(), self.thumb.get()) else {
            return s.size(0, 0);
        };
        let half = if self.vertical() {
            thumb.height / 2.0
        } else {
            thumb.width / 2.0
        };
        let center = |f: f64| self.thumb_at(f).map_or(0.0, |(along, _)| along + half);
        let length = if self.vertical() {
            track.height
        } else {
            track.width
        };
        // The start edge in the track's coordinates: the bottom of a
        // vertical track and the right of a right-to-left one.
        let start = if self.flow != TrackFlow::LeftToRight {
            length
        } else {
            0.0
        };
        let a = from.map_or(start, center);
        let b = center(to);
        let (lo, hi) = (a.min(b), a.max(b));
        let (offset, extent) = self.across(track, thumb);
        if self.vertical() {
            s.top(lo).height(hi - lo).left(offset).width(extent)
        } else {
            s.left(lo).width(hi - lo).top(offset).height(extent)
        }
    }
}

/// What each thumb says of itself: a single one is the slider, one of a
/// range has its own name and the slider's state.
fn thumb_marks(
    thumbs: Vec<(ScalarApi, Value<String>)>,
    semantics: &ControlSemantics,
    single: bool,
) -> Vec<(ScalarApi, ControlSemantics)> {
    let marks = |name| {
        if single {
            semantics.clone()
        } else {
            ControlSemantics {
                name: Some(name),
                invalid: semantics.invalid,
                disabled: semantics.disabled,
                ..ControlSemantics::default()
            }
        }
    };
    thumbs
        .into_iter()
        .map(|(scalar, name)| (scalar, marks(name)))
        .collect()
}

/// Render positioned thumbs with optional direct-touch lift motion.
fn thumb_views(
    thumbs: Vec<(ScalarApi, ControlSemantics)>,
    thumb_ref: NodeRef,
    geometry: Rc<Geometry>,
    state: impl Fn(PartState) -> AxisState + Copy + 'static,
    touch: SliderTouchMotion,
    variants: &Variants,
) -> Vec<View> {
    thumbs
        .into_iter()
        .enumerate()
        .map(|(index, (scalar, marks))| {
            let part = scalar.thumb();
            let input = part.state();
            let geometry = geometry.clone();
            let mut thumb = with_recipe_style(
                marks.give_to(node()).part(part),
                |r: &SliderTheme| r.thumb_recipe(),
                variants,
                move || state(input.get().input),
            );
            // Every thumb has the recipe's size; the first one is measured.
            if index == 0 {
                thumb = thumb.node_ref(thumb_ref);
            }
            if let SliderTouchMotion::Direct {
                lifted_scale,
                lift,
                drop,
                ..
            } = touch
                && let Some(lifted) = scalar.touch_lifted()
            {
                node()
                    .child(thumb)
                    .style(move || {
                        let position = geometry.thumb_style(input.get().fraction);
                        if kivact_core::platform::is_motion_reduced().get() {
                            position
                        } else {
                            let lifted = lifted.get();
                            position
                                .scale(if lifted { lifted_scale } else { 1.0 })
                                .transition(
                                    TransitionProp::All,
                                    Transition::spring(if lifted { lift } else { drop }),
                                )
                        }
                    })
                    .into_view()
            } else {
                thumb
                    .style(move || geometry.thumb_style(input.get().fraction))
                    .into_view()
            }
        })
        .collect()
}

/// Position the filled span using actual thumb and track geometry.
fn filled_span(
    geometry: Rc<Geometry>,
    ends: Span,
    body: Option<Part<PartState>>,
    track_state: Value<PartState>,
    state: impl Fn(PartState) -> AxisState + Copy + 'static,
    variants: &Variants,
    disabled: Option<Value<bool>>,
) -> Node {
    let span = match body {
        Some(body) => node()
            .disabled(move || disabled.is_some_and(|disabled| disabled.get()))
            .part(body),
        None => node(),
    };
    with_recipe_style(
        span,
        |r: &SliderTheme| r.range_recipe(),
        variants,
        move || state(track_state.get()),
    )
    .style(move || {
        let (from, to) = ends.get();
        geometry.range_style(from, to)
    })
}

/// The bounds (0 to 100 by default) with `step`, which the values snap to.
#[track_caller]
fn configured_range(range: Option<Value<ScalarRange>>, step: Option<f64>) -> Value<ScalarRange> {
    let range = range.unwrap_or_else(|| {
        ScalarRange::new(0.0, 100.0)
            .expect("invariant: 0 to 100 is a valid range")
            .into_value()
    });
    let Some(step) = step else { return range };
    if !(step.is_finite() && step > 0.0) {
        raise(
            ErrorKind::Message,
            format!("slider: the step {step} is not a positive finite number"),
        );
    }
    memo(move || {
        let range = range.get();
        range.with_step(step).unwrap_or(range)
    })
}
