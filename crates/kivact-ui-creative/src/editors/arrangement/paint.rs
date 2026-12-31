//! Role: Shared arrangement layout, geometry, painting and semantic regions.
use super::gesture::State;
use crate::editors::arrangement::a11y::targets::Target;
use crate::editors::arrangement::model::TrackFlag;
use crate::editors::shared::metrics::{ARRANGEMENT_SIDEBAR as LEFT, ARRANGEMENT_TOP, LOOP_RULER};
use crate::editors::shared::model::drawable;
use crate::editors::shared::region_parts::bounded_range;
use kivact::draw::{Draw, Layer, LineCap, LineJoin, Path, RegionId, Stroke, TextFormat};
use kivact::geometry::{Point, Rect, Size};
use kivact::style::Color;

use super::layout::{automation_y, clamp_pan_y, track_layout};
pub(crate) fn paint(d: &mut Draw, size: Size, state: State) {
    let tracks = state.track_data.get();
    let data = state.data.get();
    let scale = state
        .pixels
        .get()
        .clamp(state.bounds.get().min(), state.bounds.get().max());
    let pan = state.offset.get();
    let pan_y = clamp_pan_y(&tracks, size.height, pan.y);
    let selected = state.selection.get();
    let selected_point = state.point.get();
    let regions = state.regions.get();
    let frame = PaintFrame {
        state,
        size,
        tracks,
        data,
        scale,
        pan,
        pan_y,
        selected,
        selected_point,
        regions,
    };
    frame.grid(d);
    frame.ruler(d);
    frame.tracks(d);
    frame.foreground(d);
}

// Region geometry must be clipped explicitly, including its hit target.
fn ruler_region(d: &mut Draw, id: Option<u64>, left: f64, right: f64, width: f64) {
    if let Some(id) = id {
        let left = left.max(LEFT);
        let right = right.min(width);
        if right > left {
            d.region(RegionId(id), Rect::new(left, 0.0, right - left, LOOP_RULER));
        }
    }
}

fn label(d: &mut Draw, text: &str, x: f64, y: f64, color: Color) {
    d.text(
        text,
        Point::new(x, y),
        TextFormat {
            size: 10.5,
            color,
            ..Default::default()
        },
    );
}

