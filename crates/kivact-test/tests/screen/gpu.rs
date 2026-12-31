//! Role: GPU rendering verification tests.
//!
//! The GPU renderer on a real window (feature `gpu`): a representative
//! screen presented through the window's GPU surface (read back from the
//! texture copied to the window) matches the deterministic CPU frame within
//! a tolerance, as the GPU and CPU rasterizers anti-alias edges and glyphs
//! and approximate blurs slightly differently. Consumers select the GPU with
//! public `RenderOptions::gpu` and verify `Screen::renderer`; these internal
//! helpers additionally inspect the shell surface directly.
//!
//! The test is skipped, with a message, only where no hardware GPU adapter
//! exists; any other GPU failure fails it.

use std::panic::Location;

use kivact_core::style::{
    BlendMode, Filter, Gradient, Shadow, Shape, Transform, conic_gradient, linear_gradient,
    radial_gradient,
};
use kivact_core::view::image;
use kivact_engine::testing::{Renderer, gpu_unavailable};
use kivact_style::asset::{Asset, ImageFit};
use kivact_style::{BorderStyle, FlexDirection, Position, rgb};

use super::support::button_box;
use kivact_core::geometry::{Point, Rect};
use kivact_core::state::signal;
use kivact_core::style::style;
use kivact_core::view::canvas;
use kivact_core::view::{IntoView, column, node, row, text};
use kivact_style::{Align, Color, Justify, pct, rgba};
use kivact_test::Screen;
use kivact_test::Screenshot;
use kivact_test::{MirrorMode, RenderOptions};
use kivact_types::WindowId;

/// A 2 × 2 RGBA PNG (stretched and sampled bilinearly) and a two-color
/// SVG with a translucent half (rasterized at its drawn size).
static PNG: &[u8] =
    include_bytes!("../../../../dev/tests/kivact-public-api/tests/fixtures/rgba.png");
static SVG: &[u8] =
    include_bytes!("../../../../dev/tests/kivact-public-api/tests/fixtures/shapes.svg");

/// Text, rounded and bordered boxes with blurred shadows, a gradient, a
/// translucent layer, a clipped overflow and images (stretched, faded):
/// the paint kinds of a typical screen.
fn representative() -> impl IntoView {
    let card = |title: &'static str, color: u32| {
        column((
            text(title).style(style().font_size(18.0).color(rgb(0x1a1a2e))),
            text("The quick brown fox jumps over the lazy dog 0123456789")
                .style(style().font_size(12.0).color(rgb(0x444444))),
        ))
        .style(
            style()
                .padding(12.0)
                .gap(6.0)
                .border_radius(10.0)
                .border(1.5, rgb(color))
                .background(rgb(0xf7f7fb))
                .shadow(Shadow::new(0.0, 3.0, 12.0, rgb(0x303050)).spread(1.0)),
        )
    };
    column((
        card("Inbox", 0x3b82f6),
        card("Archive", 0x10b981),
        row((
            node().style(
                style()
                    .width(120.0)
                    .height(48.0)
                    .border_radius(24.0)
                    .background(linear_gradient(90).colors([rgb(0xff6b6b), rgb(0x4d96ff)])),
            ),
            node().style(
                style()
                    .width(80.0)
                    .height(48.0)
                    .background(rgb(0x222222))
                    .opacity(0.5),
            ),
            column(text("clipped overflow text that runs past its box")).style(
                style()
                    .width(90.0)
                    .height(20.0)
                    .clip(true)
                    .background(rgb(0xffe8a3)),
            ),
        ))
        .style(style().gap(10.0)),
        row((
            image(Asset::from(PNG))
                .fit(ImageFit::Fill)
                .style(style().width(48.0).height(36.0)),
            image(Asset::from(PNG))
                .fit(ImageFit::Fill)
                .style(style().width(48.0).height(36.0).opacity(0.6)),
            image(Asset::from(SVG)).style(style().width(64.0).height(32.0)),
        ))
        .style(style().gap(10.0)),
        button_box("Submit"),
    ))
    .style(style().gap(12.0).padding(16.0).background(rgb(0xffffff)))
}

