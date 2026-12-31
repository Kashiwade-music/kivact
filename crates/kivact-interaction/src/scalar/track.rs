//! Role: Map the pointer along a slider's track to the value of a thumb.

use crate::axis::Axis;
use crate::drag::{DragApi, DragCoordinates, DragUpdate, use_drag};
use crate::edit::EditSession;
use crate::focus_return::{FocusReturn, FocusReturnTarget, PopupCloseReason, ReasonSet};
use kivact_core::geometry::{Point, Rect};
use kivact_core::state::{Value, Var, memo, var};
use kivact_core::view::{ReadingDirection, use_direction};

use super::track_data::Grab;
pub(crate) use super::track_data::{Geometry, Grip, Target, ThumbValues, nearest};
use super::track_machine::{Event, Machine, State};
use kivact_core::state::{MachineHandle, machine};

/// The pointer state the thumbs and the track of one slider share.
#[derive(Clone, Copy)]
pub(crate) struct Pointer {
    phase: MachineHandle<Machine>,
    pub(crate) thumbs: Var<Vec<Target>>,
    attached: Value<bool>,
}

impl Pointer {
    pub(crate) fn attach_track(self, rect: Value<Option<Rect>>, axis: Axis) {
        let rtl = axis.is_horizontal() && use_direction() == ReadingDirection::Rtl;
        self.phase.send(Event::Attach(Geometry { rect, axis, rtl }));
    }

    /// Setup only.
    #[track_caller]
    pub(crate) fn new() -> Self {
        let phase = machine(State::Detached, || Machine, |_, effect| match effect {});
        let attached = memo(move || matches!(phase.get(), State::Attached { .. }));
        Pointer {
            phase,
            thumbs: var(Vec::new()),
            attached,
        }
    }

    pub(crate) fn geometry(self) -> Option<Geometry> {
        match self.phase.get() {
            State::Detached => None,
            State::Attached { geometry, .. } => Some(geometry),
        }
    }

    /// Move every thumb from where it was at the press (`values`) by the
    /// pointer's travel from `from` to `pos`, keeping their distances: the
    /// travel is quantized by the range's step and stops where an outer thumb
    /// meets a bound.
    ///
    /// The linear mapping keeps the value distances exactly; any other mapping
    /// keeps the position distances instead, so the thumbs no longer move by
    /// the same amount of value.
    fn move_body(self, from: f64, values: &[f64], pos: f64) {
        let (Some(geometry), thumbs) = (self.geometry(), self.thumbs.get()) else {
            return;
        };
        let Some(&first) = thumbs.first() else { return };
        let Some(rect) = geometry.rect.get() else {
            return;
        };
        let usable = geometry.length(rect) - first.length(geometry);
        if usable <= 0.0 {
            return;
        }
        let mut travel = (pos - from) / usable;
        if geometry.rtl || !geometry.axis.is_horizontal() {
            travel = -travel;
        }
        if first.mapping.get().is_linear() {
            let range = first.range.get();
            let mut delta = travel * (range.max() - range.min());
            if let Some(step) = range.step() {
                delta = (delta / step).round() * step;
            }
            move_all(
                &thumbs,
                values,
                delta,
                (range.min(), range.max()),
                Target::set,
            );
        } else {
            let positions: Vec<f64> = values.iter().map(|value| first.position(*value)).collect();
            move_all(
                &thumbs,
                &positions,
                travel,
                (0.0, 1.0),
                Target::set_position,
            );
        }
    }

    pub(crate) fn write(self, index: usize, pos: f64) {
        let (Some(geometry), Some(thumb)) =
            (self.geometry(), self.thumbs.get().get(index).copied())
        else {
            return;
        };
        if let Some(f) = geometry.fraction_at(pos, thumb.length(geometry)) {
            thumb.set_position(f);
        }
    }

    /// A press on a thumb, the track or the body starts moving a thumb.
    fn start(self, update: &DragUpdate<Grip>) {
        let (Some(geometry), thumbs) = (self.geometry(), self.thumbs.get()) else {
            return;
        };
        let Some(&first) = thumbs.first() else { return };
        let pos = geometry.along(update.pos);
        if update.payload == Grip::Body {
            let values = thumbs.iter().map(|thumb| thumb.binding.get_untracked());
            self.phase.send(Event::Grab(Grab::Body {
                from: pos,
                values: values.collect(),
            }));
            return;
        }
        let index = match update.payload {
            Grip::Thumb(index) => index,
            Grip::Track | Grip::Body => {
                nearest(&thumbs, geometry.fraction_at(pos, first.length(geometry)))
            }
        };
        let target = thumbs[index];
        let offset = match (update.payload, target.rect.get()) {
            (Grip::Thumb(_), Some(rect)) => {
                pos - (geometry.along(Point::new(rect.x, rect.y)) + geometry.length(rect) / 2.0)
            }
            _ => 0.0,
        };
        self.phase.send(Event::Grab(Grab::Thumb { index, offset }));
        // The first thumb takes the press's focus (`focus_on_press`); another
        // one moved from the track takes it too, unless it cannot (a thumb
        // made `focusable(false)` under a track that keeps the focus).
        if update.payload == Grip::Track && index > 0 {
            FocusReturn {
                target: FocusReturnTarget::Anchor(target.thumb),
                on: ReasonSet::PROGRAMMATIC,
            }
            .request(PopupCloseReason::Programmatic, None);
        }
        self.write(index, pos - offset);
    }

    fn follow(self, update: &DragUpdate<Grip>) {
        let Some(geometry) = self.geometry() else {
            return;
        };
        match self.phase.get() {
            State::Attached {
                gesture: super::track_machine::TrackGesture::Grabbing(Grab::Thumb { index, offset }),
                ..
            } => {
                self.write(index, geometry.along(update.pos) - offset);
            }
            State::Attached {
                gesture: super::track_machine::TrackGesture::Grabbing(Grab::Body { from, values }),
                ..
            } => {
                self.move_body(from, &values, geometry.along(update.pos));
            }
            _ => {}
        }
    }
}

/// Write `starts` moved by `delta` to the thumbs, stopped where the lowest or
/// the highest meets a bound. The thumb moving away from the others goes
/// first, so none stops at a neighbor's old value.
fn move_all(
    thumbs: &[Target],
    starts: &[f64],
    delta: f64,
    (min, max): (f64, f64),
    write: fn(Target, f64),
) {
    let lowest = starts.iter().copied().fold(f64::INFINITY, f64::min);
    let highest = starts.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let delta = delta.min(max - highest).max(min - lowest);
    let moves = thumbs.iter().zip(starts);
    if delta > 0.0 {
        moves
            .rev()
            .for_each(|(thumb, start)| write(*thumb, start + delta));
    } else {
        moves.for_each(|(thumb, start)| write(*thumb, start + delta));
    }
}

/// The drag of one slider's thumbs and track: its payload is where the press
/// landed. Disabled while no track is attached; a source reads the disabled
/// state of the node it is attached to at each press. Setup only.
#[track_caller]
pub(crate) fn drag(
    session: EditSession<ThumbValues>,
    snapshot: Value<ThumbValues>,
    pointer: Pointer,
) -> DragApi<Grip> {
    let off = memo(move || !pointer.attached.get());
    use_drag::<Grip>(DragCoordinates::Window)
        .disabled(off)
        .edit(session, move || snapshot.get_untracked())
        .on_start(move |update: DragUpdate<Grip>| pointer.start(&update))
        .on_update(move |update: DragUpdate<Grip>| pointer.follow(&update))
        .on_end(move |_: DragUpdate<Grip>| pointer.phase.send(Event::Stop))
}
