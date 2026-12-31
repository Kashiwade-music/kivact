//! Role: Provide binding-backed carousel commands and observable state.
use super::autoplay::{self, Autoplay};
use super::machine::{CarouselState, Effect, Event, Machine};
use kivact_core::state::{IntoValue, MachineHandle, Signal, Value, machine, memo, on_mount};
use kivact_macros::Prop;
use std::time::Duration;
/// How scrolling settles between slides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Prop)]
pub enum Snap {
    /// Preserve the user's scroll position.
    None,
    /// Settle on the nearest slide after scrolling stops.
    #[default]
    Mandatory,
}
/// Headless carousel controller. Slide geometry belongs to its viewport.
#[derive(Clone, Copy)]
pub struct CarouselApi {
    state: MachineHandle<Machine>,
    index: Signal<usize>,
    count: usize,
}
/// Create a carousel controller over a caller-owned index and slide count.
///
/// `scroll_to` moves the viewport to a slide. It runs for every command and
/// every outside write of the index, never for the user's own scroll.
#[track_caller]
pub fn use_carousel(
    index: Signal<usize>,
    count: usize,
    scroll_to: impl Fn(usize) + 'static,
) -> CarouselApi {
    let state = machine(
        CarouselState::Idle {
            index: index.get_untracked().min(count.saturating_sub(1)),
        },
        || Machine,
        move |_, effect| match effect {
            Effect::Go(at) => {
                index.set(at);
                scroll_to(at);
            }
            Effect::Settled(at) => index.set(at),
        },
    );
    state.feed(
        memo(move || index.get().min(count.saturating_sub(1))),
        Event::GoTo,
    );
    CarouselApi {
        state,
        index,
        count,
    }
}
impl CarouselApi {
    /// Observe the navigation state.
    pub fn state(self) -> Value<CarouselState> {
        memo(move || self.state.get())
    }
    /// Read the caller's selected slide.
    pub fn index(self) -> Value<usize> {
        self.index.into_value()
    }
    /// Select a slide, clamped to the available range.
    pub fn go_to(self, index: usize) {
        self.state
            .send(Event::GoTo(index.min(self.count.saturating_sub(1))));
    }
    /// Move by a signed number of slides, optionally wrapping.
    pub fn step(self, delta: isize, looping: bool) {
        if self.count == 0 {
            return;
        }
        let at = self.index.get_untracked() as isize;
        let count = self.count as isize;
        self.go_to(if looping {
            (at + delta).rem_euclid(count)
        } else {
            (at + delta).clamp(0, count - 1)
        } as usize);
    }
    /// Call `advance` each time `interval` has passed while `running` is true.
    ///
    /// The time starts again when the slide changes, whatever changed it, and
    /// when `running` becomes true. The caller keeps `running` false while the
    /// pointer or the focus is in the carousel and under reduced motion. An
    /// interval of zero never runs. Setup only.
    #[track_caller]
    pub fn autoplay(
        self,
        interval: Duration,
        running: impl IntoValue<bool>,
        advance: impl Fn() + 'static,
    ) {
        let timer = machine(
            Autoplay::Held,
            move || autoplay::Machine { interval },
            move |_, autoplay::Effect::Advance| advance(),
        );
        let running = running.into_value();
        let runs = memo(move || !interval.is_zero() && running.get());
        timer.feed(self.index(), |_| autoplay::Event::Moved);
        timer.feed(runs, autoplay::Event::Run);
        // `feed` leaves out the first value.
        on_mount(move || timer.send(autoplay::Event::Run(runs.get_untracked())));
    }
    /// Record the nearest slide during scrolling; commits after 120 ms of idle.
    pub fn scrolling(self, nearest: usize) {
        self.state.send(Event::ScrollObserved(
            nearest.min(self.count.saturating_sub(1)),
            kivact_core::custom::clock_now(),
        ));
    }
}