/// The element paint of CSS on one screen: gradient layers and tiles,
/// per-side, dashed and elliptical borders, inset and stacked shadows,
/// group opacity, color filters, blur and drop shadow filters, a backdrop
/// blur, a blend mode, a gradient mask, a rounded clip and a clip path.
fn stripes() -> Gradient {
    linear_gradient(90)
        .repeating()
        .stop(rgb(0x1e293b), 0)
        .stop(rgb(0x1e293b), 3)
        .stop(rgb(0xf8fafc), 3)
        .stop(rgb(0xf8fafc), 8)
}

fn effects() -> impl IntoView {
    let stripes = stripes();
    node()
        .child((
            layered_gradient(),
            conic_border(),
            node().style(
                effect_position(150, 60, 120, 40)
                    .border_radius_corners(16, 0, 16, 0)
                    .border_left(4, rgb(0xdc2626))
                    .border_top(2, rgb(0x2563eb))
                    .background(rgb(0xffffff)),
            ),
            node().style(
                effect_position(290, 10, 80, 40)
                    .border(2, rgb(0x0f172a))
                    .border_style(BorderStyle::Dashed)
                    .border_radius(8),
            ),
            node()
                .child((
                    node().style(effect_position(0, 0, 40, 30).background(rgb(0x2563eb))),
                    node().style(effect_position(20, 10, 40, 30).background(rgb(0xdc2626))),
                ))
                .style(effect_position(290, 60, 60, 40).opacity(0.6)),
            node().style(effect_position(10, 120, 460, 60).background(stripes)),
            node().style(
                effect_position(30, 125, 120, 50)
                    .border_radius(10)
                    .backdrop_filter(Filter::new().blur(4).saturate(1.6))
                    .background(rgba(0xffffff, 0.3)),
            ),
            filtered_content(),
            node().style(
                effect_position(280, 130, 40, 40)
                    .border_radius(pct(50))
                    .background(rgb(0x2563eb))
                    .filter(Filter::new().drop_shadow(0, 3, 6, rgba(0x000000, 0.6))),
            ),
            node().style(
                effect_position(340, 130, 40, 40)
                    .background(rgb(0xffffff))
                    .mix_blend_mode(BlendMode::Difference),
            ),
            node().style(
                effect_position(400, 130, 50, 40)
                    .background(rgb(0x16a34a))
                    .filter(Filter::new().blur(3)),
            ),
            node()
                .child(
                    image(Asset::from(SVG))
                        .fit(ImageFit::Fill)
                        .style(style().size(100, 60)),
                )
                .style(
                    effect_position(10, 200, 100, 60)
                        .border_radius(20)
                        .clip(true),
                ),
            node().style(
                effect_position(130, 200, 120, 60)
                    .background(linear_gradient(135).colors([rgb(0x7c3aed), rgb(0x22d3ee)]))
                    .mask(linear_gradient(180).colors([Color::BLACK, Color::TRANSPARENT])),
            ),
            node().style(
                effect_position(270, 200, 120, 50)
                    .background(rgb(0x0ea5e9))
                    .clip_path(
                        Shape::polygon()
                            .point(0, 0)
                            .point(pct(100) - 18, 0)
                            .point(pct(100), 18)
                            .point(pct(100), pct(100))
                            .point(0, pct(100)),
                    ),
            ),
        ))
        .style(style().size(480, 360).background(rgb(0xffffff)))
}

