# Draw with a canvas

[日本語](../../jp/how-to-guide/canvas.md)

Use a canvas when the standard layout elements cannot express what you want to
show: charts, diagrams, game boards, custom meters, image editors. You draw
shapes, paths, text and images with plain function calls, and Kivact redraws
when the signals you read change. This guide also covers making drawn parts
clickable and readable by screen readers, showing frames from your own
renderer, and exporting pictures without a window.

## Draw shapes

`canvas` takes a closure that receives a `Draw` and the node's current `Size`.
Coordinates are in logical pixels, measured from the canvas's own top-left
corner.

```rust,no_run
use kivact::geometry::Rect;
use kivact::prelude::*;

#[component]
fn badge() -> impl Element {
    canvas(|draw, size| {
        draw.fill_rect(Rect::new(0.0, 0.0, size.width, size.height), rgb(0x20242c));
        draw.circle(Point::new(48.0, 48.0), 20, rgb(0x6699ff));
        draw.rounded_rect(Rect::new(96.0, 28.0, 120.0, 40.0), 8.0, color::ACCENT);
        draw.line(
            Point::new(12.0, 100.0),
            Point::new(size.width - 12.0, 100.0),
            2,
            rgb(0xffffff),
        );
    })
    .style(style().size(240, 120))
    .name("A blue circle and an accent bar on a dark background")
}

fn main() -> kivact::Result<()> {
    App::new("Canvas").run(badge)
}
```

- A canvas has no size of its own. Give it one with `.style(style().size(w, h))`
  or let layout stretch it, and read the real size from the closure's second
  argument. The first draw happens at size zero, then again after layout, so
  always draw relative to `size`.
- Give the canvas a `.name(..)`. It is the text a screen reader announces for
  the picture.
- Colors are `rgb(0xrrggbb)`, `rgba(0xrrggbb, alpha)`, or theme tokens such as
  `color::ACCENT`, which follow the active theme (light, dark, a custom
  theme). Anything that converts to a `Paint` works wherever a paint is
  expected: a color, a token or a gradient.
- Strokes take a width (`2` is a solid line two pixels wide) or a full `Stroke`
  for caps, joins and dashes.

## Draw paths

A `Path` is a chain of moves and segments. `fill_path` fills it,
`stroke_path` outlines it.

```rust,no_run
use kivact::draw::{LineCap, LineJoin, Path, Stroke};
use kivact::prelude::*;

#[component]
fn wave() -> impl Element {
    canvas(|draw, size| {
        let mid = size.height / 2.0;
        let wave = Path::new()
            .move_to(Point::new(8.0, mid))
            .cubic_to(
                Point::new(size.width * 0.3, mid - 40.0),
                Point::new(size.width * 0.6, mid + 40.0),
                Point::new(size.width - 8.0, mid),
            );
        let stroke = Stroke::new(4).cap(LineCap::Round).join(LineJoin::Round);
        draw.stroke_path(&wave, &stroke, color::ACCENT);

        let triangle = Path::new()
            .move_to(Point::new(20.0, 20.0))
            .line_to(Point::new(60.0, 20.0))
            .line_to(Point::new(40.0, 50.0))
            .close();
        draw.fill_path(&triangle, rgb(0xe5484d));
        draw.stroke_path(&triangle, &Stroke::new(2).dash([4.0, 3.0]), rgb(0xffffff));
    })
    .style(style().size(240, 120).background(rgb(0x20242c)))
    .name("A wave and a triangle")
}
# fn main() -> kivact::Result<()> { App::new("Paths").run(wave) }
```

