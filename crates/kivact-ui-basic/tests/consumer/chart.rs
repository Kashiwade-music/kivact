//! Role: Chart tests: series colors in both themes, value locale and the tooltip card.

use crate::support::distance;
use kivact::prelude::*;
use kivact::test::Screen;
use kivact::view::Node;
use kivact_ui_basic as basic;

/// A page painted with the `background` token of the theme in effect.
fn page(child: impl IntoView) -> Node {
    column(child).style(
        style()
            .background(basic::BACKGROUND)
            .color(basic::FOREGROUND)
            .padding(16)
            .gap(16)
            .flex_grow(1)
            .align_items(Align::Start),
    )
}

fn series() -> Vec<basic::ChartSeries> {
    vec![
        basic::ChartSeries::new("Desktop").color(rgb(0xe11d48)),
        basic::ChartSeries::new("Mobile").color(rgb(0x2563eb)),
    ]
}

fn rows() -> Vec<basic::ChartRow> {
    vec![
        basic::ChartRow::new("January", [186.0, 80.0]),
        basic::ChartRow::new("February", [305.0, 200.0]),
        basic::ChartRow::new("March", [237.0, 120.0]),
        basic::ChartRow::new("April", [73.0, 190.0]),
    ]
}

/// How many pixels of `screen` inside `rect` are near `color`.
fn count_near(screen: &Screen, rect: kivact::geometry::Rect, color: u32) -> usize {
    let shot = screen.screenshot();
    let scale = screen.scale();
    let (x0, y0) = ((rect.x * scale) as u32, (rect.y * scale) as u32);
    let x1 = ((rect.x + rect.width) * scale) as u32;
    let y1 = ((rect.y + rect.height) * scale) as u32;
    let mut found = 0;
    for y in y0..y1.min(shot.height) {
        for x in x0..x1.min(shot.width) {
            if shot.pixel(x, y).is_some_and(|p| distance(p, color) <= 6) {
                found += 1;
            }
        }
    }
    found
}

const RED: u32 = 0xe11d48;
const BLUE: u32 = 0x2563eb;

fn chart_of(kind: basic::ChartKind) -> basic::Chart {
    basic::chart(series(), rows())
        .kind(kind)
        .legend(basic::ChartLegend::Bottom)
        .style(style().size(520, 240))
        .test_id("chart")
}

#[test]
fn a_legend_stands_over_or_under_the_plot() {
    for (place, is_over) in [
        (basic::ChartLegend::Top, true),
        (basic::ChartLegend::Bottom, false),
    ] {
        let screen = mount_chart(kivact::style::ThemeMode::Light, move || {
            chart_of(basic::ChartKind::Bar).legend(place)
        });
        let chart = screen.get_by_test_id("chart").rect().expect("laid out");
        let label = screen.get_by_text("Desktop").rect().expect("laid out");
        assert_eq!(label.y < chart.y + chart.height / 2.0, is_over);
        assert!(screen.errors().is_empty(), "{:?}", screen.errors());
        screen.assert_layout();
    }
    let hidden = mount_chart(kivact::style::ThemeMode::Light, || {
        basic::chart(series(), rows())
    });
    assert!(hidden.query_by_text("Desktop").is_none());
}

/// The number of pixels in the color of the first series left of its label
/// `at` index in the page.
fn mark_pixels(screen: &Screen, at: usize) -> usize {
    let labels = screen.all_by_text("Desktop");
    let label = labels[at].rect().expect("laid out");
    let before = kivact::geometry::Rect::new(label.x - 20.0, label.y, 20.0, label.height);
    count_near(screen, before, RED)
}

#[test]
fn the_icon_of_a_series_stands_in_for_its_mark() {
    let mount = |shows_icons: bool| {
        mount_chart(kivact::style::ThemeMode::Light, move || {
            let [desktop, mobile] = ["phone", "app-window"];
            let series = series()
                .into_iter()
                .zip([desktop, mobile])
                .map(|(series, icon)| series.icon(icon))
                .collect::<Vec<_>>();
            basic::chart(series, rows())
                .legend(basic::ChartLegend::Top)
                .legend_icons(shows_icons)
                .style(style().size(520, 240))
        })
    };
    assert_eq!(mark_pixels(&mount(true), 0), 0, "an icon is muted");
    assert!(mark_pixels(&mount(false), 0) >= 40, "a mark has the color");
}