/// Locator transforms: rotated text (unhinted outlines), a skewed button
/// with its counter-skewed label (hinted again), a rotated image, a world
/// scaled 1.5× holding text, an SVG (rasterized for the zoom) and a
/// rounded, shadowed card, and boxes ordered by z-index.
fn transforms() -> impl IntoView {
    let at = |x: i32, y: i32, w: i32, h: i32| {
        style()
            .position(Position::Absolute)
            .left(x)
            .top(y)
            .size(w, h)
    };
    node()
        .child((
            text("Rotated text, 30 degrees").style(
                at(20, 60, 220, 24)
                    .font_size(16.0)
                    .color(rgb(0x111827))
                    .rotate(30),
            ),
            node()
                .child(
                    text("PLAY").style(
                        style()
                            .font_size(20.0)
                            .color(rgb(0xffffff))
                            .transform(Transform::new().skew_x(14)),
                    ),
                )
                .style(
                    at(260, 30, 140, 44)
                        .flex_direction(FlexDirection::Row)
                        .align_items(Align::Center)
                        .justify_content(Justify::Center)
                        .background(linear_gradient(90).colors([rgb(0x2563eb), rgb(0x7c3aed)]))
                        .shadow(Shadow::new(0, 4, 10, rgba(0x000000, 0.4)))
                        .transform(Transform::new().skew_x(-14)),
                ),
            image(Asset::from(PNG))
                .fit(ImageFit::Fill)
                .style(at(400, 110, 48, 36).rotate(-20)),
            node()
                .child((
                    text("Zoomed world").style(style().font_size(12.0).color(rgb(0x111827))),
                    image(Asset::from(SVG)).style(style().width(64.0).height(32.0)),
                    node().style(
                        style()
                            .size(80, 30)
                            .border_radius(8)
                            .background(rgb(0xffffff))
                            .border(1, rgb(0xcbd5e1))
                            .shadow(Shadow::new(0, 2, 6, rgba(0x000000, 0.3))),
                    ),
                ))
                .style(
                    at(20, 130, 160, 110)
                        .gap(6)
                        .padding(6)
                        .background(rgb(0xf1f5f9))
                        .transform_origin(0, 0)
                        .scale(1.5),
                ),
            node().style(at(300, 220, 80, 60).background(rgb(0xef4444)).z_index(2)),
            node().style(at(340, 240, 80, 60).background(rgb(0x22c55e))),
            node().style(at(320, 260, 80, 60).background(rgb(0x3b82f6)).z_index(-1)),
        ))
        .style(style().size(480, 360).background(rgb(0xffffff)))
}

#[track_caller]
fn shot(gpu: bool) -> (Screenshot, Option<Renderer>) {
    shot_of(gpu, || representative().into_view())
}

#[track_caller]
fn shot_of(gpu: bool, scene: fn() -> kivact_core::view::View) -> (Screenshot, Option<Renderer>) {
    let options = RenderOptions::default()
        .window_size(480.0, 360.0)
        .mirror(MirrorMode::Required);
    let options = if gpu { options.gpu() } else { options };
    let screen = Screen::start(options, Box::new(scene), Location::caller());
    let shot = screen.screenshot();
    let renderer = screen.with_host(|host| host.renderer(WindowId::MAIN));
    (shot, renderer)
}