struct PaintFrame {
    state: State,
    size: Size,
    tracks: Vec<crate::TimelineTrack>,
    data: Vec<crate::Clip>,
    scale: f64,
    pan: Point,
    pan_y: f64,
    selected: Vec<u64>,
    selected_point: Option<(u64, u64)>,
    regions: crate::editors::arrangement::a11y::targets::Regions,
}
impl PaintFrame {
    fn grid(&self, d: &mut Draw) {
        let state = self.state;
        let size = self.size;
        let scale = self.scale;
        let pan = self.pan;
        d.fill_rect(size.to_rect(), crate::color::CANVAS);
        let first = ((-pan.x / scale).floor().max(0.0)) as u64;
        let last = ((size.width - LEFT - pan.x) / scale)
            .ceil()
            .max(0.0)
            .min(state.length.get()) as u64;
        for b in first..=last {
            let x = LEFT + b as f64 * scale + pan.x;
            d.line(
                Point::new(x, ARRANGEMENT_TOP),
                Point::new(x, size.height),
                1.0,
                if b % 4 == 0 {
                    crate::color::HAIR_STRONG
                } else {
                    crate::color::HAIR
                },
            );
            if b % 4 == 0 {
                label(
                    d,
                    &format!("{}", b / 4 + 1),
                    x + 4.0,
                    27.0,
                    crate::color::DIM,
                );
            }
        }
    }
    fn ruler(&self, d: &mut Draw) {
        let state = self.state;
        let size = self.size;
        let tracks = &self.tracks;
        let scale = self.scale;
        let pan = self.pan;
        let regions = &self.regions;
        d.fill_rect(Rect::new(0.0, 0.0, LEFT, size.height), crate::color::HEADER);
        label(
            d,
            &state.texts.tracks(tracks.len()),
            8.0,
            16.0,
            crate::color::DIM,
        );
        let (lo, hi) = bounded_range(
            state.range.get(),
            state.length.get(),
            state.loop_min_duration.get(),
        );
        let lx = LEFT + lo * scale + pan.x;
        let hx = LEFT + hi * scale + pan.x;
        d.rounded_rect(
            Rect::new(lx, 1.0, (hx - lx).max(1.0), 9.0),
            4.0,
            crate::color::ACCENT.with_alpha(if state.cycle.get() { 0.4 } else { 0.12 }),
        );
        ruler_region(
            d,
            regions.id(Target::LoopCreate),
            LEFT,
            size.width,
            size.width,
        );
        ruler_region(
            d,
            regions.id(Target::LoopBody),
            lx + 6.0,
            hx - 6.0,
            size.width,
        );
        for (target, x) in [(Target::LoopStart, lx), (Target::LoopEnd, hx)] {
            ruler_region(d, regions.id(target), x - 5.0, x + 5.0, size.width);
        }
        for marker in state.markers.get() {
            let x = LEFT + marker.beat * scale + pan.x;
            d.rounded_rect(
                Rect::new(x, 13.0, marker.label.len() as f64 * 6.0 + 8.0, 14.0),
                4.0,
                marker.color,
            );
            label(d, &marker.label, x + 3.0, 15.0, crate::color::CANVAS);
        }
    }
    fn tracks(&self, d: &mut Draw) {
        let size = self.size;
        let tracks = &self.tracks;
        let pan_y = self.pan_y;
        d.layer(
            Layer::new().clip_rect(Rect::new(
                0.0,
                ARRANGEMENT_TOP,
                size.width,
                (size.height - ARRANGEMENT_TOP).max(0.0),
            )),
            |d| {
                for (i, (track, row)) in tracks.iter().zip(track_layout(tracks, pan_y)).enumerate()
                {
                    self.track(d, track, row, i);
                }
            },
        );
    }
    fn foreground(&self, d: &mut Draw) {
        let state = self.state;
        let size = self.size;
        let tracks = &self.tracks;
        let scale = self.scale;
        let pan = self.pan;
        let regions = &self.regions;
        d.fill_rect(
            Rect::new(0.0, 0.0, LEFT, ARRANGEMENT_TOP),
            crate::color::HEADER,
        );
        label(
            d,
            &state.texts.tracks(tracks.len()),
            8.0,
            16.0,
            crate::color::DIM,
        );
        let x = LEFT + state.frame.get() * scale + pan.x;
        label(d, "+", LEFT - 22.0, 16.0, crate::color::TEXT);
        if let Some(id) = regions.id(Target::AddTrack) {
            d.region(RegionId(id), Rect::new(LEFT - 30.0, 8.0, 24.0, 24.0));
        }
        d.line(
            Point::new(x, LOOP_RULER),
            Point::new(x, size.height),
            1.0,
            crate::color::TEXT_HIGH,
        );
        if let Some(id) = regions.id(Target::Playhead) {
            d.region(
                RegionId(id),
                Rect::new(
                    LEFT,
                    LOOP_RULER,
                    (size.width - LEFT).max(0.0),
                    ARRANGEMENT_TOP - LOOP_RULER,
                ),
            );
        }
        if let Some((a, b)) = state.marquee() {
            let r = Rect::new(
                a.x.min(b.x),
                a.y.min(b.y),
                (a.x - b.x).abs(),
                (a.y - b.y).abs(),
            );
            d.fill_rect(r, crate::color::ACCENT.with_alpha(0.12));
            d.stroke_rect(r, 1.0, crate::color::ACCENT);
        }
    }
    fn track(
        &self,
        d: &mut Draw,
        track: &crate::TimelineTrack,
        row: super::layout::TrackRow,
        i: usize,
    ) {
        let size = self.size;
        let mut y = row.top;
        let h = row.height;
        d.fill_rect(Rect::new(0.0, y, 3.0, h), track.color);
        label(
            d,
            &format!("{}   {}", i + 1, track.name),
            12.0,
            y + 8.0,
            crate::color::TEXT,
        );
        self.switches(d, track, y);
        self.clips(d, track, y, h);
        y += h;
        if let Some((top, height)) = row.automation {
            self.automation(d, track, top, y);
            y = top + height;
        }
        d.line(
            Point::new(0.0, y),
            Point::new(size.width, y),
            1.0,
            crate::color::HAIR,
        );
    }
    fn switches(&self, d: &mut Draw, track: &crate::TimelineTrack, y: f64) {
        let state = self.state;
        let regions = &self.regions;
        for tag in TrackFlag::ALL {
            let checked = tag.checked(track);
            let x = 10.0
                + TrackFlag::ALL
                    .iter()
                    .position(|candidate| *candidate == tag)
                    .expect("invariant: switch is in ALL") as f64
                    * 24.0;
            d.rounded_rect(
                Rect::new(x, y + 29.0, 20.0, 18.0),
                4.0,
                if checked {
                    track.color.with_alpha(0.4)
                } else {
                    kivact::style::color::HOVER
                },
            );
            label(
                d,
                &state.texts.switch_letter(tag),
                x + 6.0,
                y + 33.0,
                crate::color::TEXT,
            );
            if let Some(id) = regions.id(Target::Track(track.id, tag)) {
                d.region(RegionId(id), Rect::new(x, y + 29.0, 20.0, 18.0));
            }
        }
    }
    fn clips(&self, d: &mut Draw, track: &crate::TimelineTrack, y: f64, h: f64) {
        let data = &self.data;
        let scale = self.scale;
        let pan = self.pan;
        let selected = &self.selected;
        let regions = &self.regions;
        for clip in data.iter().filter(|c| c.lane == track.id && drawable(c)) {
            let r = Rect::new(
                LEFT + clip.start * scale + pan.x,
                y + 3.0,
                clip.duration * scale,
                h - 6.0,
            );
            let mut paint = clip.clone();
            paint.muted |= track.muted;
            crate::editors::time::paint::paint_item(d, &paint, r, selected.contains(&clip.id));
            if let Some(id) = regions.id(Target::Item(clip.id)) {
                d.region(RegionId(id), r);
            }
            if selected.contains(&clip.id) {
                for (right, x) in [(false, r.x), (true, r.x + r.width - 6.0)] {
                    if let Some(id) = regions.id(Target::Trim(clip.id, right)) {
                        d.fill_rect(
                            Rect::new(x, r.y + 15.0, 6.0, r.height - 15.0),
                            crate::color::TEXT_HIGH.with_alpha(0.4),
                        );
                        d.region(RegionId(id), Rect::new(x - 3.0, r.y, 12.0, r.height));
                    }
                }
            }
        }
    }
    fn automation(&self, d: &mut Draw, track: &crate::TimelineTrack, top: f64, y: f64) {
        let scale = self.scale;
        let pan = self.pan;
        let regions = &self.regions;
        if !track.automation_label.is_empty() {
            label(
                d,
                &track.automation_label,
                30.0,
                y + 10.0,
                crate::color::DIM,
            );
        }

        let mut path = Path::new();
        for (n, knot) in track
            .automation
            .iter()
            .filter(|p| p.beat.is_finite() && p.value.is_finite())
            .enumerate()
        {
            let point = Point::new(
                LEFT + knot.beat * scale + pan.x,
                automation_y(knot.value, top),
            );
            path = if n == 0 {
                path.move_to(point)
            } else {
                path.line_to(point)
            };
            if self.selected_point == Some((track.id, knot.id)) {
                d.rounded_rect(
                    Rect::new(point.x - 6.0, point.y - 6.0, 12.0, 12.0),
                    6.0,
                    crate::color::ACCENT,
                );
            }
            d.rounded_rect(
                Rect::new(point.x - 3.5, point.y - 3.5, 7.0, 7.0),
                3.5,
                crate::color::TEXT,
            );
            if let Some(id) = regions.id(Target::Automation(track.id, knot.id)) {
                d.region(
                    RegionId(id),
                    Rect::new(point.x - 7.0, point.y - 7.0, 14.0, 14.0),
                );
            }
        }
        d.stroke_path(
            &path,
            &Stroke::new(2.0).cap(LineCap::Round).join(LineJoin::Round),
            track.color,
        );
    }
}
