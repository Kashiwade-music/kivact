//! Role: A pane of a split: its content, its limits and its size to start with.

use crate::pane_limits::PaneLimits;
use kivact_core::view::{IntoView, View};

/// The least share of a pane that sets none.
const LEAST_SHARE: f64 = 0.1;

/// A pane of a [`split`](crate::split) with limits. Built by [`split_pane`].
pub struct SplitPane {
    pub(super) content: View,
    pub(super) size: PaneSize,
}

/// The sizes of a pane as the caller gave them, in shares of the group.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct PaneSize {
    min: Option<f64>,
    max: Option<f64>,
    default: Option<f64>,
    collapsed: Option<f64>,
    collapsible: bool,
}

/// A pane of a [`split`](crate::split) around `content`, for the ones with
/// limits; a pane without any is the view itself.
///
/// All sizes are shares of the group, from 0 to 1. `min_size` (default 0.1)
/// and `max_size` (default 1) are the limits of a drag. `default_size` is the
/// share the pane has while the `sizes` of the split are empty, and the one a
/// double click on its handle gives back. A `collapsible(true)` pane goes to
/// its `collapsed_size` (default 0) when it is dragged to less than half way
/// between that and its minimum, and Enter on its handle collapses it and
/// opens it again. The arrow keys stop at the minimum.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{split, split_pane};
///
/// fn workspace() -> impl IntoView {
///     let sizes = signal(Vec::new());
///     let files = split_pane(text("Files"))
///         .default_size(0.25)
///         .min_size(0.15)
///         .max_size(0.4)
///         .collapsible(true);
///     split(sizes, (files, text("Editor"))).style(style().height(200))
/// }
/// ```
#[track_caller]
pub fn split_pane(content: impl IntoView) -> SplitPane {
    SplitPane {
        content: content.into_view(),
        size: PaneSize::default(),
    }
}

impl SplitPane {
    /// The least share of the pane while it is open.
    pub fn min_size(mut self, share: impl Into<f64>) -> Self {
        self.size.min = Some(share.into());
        self
    }

    /// The greatest share of the pane.
    pub fn max_size(mut self, share: impl Into<f64>) -> Self {
        self.size.max = Some(share.into());
        self
    }

    /// The share the pane starts with and returns to on a double click.
    pub fn default_size(mut self, share: impl Into<f64>) -> Self {
        self.size.default = Some(share.into());
        self
    }

    /// Whether the pane collapses (default false).
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.size.collapsible = collapsible;
        self
    }

    /// The share of the collapsed pane, such as the room of its icons.
    pub fn collapsed_size(mut self, share: impl Into<f64>) -> Self {
        self.size.collapsed = Some(share.into());
        self
    }
}

impl<V: IntoView> From<V> for SplitPane {
    fn from(content: V) -> Self {
        split_pane(content)
    }
}

impl PaneSize {
    /// The limits in percent of the group, with nonsense values replaced.
    pub(super) fn limits(self) -> PaneLimits {
        let share = |given: Option<f64>, default: f64| {
            let given = given.filter(|share| share.is_finite());
            given.map_or(default, |share| share.clamp(0.0, 1.0)) * 100.0
        };
        let min = share(self.min, LEAST_SHARE);
        PaneLimits {
            min,
            max: share(self.max, 1.0).max(min),
            collapsed: self.collapsible.then(|| share(self.collapsed, 0.0)),
        }
    }

    /// The share to start with.
    pub(super) fn default_share(self) -> Option<f64> {
        self.default
            .filter(|share| share.is_finite())
            .map(|share| share.clamp(0.0, 1.0))
    }
}

/// The panes of a [`split`](crate::split): a tuple, an array or a `Vec` of
/// views and [`split_pane`]s.
pub struct SplitPanes(pub(super) Vec<SplitPane>);

impl<P: Into<SplitPane>> From<Vec<P>> for SplitPanes {
    fn from(panes: Vec<P>) -> Self {
        Self(panes.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<SplitPane>, const N: usize> From<[P; N]> for SplitPanes {
    fn from(panes: [P; N]) -> Self {
        Self(panes.into_iter().map(Into::into).collect())
    }
}

macro_rules! panes_from_tuple {
    ($($name:ident),+) => {
        impl<$($name: Into<SplitPane>),+> From<($($name,)+)> for SplitPanes {
            #[allow(non_snake_case, reason = "tuple element bindings reuse the type parameter names")]
            fn from(($($name,)+): ($($name,)+)) -> Self {
                Self(vec![$($name.into()),+])
            }
        }
    };
}

panes_from_tuple!(A);
panes_from_tuple!(A, B);
panes_from_tuple!(A, B, C);
panes_from_tuple!(A, B, C, D);
panes_from_tuple!(A, B, C, D, E);
panes_from_tuple!(A, B, C, D, E, F);