#[test]
fn gpu_frames_in_a_real_window_match_cpu_frames() {
    if let Some(reason) = gpu_unavailable() {
        eprintln!("SKIPPED gpu_frames_in_a_real_window_match_cpu_frames: {reason}");
        return;
    }
    let (cpu, cpu_renderer) = shot(false);
    let (gpu, gpu_renderer) = shot(true);
    assert_eq!(cpu_renderer, Some(Renderer::Cpu));
    assert_eq!(
        gpu_renderer,
        Some(Renderer::Gpu),
        "the frame went through the window's GPU surface"
    );
    assert_close(&cpu, &gpu, "gpu_smoke");
    let (cpu, _) = shot_of(false, || effects().into_view());
    let (gpu, gpu_renderer) = shot_of(true, || effects().into_view());
    assert_eq!(gpu_renderer, Some(Renderer::Gpu));
    assert_close(&cpu, &gpu, "gpu_effects");
    let (cpu, _) = shot_of(false, || transforms().into_view());
    let (gpu, gpu_renderer) = shot_of(true, || transforms().into_view());
    assert_eq!(gpu_renderer, Some(Renderer::Gpu));
    assert_close(&cpu, &gpu, "gpu_transforms");
    let (cpu, _) = shot_of(false, || canvas_vocabulary().into_view());
    let (gpu, gpu_renderer) = shot_of(true, || canvas_vocabulary().into_view());
    assert_eq!(gpu_renderer, Some(Renderer::Gpu));
    assert_close(&cpu, &gpu, "gpu_canvas");
    let (cpu, _) = shot_of(false, || plates(false).into_view());
    let (gpu, gpu_renderer) = shot_of(true, || plates(false).into_view());
    assert_eq!(gpu_renderer, Some(Renderer::Gpu));
    assert_close(&cpu, &gpu, "gpu_shadows");
    let (cpu, _) = shot_of(false, || plates(true).into_view());
    let (gpu, gpu_renderer) = shot_of(true, || plates(true).into_view());
    assert_eq!(gpu_renderer, Some(Renderer::Gpu));
    assert_close(&cpu, &gpu, "gpu_shadow_surfaces");
}

/// A host transition is sampled before presenting through each real surface.
#[test]
fn gpu_host_state_transition_matches_the_cpu_intermediate_frame() {
    if let Some(reason) = gpu_unavailable() {
        eprintln!("SKIPPED gpu_host_state_transition_matches_the_cpu_intermediate_frame: {reason}");
        return;
    }
    let shot = |gpu| {
        let options = RenderOptions::default()
            .window_size(180.0, 100.0)
            .mirror(MirrorMode::Required);
        let options = if gpu { options.gpu() } else { options };
        let screen = Screen::start(
            options,
            Box::new(|| {
                node()
                    .child(text("motion"))
                    .test_id("card")
                    .style(
                        style()
                            .size(100, 40)
                            .background(rgb(0xff0000))
                            .hover(style().background(rgb(0x0000ff)).translate(20, 0))
                            .transition(
                                kivact_style::TransitionProp::All,
                                kivact_core::motion::Transition::tween(
                                    200,
                                    kivact_core::motion::Easing::Linear,
                                ),
                            ),
                    )
                    .into_view()
            }),
            Location::caller(),
        );
        screen.get_by_test_id("card").hover();
        screen.advance(std::time::Duration::from_millis(80));
        assert!(screen.errors().is_empty(), "{:?}", screen.errors());
        let screenshot = screen.screenshot();
        let renderer = screen.with_host(|host| host.renderer(WindowId::MAIN));
        (screenshot, renderer)
    };
    let (cpu, _) = shot(false);
    let (gpu, renderer) = shot(true);
    assert_eq!(renderer, Some(Renderer::Gpu));
    assert_close(&cpu, &gpu, "host_motion");
}