`Path` also has `quad_to`, `arc`, `ellipse`, `svg_arc_to` (SVG's `A`), `rect` and
`rounded_rect`. Angles are in degrees, and zero points right. By default a path
is filled with the non-zero rule. For holes, use
`path.with_fill_rule(FillRule::EvenOdd)`. For plain
shapes, `draw.circle` and `draw.fill_shape(rect, &Shape, paint)` are shorter than
building a path.

Use `arc_to(p1, p2, radius)` to round a canvas corner, and `Path::parse_svg(data)?` to read SVG path data. `contains(point, rule)` tests a fill; `stroke_contains(point, &stroke)` tests its stroke.

## Fill with a gradient

There are two kinds, and they place color differently.

```rust,no_run
use kivact::style::{CanvasGradient, linear_gradient};
use kivact::geometry::Rect;
use kivact::prelude::*;

#[component]
fn gradients() -> impl Element {
    canvas(|draw, size| {
        // 1. Relative to the shape being filled, as in CSS.
        let sky = linear_gradient(180).colors([rgb(0x1e3a8a), rgb(0x93c5fd)]);
        draw.fill_rect(Rect::new(0.0, 0.0, size.width, 60.0), sky);

        // 2. Placed by coordinates, as in an HTML canvas. Two shapes that
        //    use the same gradient show the same colors at the same spot.
        let ramp = CanvasGradient::linear(Point::new(0.0, 0.0), Point::new(size.width, 0.0))
            .stop(0.0, rgb(0xe5484d))
            .stop(1.0, rgb(0x3e63dd));
        draw.fill_rect(Rect::new(0.0, 70.0, size.width, 20.0), ramp.clone());
        draw.circle(Point::new(size.width / 2.0, 110.0), 16, ramp);
    })
    .style(style().size(240, 130))
    .name("Gradient samples")
}
# fn main() -> kivact::Result<()> { App::new("Gradients").run(gradients) }
```

`linear_gradient`, `radial_gradient` and `conic_gradient` stretch to the shape
they fill. `CanvasGradient::{linear, radial, conic}` are anchored to points of
the canvas. Both can be used wherever a paint is accepted, including strokes,
and a coordinate gradient can be extended past its ends with
`.extend(GradientExtend::Repeat)`.

## Draw and measure text

`draw.text(text, position, style)` draws one line. The position is the
text's top-left corner unless the `TextFormat` changes its anchor with
`align` and `baseline`. To size things around a label, measure it first with
the same shaping the drawing uses:

```rust,no_run
use kivact::draw::{Draw, TextBaseline, TextFormat};
use kivact::geometry::Rect;
use kivact::prelude::*;
use kivact::style::TextAlign;

/// A pill exactly as wide as its label plus 12 px of padding.
fn pill(draw: &mut Draw, label: &str, at: Point) {
    let style = TextFormat {
        size: 12.0,
        weight: 600,
        color: rgb(0xffffff),
        ..TextFormat::default()
    };
    let metrics = draw.measure_text(label, &style);
    let rect = Rect::new(at.x, at.y, metrics.size.width + 12.0, metrics.size.height + 8.0);
    draw.rounded_rect(rect, rect.height / 2.0, color::ACCENT);
    draw.text(label, Point::new(at.x + 6.0, at.y + 4.0), style);
}

#[component]
fn labels() -> impl Element {
    canvas(|draw, size| {
        pill(draw, "New", Point::new(12.0, 12.0));
        pill(draw, "In progress", Point::new(12.0, 44.0));

        // Centered on a point: use the anchor instead of measuring.
        let centered = TextFormat {
            align: TextAlign::Center,
            baseline: TextBaseline::Middle,
            ..TextFormat::default()
        };
        draw.text("Centered", Point::new(size.width / 2.0, 100.0), centered);
    })
    .style(style().size(240, 120))
    .name("Label samples")
}
# fn main() -> kivact::Result<()> { App::new("Labels").run(labels) }
```

`TextMetrics` gives the text's `size` (`size.width`, `size.height`) and the
`baseline` offset in logical pixels. For wrapped text use `draw.layout_paragraph(text, &style, Some(max_width))`
and draw the result with `draw.paragraph(&paragraph, origin, color)`.
`TextFormat` has the same vocabulary as element text: `family`, `weight`,
`italic`, `letter_spacing`, `decoration` and so on.

## Transform, clip and fade a group

`draw.layer(Layer, |draw| { … })` applies a transform, clip, opacity, blend mode,
filter, mask or shadow to everything drawn inside the closure. The group ends
when the closure returns. A layer's transform maps text, images and clips too.

```rust,no_run
# use kivact::view::canvas;
# use kivact::draw::Layer;
# use kivact::style::Transform;
use kivact::geometry::{Point, Rect};
# use kivact::prelude::*;
#[component]
fn spinner() -> impl Element {
    canvas(|draw, size| {
        let center = Transform::new()
            .translate(size.width / 2.0, size.height / 2.0)
            .rotate(30);
        draw.layer(Layer::new().transform(center).opacity(0.8), |draw| {
            draw.fill_rect(Rect::new(-20.0, -4.0, 40.0, 8.0), color::ACCENT);
        });
    })
    .style(style().size(80, 80))
    .name("Spinner")
}
# fn main() -> kivact::Result<()> { App::new("Layer").run(spinner) }
```

## Paint in 3D, composite and draw a border image

A layer's transform may include a perspective and rotations about the x and y
axes, so a drawn shape can turn in space. Three more layer settings control how
a 3D group appears:

- `transform_style(TransformStyle::Preserve3d)` keeps the layers drawn inside the
  group in the group's own 3D space, as CSS `transform-style: preserve-3d` does.
- `backface_visibility(BackfaceVisibility::Hidden)` hides the group when it turns
  past 90 degrees, so only its front shows.
- `mix(Mix::Composite(..))` chooses how the layer combines with what is already
  drawn, as `globalCompositeOperation` does in an HTML canvas. `SourceIn` keeps
  only the part of the layer that lies over existing pixels, `DestinationOver`
  draws the layer behind what is there, and `Xor` keeps the parts that do not overlap.
  `Mix::Blend(BlendMode::..)` blends it instead. One layer has one mix.

`draw.border_image(rect, &image)` draws a nine-slice: the corners of a picture
stay as they are, and the edges and the middle stretch or repeat to fill `rect`.
`BorderImage::new(source)` takes a picture's bytes (SVG included), a file name or a
gradient. `.slice(n)` says where to cut the picture, in its own pixels, `.width(..)`
gives the frame's size on screen, and `.repeat(BorderImageRepeat::Round)` repeats
the edge pieces so they fit a whole number of times.

```rust,no_run
use kivact::draw::{Composite, Layer, Mix};
use kivact::style::{BorderImage, Transform};
use kivact::geometry::Rect;
use kivact::prelude::*;
use kivact::style::{BackfaceVisibility, TransformStyle};

#[component]
fn tilted_panel() -> impl Element {
    canvas(|draw, size| {
        let centre = Point::new(size.width / 2.0, size.height / 2.0);
        // The panel turns about its vertical axis, seen from 400 px away.
        let tilt = Transform::new()
            .translate(centre.x, centre.y)
            .perspective(400.0)
            .rotate_y(25.0);
        draw.layer(
            Layer::new()
                .transform(tilt)
                .transform_style(TransformStyle::Preserve3d)
                .backface_visibility(BackfaceVisibility::Hidden),
            |draw| {
                draw.fill_rect(Rect::new(-60.0, -40.0, 120.0, 80.0), color::ACCENT);
            },
        );

        // A frame drawn only where the panel already is.
        let frame = BorderImage::new(br##"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12"><rect width="12" height="12" fill="#f59e0b"/></svg>"##)
            .slice(4)
            .width(4)
            .repeat(kivact::style::BorderImageRepeat::Round);
        draw.layer(Layer::new().mix(Mix::Composite(Composite::SourceIn)), |draw| {
            draw.border_image(Rect::new(0.0, 0.0, size.width, size.height), &frame);
        });
    })
    .style(style().size(240, 160))
    .name("Tilted panel")
}
# fn main() -> kivact::Result<()> { App::new("Panel").run(tilted_panel) }
```

## Fill, stroke and outline text

A paragraph made once with `layout_paragraph` can be drawn three ways. Its fill
takes any paint, so a gradient colors the letters; `stroke_paragraph` outlines
the glyphs with a `Stroke`; and `paragraph_path` returns the outline of the
glyphs as a `Path`, which you can fill or stroke. A single line of
text can give its outline directly with `draw.text_path(text, at, &format)`.

```rust,no_run
use kivact::draw::{Stroke, TextFormat};
use kivact::style::linear_gradient;
use kivact::prelude::*;

#[component]
fn headline() -> impl Element {
    canvas(|draw, _size| {
        let format = TextFormat {
            size: 40.0,
            weight: 800,
            ..TextFormat::default()
        };
        let paragraph = draw.layout_paragraph("SHIFT", &format, None);
        let origin = Point::new(12.0, 8.0);

        // The letters take a gradient, then an outline is drawn over them.
        let fill = linear_gradient(90).colors([rgb(0xffb300), rgb(0xff5a6e)]);
        draw.paragraph(&paragraph, origin, fill);
        draw.stroke_paragraph(&paragraph, origin, &Stroke::new(2.0), rgb(0x1a1a1a));

        // The same outline as a path, here drawn a second time, thin and bright.
        let outline = draw.paragraph_path(&paragraph, origin);
        draw.stroke_path(&outline, &Stroke::new(0.5), rgb(0xffffff));
    })
    .style(style().size(240, 64))
    .name("Headline")
}
# fn main() -> kivact::Result<()> { App::new("Headline").run(headline) }
```

Element text has the same effects in its style: `style().text_stroke(width, color)`
outlines the glyphs, `paint_order` decides whether the fill or the stroke is drawn
first, and `text_shadow(..)` adds a shadow. Use the canvas when the outline must
follow a path or a gradient that the style cannot express.

## Show a drawable inside a canvas

A drawable is a view subtree that a canvas draws as a picture, so it can be
turned, clipped or layered like other canvas content. Create it in setup with
`drawable()`, mount its content on a node with `node().drawable(d, content)`, and
draw it inside the canvas with `draw.drawable(d, at)`, under the layers and
transforms you open. Hit testing and accessibility of the content follow the
drawn picture automatically. The [drawables guide](drawables.md) explains the whole
flow, and [Share GPU textures with a canvas](gpu-texture-sharing.md) covers pictures
from your own renderer.

## Redraw when state changes

Whatever you read from a signal inside the closure becomes a dependency. When
the signal changes, only this canvas is redrawn. You do not write to a
"dirty" flag or call a repaint function.

```rust,no_run
use kivact::draw::{LineJoin, Path, Stroke};
use kivact::prelude::*;

#[component]
fn sparkline(values: Signal<Vec<f64>>) -> impl Element {
    canvas(move |draw, size| {
        let values = values.get(); // reading subscribes this canvas
        let step = size.width / values.len().saturating_sub(1).max(1) as f64;
        let path = values.iter().enumerate().fold(Path::new(), |path, (i, v)| {
            let point = Point::new(i as f64 * step, size.height * (1.0 - v.clamp(0.0, 1.0)));
            if i == 0 { path.move_to(point) } else { path.line_to(point) }
        });
        draw.stroke_path(&path, &Stroke::new(2).join(LineJoin::Round), color::ACCENT);
    })
    .style(style().size(240, 60))
    .name("Trend line")
}

fn app() -> impl IntoView {
    let values = signal(vec![0.5_f64]);
    column((
        sparkline(values),
        button("Add a point").on_press(move || {
            values.update(|v| v.push(((v.len() as f64) * 1.7).sin() * 0.5 + 0.5));
        }),
    ))
    .style(style().gap(8).padding(12))
}

fn main() -> kivact::Result<()> {
    App::new("Sparkline").run(app)
}
```

Keep the closure a pure function of its inputs: read signals, call `draw`
methods, nothing else. Do not write to signals inside it. Load images once
outside the closure (`let logo = Asset::from(bytes)` and then
`draw.image(&logo, rect)`): images are cached by the identity of the `Asset`,
so creating a new `Asset` on every draw decodes the image on every draw.

To animate a canvas, drive a signal from `frame_loop` or `animated` and read it
in the closure. See [Animate values and elements](animation.md).

## Move a large canvas

When a large drawing only moves (a map, a node editor), do not read the
position inside the closure: every step would draw everything again. Move the
canvas with `translate` instead, and add `will_change(WillChange::Transform)`.
Kivact then keeps the drawn pixels, and one step draws only the strip that
comes into view.

```rust,no_run
use kivact::platform::scale_factor;
use kivact::prelude::*;
use kivact::style::WillChange;
use kivact::view::canvas;

#[component]
fn map() -> impl Element {
    let pan = signal(0.0_f64);
    let world = canvas(|draw, size| {
        for i in 0..200 {
            let x = f64::from(i) * 20.0;
            draw.fill_rect(Rect::new(x, 0.0, 1.0, size.height), color::ACCENT);
        }
    })
    .style(move || {
        let scale = scale_factor().get();
        let x = (pan.get() * scale).round() / scale; // a whole device pixel
        style()
            .size(4000, 300)
            .translate(x, 0.0)
            .will_change(WillChange::Transform)
    });
    node()
        .child(world)
        .on_wheel(move |e: WheelEvent| {
            pan.update(|x| *x += e.delta().x);
            Handled::Yes
        })
        .style(style().size(600, 300).overflow(Overflow::Hidden))
}

fn main() -> kivact::Result<()> {
    App::new("Map").run(map)
}
```

Round the position to whole device pixels, as above. The kept pixels are then
copied as they are, which is fast and stays sharp.

Do not add `will_change` to a canvas whose content changes on every frame. Put
the parts that change in a second canvas on top of the still one, so that a
change draws only that canvas.

## Make drawn parts clickable and accessible

A canvas is one node. Pixels you draw have no meaning to the pointer, the
keyboard or a screen reader until you declare them as *regions*. A region has a
shape (the hit area), an accessible role and name, and handlers. You do this in
two steps:

1. In setup, declare behavior with `.region(id, part)` on the canvas. The part
   uses `kivact::custom::Part::new(state, apply)`. Its transformation sets
   the role, name and handlers on the host node, just as for an ordinary element.
2. In the draw closure, give the same `RegionId` its geometry with
   `draw.region(id, rect)`.

```rust,test_harness
use kivact::draw::RegionId;
use kivact::geometry::{Rect};
use kivact::prelude::*;
use kivact::custom::Part;
use kivact::state::IntoValue;

const SWATCHES: [(&str, u32); 3] = [("Red", 0xe5484d), ("Green", 0x30a46c), ("Blue", 0x3e63dd)];

#[component]
fn swatches() -> impl Element {
    let chosen = signal(0usize);

    let mut board = canvas(move |draw, size| {
        for (i, (_, color)) in SWATCHES.iter().enumerate() {
            let rect = Rect::new(i as f64 * 56.0, 0.0, 48.0, size.height);
            draw.fill_rect(rect, rgb(*color));
            if chosen.get() == i {
                draw.stroke_rect(rect, 3, rgb(0xffffff));
            }
            draw.region(RegionId(i as u64), rect);
        }
    });
    for (i, (name, _)) in SWATCHES.iter().enumerate() {
        board = board.region(
            RegionId(i as u64),
            Part::new(().into_value(), move |host| host
                .role(Role::Button)
                .name(*name)
                .selected(move || chosen.get() == i)
                .on_press(move || chosen.set(i))),
        );
    }

    column((
        board.style(style().size(168, 48)).name("Color swatches"),
        text(move || format!("Chosen: {}", SWATCHES[chosen.get()].0)),
    ))
    .style(style().gap(8).padding(12))
}

fn main() -> kivact::Result<()> {
    App::new("Swatches").run(swatches)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_region_is_a_button_for_tests_and_screen_readers() {
        let screen = kivact::test::render(swatches);
        screen.get_by_text("Chosen: Red");
        screen.get_by_role(Role::Button, "Green").click();
        screen.get_by_text("Chosen: Green");
        assert!(screen.get_by_role(Role::Button, "Green").is_selected());
    }
}
```

The regions get keyboard focus in the order you declared them, respond to
Enter and Space through `on_press`, and show up in the accessibility tree like
buttons, so `kivact::test` can find and click them by role and name.

Things to know:

- **Declare, then draw.** A `RegionId` that is drawn but not declared, or drawn
  twice in the same layer, is reported as an error and ignored. A declared
  region that is never drawn is simply absent.
- **The hit area follows what you draw.** A region keeps the transform of the
  layer it was drawn in, so rotated and scaled shapes are hit where they appear.
  For non-rectangular areas use `draw.region_shape(id, rect, &Shape::circle(r))`
  or `draw.region_path(id, rect, &path)`.
- **Overlap resolves by drawing order**, and Tab follows declaration order.
- For a changing number of items, `canvas.regions(items, key, make)` declares a
  keyed collection and keeps each item's state while it stays in the list.
- To react to the pointer anywhere on the canvas (a paint brush, a drag), use
  `.on_pointer(|event| …)`. `PointerEvent::pos` is in the canvas's coordinates
  and `PointerEvent::region()` says which region, if any, was hit.
- Editable text fields cannot be put inside a canvas region.

## Show frames from your own renderer

If your application renders pictures itself (an emulator, a 3D viewport, a
video decoder), render on a worker thread, send each frame as `Pixels`
(RGBA8, straight alpha) and draw the newest one in a canvas. The channel
passes frames to the UI thread; no polling is needed.

```rust,no_run
use std::time::Duration;
use kivact::draw::{ImageOptions, Pixels};
use kivact::geometry::{Rect};
use kivact::prelude::*;

#[component]
fn renderer_preview() -> impl Element {
    let image = signal(None::<Pixels>);
    let (tx, rx) = async_channel::bounded(2);

    // Frame size in physical pixels: logical size times the display scale.
    let scale = kivact::platform::scale_factor().get();
    let width = (320.0 * scale).ceil().max(1.0) as u32;
    let height = (180.0 * scale).ceil().max(1.0) as u32;

    std::thread::spawn(move || {
        for red in (0..=255u8).cycle() {
            // Replace this solid color with your renderer's output.
            let rgba = [red, 64, 128, 255]
                .repeat(width as usize * height as usize);
            if tx.send_blocking(Pixels::new(width, height, rgba)).is_err() {
                break; // the window closed
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    });

    spawn(async move {
        while let Ok(mut newest) = rx.recv().await {
            // Skip frames that piled up while the UI was busy.
            for _ in 0..rx.len() {
                if let Ok(frame) = rx.try_recv() {
                    newest = frame;
                }
            }
            image.set(Some(newest));
        }
    });

    canvas(move |draw, size| {
        if let Some(frame) = image.get() {
            let target = Rect::new(0.0, 0.0, size.width, size.height);
            draw.pixels(&frame, target, ImageOptions::default());
        }
    })
    .style(style().size(320, 180))
    .name("Renderer preview")
}

fn main() -> kivact::Result<()> {
    App::new("Renderer").run(renderer_preview)
}
```

- `async-channel` is a dependency you add to your own `Cargo.toml`. Any
  channel that wakes the receiving task works.
- When the window or the component goes away, the receiving task is dropped,
  the channel closes, and `send_blocking` returns `Err`. End your worker loop
  there.
- Keep the channel small and drop old frames, as above, so a slow UI never
  builds up a backlog.
- If the window can be resized or its scale can change, tell the worker the new
  size and render again. `ImageOptions` can crop (`source`), fade (`opacity`)
  or switch to nearest-neighbour sampling (`pixelated`) for pixel art.
- Keep and clone a `Pixels` or `AssetBytes` value when a frame has not changed.
  Clones retain its byte allocation; creating new bytes on every draw does not.
- When reading frames back from the GPU is too slow, see
  [Share GPU textures with a canvas](gpu-texture-sharing.md).

## Export an image without a window

`Offscreen` renders the same `Draw` vocabulary into an RGBA image of an exact
size. It needs no `App` and opens no window, so use it for exporting artwork,
thumbnails and frame sequences, or from a command-line tool. Write the picture
as one function and use it for both the screen and the export:

```rust
use kivact::draw::{Draw, Offscreen};
use kivact::geometry::Rect;
use kivact::prelude::*;

fn artwork(draw: &mut Draw, size: Size) {
    draw.fill_rect(Rect::new(0.0, 0.0, size.width, size.height), rgb(0x101820));
    let center = Point::new(size.width / 2.0, size.height / 2.0);
    draw.circle(center, size.height / 3.0, rgb(0xf2aa4c));
}

fn main() -> kivact::Result<()> {
    let mut renderer = Offscreen::new();
    let image = renderer.render(640.0, 360.0, artwork)?;

    // Tightly packed RGBA, top row first, straight (not premultiplied) alpha.
    assert_eq!(image.rgba.len(), 640 * 360 * 4);
    assert_eq!(&image.rgba[..4], &[0x10, 0x18, 0x20, 0xff]);
    // Encode `image.rgba` with the PNG or image crate of your choice.
    Ok(())
}
```

In the same app, `canvas(artwork)` shows the exact function you export.

- The image starts transparent. Paint a background to get an opaque picture.
- Coordinates are output pixels at scale 1. A size of zero, or beyond what the
  renderer accepts, is an error and `paint` is not called.
- Drawing commands that cannot be drawn (non-finite coordinates, negative
  radii, `Pixels` whose buffer length does not match) and images or fonts
  that fail to load are returned as errors, where a canvas reports them and
  draws the rest. Check the `Result` before saving.
- Text uses the system's fonts. For identical output on every machine, register
  the files you ship with `renderer.font(include_bytes!("…"))` and give the
  renderer your app's theme with `Offscreen::theme(theme)`.
- An `Offscreen` stays on the thread that made it. To export in the background,
  create it inside `blocking`:

```rust,no_run
use kivact::draw::{Draw, Offscreen};
use kivact::geometry::Rect;
use kivact::prelude::*;

fn artwork(draw: &mut Draw, size: Size) {
    draw.fill_rect(Rect::new(0.0, 0.0, size.width, size.height), rgb(0x101820));
}

use kivact::task::blocking;
#[component]
fn exporter() -> impl Element {
    let export = action(|(width, height): (f64, f64)| async move {
        let image = blocking(move || Offscreen::new().render(width, height, artwork)).await?;
        // Write `image` to disk here, still off the UI thread.
        Ok(image.rgba.len())
    });
    column((
        button("Export 1920 × 1080").on_press(move || export.run((1920.0, 1080.0))),
        dynamic(move || export.state(), |state| match state {
            AsyncState::Idle => text(""),
            AsyncState::Pending => text("Exporting…"),
            AsyncState::Ready(bytes) => text(format!("Rendered {bytes} bytes")),
            AsyncState::Failed(error) => text(format!("Failed: {error}")),
        }),
    ))
}
# fn main() -> kivact::Result<()> { App::new("Export").run(exporter) }
```

## Write a drawing as SVG

`Offscreen::render_svg` writes the same drawing as one SVG 1.1 document. It
uses the `Draw` vocabulary, the theme and the registered fonts of the
`Offscreen` that `render` uses too, so one `Offscreen` serves the PNG and the
SVG export of one picture function:

```rust,no_run
use kivact::draw::{Draw, Offscreen};
use kivact::geometry::{Point, Rect, Size};
use kivact::prelude::*;

fn artwork(draw: &mut Draw, size: Size) {
    draw.fill_rect(Rect::new(0.0, 0.0, size.width, size.height), rgb(0x101820));
    let center = Point::new(size.width / 2.0, size.height / 2.0);
    draw.circle(center, size.height / 3.0, rgb(0xf2aa4c));
}

fn main() -> kivact::Result<()> {
    let mut renderer = Offscreen::new();
    let document = renderer.render_svg(640.0, 360.0, artwork)?;
    assert!(document.starts_with("<?xml"));
    let image = renderer.render(640.0, 360.0, artwork)?;
    assert_eq!(image.rgba.len(), 640 * 360 * 4);
    // Write `document` to a `.svg` file here.
    Ok(())
}
```

- The size is in logical pixels, and the `width`, `height` and `viewBox` of
  the document are that size. The document has no background; paint one to
  make it opaque.
- Rectangles, rounded rectangles, lines, paths, shapes, text, clips,
  transforms, layers with opacity, linear and radial gradients, and images
  are written as SVG elements. Images are embedded as PNG data URIs at the
  size they are drawn.
- Features that SVG 1.1 and CSS can express (font features and variations,
  `mix-blend-mode`, text decorations, fills and strokes) are written; only a
  feature with no SVG or CSS equivalent fails the export with
  `ErrorKind::Unsupported`, not a silent omission. A size that is not a positive
  finite pair is an `ErrorKind::Message` error, and `paint` is not called.
- SVG does not embed fonts. Register the fonts the text uses with
  `renderer.font(include_bytes!("…"))` so the text is measured as the
  drawing needs, and install the same fonts (under the same family names)
  where the document is viewed.

## Capture a mounted node

Bind a `NodeRef` with `.node_ref(target)` and await `target.snapshot()` from
an async action or task. It returns owned `Pixels` in straight-alpha RGBA8,
cropped to the node's layout size, including its background and descendants.
One logical pixel becomes one output pixel; a fractional size rounds up.
The CPU rasterizer draws the current scene even when the window uses a GPU.
Ordinary `Pixels` are included. A shared GPU frame has no CPU pixel
representation and returns a located `ErrorKind::Unsupported` error.
An unbound or removed target is an error. The future follows the reference's
current binding when polled and fails if its owner has been disposed.

## See also

- [Animate values and elements](animation.md): drive a canvas from a frame loop.
- [Run async work from a component](async-and-tasks.md): channels, `spawn` and `blocking`.
- [Share GPU textures with a canvas](gpu-texture-sharing.md): frames from a GPU renderer without a read-back.
- [Test your app](testing.md): find regions by role, compare screenshots.
- API reference: `cargo doc -p kivact --open`, then `kivact::draw` and `kivact::view::canvas`.

Call `event.capture()` inside a pointer handler to keep subsequent events for that pointer at the node, including when it moves outside. `event.release_capture()` returns subsequent events to hit testing. Explicit capture can begin while hovering without a button held; it ends on the final button release, cancellation, or node removal. Presses still capture implicitly by default.
