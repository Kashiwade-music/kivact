//! Role: Preserve collapsed sizes and settle splitter drags at normalized stops.
use super::options::{Input, SplitterSide};
use crate::nearest_snap;
use crate::policy::scalar::ScalarRange;
use kivact_core::state::{Machine as MachineTrait, Step};
#[derive(Clone, Copy, PartialEq)]
pub(super) enum PanelSize {
    Expanded(f64),
    Collapsed { restore: f64 },
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Drag {
    Idle,
    Dragging { origin: f64 },
}
#[derive(Clone, Copy, PartialEq)]
pub(super) struct State {
    pub panel: PanelSize,
    pub drag: Drag,
}
pub(super) enum Event {
    Observe(f64),
    Begin,
    Move(f64),
    End(bool),
    Toggle,
    Disabled(bool),
}
pub(super) enum Effect {
    Write(f64),
}
pub(super) struct Machine {
    pub options: Input,
    pub range: ScalarRange,
    pub value: f64,
}
impl MachineTrait for Machine {
    type State = State;
    type Event = Event;
    type Effect = Effect;
    fn transition(&self, state: &State, event: Event) -> Step<State, Event, Effect> {
        let mut next = *state;
        match event {
            Event::Disabled(false) => Step::stay(),
            Event::Disabled(true) => {
                next.drag = Drag::Idle;
                Step::to(next)
            }
            Event::Observe(value) => {
                next.panel = self.panel_at(state, value);
                Step::to(next)
            }
            Event::Begin => {
                next.drag = Drag::Dragging { origin: self.value };
                Step::to(next)
            }
            Event::Move(travel) => {
                let Drag::Dragging { origin } = state.drag else {
                    return Step::stay();
                };
                Step::stay().with(Effect::Write(origin + travel * self.options.scale))
            }
            Event::End(commit) => {
                next.drag = Drag::Idle;
                if !commit {
                    return Step::to(next);
                }
                let span = self.range.max() - self.range.min();
                let ratio = if span > 0.0 {
                    (self.value - self.range.min()) / span
                } else {
                    0.0
                };
                let share = match self.options.side {
                    SplitterSide::Leading => ratio,
                    SplitterSide::Trailing => 1.0 - ratio,
                };
                if self
                    .options
                    .collapse
                    .is_some_and(|threshold| share < threshold)
                {
                    let restore = match state.drag {
                        Drag::Dragging { origin } => origin,
                        Drag::Idle => self.value,
                    };
                    next.panel = PanelSize::Collapsed { restore };
                    return Step::to(next).with(Effect::Write(self.collapsed()));
                }
                if let Some(index) = nearest_snap(ratio, &self.options.snaps) {
                    let value = self.range.min() + span * self.options.snaps[index];
                    next.panel = self.panel_at(state, value);
                    return Step::to(next).with(Effect::Write(value));
                }
                next.panel = self.panel_at(state, self.value);
                Step::to(next)
            }
            Event::Toggle => {
                let value = if self.is_collapsed(self.value) {
                    let restore = self.restore(state);
                    next.panel = PanelSize::Expanded(restore);
                    restore
                } else {
                    next.panel = PanelSize::Collapsed {
                        restore: self.value,
                    };
                    self.collapsed()
                };
                Step::to(next).with(Effect::Write(value))
            }
        }
    }
}

impl Machine {
    /// The end of the range where the pane that collapses is smallest.
    fn collapsed(&self) -> f64 {
        match self.options.side {
            SplitterSide::Leading => self.range.min(),
            SplitterSide::Trailing => self.range.max(),
        }
    }
    /// Whether `value` is there, up to the rounding of a share.
    fn is_collapsed(&self, value: f64) -> bool {
        let span = self.range.max() - self.range.min();
        (value - self.collapsed()).abs() <= span.abs() * 1e-9
    }
    /// Where the pane opens again: where it was, else the reset value, else
    /// the middle of the range.
    fn restore(&self, state: &State) -> f64 {
        match state.drag {
            Drag::Dragging { origin } if !self.is_collapsed(origin) => origin,
            _ => match state.panel {
                PanelSize::Collapsed { restore } => restore,
                PanelSize::Expanded(value) if !self.is_collapsed(value) => value,
                PanelSize::Expanded(_) => self
                    .options
                    .reset
                    .filter(|reset| !self.is_collapsed(*reset))
                    .unwrap_or_else(|| (self.range.min() + self.range.max()) / 2.0),
            },
        }
    }
    fn panel_at(&self, state: &State, value: f64) -> PanelSize {
        if self.is_collapsed(value) {
            PanelSize::Collapsed {
                restore: self.restore(state),
            }
        } else {
            PanelSize::Expanded(value)
        }
    }
}