#[test]
fn the_tooltip_takes_a_title_of_its_own_no_marks_and_lines_of_its_own() {
    let hover = |screen: &Screen| {
        let rect = screen.get_by_test_id("chart").rect().expect("laid out");
        screen.mouse_move(rect.x + rect.width * 0.4, rect.y + 100.0);
        screen.run_until_idle();
    };
    let plain = mount_chart(kivact::style::ThemeMode::Light, || {
        chart_of(basic::ChartKind::Bar)
            .legend(basic::ChartLegend::Hidden)
            .indicator(basic::ChartIndicator::None)
            .tooltip_title_format(|month| format!("{month} 2024"))
    });
    hover(&plain);
    plain.get_by_text("February 2024");
    plain.get_by_text("305");
    let title = plain.get_by_text("February 2024").rect().expect("laid out");
    let label = plain.get_by_text("Desktop").rect().expect("laid out");
    assert_eq!(label.x, title.x, "nothing stands before the label");
    let own = mount_chart(kivact::style::ThemeMode::Light, || {
        chart_of(basic::ChartKind::Bar)
            .legend(basic::ChartLegend::Hidden)
            .tooltip_row(|series, value| {
                text(format!("{}: {value} visits", series.label())).into_view()
            })
    });
    hover(&own);
    own.get_by_text("Desktop: 305 visits");
    own.get_by_text("Mobile: 200 visits");
    for screen in [plain, own] {
        assert!(screen.errors().is_empty(), "{:?}", screen.errors());
        screen.assert_layout();
    }
}

#[test]
fn a_chart_total_keeps_its_digits_in_the_middle_over_its_label() {
    let screen = mount_chart(kivact::style::ThemeMode::Light, || {
        basic::chart(series(), rows())
            .kind(basic::ChartKind::Pie)
            .inner_radius(60.0)
            .center(basic::chart_total(1125.0).label("Visitors"))
            .style(style().size(250, 250))
            .test_id("chart")
    });
    let chart = screen.get_by_test_id("chart").rect().expect("laid out");
    let digits = screen.get_by_text("1,125").rect().expect("laid out");
    let label = screen.get_by_text("Visitors").rect().expect("laid out");
    let middle =
        |rect: kivact::geometry::Rect| (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    let ((chart_x, chart_y), (x, y)) = (middle(chart), middle(digits));
    assert!((x - chart_x).abs() <= 1.0 && (y - chart_y).abs() <= 1.0);
    assert!((middle(label).0 - chart_x).abs() <= 1.0);
    assert!((label.y - chart_y - 16.0).abs() <= 1.0);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

fn mount_chart(
    mode: kivact::style::ThemeMode,
    chart: impl FnOnce() -> basic::Chart + 'static,
) -> Screen {
    kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(basic::theme(mode))
            .window_size(640.0, 2400.0)
            .reduced_motion(),
        move || ((), page(chart())),
    )
    .0
}

#[test]
fn every_chart_kind_draws_its_series_in_their_colors_in_both_themes() {
    for mode in [
        kivact::style::ThemeMode::Light,
        kivact::style::ThemeMode::Dark,
    ] {
        for kind in [
            basic::ChartKind::Bar,
            basic::ChartKind::Line,
            basic::ChartKind::Area,
            basic::ChartKind::Pie,
            basic::ChartKind::Radar,
            basic::ChartKind::Radial,
        ] {
            let screen = mount_chart(mode, move || chart_of(kind));
            let rect = screen.get_by_test_id("chart").rect().expect("laid out");
            for (name, color) in [("red", RED), ("blue", BLUE)] {
                assert!(
                    count_near(&screen, rect, color) >= 10,
                    "{kind:?} draws the {name} series in {mode:?}"
                );
            }
            assert!(screen.errors().is_empty(), "{:?}", screen.errors());
            screen.assert_layout();
            screen.assert_layout();
        }
    }
}

#[test]
fn the_default_value_text_is_written_in_the_app_locale() {
    let screen = kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light))
            .window_size(640.0, 400.0)
            .reduced_motion()
            .host_locale("de-DE"),
        move || {
            let data = vec![basic::ChartRow::new("January", [1234.5, 80.0])];
            ((), basic::chart(series(), data).style(style().height(220)))
        },
    )
    .0;
    let chart = || screen.find_by_role(kivact::view::Role::Image, "Bar chart: Desktop, Mobile");
    assert!(chart().description().contains("1.234,5"));
    // The tooltip card is written in the locale too, and follows a change.
    let rect = chart().rect().expect("laid out");
    screen.mouse_move(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    screen.run_until_idle();
    assert!(screen.query_by_text("1.234,5").is_some());
    screen.set_host_locale(Some("en-US"));
    assert!(chart().description().contains("1,234.5"));
    assert!(screen.query_by_text("1.234,5").is_none());
    assert!(screen.query_by_text("1,234.5").is_some());
}

