//! Role: Store setup-only splitter options and immutable transition snapshots.
use kivact_core::state::Value;

pub(super) struct Input {
    pub scale: f64,
    pub snaps: Vec<f64>,
    pub collapse: Option<f64>,
    pub reset: Option<f64>,
    pub side: SplitterSide,
}

/// The pane of a splitter that Enter and a release below the threshold collapse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SplitterSide {
    /// The leading pane, whose size the splitter edits.
    #[default]
    Leading,
    /// The pane after the handle, which takes what the leading one leaves.
    Trailing,
}

/// What the setters of a [`super::SplitterApi`] store; read where they apply, so they
/// work in any order.
#[derive(Clone, Copy, Default)]
pub(super) struct SplitterOptions {
    pub(super) key_step: Option<Value<f64>>,
    pub(super) shift_step_factor: Option<f64>,
    pub(super) reset: Option<Value<Option<f64>>>,
    pub(super) scale: Option<Value<f64>>,
    pub(super) collapse: Option<f64>,
    pub(super) side: SplitterSide,
    pub(super) snaps: Option<Value<Vec<f64>>>,
}

impl SplitterOptions {
    pub(super) fn snapshot(self) -> Input {
        Input {
            scale: self.scale.map_or(1.0, |scale| scale.get_untracked()),
            snaps: self
                .snaps
                .map(|stops| stops.get_untracked())
                .unwrap_or_default()
                .into_iter()
                .filter(|stop| stop.is_finite() && (0.0..=1.0).contains(stop))
                .collect(),
            collapse: self.collapse,
            reset: self.reset.and_then(|reset| reset.get_untracked()),
            side: self.side,
        }
    }
}
