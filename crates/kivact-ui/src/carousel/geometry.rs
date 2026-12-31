//! Role: Resolve measured native carousel page navigation without retaining geometry.
use kivact_core::geometry::{Point, Rect};
use kivact_core::view::{NodeRef, ScrollBehavior};
use kivact_interaction::Snap;
use kivact_macros::Prop;

/// Where a carousel puts its current slide when several fit into the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Prop)]
pub enum CarouselAlign {
    /// At the start of the view.
    #[default]
    Start,
    /// In the middle of the view.
    Center,
    /// At the end of the view.
    End,
}

/// The positions a translated track of equal slides can take, in slides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct TrackStops {
    /// The slides before the aligned one in the view.
    lead: f64,
    /// The furthest offset of the track.
    limit: f64,
}

impl TrackStops {
    /// For `count` slides of which `visible` fit.
    pub(super) fn new(align: CarouselAlign, count: usize, visible: f64) -> Self {
        let lead = match align {
            CarouselAlign::Start => 0.0,
            CarouselAlign::Center => (visible - 1.0) / 2.0,
            CarouselAlign::End => visible - 1.0,
        };
        Self {
            lead,
            limit: (count as f64 - visible).max(0.0),
        }
    }
    /// The first and the last slide that moves the track: the slides outside
    /// them are in view already.
    pub(super) fn ends(self) -> (usize, usize) {
        if self.limit <= 0.0 {
            return (0, 0);
        }
        (
            self.lead.floor() as usize,
            (self.limit + self.lead).ceil() as usize,
        )
    }
    /// The offset of the track with slide `at` aligned.
    pub(super) fn offset(self, at: usize) -> f64 {
        (at as f64 - self.lead).clamp(0.0, self.limit)
    }
}

/// How far the view must scroll along its axis to align `slide`.
pub(super) fn scroll_distance(slide: Rect, view: Rect, request: SlideAxis) -> f64 {
    let (slide, view) = if request.vertical {
        ((slide.y, slide.bottom()), (view.y, view.bottom()))
    } else {
        ((slide.x, slide.right()), (view.x, view.right()))
    };
    let low = slide.0 - view.0 - request.padding;
    let high = slide.1 - view.1 + request.padding;
    match (request.align, request.rtl && !request.vertical) {
        (CarouselAlign::Center, _) => (slide.0 + slide.1 - view.0 - view.1) / 2.0,
        (CarouselAlign::Start, false) | (CarouselAlign::End, true) => low,
        (CarouselAlign::Start, true) | (CarouselAlign::End, false) => high,
    }
}

/// The axis of a native scrolling viewport and where a slide rests on it.
#[derive(Clone, Copy)]
pub(super) struct SlideAxis {
    pub(super) vertical: bool,
    pub(super) rtl: bool,
    pub(super) align: CarouselAlign,
    pub(super) padding: f64,
}

pub(super) struct PageRequest {
    pub(super) axis: SlideAxis,
    pub(super) next: bool,
    pub(super) looping: bool,
    pub(super) snap: Snap,
}
pub(super) fn page(viewport: NodeRef, slides: &[NodeRef], request: PageRequest) -> Option<usize> {
    let PageRequest {
        axis,
        next,
        looping,
        snap,
    } = request;
    let SlideAxis { vertical, rtl, .. } = axis;
    let view = viewport.rect().get_untracked()?;
    let current = viewport.scroll_offset().get_untracked();
    let offset = if vertical { current.y } else { current.x };
    let extent = if vertical { view.height } else { view.width };
    let (_, limit) = bounds(
        viewport,
        (slides.first().copied(), slides.last().copied()),
        vertical,
    )?;
    let forward = vertical || !rtl;
    let forward = if next { forward } else { !forward };
    let first = slides.first()?.rect().get_untracked()?;
    let first = if vertical { first.height } else { first.width };
    let distance = (extent - first * 0.5).max(first);
    let wrapped = looping
        && if forward {
            offset >= limit - 1.0
        } else {
            offset <= 1.0
        };
    let target = if wrapped {
        if forward { 0.0 } else { limit }
    } else {
        (offset + if forward { distance } else { -distance }).clamp(0.0, limit)
    };
    if snap == Snap::None {
        viewport.scroll_to(
            if vertical {
                Point {
                    x: current.x,
                    y: target,
                }
            } else {
                Point {
                    x: target,
                    y: current.y,
                }
            },
            if kivact_core::platform::is_motion_reduced().get_untracked() {
                ScrollBehavior::Instant
            } else {
                ScrollBehavior::Smooth(kivact_core::motion::Easing::EaseOut)
            },
        );
        return None;
    }
    slides
        .iter()
        .enumerate()
        .filter_map(|(index, reference)| {
            let rect = reference.rect().get_untracked()?;
            let position = (offset + scroll_distance(rect, view, axis)).clamp(0.0, limit);
            (wrapped
                || if forward {
                    position > offset + 1.0
                } else {
                    position < offset - 1.0
                })
            .then_some((index, position))
        })
        .min_by(|a, b| (a.1 - target).abs().total_cmp(&(b.1 - target).abs()))
        .map(|p| p.0)
}

pub(super) fn can_scroll(
    viewport: NodeRef,
    edges: (Option<NodeRef>, Option<NodeRef>),
    vertical: bool,
    rtl: bool,
    next: bool,
    looping: bool,
) -> bool {
    let Some((offset, limit)) = bounds(viewport, edges, vertical) else {
        return false;
    };
    let forward = if next {
        vertical || !rtl
    } else {
        !vertical && rtl
    };
    limit > 1.0
        && (looping
            || if forward {
                offset < limit - 1.0
            } else {
                offset > 1.0
            })
}

/// Derive content extent from slide geometry: a flex track's own box can be viewport-sized while its children overflow.
pub(super) fn bounds(
    viewport: NodeRef,
    edges: (Option<NodeRef>, Option<NodeRef>),
    vertical: bool,
) -> Option<(f64, f64)> {
    let view = viewport.rect().get()?;
    let first = edges.0?.rect().get()?;
    let last = edges.1?.rect().get()?;
    let point = viewport.scroll_offset().get();
    let (offset, extent, visible) = if vertical {
        (
            point.y,
            first.bottom().max(last.bottom()) - first.y.min(last.y),
            view.height,
        )
    } else {
        (
            point.x,
            first.right().max(last.right()) - first.x.min(last.x),
            view.width,
        )
    };
    Some((offset, (extent - visible).max(0.0)))
}
