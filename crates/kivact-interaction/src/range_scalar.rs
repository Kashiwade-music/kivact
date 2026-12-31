//! Role: Several thumbs editing values of one range without crossing.

use crate::drag::DragApi;
use crate::options_cell::OptionsCell;
use crate::policy::scalar::{ScalarRange, ScalarRangeError, ScalarStep};
use crate::policy::scalar_mapping::ScalarMapping;
use crate::scalar::{Edit, Grip, ScalarApi, ScalarOps, Shared, ThumbValues, follow_ranges};
use kivact_core::custom::{Part, PartState, part};
use kivact_core::state::IntoValue;
use kivact_core::state::{Signal, Value, binding, memo};
use kivact_core::view::EditPhase;
use kivact_core::view::{HandlerResult, Orientation};

/// Copy handle for a slider with `N` thumbs, the behavior of react-aria's
/// `useSlider` with several `useSliderThumb`s (Ark UI's range slider).
///
/// Each thumb is a [`ScalarApi`] of the same range ([`thumbs`](Self::thumbs))
/// whose writes stop at its neighbors, so the thumbs never cross: a write past
/// another thumb lands on it. A thumb publishes its neighbors' values as its
/// `value_min` and `value_max`; the outer ones publish the range's bounds on
/// their free side. The [`track`](Self::track) moves the thumb nearest to the
/// press (between two thumbs on the same value, the one on the press's side),
/// and the [`body`](Self::body), the span between the outer thumbs, moves all
/// of them. The thumbs share one edit ([`on_edit`](Self::on_edit)): a drag, a
/// key press and an assistive technology action are each one edit, and a
/// canceled drag writes every value back.
#[derive(Clone, Copy)]
pub struct RangeScalarApi<const N: usize> {
    thumbs: [ScalarApi; N],
}

/// Use the bindings, in ascending order, as the sole writers of the thumbs of
/// one range.
///
/// `range` bounds and quantizes them all, as for [`use_scalar`](crate::use_scalar).
/// The thumbs keep the values in order for their own writes; direct writes to
/// the bindings are not validated. When the range changes, one transition moves
/// every value that lies outside the new range to its nearest bound together,
/// so they stay ordered whatever order the thumbs were made in. An empty array
/// does not compile. Setup only.
///
/// ```no_run
/// use kivact::interaction::{ScalarRange, use_range_scalar};
/// use kivact::prelude::*;
/// use kivact::view::Orientation;
/// let (from, to) = (signal(20.0), signal(80.0));
/// let price = use_range_scalar([from, to], ScalarRange::new(0.0, 100.0).unwrap());
/// let [low, high] = price.thumbs();
/// let view = node()
///     .part(price.track(Orientation::Horizontal))
///     .style(style().size(200, 24))
///     .child((
///         node().part(low.thumb()).name("Minimum price"),
///         node().part(high.thumb()).name("Maximum price"),
///     ));
/// ```
#[track_caller]
pub fn use_range_scalar<const N: usize>(
    values: [Signal<f64>; N],
    range: impl IntoValue<ScalarRange>,
) -> RangeScalarApi<N> {
    const { assert!(N > 0, "a range scalar needs at least one thumb") };
    let range = range.into_value();
    let snapshot = memo(move || ThumbValues::from(values.map(|value| value.get())));
    let shared = Shared::new(snapshot, move |starts: ThumbValues| {
        for (value, start) in values.iter().zip(starts.iter()) {
            value.set(*start);
        }
    });
    // Every thumb moves through one mapping, so a range's body keeps the
    // position distances under a non-linear curve.
    let mapping = OptionsCell::new(ScalarMapping::linear());
    let min = memo(move || range.get().min());
    let max = memo(move || range.get().max());
    let thumbs = std::array::from_fn(|index| {
        let value = values[index];
        let below = index.checked_sub(1).map(|below| values[below]);
        let above = values.get(index + 1).copied();
        let write = binding(value.into_value(), move |next: f64| {
            let next = above.map_or(next, |above| next.min(above.get()));
            value.set(below.map_or(next, |below| next.max(below.get())));
        });
        let bounds = (
            below.map_or(min, IntoValue::into_value),
            above.map_or(max, IntoValue::into_value),
        );
        ScalarApi {
            ops: ScalarOps {
                binding: write,
                range,
                mapping,
            },
            edit: Edit::new(shared, index, Some(bounds)),
        }
    });
    follow_ranges(values, range);
    let targets = thumbs.iter().map(|thumb: &ScalarApi| thumb.target());
    shared.pointer.thumbs.set(targets.collect());
    RangeScalarApi { thumbs }
}

