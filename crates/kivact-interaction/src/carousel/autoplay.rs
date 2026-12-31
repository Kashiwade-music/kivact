//! Role: Own the timer that moves a carousel by itself while nothing holds it.
use kivact_core::state::{Machine as MachineTrait, Step};
use std::time::Duration;

/// Whether the timer runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Autoplay {
    /// The user is at the carousel, or motion is reduced.
    Held,
    /// The next move is scheduled.
    Waiting,
}

pub(super) enum Event {
    /// Whether the carousel may move by itself changed.
    Run(bool),
    /// The slide changed: it stays for a whole interval.
    Moved,
    Due,
}

pub(super) enum Effect {
    Advance,
}

pub(super) struct Machine {
    pub(super) interval: Duration,
}

impl MachineTrait for Machine {
    type State = Autoplay;
    type Event = Event;
    type Effect = Effect;
    fn transition(&self, state: &Autoplay, event: Event) -> Step<Autoplay, Event, Effect> {
        match (state, event) {
            (_, Event::Run(false)) => Step::to(Autoplay::Held).cancel(Event::Due),
            (Autoplay::Held, Event::Run(true)) | (Autoplay::Waiting, Event::Moved) => {
                Step::to(Autoplay::Waiting).after(self.interval, Event::Due)
            }
            (Autoplay::Waiting, Event::Due) => Step::stay()
                .after(self.interval, Event::Due)
                .with(Effect::Advance),
            _ => Step::stay(),
        }
    }
}
