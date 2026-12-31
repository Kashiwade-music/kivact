//! Role: Value scales and round ticks of the chart kinds.

/// The number of ticks on a value axis, both ends included.
const TICKS: usize = 5;

/// A linear value axis from `lo` to `hi` in steps of `step`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Domain {
    pub(super) lo: f64,
    pub(super) hi: f64,
    step: f64,
}

impl Domain {
    /// A domain of five ticks on round values that contains zero and
    /// `min`..`max`.
    pub(super) fn nice(min: f64, max: f64) -> Self {
        let (mut lo, mut hi) = (min.min(0.0), max.max(0.0));
        // Values that are not finite, or whose width overflows, get a unit range.
        if !(hi - lo).is_finite() {
            (lo, hi) = (0.0, 1.0);
        }
        if hi - lo <= f64::EPSILON {
            hi = lo + 1.0;
        }
        // Zero is a tick, so a range on both sides of it can need a step more
        // than its width says: widen the step until five ticks are enough.
        let intervals = (TICKS - 1) as f64;
        let mut step = axis_step((hi - lo) / intervals, 0);
        let (mut below, mut above) = (0.0, 0.0);
        for wider in 0..TICKS {
            step = axis_step((hi - lo) / intervals, wider);
            (below, above) = ((-lo / step).ceil(), (hi / step).ceil());
            if below + above <= intervals {
                break;
            }
        }
        let spare = (intervals - below - above).max(0.0);
        if hi > 0.0 {
            above += spare;
        } else {
            below += spare;
        }
        Self {
            lo: -below * step,
            hi: above * step,
            step,
        }
    }

    /// The tick values from `lo` to `hi`.
    pub(super) fn ticks(&self) -> Vec<f64> {
        let count = ((self.hi - self.lo) / self.step).round() as usize;
        (0..=count)
            .map(|i| self.lo + self.step * i as f64)
            .collect()
    }

    /// Where `value` lies between `lo` (0) and `hi` (1).
    pub(super) fn fraction(&self, value: f64) -> f64 {
        (value - self.lo) / (self.hi - self.lo)
    }
}

/// The step of an axis with a fixed number of ticks: `rough` rounded up to a
/// multiple of a twentieth of the power of ten above it (a tenth for a step
/// below 10), and `wider` such parts more.
///
/// These are the ticks of Recharts, which draws shadcn's charts: always five,
/// on steps such as 80 or 150. `kivact_plot::nice::round_step` gives a plot
/// steps of 1, 2 and 5 only and as many ticks as fit, so a chart that used it
/// would not look like the original.
fn axis_step(rough: f64, wider: usize) -> f64 {
    let digits = rough.log10().floor() + 1.0;
    let power = 10f64.powf(digits);
    let parts = if digits == 1.0 { 10.0 } else { 20.0 };
    // The small allowance keeps an exact multiple from rounding up.
    ((rough / power * parts - 1e-9).ceil() + wider as f64) * power / parts
}

/// A generous estimate of the width of `text` set at `size` px.
///
/// Hit testing runs outside the drawing closure, where text cannot be
/// measured, so axis gutters use this estimate in both places.
pub(super) fn text_width(text: &str, size: f64) -> f64 {
    text.chars()
        .map(|c| match c {
            '.' | ',' | ' ' | ':' | '\'' | 'i' | 'l' | 'j' | 't' | 'f' | 'I' => 0.36,
            'm' | 'w' | 'M' | 'W' => 0.9,
            c if c.is_ascii() => 0.62,
            _ => 1.0,
        })
        .sum::<f64>()
        * size
}

#[cfg(test)]
mod tests {
    //! Role: Tests for the value domains of the charts.

    use super::*;

    #[test]
    fn a_domain_has_five_round_ticks_and_contains_zero() {
        let high = Domain::nice(0.0, 305.0);
        assert_eq!(high.ticks(), vec![0.0, 80.0, 160.0, 240.0, 320.0]);
        let mixed = Domain::nice(-3.0, 9.0);
        assert_eq!(mixed.ticks(), vec![-3.0, 0.0, 3.0, 6.0, 9.0]);
        // Zero is a tick, so the step is wider than a quarter of the range.
        let split = Domain::nice(-10.0, 90.0);
        assert!(split.ticks().contains(&0.0));
        assert!(split.lo <= -10.0 && split.hi >= 90.0);
        assert_eq!(split.ticks().len(), 5);
        assert_eq!(Domain::nice(-8.0, 0.0).ticks().last(), Some(&0.0));
    }

    #[test]
    fn an_empty_or_overflowing_range_still_has_a_finite_domain() {
        let empty = Domain::nice(0.0, 0.0);
        assert!(empty.step > 0.0 && empty.hi > empty.lo);
        let wide = Domain::nice(-f64::MAX, f64::MAX);
        assert_eq!((wide.lo, wide.hi), (0.0, 1.0));
    }
}
