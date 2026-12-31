//! Role: Text with a band of light running over it, for work in progress.

use crate::FOREGROUND;
use kivact::component;
use kivact::motion::{Easing, Transition, looping};
use kivact::platform::is_motion_reduced;
use kivact::state::{Value, memo};
use kivact::style::{Color, Gradient, ThemeMode, linear_gradient, pct, style, use_theme};
use kivact::view::{node, node_ref, text};

/// Half the width of the band: `3ch + 40px` of the kit's 12 px text.
const SPREAD: f64 = 63.0;
/// The direction of the band: 20 degrees off the reading direction.
const ANGLE: f64 = 110.0;
/// The time one band takes to cross the text, in milliseconds.
const PERIOD_MS: f64 = 2000.0;
/// What the band leaves of the text in a light theme.
const LIGHT_BAND_ALPHA: f64 = 0.2;
/// How much of the text shows beside the band in a dark theme.
const DARK_TEXT_ALPHA: f64 = 0.65;

/// One line of text with a band of light running over it (`shimmer`), for a
/// title or a status whose work is in progress.
///
/// The text keeps the font and the color around it, and ends in an ellipsis
/// when it is cut. Under reduced motion, and while `active` is false, the text
/// is plain.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn status(busy: Signal<bool>) -> impl IntoView {
///     basic::shimmer("Reading 4 files").active(busy)
/// }
/// ```
#[component]
pub fn shimmer(
    content: Value<String>,
    #[prop(default = true)] active: Value<bool>,
) -> impl Element {
    let frame = node_ref();
    let rect = frame.rect();
    let reduced = is_motion_reduced();
    let running = memo(move || active.get() && !reduced.get());
    let round = Transition::tween(PERIOD_MS, Easing::Linear);
    let progress = looping(0.0, 1.0, round, running);
    let theme = use_theme();
    let dark = memo(move || theme.with(|theme| theme.mode() == ThemeMode::Dark));
    let line = text(content).style(move || {
        let line = style().single_line();
        if !running.get() {
            return line;
        }
        let width = rect.get().map_or(0.0, |rect| rect.width);
        // A light theme thins the text under the band; a dark one lights it.
        if dark.get() {
            line.color(FOREGROUND)
                .mask(gradient(width, progress.get(), DARK_TEXT_ALPHA, 1.0))
        } else {
            line.mask(gradient(width, progress.get(), 1.0, LIGHT_BAND_ALPHA))
        }
    });
    node()
        .node_ref(frame)
        .base_style(style().min_width(0.0))
        .child(line)
}

/// The band over a text `width` px wide at `progress` of its way: it enters
/// before the start and leaves after the end.
fn gradient(width: f64, progress: f64, text: f64, band: f64) -> Gradient {
    let (text, band) = (Color::BLACK.with_alpha(text), Color::BLACK.with_alpha(band));
    let center = progress * (width + 2.0 * SPREAD) - SPREAD - width / 2.0;
    let along = center * ANGLE.to_radians().sin();
    let at = |offset: f64| pct(50.0) + (along + offset);
    linear_gradient(ANGLE)
        .stop(text, at(-SPREAD))
        .stop(band, at(-SPREAD / 2.0))
        .stop(band, at(SPREAD / 2.0))
        .stop(text, at(SPREAD))
}
