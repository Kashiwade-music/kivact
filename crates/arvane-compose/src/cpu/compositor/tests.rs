//! Role: Tests of the CPU compositor's frame composition.
use arvane_protocol::{
    CompositeLayer, Composition, ExternalItem, LayerEffects, LayerFilter, LayerItem, LayerKey,
    PieceKey, Plane, RasterGrid, RasterPaint, RenderBackdrop, RenderCmd, RenderScene,
};
use kivact_types::Rgba;
use kivact_types::geometry::{Affine, Point, Rect};
use kivact_types::geometry3d::Matrix4;
use kivact_types::gpu::ExternalFrame;
use kivact_types::gpu::ExternalImageId;
use kivact_types::ids::NodeId;
use kivact_types::paint::BackfaceVisibility;
use kivact_types::pixel::Pixels;
use kivact_types::scene::{FillRule, Outline};

use super::{CpuCompositor, give_target, take_target};
use crate::cache::{CacheIndex, ChunkRole};
use crate::cpu::surface::Pixmap;
use crate::plan::{self, ChunkTask, Op, Source};

/// A composition of one root layer of `size` px whose only item is `scene`.
fn root_only(scene: RenderScene, content_version: u64, size: (u32, u32)) -> Composition {
    let root = CompositeLayer {
        key: LayerKey::Root,
        transform: Matrix4::IDENTITY,
        bounds: Rect::new(0.0, 0.0, f64::from(size.0), f64::from(size.1)),
        plane: Plane::Flat,
        backface: BackfaceVisibility::Visible,
        grid: RasterGrid::Target,
        effects: LayerEffects::default(),
        content_version,
        items: vec![LayerItem::Raster {
            scene,
            key: PieceKey {
                node: NodeId(0),
                n: 0,
            },
        }],
    };
    Composition {
        layers: vec![root],
        exports: Vec::new(),
    }
}

/// 3 000 squares of 8 × 8 px, one per cell of a 60 × 50 grid of 32 × 20 px
/// cells; the square `recolored` (an index) is drawn in another colour.
fn grid_scene(recolored: Option<usize>) -> RenderScene {
    let commands: Vec<RenderCmd> = (0..3000)
        .map(|i| {
            let (col, row) = (i % 60, i / 60);
            let red = if recolored == Some(i) { 0.9 } else { 0.2 };
            RenderCmd::FillShape {
                shape: Outline::Rect(Rect::new(col as f64 * 32.0, row as f64 * 20.0, 8.0, 8.0)),
                paint: RasterPaint::Solid(Rgba {
                    r: red,
                    g: 0.5,
                    b: 0.3,
                    a: 1.0,
                }),
            }
        })
        .collect();
    RenderScene::from(commands)
}

/// A frame that changes one small square of a large raster composites only that square.
#[test]
fn a_small_change_composites_only_its_damage() {
    let size = (2048, 1024);
    let mut compositor = CpuCompositor::new();
    compositor
        .frame(&root_only(grid_scene(None), 1, size), size, 1.0)
        .expect("frame 1 draws");
    let damage_pixels = compositor
        .frame(&root_only(grid_scene(Some(1234)), 2, size), size, 1.0)
        .expect("frame 2 draws")
        .report
        .stats
        .damage_pixels;
    assert_eq!(damage_pixels, 64, "one 8 × 8 square changed");
    assert!(
        compositor.composited <= 4 * damage_pixels,
        "frame 2 composited {} px for {damage_pixels} px of damage",
        compositor.composited
    );
}

/// A full frame of a root-only composition is one copy of the root's chunk, with no clear.
#[test]
fn a_full_frame_is_a_copy() {
    // The squares reach 1 896 px across: the root's cell is the whole 1 920 px window.
    let size = (1920, 1024);
    let composition = root_only(grid_scene(None), 1, size);
    let cache = CacheIndex::default();
    let plan = plan::build(&composition, size, 1.0, &cache, false).expect("the root plans");
    assert!(
        plan.ops.iter().any(|op| matches!(op, Op::Copy { .. })),
        "a full frame copies its chunk onto the output"
    );
    assert!(
        !plan.ops.iter().any(|op| matches!(op, Op::Clear { .. })),
        "the copy replaces the output's clear"
    );
    let mut compositor = CpuCompositor::new();
    compositor
        .frame(&composition, size, 1.0)
        .expect("the root draws");
    let chunks: Vec<&Pixmap> = compositor.stores.chunks.values().collect();
    assert_eq!(chunks.len(), 1, "the root raster is one chunk");
    assert!(
        compositor.output.data == chunks[0].data,
        "the output bytes equal the chunk bytes"
    );
}

