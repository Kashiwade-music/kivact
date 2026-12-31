//! Role: The sizes a pane beside a handle may take.

/// The limits of a pane, in the unit its handle edits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PaneLimits {
    pub(crate) min: f64,
    pub(crate) max: f64,
    /// The size of the collapsed pane, for one that collapses.
    pub(crate) collapsed: Option<f64>,
}

impl PaneLimits {
    /// The least size there is, open or collapsed.
    pub(crate) fn least(self) -> f64 {
        self.collapsed
            .map_or(self.min, |collapsed| collapsed.min(self.min))
    }

    /// The size a pane asked to be `size` takes: below its minimum it stays
    /// at the minimum, and one that collapses does so from half way down.
    pub(crate) fn settle(self, size: f64) -> f64 {
        let size = size.min(self.max);
        if size >= self.min {
            return size;
        }
        match self.collapsed {
            Some(collapsed) if size < (collapsed + self.min) / 2.0 => collapsed.min(self.min),
            _ => self.min,
        }
    }
}

#[cfg(test)]
mod tests {
    //! Role: Check where a dragged pane settles.
    use super::PaneLimits;

    #[test]
    fn a_pane_collapses_from_half_way_below_its_minimum() {
        let pane = PaneLimits {
            min: 100.0,
            max: 300.0,
            collapsed: Some(20.0),
        };
        assert_eq!(pane.settle(400.0), 300.0);
        assert_eq!(pane.settle(150.0), 150.0);
        assert_eq!(pane.settle(61.0), 100.0);
        assert_eq!(pane.settle(59.0), 20.0);
        assert_eq!(pane.least(), 20.0);
    }

    #[test]
    fn a_pane_that_does_not_collapse_stays_at_its_minimum() {
        let pane = PaneLimits {
            min: 100.0,
            max: 300.0,
            collapsed: None,
        };
        assert_eq!(pane.settle(0.0), 100.0);
        assert_eq!(pane.least(), 100.0);
    }
}
