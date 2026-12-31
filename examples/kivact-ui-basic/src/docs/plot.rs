//! Catalog page of Plot: lines, points, stems, histograms and heatmaps.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact_plot::{
    AxisScale, LineDash, PlotAxis, PlotModel, PlotRange, PlotSeries, PlotView, TickFormat, plot,
};

pub(crate) fn page() -> Page {
    Page::new("plot", "Plot", "Components", include_str!("plot.rs"))
        .description("Draws the series of a PlotModel on axes that can be zoomed and panned. Drag to move; the wheel zooms the x axis (with Ctrl, the y axis; the horizontal wheel and the wheel with Shift move it); + and -, PageUp, PageDown and the arrow keys work too; 0 or a double click returns to the automatic range. Each axis can be linear or logarithmic (Log10), and the tick format can be changed.")
        .usage("use kivact::prelude::*;\nuse kivact_plot::{PlotAxis, PlotModel, PlotSeries, plot};")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "frequency",
            "Frequency Response",
            "A line with a logarithmic x axis and SI tick labels. The range starts as PlotRange::Auto, and each change makes it PlotRange::Manual.",
            frequency,
        ).wide())
        .example(Example::new(
            "heatmap",
            "Heatmap",
            "PlotSeries::heatmap draws a grid of z values, with the row and column edges, in colors. Unless z_range sets the color range, the finite minimum and maximum of z are used. Pointing at a cell shows its value.",
            heatmap,
        ).wide())
        .example(Example::new(
            "lines",
            "Lines",
            "Each series takes the next chart color of the theme. dash(..), width(..) and color(..) change one of them, and the legend names them.",
            lines,
        ).wide())
        .example(Example::new(
            "points",
            "Points and Stems",
            "PlotSeries::points draws measurements as circles. PlotSeries::stems draws a line from the bottom of the plot to each value.",
            points_and_stems,
        ).wide())
        .example(Example::new(
            "histogram",
            "Histogram",
            "PlotSeries::steps takes the edges of the bars and one value for each bar, so there is one edge more than there are values.",
            histogram,
        ).wide())
        .example(Example::new(
            "range",
            "Controlled Range",
            "With range(signal) the app owns the visible range. The buttons write it, and moving or zooming the plot writes it too.",
            controlled_range,
        ).wide())
}

// example: frequency
fn frequency() -> impl IntoView {
    let frequencies: Vec<f64> = (0..=60)
        .map(|i| 10f64.powf(1.0 + f64::from(i) / 20.0))
        .collect();
    let gain: Vec<f64> = frequencies
        .iter()
        .map(|f| 20.0 * (1.0 / (1.0 + (f / 200.0).powi(2)).sqrt()).log10())
        .collect();
    let model = PlotModel::new(
        PlotAxis::new("Frequency")
            .scale(AxisScale::Log10)
            .format(TickFormat::Si),
        PlotAxis::new("Gain").format(TickFormat::Decibel),
    )
    .title("Low-pass response")
    .legend(false)
    .series(PlotSeries::line("Gain", frequencies, gain));
    plot(model).style(style().width(pct(100)))
}
// end example

// example: heatmap
fn heatmap() -> impl IntoView {
    let (rows, cols) = (12_u32, 24_u32);
    let x_edges: Vec<f64> = (0..=cols).map(f64::from).collect();
    let y_edges: Vec<f64> = (0..=rows).map(f64::from).collect();
    let z: Vec<f64> = (0..rows)
        .flat_map(|r| {
            (0..cols).map(move |c| {
                let (r, c) = (f64::from(r), f64::from(c));
                (r * 0.5).sin() + (c * 0.3).cos()
            })
        })
        .collect();
    let model = PlotModel::new(PlotAxis::new("Column"), PlotAxis::new("Row"))
        .title("Cell values")
        .legend(false)
        .series(PlotSeries::heatmap("Value", x_edges, y_edges, z).z_range(-2.0, 2.0));
    plot(model).style(style().width(pct(100)))
}
// end example

// example: lines
fn lines() -> impl IntoView {
    let days: Vec<f64> = (0..=30).map(f64::from).collect();
    let wave = |shift: f64, scale: f64| -> Vec<f64> {
        days.iter()
            .map(|day| 20.0 + scale * ((day + shift) / 5.0).sin())
            .collect()
    };
    let model = PlotModel::new(PlotAxis::new("Day"), PlotAxis::new("Temperature"))
        .series(PlotSeries::line("Kyoto", days.clone(), wave(0.0, 6.0)))
        .series(PlotSeries::line("Oslo", days.clone(), wave(4.0, 4.0)).dash(LineDash::Dashed))
        .series(
            PlotSeries::line("Average", days.clone(), vec![20.0; days.len()])
                .dash(LineDash::Dotted)
                .width(1.5),
        );
    plot(model).style(style().width(pct(100)))
}
// end example

// example: points
fn points_and_stems() -> impl IntoView {
    let hours: Vec<f64> = (1..=12).map(f64::from).collect();
    let measured = vec![2.1, 3.4, 2.8, 4.6, 5.2, 4.9, 6.1, 7.4, 6.8, 8.2, 8.0, 9.3];
    let errors = vec![0.4, 0.9, 0.3, 1.2, 0.8, 0.5, 0.6, 1.4, 0.7, 1.1, 0.4, 0.9];
    let model = PlotModel::new(PlotAxis::new("Hour"), PlotAxis::new("Value"))
        .series(PlotSeries::stems("Error", hours.clone(), errors))
        .series(PlotSeries::points("Measured", hours, measured).radius(4.0));
    plot(model).style(style().width(pct(100)))
}
// end example

// example: histogram
fn histogram() -> impl IntoView {
    let edges: Vec<f64> = (0..=10).map(|edge| f64::from(edge) * 10.0).collect();
    let answers = vec![2.0, 5.0, 9.0, 17.0, 26.0, 31.0, 22.0, 12.0, 6.0, 1.0];
    let model = PlotModel::new(PlotAxis::new("Score"), PlotAxis::new("Answers"))
        .legend(false)
        .series(PlotSeries::steps("Answers", edges, answers));
    plot(model).style(style().width(pct(100)))
}
// end example

// example: range
fn controlled_range() -> impl IntoView {
    let range = signal(PlotRange::Auto);
    let seconds: Vec<f64> = (0..=400).map(|i| f64::from(i) / 40.0).collect();
    let signal_level: Vec<f64> = seconds
        .iter()
        .map(|t| (t * 6.0).sin() * (-t / 4.0).exp())
        .collect();
    let model = PlotModel::new(PlotAxis::new("Seconds"), PlotAxis::new("Level"))
        .legend(false)
        .series(PlotSeries::line("Level", seconds, signal_level));
    let first_second = PlotView {
        x_min: 0.0,
        x_max: 1.0,
        y_min: -1.0,
        y_max: 1.0,
    };
    column((
        plot(model).range(range).style(style().width(pct(100))),
        row((
            button("First second")
                .variant(ButtonVariant::Outline)
                .on_press(move || range.set(PlotRange::Manual(first_second))),
            button("Everything")
                .variant(ButtonVariant::Outline)
                .on_press(move || range.set(PlotRange::Auto)),
        ))
        .style(style().gap(8)),
    ))
    .style(style().gap(16).width(pct(100)))
}
// end example