/// An 800 × 600 root of a white raster and a default-effects layer holding the L shape of the
/// e2e test: a panel along the right edge and a bar along the bottom that overlaps it by 5 px.
fn l_layers() -> Composition {
    let fill = |r: Rect| RenderCmd::FillShape {
        shape: Outline::Rect(r),
        paint: RasterPaint::Solid(Rgba {
            r: 0.0,
            g: 0.0,
            b: 1.0,
            a: 1.0,
        }),
    };
    let key = |n: u32| PieceKey { node: NodeId(0), n };
    let layer = |key_of: LayerKey, items: Vec<LayerItem>| CompositeLayer {
        key: key_of,
        transform: Matrix4::IDENTITY,
        bounds: Rect::new(0.0, 0.0, 800.0, 600.0),
        plane: Plane::Flat,
        backface: BackfaceVisibility::Visible,
        grid: RasterGrid::Target,
        effects: LayerEffects::default(),
        content_version: 1,
        items,
    };
    let white = RenderScene::from(vec![RenderCmd::FillShape {
        shape: Outline::Rect(Rect::new(0.0, 0.0, 800.0, 600.0)),
        paint: RasterPaint::Solid(Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        }),
    }]);
    let l = RenderScene::from(vec![
        fill(Rect::new(600.0, 0.0, 200.0, 580.0)),
        fill(Rect::new(0.0, 575.0, 800.0, 25.0)),
    ]);
    let root = layer(
        LayerKey::Root,
        vec![
            LayerItem::Raster {
                scene: white,
                key: key(0),
            },
            LayerItem::Layer {
                index: 1,
                clips: Vec::new(),
                key: key(1),
            },
        ],
    );
    let child = layer(
        LayerKey::Node(NodeId(2)),
        vec![LayerItem::Raster {
            scene: l,
            key: key(0),
        }],
    );
    Composition {
        layers: vec![root, child],
        exports: Vec::new(),
    }
}

/// A chunk is composited only over the clusters it draws, not over its whole cell.
#[test]
fn a_chunk_composites_only_what_it_draws() {
    let size = (800, 600);
    let mut compositor = CpuCompositor::new();
    compositor
        .frame(&l_layers(), size, 1.0)
        .expect("the frame draws");
    assert!(
        compositor.composited <= 480_000 + 140_000,
        "the L chunk was composited over its cell: {} px",
        compositor.composited
    );
}

/// Ops into one target go a band of rows at a time: the rows of every band get all of them, in
/// order, though the parts of the L begin and end inside a band.
#[test]
fn every_row_gets_every_op_in_order() {
    let size = (800, 600);
    let mut compositor = CpuCompositor::new();
    compositor
        .frame(&l_layers(), size, 1.0)
        .expect("the frame draws");
    for y in 0..size.1 {
        for x in 0..size.0 {
            let blue = (x >= 600 && y < 580) || y >= 575;
            let expected = if blue { [0.0, 0.0, 1.0, 1.0] } else { [1.0; 4] };
            assert_eq!(compositor.output.get(x, y), expected, "({x}, {y})");
        }
    }
}

