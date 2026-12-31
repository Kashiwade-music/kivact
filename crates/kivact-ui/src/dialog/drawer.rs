//! Role: A drawer's motion: its swipe, its snap points and the drawers stacked on it.
//!
//! One value says how far the panel is moved toward its edge: the resting
//! place of its snap point, plus the swipe, less what the drawers opened from
//! inside it push it back by. The recipes read the same facts from
//! [`DrawerState`].

use crate::dialog::look::{DialogState, DialogTheme, DrawerState};
use crate::layer::with_recipe_style;
use kivact_core::geometry::Edge;
use kivact_core::i18n::message;
use kivact_core::platform::window_size;
use kivact_core::state::{Signal, Value, memo, on_cleanup, on_mount, signal, try_use_context};
use kivact_core::style::{Length, Style, pct, style, use_theme};
use kivact_core::view::{Node, NodeRef, Role, Variants, node};
use kivact_interaction::{
    InteractionPolicy, SwipeDismissApi, SwipeDismissPolicy, SwipePhase, use_swipe_between,
};

/// How much smaller a drawer gets for each drawer opened from inside it.
const STACK_STEP: f64 = 0.05;
/// How many pixels of a drawer look out from behind the next one.
const STACK_PEEK: f64 = 16.0;

/// Where a drawer comes to rest, and which of those places it is in.
#[derive(Clone)]
pub(super) struct SnapPoints {
    pub(super) lengths: Vec<Length>,
    pub(super) at: Option<Signal<usize>>,
}

/// A drawer that is open inside another one.
#[derive(Clone, Copy, PartialEq)]
struct Stacked {
    panel: NodeRef,
    /// How many drawers it is, counting those open inside it; a swipe takes
    /// it away gradually.
    depth: Value<f64>,
    /// The size of the frontmost of them along the edge's axis.
    front: Value<f64>,
}

/// The drawers open inside a drawer, provided to its content.
#[derive(Clone, Copy)]
pub(super) struct DrawerStack(Signal<Vec<Stacked>>);

/// The motion of one opening of a drawer.
#[derive(Clone, Copy)]
pub(super) struct DrawerMotion {
    edge: Edge,
    swipe: SwipeDismissApi,
    /// Pixels the panel is moved toward its edge.
    shift: Value<f64>,
    pub(super) state: Value<DrawerState>,
    /// `state` without the swipe, for the parts that do not follow it.
    pub(super) resting: Value<DrawerState>,
    pub(super) stack: DrawerStack,
}

/// The motion of the drawer whose panel is `panel`. Setup only, in the owner
/// of the opening.
pub(super) fn drawer_motion(
    edge: Edge,
    panel: NodeRef,
    open: Signal<bool>,
    snaps: Option<SnapPoints>,
    handle: bool,
) -> DrawerMotion {
    let stack = DrawerStack(signal(Vec::new()));
    let depth = memo(move || {
        let depths = stack.0.get();
        depths
            .iter()
            .map(|drawer| drawer.depth.get())
            .fold(0.0, f64::max)
    });
    let rect = panel.layout_rect();
    let extent = memo(move || {
        rect.get()
            .map_or(0.0, |rect| along(edge, rect.width, rect.height))
    });
    let has_snaps = snaps.is_some();
    let (rests, at) = resting_places(edge, extent, snaps);
    let policy = use_theme().get().ext::<InteractionPolicy>().drawer.swipe;
    let policy = SwipeDismissPolicy::drawer(edge, policy);
    let swipe = use_swipe_between(policy, rect, rests, at, move || open.set(false));
    let phase = swipe.phase();
    let state = memo(move || {
        let (swiping, pulled, size) = match phase.get() {
            SwipePhase::Dragging { offset, size } => (true, offset, size),
            SwipePhase::Dismissed { travel, size } => (false, travel, size),
            SwipePhase::Rest | SwipePhase::Pressed => (false, 0.0, 1.0),
        };
        DrawerState {
            swiping,
            progress: (pulled / size).clamp(0.0, 1.0),
            nested: depth.get(),
            snaps: has_snaps,
            handle,
        }
    });
    let resting = memo(move || DrawerState {
        swiping: false,
        progress: 0.0,
        ..state.get()
    });
    let pulled = memo(move || match phase.get() {
        SwipePhase::Dragging { offset, .. } => offset,
        SwipePhase::Dismissed { travel, .. } => travel,
        SwipePhase::Rest | SwipePhase::Pressed => 0.0,
    });
    let front = memo(move || match stack.0.get().last() {
        Some(drawer) => drawer.front.get(),
        None => extent.get(),
    });
    join_stack(Stacked {
        panel,
        depth: memo(move || 1.0 - state.get().progress + depth.get()),
        front,
    });
    let shift = memo(move || {
        let rest = rests.get().get(at.get()).copied().unwrap_or(0.0);
        let back = pushed_back(edge, depth.get(), extent.get(), front.get());
        rest + pulled.get() - back
    });
    DrawerMotion {
        edge,
        swipe,
        shift,
        state,
        resting,
        stack,
    }
}