#[test]
fn hovering_a_chart_shows_the_tooltip_card_with_the_values() {
    let screen = mount_chart(kivact::style::ThemeMode::Light, || {
        chart_of(basic::ChartKind::Bar)
    });
    let rect = screen.get_by_test_id("chart").rect().expect("laid out");
    assert!(screen.query_by_text("February").is_none());
    // The second of four categories lies at 3/8 of the plot width.
    screen.mouse_move(rect.x + rect.width * 0.4, rect.y + 100.0);
    screen.run_until_idle();
    screen.get_by_text("February");
    screen.get_by_text("305");
    screen.get_by_text("200");
    assert_eq!(screen.all_by_text("Desktop").len(), 2, "legend and tooltip");
    // The tooltip swatches carry the series colors.
    let card = screen.get_by_text("February").rect().expect("laid out");
    let swatches = kivact::geometry::Rect::new(card.x - 20.0, card.y, 200.0, 80.0);
    assert!(count_near(&screen, swatches, RED) >= 20);
    // The card stands beside the category and follows the pointer along it.
    screen.mouse_move(rect.x + rect.width * 0.4 + 6.0, rect.y + 110.0);
    screen.run_until_idle();
    let moved = screen.get_by_text("February").rect().expect("laid out");
    assert_eq!((moved.x - card.x, moved.y - card.y), (0.0, 10.0));
    // The pointer passes through the card: over it, the plot still reports
    // what lies under the pointer.
    screen.mouse_move(card.x + 4.0, card.y + 4.0);
    screen.run_until_idle();
    assert!(screen.query_by_text("February").is_some() || screen.query_by_text("March").is_some());
    screen.assert_layout();
    screen.mouse_leave();
    screen.run_until_idle();
    assert!(screen.query_by_text("February").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    screen.assert_layout();
}

#[test]
fn the_arrow_keys_choose_the_row_of_the_tooltip() {
    let screen = mount_chart(kivact::style::ThemeMode::Light, || {
        chart_of(basic::ChartKind::Line)
    });
    screen.press_tab(false);
    screen.press_key(kivact::view::Key::ArrowRight);
    screen.get_by_text("January");
    screen.press_key(kivact::view::Key::ArrowRight);
    screen.get_by_text("February");
    screen.press_key(kivact::view::Key::ArrowLeft);
    screen.press_key(kivact::view::Key::ArrowLeft);
    screen.get_by_text("January");
    screen.press_key(kivact::view::Key::Escape);
    assert!(screen.query_by_text("January").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_tooltip_can_leave_out_its_title_and_a_chart_can_show_a_view_in_its_middle() {
    let screen = mount_chart(kivact::style::ThemeMode::Light, || {
        basic::chart(series(), rows())
            .kind(basic::ChartKind::Pie)
            .inner_radius(60.0)
            .center(text("1,363"))
            .tooltip_title(false)
            .style(style().size(250, 250))
            .test_id("chart")
    });
    let rect = screen.get_by_test_id("chart").rect().expect("laid out");
    let total = screen.get_by_text("1,363").rect().expect("laid out");
    let middle = rect.x + rect.width / 2.0;
    assert!((total.x + total.width / 2.0 - middle).abs() <= 1.0);
    // The first slice starts at the right and goes counterclockwise.
    screen.mouse_move(middle + 70.0, rect.y + rect.height / 2.0 - 10.0);
    screen.run_until_idle();
    screen.get_by_text("801");
    // The middle of the ring is no slice.
    screen.mouse_move(middle, rect.y + rect.height / 2.0);
    screen.run_until_idle();
    assert!(screen.query_by_text("801").is_none());
}
