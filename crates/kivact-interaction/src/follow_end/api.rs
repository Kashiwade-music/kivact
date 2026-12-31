//! Role: Keep a vertical scroll viewport attached to the end of growing content.

use super::machine::{Effect, Event, Machine, Motion, Sample, State};
use crate::options_cell::OptionsCell;
use kivact_types::Revision;

use kivact_core::geometry::Point;
use kivact_core::motion::Easing;
use kivact_core::platform::is_motion_reduced;
use kivact_core::state::{MachineHandle, Value, effect, machine, memo};
use kivact_core::view::{NodeRef, ScrollBehavior};

/// Queries and commands for a vertical viewport that follows growing content.
#[derive(Clone, Copy)]
pub struct FollowEndApi {
    end: Value<Option<f64>>,
    distance: Value<f64>,
    state: MachineHandle<Machine>,
}

impl FollowEndApi {
    /// The distance in pixels from the current offset to the end.
    ///
    /// Before layout establishes an end, this reports zero.
    pub fn distance(&self) -> Value<f64> {
        self.distance
    }

    /// Reattach to the end and bring it into view.
    pub fn jump_to_end(&self) {
        if let Some(end) = self.end.get_untracked() {
            self.state.send(Event::Jump(end));
        }
    }

    /// The greatest offset, once the content is laid out.
    pub(crate) fn end(&self) -> Value<Option<f64>> {
        self.end
    }

    /// Leave the end and glide to `offset`.
    pub(crate) fn go_to(&self, offset: f64) {
        self.state.send(Event::GoTo(offset));
    }

    /// Leave the end and put `offset` at the start of the view. Each ticket
    /// moves it once, and one that is older than the last does nothing.
    pub(crate) fn place(&self, ticket: u64, offset: f64, motion: Motion) {
        self.state.send(Event::Place {
            ticket,
            offset,
            motion,
        });
    }
}

/// How a viewport follows its end.
#[derive(Clone, Copy, Default)]
pub(crate) struct FollowOptions {
    /// How near to the end scrolling resumes following, in pixels.
    pub(crate) reattach: f64,
    /// The generation of the history before the content.
    pub(crate) history: Option<Value<u64>>,
}

/// Follow content growth until the user scrolls away from the end.
///
/// Call during setup and attach both references to the vertical viewport and its
/// measured content. Scrolling back within `reattach_distance` pixels resumes
/// following. An optional history revision preserves the position on prepend.
/// Update that revision in the same batch as the prepended content.
pub fn use_follow_end(
    viewport: NodeRef,
    content: NodeRef,
    reattach_distance: impl Into<f64>,
    history_revision: Option<Value<u64>>,
) -> FollowEndApi {
    let options = OptionsCell::new(FollowOptions {
        reattach: reattach_distance.into(),
        history: history_revision,
    });
    follow(viewport, content, options)
}

/// [`use_follow_end`] with options that the viewport's own setup may still set.
pub(crate) fn follow(
    viewport: NodeRef,
    content: NodeRef,
    options: OptionsCell<FollowOptions>,
) -> FollowEndApi {
    let viewport_rect = viewport.rect();
    let content_rect = content.rect();
    let offset = viewport.scroll_offset();
    let geometry = memo(move || {
        content_rect
            .get()
            .zip(viewport_rect.get())
            .map(|(content, viewport)| {
                ((content.height - viewport.height).max(0.0), content.height)
            })
    });
    let end = memo(move || geometry.get().map(|(end, _)| end));
    let distance = memo(move || end.get().map_or(0.0, |end| (end - offset.get().y).max(0.0)));
    let state = machine(
        State::default(),
        move || Machine {
            reattach: options.get().reattach,
        },
        move |_, command| {
            let (y, behavior) = match command {
                Effect::Scroll(y) => (y, ScrollBehavior::Instant),
                Effect::Glide(y) if is_motion_reduced().get_untracked() => {
                    (y, ScrollBehavior::Instant)
                }
                Effect::Glide(y) => (y, ScrollBehavior::Smooth(Easing::EaseOut)),
            };
            viewport.scroll_to(Point::new(offset.get_untracked().x, y), behavior);
        },
    );
    effect(move || {
        let Some((end, height)) = geometry.get() else {
            return;
        };
        state.send(Event::Observe(Sample {
            end,
            height,
            offset: offset.get().y,
            revision: options
                .value()
                .get()
                .history
                .map(|revision| Revision(revision.get())),
        }));
    });
    FollowEndApi {
        end,
        distance,
        state,
    }
}