fn canvas_vocabulary() -> impl IntoView {
    use kivact_core::draw::{ImageOptions, Layer, Mix, Path, Pixels, TextBaseline, TextFormat};
    use kivact_core::draw::{LineCap, Stroke};
    use kivact_style::TextAlign;
    canvas(|d, size| {
        d.layer(
            Layer::new().transform(Transform::new().translate(100, 20).rotate(30)),
            |d| {
                d.text(
                    "Canvas",
                    Point::new(0., 0.),
                    TextFormat {
                        color: Color::BLACK,
                        ..Default::default()
                    },
                );
                d.pixels(
                    &Pixels::new(2, 1, vec![255u8, 0, 0, 255, 0, 0, 255, 255]),
                    Rect::new(0., 30., 60., 30.),
                    ImageOptions {
                        source: Some(Rect::new(1., 0., 1., 1.)),
                        pixelated: true,
                        opacity: 0.5,
                    },
                );
            },
        );
        d.layer(
            Layer::new()
                .area(Rect::new(200., 10., 60., 60.))
                .clip(&Shape::circle(30)),
            |d| {
                d.fill_rect(
                    size.to_rect(),
                    radial_gradient().colors([rgb(0x2563eb), Color::WHITE]),
                );
            },
        );
        d.layer(
            Layer::new().shadow(Shadow::new(0, 0, 6, rgb(0xff0000))),
            |d| {
                d.stroke_path(
                    &Path::new().arc(Point::new(60., 140.), 30, 135, 405, false),
                    &Stroke::new(3).cap(LineCap::Round).dash([6., 4.]),
                    rgb(0xff0000),
                );
            },
        );
        d.layer(
            Layer::new()
                .area(size.to_rect())
                .opacity(0.7)
                .filter(Filter::new().brightness(0.8))
                .mix(Mix::Blend(BlendMode::Screen))
                .mask(Color::WHITE),
            |d| {
                d.fill_shape(
                    Rect::new(120., 100., 100., 50.),
                    &Shape::ellipse(50, 25),
                    radial_gradient().colors([rgb(0xff0000), rgb(0x0000ff)]),
                );
            },
        );
        d.text(
            "Centered",
            Point::new(200., 220.),
            TextFormat {
                align: TextAlign::Center,
                baseline: TextBaseline::Alphabetic,
                color: Color::BLACK,
                ..Default::default()
            },
        );
    })
    .style(style().size(480, 360).background(Color::WHITE))
}

/// The GPU frame `gpu` matches the CPU frame `cpu` within the tolerance of
/// the module doc (both kept as `<name>_cpu.png`/`<name>_gpu.png` in the
/// failure directory when not).
#[track_caller]
#[allow(
    clippy::print_stdout,
    reason = "the test reports how close the frames are, as the test functions do"
)]
fn assert_close(cpu: &Screenshot, gpu: &Screenshot, name: &str) {
    assert_eq!((gpu.width, gpu.height), (cpu.width, cpu.height));
    // Raster pixels (the rasterization tier of a chunk, which has no fixed bound:
    // the rasterizers' blurred shadows, glyph edges and gradients differ slightly),
    // judged by the shared tolerance.
    let diff = cpu.raster_difference(gpu);
    println!(
        "{name}: GPU vs CPU frame: mean channel difference {:.3}, {:.3}% of pixels off by more than 64, {:.2}% within 8",
        diff.mean,
        diff.far * 100.0,
        diff.close * 100.0
    );
    let differs = !diff.within_raster_tolerance();
    // `KIVACT_GPU_SMOKE_SAVE=1` keeps both frames of a passing run too.
    if differs || std::env::var_os("KIVACT_GPU_SMOKE_SAVE").is_some() {
        let dir = kivact_test::failure_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = cpu.save_png(dir.join(format!("{name}_cpu.png")));
        let _ = gpu.save_png(dir.join(format!("{name}_gpu.png")));
        assert!(
            !differs,
            "GPU frame differs from the CPU frame (frames in {})",
            dir.display()
        );
    }
}

/// A window drawn on the GPU follows a scale change (a move to a monitor
/// with another DPI): its surface takes the new device size and the frame
/// matches a CPU frame drawn at that scale.
#[test]
fn gpu_frames_follow_a_scale_change() {
    if let Some(reason) = gpu_unavailable() {
        eprintln!("SKIPPED gpu_frames_follow_a_scale_change: {reason}");
        return;
    }
    let start = |gpu: bool, scale: f64| {
        let options = RenderOptions::default()
            .window_size(480.0, 360.0)
            .scale(scale)
            .mirror(MirrorMode::Required);
        let options = if gpu { options.gpu() } else { options };
        Screen::start(
            options,
            Box::new(|| representative().into_view()),
            Location::caller(),
        )
    };
    let gpu = start(true, 1.0);
    let _ = gpu.screenshot();
    for scale in [2.0, 1.25] {
        gpu.set_scale(scale);
        let shot = gpu.screenshot();
        assert_eq!(
            gpu.with_host(|host| host.renderer(WindowId::MAIN)),
            Some(Renderer::Gpu),
            "the frame went through the window's GPU surface"
        );
        let cpu = start(false, scale).screenshot();
        assert_close(&cpu, &shot, &format!("gpu_scale_{scale}"));
    }
}

