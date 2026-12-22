//! Role: Real-window worker completion and font registration scene regressions.
//! Public Screen waits for its assets whenever it settles and fixes App fonts
//! to startup.
//! These cases use the same AppClient and production test host directly,
//! with existing normal host operations, to exercise later resource changes.
use kivact_core::__test::LaunchPolicy;
use kivact_core::App;
use kivact_core::style::{Theme, rgb, style};
use kivact_core::view::IntoView;
use kivact_core::view::View;
use kivact_engine::testing::{ArvaneTestHost, MirrorMode, TestHostOptions};
use kivact_style::asset::Asset;
use kivact_style::draw::{Point, Rect, TextFormat};
use kivact_types::WindowId;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn host(
    root: impl FnOnce() -> View + 'static,
    inline_assets: bool,
) -> (ArvaneTestHost, kivact_engine::api::Writer) {
    let (client, _) = kivact_core::__test::launch(
        App::new("retained scene")
            .theme(Theme::light())
            .blocking_threads(2),
        LaunchPolicy::plain_window(),
        root,
    );
    let host = ArvaneTestHost::new(
        client,
        TestHostOptions {
            width: 160.,
            height: 60.,
            mirror: MirrorMode::Required,
            inline_assets,
            ..Default::default()
        },
    )
    .expect("real window");
    let writer = host.writer();
    (host, writer)
}
fn frame(host: &mut ArvaneTestHost) {
    while host.redraw() {}
}
fn pixel(host: &ArvaneTestHost, x: u32, y: u32) -> u32 {
    host.frame(WindowId::MAIN)
        .expect("presented frame")
        .pixel(x, y)
        .expect("pixel")
}
fn pump_until(host: &mut ArvaneTestHost, ready: impl Fn(&ArvaneTestHost) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !ready(host) {
        assert!(
            Instant::now() < deadline,
            "worker completed within deadline"
        );
        if host.woken() || host.due() || host.redraw_requested() {
            host.wake();
            frame(host);
        } else {
            std::thread::park_timeout(Duration::from_millis(2));
        }
    }
}

#[test]
fn pending_canvas_assets_complete_after_a_presented_frame_and_remain_live_on_reuse() {
    static SVG:&[u8]=br##"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12"><rect width="12" height="12" fill="#0000ff"/></svg>"##;
    let (mut host, _) = host(
        || {
            kivact_core::view::canvas(|d, _| {
                d.fill_rect(Rect::new(0., 0., 4., 4.), rgb(0xff0000));
                d.image(&Asset::from(SVG), Rect::new(8., 8., 12., 12.));
            })
            .style(style().size(80, 40).background(rgb(0xffffff)))
            .into_view()
        },
        false,
    );
    // Present only once: its trailing host pump may apply worker completion
    // and request another redraw. Draining redraws here would replace the
    // pending frame before we can assert its pixels.
    assert!(host.redraw(), "present the initial pending frame");
    assert_eq!(
        pixel(&host, 2, 2),
        0xff0000,
        "non-resource commands draw in pending frame"
    );
    assert_eq!(
        pixel(&host, 12, 12),
        0xffffff,
        "worker pixels are pending in initial frame"
    );
    pump_until(&mut host, |h| pixel(h, 12, 12) == 0x0000ff);
    for width in [161., 162., 163.] {
        host.resize(WindowId::MAIN, width, 60.);
        frame(&mut host);
        assert_eq!(
            pixel(&host, 12, 12),
            0x0000ff,
            "cached resource remains used"
        );
    }
    host.memory_warning();
    host.resize(WindowId::MAIN, 164., 60.);
    frame(&mut host);
    pump_until(&mut host, |h| pixel(h, 12, 12) == 0x0000ff);
}

#[test]
fn registering_a_font_after_a_cached_canvas_frame_replaces_fallback_shaping() {
    let (mut host, rt) = host(
        || {
            kivact_core::view::canvas(|d, _| {
                d.text(
                    "WWWWii",
                    Point::new(4., 4.),
                    TextFormat {
                        size: 24.,
                        ..Default::default()
                    },
                );
            })
            .style(
                style()
                    .size(150, 50)
                    .font_family("Inter Variable")
                    .background(rgb(0xffffff)),
            )
            .into_view()
        },
        true,
    );
    frame(&mut host);
    let before = host
        .frame(WindowId::MAIN)
        .expect("fallback frame")
        .pixels
        .to_vec();
    host.resize(WindowId::MAIN, 161., 60.);
    frame(&mut host);
    rt.effect(
        kivact_types::RequestId(1),
        kivact_engine::contract::HostRequest::RegisterFont(Asset::from(
            &include_bytes!("../../../arvane/tests/fonts/InterVariable.ttf")[..],
        )),
    );
    rt.commit();
    host.wake();
    frame(&mut host);
    assert!(host.has_font_family("Inter Variable"));
    let after = host.frame(WindowId::MAIN).expect("registered font frame");
    let changed =
        (0..50).any(|y| (0..150).any(|x| before[y * 160 + x] != after.pixels[y * 161 + x]));
    assert!(changed, "registered family replaces cached fallback glyphs");
    host.memory_warning();
    host.resize(WindowId::MAIN, 162., 60.);
    frame(&mut host);
    assert!(
        host.has_font_family("Inter Variable"),
        "memory pressure retains registration"
    );
}

