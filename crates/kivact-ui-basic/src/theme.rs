//! Role: Install the Lyra Neutral colors and the core variables of the components.

use kivact::style::{Color, Theme, ThemeMode, control, font, radius, rgb, space};
use kivact::style::{LineHeight, color};

thread_local! {
    /// The kit's light theme, built once per UI thread on first use.
    static LIGHT: Theme = build(ThemeMode::Light);
    /// The kit's dark theme, built once per UI thread on first use.
    static DARK: Theme = build(ThemeMode::Dark);
}

/// The complete theme of the kit in `mode`. The same mode returns the same
/// shared theme, so installing it again never restyles.
pub fn theme(mode: ThemeMode) -> Theme {
    match mode {
        ThemeMode::Light => LIGHT.with(Theme::clone),
        ThemeMode::Dark => DARK.with(Theme::clone),
    }
}

fn build(mode: ThemeMode) -> Theme {
    let theme = crate::color::set_colors(Theme::light().with_mode(mode), mode);
    let theme = set_core(theme, mode);
    let theme = theme.with_icons(crate::icons::set());
    let theme = crate::recipes_controls::install(theme);
    let theme = crate::recipes_disclosure::install(theme);
    let theme = crate::recipes_overlays::install(theme);
    let theme = crate::recipes_collections::install(theme);
    let theme = crate::recipes_data_table::install(theme);
    let theme = crate::recipes_item::install(theme);
    let theme = crate::recipes_card::install(theme);
    let theme = crate::recipes_navigation::install(theme);
    let theme = crate::recipes_link::install(theme);
    let theme = crate::recipes_file_input::install(theme);
    let theme = crate::recipes_feedback::install(theme);
    let theme = crate::recipes_metrics::install(theme);
    let theme = crate::recipes_chat::install(theme);
    let theme = crate::recipes_input::install(theme);
    let theme = crate::recipes_calendar::install(theme);
    crate::recipes_code::install(theme)
}

/// The core variables the kit sets: the standard colors, spacing, radii, text and control
/// metrics, and the standard components' tokens. Colors that are a value of the kit's own
/// variables alias them, so the core variables follow the kit's colors.
fn set_core(theme: Theme, mode: ThemeMode) -> Theme {
    let dark = mode == ThemeMode::Dark;
    let focus = theme.get(&crate::color::RING_VAR).with_alpha(0.5);
    let pressed = theme.get(&crate::color::SECONDARY_VAR).mix(
        theme.get(&crate::color::FOREGROUND_VAR),
        0.05,
        &theme,
    );
    let selection = theme.get(&crate::color::PRIMARY_VAR).with_alpha(0.15);
    let theme = theme
        .set(&color::SURFACE_VAR, &crate::color::BACKGROUND_VAR)
        .set(&color::SURFACE_ALT_VAR, &crate::color::MUTED_VAR)
        .set(&color::TEXT_VAR, &crate::color::FOREGROUND_VAR)
        .set(&color::TEXT_MUTED_VAR, &crate::color::MUTED_FOREGROUND_VAR)
        .set(&color::ACCENT_VAR, &crate::color::PRIMARY_VAR)
        .set(
            &color::ACCENT_TEXT_VAR,
            &crate::color::PRIMARY_FOREGROUND_VAR,
        )
        .set(&color::BORDER_VAR, &crate::color::BORDER_VAR)
        .set(&color::FOCUS_VAR, focus)
        .set(&color::DANGER_VAR, &crate::color::DESTRUCTIVE_VAR)
        .set(
            &color::SUCCESS_VAR,
            rgb(if dark { 0x4ade80 } else { 0x16a34a }),
        )
        .set(
            &color::WARNING_VAR,
            rgb(if dark { 0xfbbf24 } else { 0xd97706 }),
        )
        // dialog.tsx: `bg-black/10` in both schemes.
        .set(&color::OVERLAY_VAR, Color::BLACK.with_alpha(0.1))
        .set(&color::SHADOW_VAR, Color::BLACK.with_alpha(0.1))
        .set(&color::SELECTION_VAR, selection)
        .set(&color::HOVER_VAR, &crate::color::MUTED_VAR)
        .set(&color::PRESSED_VAR, pressed)
        .set(&color::RAISED_VAR, &crate::color::POPOVER_VAR)
        .set(&space::XS_VAR, 4.0)
        .set(&space::SM_VAR, 8.0)
        .set(&space::MD_VAR, 12.0)
        .set(&space::LG_VAR, 16.0)
        .set(&space::XL_VAR, 24.0)
        .set(&radius::SM_VAR, 0.0)
        .set(&radius::MD_VAR, 0.0)
        .set(&radius::LG_VAR, 0.0)
        .set(&font::SIZE_VAR, 12.0)
        .set(&font::SIZE_SMALL_VAR, 12.0)
        .set(&font::SIZE_LARGE_VAR, 14.0)
        .set(&font::WEIGHT_VAR, 400u16)
        .set(&font::WEIGHT_STRONG_VAR, 500u16)
        .set(&font::LINE_HEIGHT_VAR, LineHeight::Scale(16.0 / 12.0))
        // The web page's Inter has no optical size axis: headings keep the
        // shapes of body text.
        .set(&font::OPTICAL_SIZING_VAR, false)
        .set(&control::HEIGHT_VAR, 32.0)
        .with_focus_ring(1.0);
    let theme = set_plot_syntax_sidebar(theme, dark);
    set_components(theme)
}

