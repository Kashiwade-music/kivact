//! Role: The tooltip card and the legend of a chart.

use super::model::{ChartIndicator, ChartLegend, ChartSeries, Hit, Target, series_color};
use crate::color::{BACKGROUND, BORDER_VAR, FOREGROUND, MUTED_FOREGROUND};
use crate::recipe_parts::MONO;
use kivact::geometry::{Point, Rect};
use kivact::motion::{Easing, Transition, animated};
use kivact::prelude::Element;
use kivact::state::{Value, memo};
use kivact::style::color::SHADOW_VAR;
use kivact::style::{Align, BorderStyle, Icon, Justify, Position, Shadow, Style, style, use_theme};
use kivact::view::{
    IntoView, Node, Role, View, column, dynamic, for_each, icon, node, node_ref, row, text,
};
use std::rc::Rc;

/// The distance between the chosen point and the card.
const OFFSET: f64 = 10.0;

/// Writes a card's title from the row's label.
pub(super) type TitleFormat = Rc<dyn Fn(&str) -> String>;
/// Builds the line of a series from its value.
pub(super) type SeriesRow = Rc<dyn Fn(&ChartSeries, f64) -> View>;

/// What a tooltip card shows besides the hit.
#[derive(Clone)]
pub(super) struct Card {
    pub(super) series: Value<Vec<ChartSeries>>,
    pub(super) indicator: Value<ChartIndicator>,
    pub(super) has_title: Value<bool>,
    /// Writes the title from the row's label.
    pub(super) title_format: Option<TitleFormat>,
    /// Builds the line of a series in place of the card's own.
    pub(super) row: Option<SeriesRow>,
    pub(super) format: Rc<dyn Fn(f64) -> String>,
}

impl Card {
    /// The card for `target` (chart.tsx `ChartTooltipContent`), beside the
    /// target's point in the canvas whose bounds are `bounds`.
    ///
    /// The card glides to a new point, and stands on the left of a point in
    /// the right half of the plot.
    pub(super) fn view(
        self,
        target: Value<Option<Target>>,
        bounds: Value<Option<Rect>>,
    ) -> impl IntoView {
        let glide = || Transition::tween(400.0, Easing::Ease);
        // While the card leaves, its target is gone: it stays at the last point.
        let start = Point::new(0.0, 0.0);
        let point = animated(
            move || target.with(|t| t.as_ref().map_or(start, |(_, at)| *at)),
            glide(),
        );
        let flip = animated(
            move || {
                let width = bounds.get().map_or(0.0, |rect| rect.width);
                let x = target.with(|t| t.as_ref().map_or(0.0, |(_, at)| at.x));
                if x > width / 2.0 { 1.0 } else { 0.0 }
            },
            glide(),
        );
        let card_ref = node_ref();
        let card = card_ref.rect();
        let hit = memo(move || target.with(|t| t.as_ref().map(|(hit, _)| hit.clone())));
        node()
            .with_node(|root| root.role(Role::Group))
            .node_ref(card_ref)
            // The pointer passes through the card to the plot (`pointer-events-none`).
            .hit_testable(false)
            .style(move || {
                let at = point.get();
                let height = bounds.get().map_or(0.0, |rect| rect.height);
                let own = card.get();
                let (width, own_height) = own.map_or((0.0, 0.0), |own| (own.width, own.height));
                let left = at.x + OFFSET - flip.get() * (2.0 * OFFSET + width);
                let top = (at.y + OFFSET).min(height - own_height).max(0.0);
                // The first layout measures the card; it is seen from the second.
                let opacity = if own.is_some() { 1.0 } else { 0.0 };
                surface().translate(left, top).opacity(opacity)
            })
            .child(dynamic(
                move || hit.get(),
                move |hit| hit.map(|hit| self.content(hit)),
            ))
    }

    fn content(&self, hit: Hit) -> impl IntoView + use<> {
        let count = hit.values.len();
        let indicator = self.indicator;
        // One row beside a tall mark carries the title itself.
        let is_nested = memo(move || {
            count == 1
                && matches!(
                    indicator.get(),
                    ChartIndicator::Line | ChartIndicator::Dashed
                )
        });
        let title = hit.title.map(|title| match &self.title_format {
            Some(format) => format(&title),
            None => title,
        });
        let rows: Vec<View> = hit
            .values
            .iter()
            .map(|&(index, value)| {
                let title = self.title(title.clone(), is_nested, true);
                self.line(index, value, is_nested, title)
            })
            .collect();
        column((
            self.title(title, is_nested, false),
            column(rows).style(style().gap(6)),
        ))
        .style(style().gap(6))
    }

    /// The title, where it stands while the only row carries it (`nested`) or
    /// over the rows.
    fn title(&self, title: Option<String>, is_nested: Value<bool>, nested: bool) -> View {
        let has_title = self.has_title;
        dynamic(
            move || has_title.get() && is_nested.get() == nested,
            move |is_shown| {
                title
                    .clone()
                    .filter(|_| is_shown)
                    .map(|title| text(title).style(style().font_weight(500)))
            },
        )
        .into_view()
    }