/// Two small squares in opposite corners that move with `step`, over a gradient, slanted lines
/// that run under both and past them, a translucent layer and a text between them.
fn distant_changes(step: impl Fn() -> f64 + 'static) -> impl IntoView {
    use kivact_core::draw::{Layer, Path, Stroke, TextFormat};
    canvas(move |d, size| {
        let whole = Rect::new(0.0, 0.0, size.width, size.height);
        d.fill_rect(
            whole,
            linear_gradient(135).colors([rgb(0x1e293b), rgb(0x4d96ff)]),
        );
        for i in 0..24 {
            let x = f64::from(i) * 20.0;
            let line = Path::new()
                .move_to(Point::new(x, 0.0))
                .line_to(Point::new(size.width - x, size.height));
            d.stroke_path(&line, &Stroke::new(1.5), rgb(0xf8fafc));
        }
        let at = step() * 3.3;
        d.fill_rect(Rect::new(12.2 + at, 14.7, 16.0, 16.0), rgb(0xdc2626));
        d.layer(Layer::new().opacity(0.5), |d| {
            d.rounded_rect(Rect::new(20.0, 20.0, 430.0, 320.0), 12.0, rgb(0x16a34a));
        });
        d.fill_rect(Rect::new(440.4 - at, 330.1, 16.0, 16.0), rgb(0xdc2626));
        d.text("between", Point::new(200.0, 180.0), TextFormat::default());
    })
    .style(style().size(480, 360))
}

/// Two changes far apart redraw their own rectangles only, on the CPU and on the GPU, and the
/// frame looks like one drawn whole: an edge may be one level off, as the rasterizers round it by
/// where it lies from the redrawn rectangle's corner.
#[test]
fn distant_changes_match_a_whole_redraw() {
    let gpu = gpu_unavailable();
    if let Some(reason) = &gpu {
        eprintln!("SKIPPED the GPU part of distant_changes_match_a_whole_redraw: {reason}");
    }
    for renderer in [Renderer::Cpu, Renderer::Gpu] {
        if renderer == Renderer::Gpu && gpu.is_some() {
            continue;
        }
        let start = |first: f64| {
            let options = RenderOptions::default().window_size(480.0, 360.0);
            let options = match renderer {
                Renderer::Gpu => options.mirror(MirrorMode::Required).gpu(),
                _ => options.mirror(MirrorMode::Off),
            };
            kivact_test::render_with_handle(options, move || {
                let step = signal(first);
                (step, distant_changes(move || step.get()))
            })
        };
        let (screen, step) = start(0.0);
        let _ = screen.screenshot();
        step.set(1.0);
        let changed = screen.screenshot();
        let stats = screen.frame_stats();
        assert_eq!(
            screen.with_host(|host| host.renderer(WindowId::MAIN)),
            Some(renderer),
            "the frame went through the renderer under test"
        );
        assert!(
            stats.pixels_rastered < 2_000,
            "{renderer:?}: two 16 px squares moved 3.3 px: {stats:?}"
        );
        let (whole, _) = start(1.0);
        let whole = whole.screenshot();
        assert_eq!(changed.pixels.len(), whole.pixels.len());
        let furthest = changed
            .pixels
            .iter()
            .zip(whole.pixels.iter())
            .flat_map(|(a, b)| a.to_le_bytes().into_iter().zip(b.to_le_bytes()))
            .map(|(a, b)| a.abs_diff(b))
            .max();
        assert!(
            furthest <= Some(1),
            "{renderer:?}: the frame of the changes is {furthest:?} levels from a whole redraw"
        );
    }
}