/// A clip that is a rectangle on whole pixels limits the draws to its pixels: the plan rasters no
/// coverage chunk for it, and the frame is the one the coverage of the same polygon gives.
#[test]
fn a_whole_pixel_clip_needs_no_coverage() {
    let size = (800, 600);
    let clipped = |clips: Vec<Outline>| {
        let mut composition = l_layers();
        let LayerItem::Layer { clips: slot, .. } = &mut composition.layers[0].items[1] else {
            panic!("the root's second item is the layer");
        };
        *slot = clips;
        composition
    };
    let coverage_chunks = |composition: &Composition, scale: f64| {
        let cache = CacheIndex::default();
        let plan = plan::build(composition, size, scale, &cache, false).expect("the clip plans");
        let clip = |task: &&ChunkTask<'_>| matches!(task.key.role, ChunkRole::Clip(_));
        plan.chunks.iter().filter(clip).count()
    };
    let output = |composition: &Composition| {
        let mut compositor = CpuCompositor::new();
        compositor
            .frame(composition, size, 1.0)
            .expect("the clip draws");
        compositor.output.data.clone()
    };
    let rect = Outline::Rect(Rect::new(20.0, 100.0, 700.0, 490.0));
    let inner = Outline::Rect(Rect::new(0.0, 200.0, 650.0, 400.0));
    let polygon = |r: Rect| Outline::Polygon {
        points: vec![
            Point::new(r.x, r.y),
            Point::new(r.right(), r.y),
            Point::new(r.right(), r.bottom()),
            Point::new(r.x, r.bottom()),
        ],
        rule: FillRule::NonZero,
    };
    let pixels = clipped(vec![rect.clone(), inner]);
    let coverage = clipped(vec![polygon(Rect::new(20.0, 200.0, 630.0, 390.0))]);
    assert_eq!(coverage_chunks(&pixels, 1.0), 0);
    assert_eq!(coverage_chunks(&coverage, 1.0), 1);
    assert!(output(&pixels) == output(&coverage), "the clips differ");
    // An edge between two pixels leaves part of them: that takes a coverage.
    assert_eq!(coverage_chunks(&pixels, 1.013), 1);
    // Clips that do not meet leave nothing.
    let apart = Outline::Rect(Rect::new(20.0, 0.0, 700.0, 50.0));
    assert!(
        output(&clipped(vec![rect, apart])) == output(&clipped(vec![polygon(Rect::default())])),
        "clips that do not meet draw something"
    );
}

/// A window of 640 × 480 px over a layer of 4 000 × 3 000 px that moves by `pan` and holds
/// slanted lines and squares; the square `recolored` (an index) has another colour.
fn panned(pan: (f64, f64), version: u64, recolored: Option<usize>) -> Composition {
    let solid = |r: f64| {
        RasterPaint::Solid(Rgba {
            r,
            g: 0.5,
            b: 0.3,
            a: 1.0,
        })
    };
    let mut commands: Vec<RenderCmd> = (0..40)
        .map(|i| RenderCmd::Line {
            from: Point::new(f64::from(i) * 100.0, 0.0),
            to: Point::new(4000.0 - f64::from(i) * 100.0, 3000.0),
            width: 1.5,
            color: Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            },
        })
        .collect();
    commands.extend((0..1200).map(|i| {
        let (col, row) = ((i % 40) as f64, (i / 40) as f64);
        RenderCmd::Rect {
            rect: Rect::new(col * 100.0 + 0.3, row * 100.0 + 0.6, 40.0, 40.0),
            fill: solid(if recolored == Some(i) { 0.9 } else { 0.2 }),
        }
    }));
    let mut composition = root_only(RenderScene::default(), 1, (640, 480));
    composition.layers[0].items = vec![LayerItem::Layer {
        index: 1,
        clips: Vec::new(),
        key: PieceKey {
            node: NodeId(0),
            n: 0,
        },
    }];
    composition.layers.push(CompositeLayer {
        key: LayerKey::Node(NodeId(1)),
        transform: Matrix4::translate(pan.0, pan.1, 0.0),
        bounds: Rect::new(0.0, 0.0, 4000.0, 3000.0),
        plane: Plane::Flat,
        backface: BackfaceVisibility::Visible,
        grid: RasterGrid::Layer,
        effects: LayerEffects::default(),
        content_version: version,
        items: vec![LayerItem::Raster {
            scene: commands.into(),
            key: PieceKey {
                node: NodeId(1),
                n: 0,
            },
        }],
    });
    composition
}

/// Asserts that two frames of one composition look the same. A slanted edge may be one level off:
/// the rasterizer rounds it by where it lies from the raster's corner.
fn assert_same_picture(kept: &[u8], fresh: &[u8], at: &str) {
    assert_eq!(kept.len(), fresh.len(), "{at}: the frames have two sizes");
    let furthest = kept.iter().zip(fresh).map(|(a, b)| a.abs_diff(*b)).max();
    assert!(
        furthest <= Some(1),
        "{at}: the frame is {furthest:?} levels from a new one"
    );
}

