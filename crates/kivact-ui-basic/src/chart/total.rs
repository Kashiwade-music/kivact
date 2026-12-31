//! Role: The number in the middle of a pie or radial chart, with its label.

use super::view::default_format;
use crate::MUTED_FOREGROUND;
use kivact::component;
use kivact::i18n::use_locale;
use kivact::state::{Value, memo};
use kivact::style::{Align, Position, pct, style};
use kivact::view::{column, text};

/// A total for the `.center(..)` of a [`chart`](crate::chart()): the number in
/// large digits, exactly in the middle, with a muted `label` under it.
///
/// The number is written as the chart writes its values; `value_format` writes
/// it in another way. The digits are 30 px (`text-3xl`): give the total a
/// `font_size` with `.style(..)` for others.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn visitors() -> impl IntoView {
///     let browsers = ["Chrome", "Safari"].map(basic::ChartSeries::new);
///     basic::chart(browsers.to_vec(), vec![basic::ChartRow::new("Visitors", [275.0, 200.0])])
///         .kind(basic::ChartKind::Pie)
///         .inner_radius(60.0)
///         .center(basic::chart_total(475.0).label("Visitors"))
/// }
/// ```
#[component]
pub fn chart_total(
    value: Value<f64>,
    label: Option<Value<String>>,
    value_format: Option<Rc<dyn Fn(f64) -> String>>,
) -> impl Element {
    let format = value_format.unwrap_or_else(|| default_format(use_locale()));
    let digits = text(memo(move || format(value.get()))).style(style().line_height(1.2));
    let label = label.map(|label| {
        // Out of the flow, so that the digits keep the middle (`y + 24`).
        text(label).style(
            style()
                .position(Position::Absolute)
                .top(pct(50))
                .margin_top(16)
                .font_size(12)
                .line_height(16.0 / 12.0)
                .font_weight(400)
                .color(MUTED_FOREGROUND),
        )
    });
    column((digits, label)).base_style(
        style()
            .position(Position::Relative)
            .align_items(Align::Center)
            .font_size(30)
            .font_weight(700)
            .tabular_nums(),
    )
}