/// Tell the drawer around this one, if any, that `drawer` is open inside it.
fn join_stack(drawer: Stacked) {
    let Some(DrawerStack(around)) = try_use_context::<DrawerStack>() else {
        return;
    };
    on_mount(move || around.update(|drawers| drawers.push(drawer)));
    on_cleanup(move || {
        around.update(|drawers| drawers.retain(|other| other.panel != drawer.panel));
    });
}

/// How far the panel is pulled at each snap point, and the one it is at. A
/// drawer without snap points rests fully open.
fn resting_places(
    edge: Edge,
    extent: Value<f64>,
    snaps: Option<SnapPoints>,
) -> (Value<Vec<f64>>, Signal<usize>) {
    let snaps = snaps.unwrap_or(SnapPoints {
        lengths: vec![pct(100.0)],
        at: None,
    });
    let at = snaps.at.unwrap_or_else(|| signal(0));
    let window = window_size();
    let lengths = snaps.lengths;
    let rests = memo(move || {
        let window = window.get();
        let whole = along(edge, window.width, window.height);
        let extent = extent.get();
        lengths
            .iter()
            .map(|length| (extent - shown(*length, whole)).max(0.0))
            .collect::<Vec<_>>()
    });
    (rests, at)
}

/// The pixels a snap point shows of a drawer in a window `whole` pixels long.
fn shown(length: Length, whole: f64) -> f64 {
    match length {
        Length::Px(px) => px,
        Length::Percent(percent) => whole * percent / 100.0,
        Length::Calc { percent, px, .. } => whole * percent / 100.0 + px,
        _ => whole,
    }
}

/// The size along the axis a drawer at `edge` moves on.
fn along(edge: Edge, width: f64, height: f64) -> f64 {
    match edge {
        Edge::Left | Edge::Right => width,
        Edge::Top | Edge::Bottom => height,
    }
}

fn stack_scale(depth: f64) -> f64 {
    (1.0 - STACK_STEP * depth).max(0.1)
}

/// How far a drawer `extent` long moves away from its edge so that it looks
/// out by [`STACK_PEEK`] for each drawer in front of it. A top or bottom
/// drawer takes the height of the `front` one.
fn pushed_back(edge: Edge, depth: f64, extent: f64, front: f64) -> f64 {
    let shrunk = (1.0 - stack_scale(depth)) * extent;
    let taller = match edge {
        Edge::Left | Edge::Right => 0.0,
        Edge::Top | Edge::Bottom => (front - extent) * depth.min(1.0),
    };
    STACK_PEEK * depth + shrunk + taller
}

impl DrawerMotion {
    /// Move `panel` with the swipe, the snap point and the stack, and let a
    /// finger or a pen swipe it anywhere.
    pub(super) fn panel(self, panel: Node) -> Node {
        let Self { edge, shift, .. } = self;
        let depth = self.resting;
        panel
            .part(self.swipe.surface())
            .style(move || moved(edge, shift.get(), stack_scale(depth.get().nested)))
    }

    /// The grip along the panel's free side, which every pointer can drag.
    pub(super) fn handle(self, open: Value<bool>, state: DialogState, variants: &Variants) -> Node {
        let part = self.swipe.control();
        let input = part.state();
        let drawer = self.state;
        with_recipe_style(
            node()
                .part(part)
                .role(Role::Group)
                .name(message("drawer.drag_handle", "Drag to close")),
            |r: &DialogTheme| r.drag_handle_recipe(),
            variants,
            move || DialogState {
                input: input.get(),
                open: open.get(),
                drawer: drawer.get(),
                ..state
            },
        )
    }
}

/// `distance` toward `edge`, scaled from it.
fn moved(edge: Edge, distance: f64, scale: f64) -> Style {
    let (x, y) = match edge {
        Edge::Left => (-distance, 0.0),
        Edge::Right => (distance, 0.0),
        Edge::Top => (0.0, -distance),
        Edge::Bottom => (0.0, distance),
    };
    let (origin_x, origin_y) = match edge {
        Edge::Left => (0.0, 50.0),
        Edge::Right => (100.0, 50.0),
        Edge::Top => (50.0, 0.0),
        Edge::Bottom => (50.0, 100.0),
    };
    style()
        .translate(x, y)
        .scale(scale)
        .transform_origin(pct(origin_x), pct(origin_y))
}