/// The chart colors of `kivact-plot`, the GitHub syntax colors of the code
/// blocks and the sidebar's variables, all taken from the kit's colors.
fn set_plot_syntax_sidebar(theme: Theme, dark: bool) -> Theme {
    use kivact::ui::theme::{sidebar, syntax};
    let pick = |light: u32, dark_value: u32| rgb(if dark { dark_value } else { light });
    // The palettes of Shiki's `github-light` and `github-dark`.
    let text = pick(0x24292e, 0xe1e4e8);
    let keyword = pick(0xd73a49, 0xf97583);
    let constant = pick(0x005cc5, 0x79b8ff);
    let function = pick(0x6f42c1, 0xb392f0);
    theme
        .set(
            &kivact_plot::color::SERIES_1_VAR,
            &crate::color::CHART_1_VAR,
        )
        .set(
            &kivact_plot::color::SERIES_2_VAR,
            &crate::color::CHART_2_VAR,
        )
        .set(
            &kivact_plot::color::SERIES_3_VAR,
            &crate::color::CHART_3_VAR,
        )
        .set(
            &kivact_plot::color::SERIES_4_VAR,
            &crate::color::CHART_4_VAR,
        )
        .set(
            &kivact_plot::color::SERIES_5_VAR,
            &crate::color::CHART_5_VAR,
        )
        .set(&kivact_plot::color::GRID_VAR, &crate::color::BORDER_VAR)
        .set(
            &kivact_plot::color::AXIS_VAR,
            &crate::color::MUTED_FOREGROUND_VAR,
        )
        .set(&syntax::KEYWORD_VAR, keyword)
        .set(&syntax::OPERATOR_VAR, keyword)
        .set(&syntax::STRING_VAR, pick(0x032f62, 0x9ecbff))
        .set(&syntax::NUMBER_VAR, constant)
        .set(&syntax::CONSTANT_VAR, constant)
        .set(&syntax::COMMENT_VAR, pick(0x6a737d, 0x6a737d))
        .set(&syntax::FUNCTION_VAR, function)
        .set(&syntax::TYPE_VAR, function)
        .set(&syntax::ATTRIBUTE_VAR, function)
        .set(&syntax::MACRO_VAR, function)
        .set(&syntax::LIFETIME_VAR, keyword)
        .set(&syntax::VARIABLE_VAR, pick(0xe36209, 0xffab70))
        .set(&syntax::TAG_VAR, pick(0x22863a, 0x85e89d))
        .set(&syntax::PUNCTUATION_VAR, text)
        .set(&syntax::PROPERTY_VAR, text)
        .set(&sidebar::BACKGROUND_VAR, &crate::color::SIDEBAR_VAR)
        .set(
            &sidebar::FOREGROUND_VAR,
            &crate::color::SIDEBAR_FOREGROUND_VAR,
        )
        .set(&sidebar::PRIMARY_VAR, &crate::color::SIDEBAR_PRIMARY_VAR)
        .set(
            &sidebar::PRIMARY_FOREGROUND_VAR,
            &crate::color::SIDEBAR_PRIMARY_FOREGROUND_VAR,
        )
        .set(&sidebar::ACCENT_VAR, &crate::color::SIDEBAR_ACCENT_VAR)
        .set(
            &sidebar::ACCENT_FOREGROUND_VAR,
            &crate::color::SIDEBAR_ACCENT_FOREGROUND_VAR,
        )
        .set(&sidebar::BORDER_VAR, &crate::color::SIDEBAR_BORDER_VAR)
        .set(&sidebar::RING_VAR, &crate::color::SIDEBAR_RING_VAR)
        .set(&sidebar::PAGE_VAR, &crate::color::BACKGROUND_VAR)
}

/// The variables of the standard components the kit sets; its recipes and the
/// core read them.
fn set_components(theme: Theme) -> Theme {
    use kivact::ui::theme::{calendar, chat_thread, code_block, combobox};
    theme
        .set(&chat_thread::FOLLOW_SLACK_VAR, 1.5)
        .set(&code_block::FONT_SIZE_VAR, 14.0)
        .set(&code_block::LINE_HEIGHT_VAR, 14.0 * 1.625)
        .set(&code_block::COPY_FEEDBACK_MS_VAR, 2000.0)
        .set(&calendar::CELL_SIZE_VAR, 28.0)
        .set(&calendar::MONTH_GAP_VAR, 16.0)
        .set(&calendar::WEEK_GAP_VAR, 8.0)
        .set(&combobox::LIST_HEIGHT_VAR, 252.0)
        .set(&combobox::FIELD_RADIUS_VAR, 0.0)
        .set(&combobox::CHIP_RADIUS_VAR, 0.0)
}