impl<const N: usize> RangeScalarApi<N> {
    /// The first thumb, through which the settings all thumbs share are made.
    fn first(self) -> ScalarApi {
        self.thumbs[0]
    }

    /// Map the values to one curve, as [`ScalarApi::mapping`] does; the
    /// track, every thumb and the body follow it. Setup only.
    pub fn mapping(self, mapping: ScalarMapping) -> Self {
        self.first().mapping(mapping);
        self
    }

    /// Override the positive keyboard and accessibility increment of every
    /// thumb, as [`ScalarApi::key_step`] does: a value or a position step.
    pub fn key_step(self, step: impl IntoValue<ScalarStep>) -> Result<Self, ScalarRangeError> {
        self.first().key_step(step)?;
        Ok(self)
    }

    /// Report the start and end of each edit of any thumb as an
    /// [`EditPhase`], with the rules of [`ScalarApi::on_edit`]. Setup only.
    pub fn on_edit<R: HandlerResult>(self, f: impl Fn(EditPhase) -> R + 'static) -> Self {
        self.first().on_edit(f);
        self
    }

    /// Run `write` as one edit of the range, as [`ScalarApi::once`] does; a
    /// write of several values (moving the whole interval) is one edit too.
    /// Call it from a handler.
    pub fn once(self, write: impl FnOnce() -> bool) -> bool {
        self.first().once(write)
    }

    /// Make each drag of `drag` one edit of the range, as [`ScalarApi::scrub`]
    /// does: a cancel writes every value from before the press back. Setup only.
    pub fn scrub<T: Clone + 'static>(self, drag: DragApi<T>) -> DragApi<T> {
        self.first().scrub(drag)
    }

    /// The scalar operations of each thumb, in the order of the values; the
    /// writes of one stop at its neighbors. Attach each one's
    /// [`thumb`](ScalarApi::thumb) to its element.
    pub fn thumbs(self) -> [ScalarApi; N] {
        self.thumbs
    }

    /// The bounds and optional quantization, following a reactive range.
    pub fn range(self) -> Value<ScalarRange> {
        self.first().range()
    }

    /// The track the thumbs move along, as [`ScalarApi::track`]; a press moves
    /// the thumb nearest to it, which takes the focus. A component that keeps
    /// one focus for all thumbs makes them `focusable(false)` and the track
    /// focusable: the press then leaves the focus on the track. Setup only.
    #[track_caller]
    pub fn track(self, axis: Orientation) -> Part<PartState> {
        self.first().track(axis)
    }

    /// The span between the outer thumbs (the filled range), inside the
    /// [`track`](Self::track): a press on it drags all thumbs together,
    /// keeping their distances. The travel follows the pointer along the
    /// track, snaps to the range's step and stops where an outer thumb meets a
    /// bound. The drag is one edit, and Escape or a canceled pointer writes
    /// every value back. A press focuses the first thumb. Setup only.
    #[track_caller]
    pub fn body(self) -> Part<PartState> {
        let edit = self.first().edit;
        let input = part(|input| input);
        let part_state = input.state();
        Part::new(part_state, move |mut host| {
            let disabled = host
                .accessible_disabled()
                .unwrap_or_else(|| false.into_value());
            edit.shared
                .touch_source(
                    host.part(input).focus_on_press(edit.thumb),
                    Grip::Body,
                    disabled,
                )
                .part(edit.shared.drag.source(Grip::Body))
        })
    }
}