/// A layer that moves keeps the pixels that stay in view: each step rasters the newly covered
/// part and what changed, and shows the frame a new compositor draws.
#[test]
fn a_moved_layer_rasters_only_what_comes_into_view() {
    let size = (640, 480);
    let mut compositor = CpuCompositor::new();
    compositor
        .frame(&panned((0.0, 0.0), 1, None), size, 1.0)
        .expect("the first frame draws");
    // The visible part grows to cells of 256 px: 900 × 740 px at most.
    let whole = 1024 * 768;
    let steps = [
        ((-300.0, 0.0), 1, None),
        ((-300.0, -290.0), 1, None),
        ((-40.0, -20.0), 1, None),
        ((-300.0, -20.0), 2, Some(6 + 3 * 40)),
    ];
    for (pan, version, recolored) in steps {
        let composition = panned(pan, version, recolored);
        let moved = compositor
            .frame(&composition, size, 1.0)
            .expect("the moved layer draws");
        let rastered = moved.report.stats.pixels_rastered;
        assert!(
            rastered < whole * 3 / 4,
            "{pan:?}: {rastered} of {whole} px were rastered"
        );
        let mut fresh = CpuCompositor::new();
        let fresh = fresh
            .frame(&composition, size, 1.0)
            .expect("the new compositor draws");
        assert_same_picture(moved.rgba, fresh.rgba, &format!("{pan:?}"));
    }
}

/// A moved layer whose scene is cut to the view, so that it gains and loses commands off the
/// view, rasters only what comes into view.
#[test]
fn commands_off_the_view_redraw_nothing() {
    let size = (640, 480);
    // Two passes of columns of 30 squares: each pass holds the columns the view reaches, out to
    // 512 px steps of the view grown by 40 px, so commands go in the middle of the scene too.
    let cut = |pan: f64, version: u64| {
        let first = ((-pan - 40.0) / 512.0).floor() * 512.0;
        let last = ((680.0 - pan) / 512.0).ceil() * 512.0;
        let commands: Vec<RenderCmd> = [0.0, 10.0]
            .into_iter()
            .flat_map(|pass| (0..200).map(move |col| f64::from(col) * 20.0 + pass))
            .filter(|x| *x + 8.0 > first && *x < last)
            .flat_map(|x| (0..30).map(move |row| (x, f64::from(row) * 16.0)))
            .map(|(x, y)| RenderCmd::Rect {
                rect: Rect::new(x, y, 8.0, 8.0),
                fill: RasterPaint::Solid(Rgba {
                    r: 0.2,
                    g: 0.5,
                    b: 0.3,
                    a: 1.0,
                }),
            })
            .collect();
        let mut composition = panned((pan, 0.0), version, None);
        if let LayerItem::Raster { scene, .. } = &mut composition.layers[1].items[0] {
            *scene = commands.into();
        }
        composition
    };
    let mut compositor = CpuCompositor::new();
    compositor
        .frame(&cut(-500.0, 1), size, 1.0)
        .expect("the first frame draws");
    // Into the next cells of 256 px, then on in them: the scene's edge moves in the second step.
    for (pan, version, most) in [(-530.0, 2, 256 * 512), (-560.0, 3, 0)] {
        let composition = cut(pan, version);
        let moved = compositor
            .frame(&composition, size, 1.0)
            .expect("the moved layer draws");
        let rastered = moved.report.stats.pixels_rastered;
        assert!(rastered <= most, "{pan}: {rastered} px were rastered");
        let mut fresh = CpuCompositor::new();
        let fresh = fresh
            .frame(&composition, size, 1.0)
            .expect("the new compositor draws");
        assert!(
            moved.rgba == fresh.rgba,
            "{pan}: the frame differs from a new one"
        );
    }
}