    /// The line of series `index`: its mark, its name and `value`, or what
    /// the caller builds of them.
    fn line(&self, index: usize, value: f64, is_nested: Value<bool>, title: View) -> View {
        let (series, indicator) = (self.series, self.indicator);
        if let Some(own) = self.row.clone() {
            return dynamic(
                move || series.with(|series| series.get(index).cloned()),
                move |series| series.map(|series| own(&series, value)),
            )
            .into_view();
        }
        let names = column((
            title,
            text(memo(move || name(series, index)))
                .style(style().color(MUTED_FOREGROUND).line_height(1.0)),
        ))
        .style(style().gap(6));
        let format = self.format.clone();
        let value = text(memo(move || format(value))).style(
            style()
                .font_family(MONO)
                .font_weight(500)
                .tabular_nums()
                .line_height(1.0),
        );
        let line = row((names, value)).style(move || {
            style()
                .flex_grow(1.0)
                .gap(8)
                .justify_content(Justify::SpaceBetween)
                .align_items(if is_nested.get() {
                    Align::End
                } else {
                    Align::Center
                })
        });
        let mark = dynamic(
            move || (series_icon(series, index), indicator.get()),
            move |(icon, indicator)| match (icon, indicator) {
                (Some(icon), _) => Some(icon_mark(icon, 10.0)),
                (None, ChartIndicator::None) => None,
                (None, indicator) => Some(mark(series, index, indicator, is_nested)),
            },
        );
        row((mark, line))
            .style(move || {
                style().gap(8).align_items(match indicator.get() {
                    ChartIndicator::Dot | ChartIndicator::None => Align::Center,
                    ChartIndicator::Line | ChartIndicator::Dashed => Align::Stretch,
                })
            })
            .into_view()
    }
}

/// `min-w-32 border border-border/50 bg-background px-2.5 py-1.5 shadow-xl`.
fn surface() -> Style {
    let theme = use_theme().get();
    let shadow = theme.get(&SHADOW_VAR);
    style()
        .position(Position::Absolute)
        .top(0)
        .left(0)
        .z_index(10)
        .min_width(128)
        .padding_x(10)
        .padding_y(6)
        .background(BACKGROUND)
        .color(FOREGROUND)
        .border(1, theme.get(&BORDER_VAR).with_alpha(0.5))
        .font_size(12)
        .line_height(16.0 / 12.0)
        .shadow(Shadow::new(0.0, 20.0, 25.0, shadow).spread(-5.0))
        .shadow(Shadow::new(0.0, 8.0, 10.0, shadow).spread(-6.0))
}

fn name(series: Value<Vec<ChartSeries>>, index: usize) -> String {
    series.with(|series| {
        series
            .get(index)
            .map(|s| s.label.clone())
            .unwrap_or_default()
    })
}

/// The icon of series `index`.
fn series_icon(series: Value<Vec<ChartSeries>>, index: usize) -> Option<Icon> {
    series.with(|series| series.get(index).and_then(|series| series.icon.clone()))
}

/// The icon of a series, `side` px and muted.
fn icon_mark(glyph: Icon, side: f64) -> Node {
    icon(glyph).style(
        style()
            .size(side, side)
            .flex_shrink(0.0)
            .align_self(Align::Center)
            .color(MUTED_FOREGROUND),
    )
}

/// The mark of series `index` in the tooltip, in its color.
fn mark(
    series: Value<Vec<ChartSeries>>,
    index: usize,
    indicator: ChartIndicator,
    is_nested: Value<bool>,
) -> Node {
    node().style(move || {
        let color = series.with(|series| series_color(series, index));
        let base = style().flex_shrink(0.0).border_radius(2.0);
        match indicator {
            ChartIndicator::Dot => base.size(10, 10).background(color),
            ChartIndicator::Line => base.width(4).background(color),
            ChartIndicator::Dashed => base
                .border(1.5, color)
                .border_style(BorderStyle::Dashed)
                .margin_y(if is_nested.get() { 2.0 } else { 0.0 }),
            ChartIndicator::None => base,
        }
    })
}

/// The legend at `place` of the plot (chart.tsx `ChartLegendContent`): the
/// icon of each series, or a swatch in its color, and its label.
pub(super) fn legend(
    series: Value<Vec<ChartSeries>>,
    place: ChartLegend,
    shows_icons: Value<bool>,
) -> Node {
    let count = memo(move || series.with(Vec::len));
    let items = for_each(
        move || (0..count.get()).collect::<Vec<_>>(),
        |index| *index,
        move |index| {
            let index = index.get_untracked();
            let mark = dynamic(
                move || series_icon(series, index).filter(|_| shows_icons.get()),
                move |icon| match icon {
                    Some(icon) => icon_mark(icon, 12.0),
                    None => swatch(series, index),
                },
            );
            row((mark, text(memo(move || name(series, index)))))
                .style(style().gap(6).align_items(Align::Center))
        },
    );
    let legend = style()
        .justify_content(Justify::Center)
        .align_items(Align::Center)
        .gap(16)
        .font_size(12)
        .line_height(16.0 / 12.0);
    row(items).style(if place == ChartLegend::Top {
        legend.padding_bottom(12)
    } else {
        legend.padding_top(12)
    })
}

/// `h-2 w-2 rounded-[2px]` in the color of series `index`.
fn swatch(series: Value<Vec<ChartSeries>>, index: usize) -> Node {
    node().style(move || {
        style()
            .size(8, 8)
            .flex_shrink(0.0)
            .border_radius(2.0)
            .background(series.with(|series| series_color(series, index)))
    })
}