fn layered_gradient() -> impl IntoView {
    let at = |x: i32, y: i32, w: i32, h: i32| {
        style()
            .position(Position::Absolute)
            .left(x)
            .top(y)
            .size(w, h)
    };
    let line = rgba(0x334155, 0.5);
    node().style(
        at(10, 10, 120, 90).border_radius(12).background((
            linear_gradient(180)
                .stop(line, 1)
                .stop(Color::TRANSPARENT, 1)
                .size(16, 16),
            linear_gradient(90)
                .stop(line, 1)
                .stop(Color::TRANSPARENT, 1)
                .size(16, 16),
            radial_gradient()
                .radii(pct(80), pct(60))
                .at(pct(20), 0)
                .colors([rgba(0x2563eb, 0.4), Color::TRANSPARENT]),
            rgb(0xf1f5f9),
        )),
    )
}
fn conic_border() -> impl IntoView {
    let at = |x: i32, y: i32, w: i32, h: i32| {
        style()
            .position(Position::Absolute)
            .left(x)
            .top(y)
            .size(w, h)
    };
    node().style(
        at(150, 10, 120, 40)
            .border_radius((pct(50), pct(50)))
            .background(conic_gradient(-60).colors([
                rgb(0xff4040),
                rgb(0xffd040),
                rgb(0x40ff60),
                rgb(0x4060ff),
                rgb(0xff4040),
            ]))
            .shadow(Shadow::new(0, 6, 14, rgba(0x000000, 0.5)).spread(-4))
            .shadow(Shadow::new(0, 1, 0, rgba(0xffffff, 0.6)).inset()),
    )
}

fn filtered_content() -> impl IntoView {
    let at = |x: i32, y: i32, w: i32, h: i32| {
        style()
            .position(Position::Absolute)
            .left(x)
            .top(y)
            .size(w, h)
    };
    column((
        text("Filtered").style(style().font_size(14.0).color(rgb(0xdc2626))),
        image(Asset::from(PNG))
            .fit(ImageFit::Fill)
            .style(style().width(30.0).height(20.0)),
    ))
    .style(
        at(170, 125, 90, 50)
            .background(rgb(0xfde68a))
            .filter(Filter::new().grayscale(1).brightness(1.1)),
    )
}

fn effect_position(x: i32, y: i32, w: i32, h: i32) -> kivact_style::Style {
    style()
        .position(Position::Absolute)
        .left(x)
        .top(y)
        .size(w, h)
}

/// Raised plates, knobs and a bar: each a canvas layer with one drop shadow over one shape
/// (`twice`: the shape drawn twice, which keeps the layer a compositor surface).
fn plates(twice: bool) -> impl IntoView {
    use kivact_core::draw::Layer;
    canvas(move |d, _| {
        let shadow = Shadow::new(0.0, 1.0, 4.0, rgb(0x000000).with_alpha(0.4));
        for i in 0..20 {
            let r = Rect::new(
                10.0 + f64::from(i % 5) * 40.0,
                10.0 + f64::from(i / 5) * 30.0,
                24.0,
                16.0,
            );
            d.layer(Layer::new().shadow(shadow), |d| {
                d.fill_rect(r, rgb(0xd0d0d8));
                if twice {
                    d.fill_rect(r, rgb(0xd0d0d8));
                }
            });
        }
        for i in 0..5 {
            let center = Point::new(30.0 + f64::from(i) * 40.0, 150.0);
            d.layer(Layer::new().shadow(shadow), |d| {
                d.circle(center, 12.0, rgb(0xd0d0d8));
                if twice {
                    d.circle(center, 12.0, rgb(0xd0d0d8));
                }
            });
        }
        let bar = Rect::new(10.0, 175.0, 200.0, 20.0);
        let wide = Shadow::new(0.0, 2.0, 6.0, rgb(0x000000).with_alpha(0.5));
        d.layer(Layer::new().shadow(wide), |d| {
            d.rounded_rect(bar, 6.0, rgb(0xd0d0d8));
            if twice {
                d.rounded_rect(bar, 6.0, rgb(0xd0d0d8));
            }
        });
    })
    .style(style().size(220, 210).background(rgb(0x303038)))
}