fn retained_host(
    scene: std::sync::Arc<kivact_types::DrawList>,
    inline_assets: bool,
    scale: f64,
) -> ArvaneTestHost {
    retained_reporting_host(scene, inline_assets, scale, Rc::default())
}
fn retained_reporting_host(
    scene: std::sync::Arc<kivact_types::DrawList>,
    inline_assets: bool,
    scale: f64,
    reports: Rc<std::cell::RefCell<Vec<u32>>>,
) -> ArvaneTestHost {
    use kivact_engine::api::Client;
    use kivact_engine::contract::{NodeKind, SceneLayer, TurnOutput};
    use kivact_types::{LayoutProps, Length, NodeId};
    ArvaneTestHost::new(
        Client::new(
            move |_, _, writer| {
                writer.create(WindowId::MAIN, NodeId(1), NodeKind::Root);
                writer.create(WindowId::MAIN, NodeId(2), NodeKind::Box(Default::default()));
                writer.set_layout(
                    NodeId(2),
                    LayoutProps {
                        width: Length::Px(160.),
                        height: Length::Px(60.),
                        ..Default::default()
                    },
                );
                writer.insert(NodeId(1), NodeId(2), None);
                writer.set_scene(NodeId(2), SceneLayer::Draw, scene.clone());
                writer.commit();
            },
            move |events, _, _| {
                for event in events {
                    if let kivact_engine::contract::HostEvent::DrawDropped { count, .. } = event {
                        reports.borrow_mut().push(*count);
                    }
                }
                TurnOutput::default()
            },
        ),
        TestHostOptions {
            width: 160.,
            height: 60.,
            scale,
            mirror: MirrorMode::Required,
            inline_assets,
            ..Default::default()
        },
    )
    .expect("real retained-scene host")
}

#[test]
fn a_successful_old_svg_raster_is_invalidated_when_the_worker_completes_its_replacement() {
    use kivact_types::{DrawCmd, DrawList, Fill, Rgba};
    use std::sync::Arc;
    static SVG:&[u8]=br##"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12"><circle cx="6" cy="6" r="5" fill="#0000ff"/></svg>"##;
    let scene = Arc::new(DrawList {
        cmds: vec![
            DrawCmd::Rect {
                rect: Rect::new(0., 0., 160., 60.),
                fill: Fill::Solid(Rgba {
                    r: 1.,
                    g: 1.,
                    b: 1.,
                    a: 1.,
                }),
            },
            DrawCmd::Image {
                source: Asset::from(SVG),
                rect: Rect::new(8., 8., 12., 12.),
            },
        ],
        ..Default::default()
    });
    // This allocation is sent exactly once; scale changes never record a new scene.
    let mut host = retained_host(scene.clone(), false, 1.);
    frame(&mut host);
    pump_until(&mut host, |h| pixel(h, 14, 14) == 0x0000ff);
    // Present again with the successful small raster available.
    host.resize(WindowId::MAIN, 161., 60.);
    frame(&mut host);
    host.set_scale(WindowId::MAIN, 2.);
    assert!(
        host.redraw(),
        "present exactly the successful fallback frame"
    );
    let fallback = {
        let frame = host.frame(WindowId::MAIN).expect("fallback raster frame");
        (0..120)
            .flat_map(|y| frame.pixels[y * 322..y * 322 + 320].iter().copied())
            .collect::<Vec<_>>()
    };
    let mut reference = retained_host(scene.clone(), true, 2.);
    frame(&mut reference);
    let sharp = reference
        .frame(WindowId::MAIN)
        .expect("fresh high resolution raster")
        .pixels
        .to_vec();
    assert!(
        fallback != sharp,
        "old small raster is a successful temporary fallback"
    );
    pump_until(&mut host, |h| {
        let current = h.frame(WindowId::MAIN).expect("replacement frame");
        (0..120).all(|y| (0..320).all(|x| current.pixels[y * 322 + x] == sharp[y * 320 + x]))
    });
    let ready = host.frame(WindowId::MAIN).expect("sharp replacement");
    for y in 0..120 {
        for x in 0..320 {
            assert_eq!(
                ready.pixels[y * 322 + x],
                sharp[y * 320 + x],
                "ready raster {x},{y}"
            );
        }
    }
}

#[test]
fn a_depth_fallback_reports_a_dropped_local_command_only_once() {
    use kivact_types::{DrawCmd, DrawList, Fill, Rgba};
    use std::sync::Arc;
    let mut cmds = vec![DrawCmd::PushTransform(kivact_types::Affine::IDENTITY); 256];
    let red = Fill::Solid(Rgba {
        r: 1.,
        g: 0.,
        b: 0.,
        a: 1.,
    });
    cmds.push(DrawCmd::Rect {
        rect: Rect::new(f64::NAN, 0., 2., 2.),
        fill: red.clone(),
    });
    cmds.push(DrawCmd::Rect {
        rect: Rect::new(2., 2., 12., 12.),
        fill: red,
    });
    cmds.extend(std::iter::repeat_n(DrawCmd::PopTransform, 256));
    let reports = Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut host = retained_reporting_host(
        Arc::new(DrawList {
            cmds,
            ..Default::default()
        }),
        true,
        1.,
        reports.clone(),
    );
    frame(&mut host);
    host.wake();
    frame(&mut host);
    assert_eq!(pixel(&host, 5, 5), 0xff0000);
    assert_eq!(
        &*reports.borrow(),
        &[1],
        "zero-origin trial diagnostics are discarded before fallback"
    );
}