/// A layer that moves under a clip changes only what the clip shows now or showed before.
#[test]
fn a_moved_layer_changes_only_its_clip() {
    let size = (640, 480);
    let clipped = |x: f64, version: u64, clip: Rect| {
        let mut composition = panned((x, 0.0), version, None);
        if let LayerItem::Layer { clips, .. } = &mut composition.layers[0].items[0] {
            *clips = vec![Outline::Rect(clip)];
        }
        // The root's items changed with the clip.
        composition.layers[0].content_version = version;
        composition
    };
    let mut compositor = CpuCompositor::new();
    let left = Rect::new(0.0, 0.0, 200.0, 480.0);
    let first = compositor
        .frame(&clipped(0.0, 1, left), size, 1.0)
        .expect("the first frame draws");
    // The layer keeps the cells of 256 px the clip shows, not the ones the window would.
    assert_eq!(first.report.stats.pixels_rastered, 256 * 512);
    let right = Rect::new(100.0, 0.0, 200.0, 480.0);
    for (x, version, clip, damage) in [(-30.0, 1, left, 200 * 480), (-60.0, 2, right, 300 * 480)] {
        let composition = clipped(x, version, clip);
        let kept = compositor
            .frame(&composition, size, 1.0)
            .expect("the moved layer draws");
        assert_eq!(kept.report.stats.damage_pixels, damage, "at {x}");
        let fresh = CpuCompositor::new()
            .frame(&composition, size, 1.0)
            .expect("the new compositor draws")
            .rgba
            .to_vec();
        assert_same_picture(kept.rgba, &fresh, &format!("{x}"));
    }
}

/// A plan that reads the output before its first writer keeps the output's clear and has no copy.
#[test]
fn an_early_read_of_the_output_keeps_the_clears() {
    let size = (64, 64);
    let root = CompositeLayer {
        key: LayerKey::Root,
        transform: Matrix4::IDENTITY,
        bounds: Rect::new(0.0, 0.0, 64.0, 64.0),
        plane: Plane::Flat,
        backface: BackfaceVisibility::Visible,
        grid: RasterGrid::Target,
        effects: LayerEffects::default(),
        content_version: 1,
        items: vec![
            LayerItem::Layer {
                index: 1,
                clips: Vec::new(),
                key: PieceKey {
                    node: NodeId(0),
                    n: 0,
                },
            },
            LayerItem::Raster {
                scene: RenderScene::default(),
                key: PieceKey {
                    node: NodeId(0),
                    n: 1,
                },
            },
        ],
    };
    // The child's backdrop reads what lies behind it: the output, before the root's raster draws it.
    let child = CompositeLayer {
        key: LayerKey::Node(NodeId(1)),
        transform: Matrix4::IDENTITY,
        bounds: Rect::new(8.0, 8.0, 32.0, 32.0),
        plane: Plane::Flat,
        backface: BackfaceVisibility::Visible,
        grid: RasterGrid::Target,
        effects: LayerEffects {
            backdrop: Some(RenderBackdrop {
                shape: Outline::Rect(Rect::new(8.0, 8.0, 32.0, 32.0)),
                filters: Vec::new(),
            }),
            ..LayerEffects::default()
        },
        content_version: 1,
        items: vec![LayerItem::Raster {
            scene: RenderScene::default(),
            key: PieceKey {
                node: NodeId(0),
                n: 0,
            },
        }],
    };
    let composition = Composition {
        layers: vec![root, child],
        exports: Vec::new(),
    };
    let cache = CacheIndex::default();
    let plan = plan::build(&composition, size, 1.0, &cache, false).expect("the layers plan");
    assert!(
        plan.ops
            .iter()
            .any(|op| matches!(op, Op::Draw(draw) if matches!(draw.source, Source::Target(0)))),
        "the backdrop reads the output"
    );
    assert!(
        plan.ops
            .iter()
            .any(|op| matches!(op, Op::Clear { target: 0, .. })),
        "the output keeps its clear"
    );
    assert!(
        !plan.ops.iter().any(|op| matches!(op, Op::Copy { .. })),
        "a plan that reads the output early has no copy"
    );
}

/// A 64 × 64 px window: a root that draws one blurred child layer, which
/// is drawn through a temporary target (its filter's input).
fn blurred_child() -> Composition {
    let root = CompositeLayer {
        key: LayerKey::Root,
        transform: Matrix4::IDENTITY,
        bounds: Rect::new(0.0, 0.0, 64.0, 64.0),
        plane: Plane::Flat,
        backface: BackfaceVisibility::Visible,
        grid: RasterGrid::Target,
        effects: LayerEffects::default(),
        content_version: 1,
        items: vec![LayerItem::Layer {
            index: 1,
            clips: Vec::new(),
            key: PieceKey {
                node: NodeId(0),
                n: 0,
            },
        }],
    };
    let child = CompositeLayer {
        key: LayerKey::Node(NodeId(1)),
        transform: Matrix4::IDENTITY,
        bounds: Rect::new(8.0, 8.0, 32.0, 32.0),
        plane: Plane::Flat,
        backface: BackfaceVisibility::Visible,
        grid: RasterGrid::Target,
        effects: LayerEffects {
            filters: vec![LayerFilter::Blur { std_dev: 2.0 }],
            ..LayerEffects::default()
        },
        content_version: 1,
        items: vec![LayerItem::Raster {
            scene: RenderScene::default(),
            key: PieceKey {
                node: NodeId(0),
                n: 0,
            },
        }],
    };
    Composition {
        layers: vec![root, child],
        exports: Vec::new(),
    }
}

