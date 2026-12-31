//! Role: What a slider edits: one value or several, each with its thumb.

use kivact_core::custom::{Part, PartState};
use kivact_core::i18n::{interpolate, message};
use kivact_core::state::{Callback, Signal, Value, memo};
use kivact_core::view::{EditPhase, Orientation};
use kivact_interaction::{ScalarApi, ScalarRange, SliderTouchMotion, use_range_scalar, use_scalar};

/// What a [`slider`](crate::slider) edits: one value (`Signal<f64>`, one thumb) or several
/// in ascending order (`[Signal<f64>; N]`, one thumb each).
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a slider's value",
    label = "expected a `Signal<f64>` or an array of them",
    note = "`slider(volume)` has one thumb; `slider([low, high])` has one per signal"
)]
pub trait SliderValues: Values {}

impl SliderValues for Signal<f64> {}
impl<const N: usize> SliderValues for [Signal<f64>; N] {}

/// Builds the track and the thumbs of the values. It cannot be named outside
/// this crate, so [`SliderValues`] stays closed.
pub trait Values: 'static {
    /// Whether the slider is one thumb that carries the slider's own name,
    /// not a group of named thumbs.
    const SINGLE: bool;

    fn parts(self, setup: SliderSetup) -> SliderParts;
}

/// What the parts of a slider are made from besides its values.
pub struct SliderSetup {
    /// The name of a single thumb.
    pub(super) label: Value<String>,
    pub(super) range: Value<ScalarRange>,
    pub(super) orientation: Orientation,
    pub(super) on_edit: Option<Callback<EditPhase>>,
    pub(super) touch: SliderTouchMotion,
}

impl Values for Signal<f64> {
    const SINGLE: bool = true;

    fn parts(self, setup: SliderSetup) -> SliderParts {
        let scalar = use_scalar(self, setup.range).on_edit(report(setup.on_edit));
        allow_touch(scalar, setup.touch);
        SliderParts {
            track: scalar.track(setup.orientation),
            thumbs: vec![(scalar, setup.label)],
            span: Span {
                from: None,
                to: scalar.value(),
                range: setup.range,
            },
            body: None,
        }
    }
}

impl<const N: usize> Values for [Signal<f64>; N] {
    const SINGLE: bool = false;

    fn parts(self, setup: SliderSetup) -> SliderParts {
        let range = use_range_scalar(self, setup.range).on_edit(report(setup.on_edit));
        let thumbs = range.thumbs();
        allow_touch(thumbs[0], setup.touch);
        SliderParts {
            track: range.track(setup.orientation),
            thumbs: thumbs
                .into_iter()
                .enumerate()
                .map(|(index, thumb)| (thumb, thumb_name(index, N)))
                .collect(),
            span: Span {
                from: Some(thumbs[0].value()),
                to: thumbs[N - 1].value(),
                range: setup.range,
            },
            // Between more than two thumbs a press is for the one next to it.
            body: (N == 2).then(|| range.body()),
        }
    }
}

/// The observer of the edits, for a slider with or without `on_edit`.
fn report(on_edit: Option<Callback<EditPhase>>) -> impl Fn(EditPhase) {
    move |phase| {
        if let Some(on_edit) = on_edit {
            on_edit.call(phase);
        }
    }
}

/// Let touches move the thumbs directly when the theme's policy says so; the
/// thumbs of one slider share the setting.
fn allow_touch(scalar: ScalarApi, touch: SliderTouchMotion) {
    if let SliderTouchMotion::Direct { gesture, .. } = touch {
        scalar.touch_gesture(gesture);
    }
}

/// The name of thumb `index` of `count`: the ends of a range have names of
/// their own, and more thumbs are numbered from 1.
fn thumb_name(index: usize, count: usize) -> Value<String> {
    match (index, count) {
        (0, 2) => message("slider.minimum", "Minimum"),
        (1, 2) => message("slider.maximum", "Maximum"),
        _ => {
            let template = message("slider.value", "Value {number}");
            memo(move || {
                let number = (index + 1).to_string();
                interpolate(&template.get(), &[("number", &number)])
            })
        }
    }
}

/// The values the filled range spans: from the first thumb's (none for a
/// single thumb, whose range starts at the track's start) to the last one's.
#[derive(Clone, Copy)]
pub(super) struct Span {
    from: Option<Value<f64>>,
    to: Value<f64>,
    range: Value<ScalarRange>,
}

impl Span {
    /// The ends as fractions of the range.
    pub(super) fn get(self) -> (Option<f64>, f64) {
        let range = self.range.get();
        let span = range.max() - range.min();
        let fraction = |value: Value<f64>| {
            if span > 0.0 {
                (value.get() - range.min()) / span
            } else {
                0.0
            }
        };
        (self.from.map(fraction), fraction(self.to))
    }
}

/// The parts a slider is composed of, whatever its values are.
pub struct SliderParts {
    pub(super) track: Part<PartState>,
    /// Each thumb with its accessible name.
    pub(super) thumbs: Vec<(ScalarApi, Value<String>)>,
    pub(super) span: Span,
    /// The drag of the filled range, when it moves the thumbs.
    pub(super) body: Option<Part<PartState>>,
}