#[test]
fn the_target_pool_keeps_at_most_64_mib() {
    let size = (4096, 2048);
    let mut pool = Vec::new();
    for _ in 0..3 {
        give_target(&mut pool, Pixmap::new(size.0, size.1));
    }
    assert_eq!(pool.len(), 2, "two targets of 32 MiB fit in 64 MiB");
    let pooled: Vec<*const u8> = pool.iter().map(|px| px.data.as_ptr()).collect();
    let first = take_target(&mut pool, size);
    let second = take_target(&mut pool, size);
    assert!(pool.is_empty(), "both pooled targets were taken");
    assert!(pooled.contains(&first.data.as_ptr()));
    assert!(pooled.contains(&second.data.as_ptr()));
    let third = take_target(&mut pool, size);
    assert_eq!(third.size(), size);
    assert!(pool.is_empty(), "a third target is made, not pooled");
    assert!(!pooled.contains(&third.data.as_ptr()));
}

#[test]
fn forget_frame_state_releases_every_pooled_target() {
    let composition = blurred_child();
    let mut compositor = CpuCompositor::new();
    compositor
        .frame(&composition, (64, 64), 1.0)
        .expect("the blurred child draws");
    assert!(
        !compositor.pool.is_empty(),
        "the child's temporary target is pooled after the frame"
    );
    compositor.invalidate();
    assert!(compositor.pool.is_empty());
}

/// A 64 × 64 root of a white raster and, while `with`, an external item of 16 × 16 red CPU pixels at (8, 8).
fn with_external(with: bool) -> Composition {
    let white = RenderScene::from(vec![RenderCmd::FillShape {
        shape: Outline::Rect(Rect::new(0.0, 0.0, 64.0, 64.0)),
        paint: RasterPaint::Solid(Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        }),
    }]);
    let mut items = vec![LayerItem::Raster {
        scene: white,
        key: PieceKey {
            node: NodeId(0),
            n: 0,
        },
    }];
    if with {
        items.push(LayerItem::External(ExternalItem {
            frame: ExternalFrame {
                image: ExternalImageId(1),
                slot: 0,
                value: 1,
            },
            rect: Rect::new(8.0, 8.0, 16.0, 16.0),
            source: None,
            transform: Affine::IDENTITY,
            clips: Vec::new(),
            opacity: 1.0,
            pixelated: true,
            cpu: Some(Pixels::new(16, 16, [255u8, 0, 0, 255].repeat(256))),
            key: PieceKey {
                node: NodeId(0),
                n: 1,
            },
        }));
    }
    let root = CompositeLayer {
        key: LayerKey::Root,
        transform: Matrix4::IDENTITY,
        bounds: Rect::new(0.0, 0.0, 64.0, 64.0),
        plane: Plane::Flat,
        backface: BackfaceVisibility::Visible,
        grid: RasterGrid::Target,
        effects: LayerEffects::default(),
        content_version: 1,
        items,
    };
    Composition {
        layers: vec![root],
        exports: Vec::new(),
    }
}

/// An external item that goes away leaves nothing on the output.
#[test]
fn a_removed_external_leaves_nothing() {
    let size = (64, 64);
    let mut compositor = CpuCompositor::new();
    compositor
        .frame(&with_external(true), size, 1.0)
        .expect("frame 1 draws");
    compositor
        .frame(&with_external(false), size, 1.0)
        .expect("frame 2 draws");
    let mut fresh = CpuCompositor::new();
    fresh
        .frame(&with_external(false), size, 1.0)
        .expect("the fresh frame draws");
    let differ = compositor
        .output
        .data
        .chunks(4)
        .zip(fresh.output.data.chunks(4))
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(
        differ, 0,
        "after the removed external: {differ} pixels differ"
    );
}
