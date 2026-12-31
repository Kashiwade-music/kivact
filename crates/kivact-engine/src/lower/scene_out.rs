//! Role: The output of one lowering: the commands of the innermost open
//! layer, and the layers and items the lowering added to the composition.
//!
//! Invariants:
//! - A command goes to the chunk of the innermost open layer. The groups
//!   and clips the chunk has open are kept with their payload ([`Opened`]),
//!   so a child layer or an item splits the chunk: the chunk closes with
//!   their pops, the layer or item follows, and the same groups are opened
//!   again, in the same order, in the next chunk.
//! - A layer's pieces, in paint order, are its raster chunks, its items and
//!   its child layers. The composition numbers the layers when it is built.
//! - A piece or item is keyed by the node that opened it and how many pieces
//!   and items that node opened before it in the layer ([`PieceKey`]).
//! - `space` is the transform from the open layer's space to the chunk's
//!   current space. Clips and items are kept in layer space.

use std::collections::HashMap;
use std::sync::Arc;

use arvane_protocol::{
    CompositeLayer, Composition, Group, LayerEffects, LayerItem, LayerKey, PieceKey, Plane,
    RasterGrid, RasterPaint, RenderCmd as D, RenderScene,
};
use kivact_types::geometry3d::Matrix4;
use kivact_types::paint::BackfaceVisibility;
use kivact_types::scene::Outline;
use kivact_types::{Affine, BlendMode, NodeId, Point, Rect, Size};

/// A group or clip a chunk has open, with what opens it again.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Opened {
    /// A transform of the chunk's space.
    Transform(Affine),
    /// A rect clip, as pushed, and the same clip in layer space.
    Clip { local: Rect, layer: Outline },
    /// A group that only clips (opacity 1, normal blend, no blur), as
    /// pushed, and the same clip in layer space.
    ClipGroup { local: Outline, layer: Outline },
    /// Any other group.
    Group(Group),
}

impl Opened {
    /// The command that opens this group or clip.
    fn open(&self) -> D {
        match self {
            Opened::Transform(t) => D::PushTransform(*t),
            Opened::Clip { local, .. } => D::PushClip(*local),
            Opened::ClipGroup { local, .. } => D::PushGroup(Group {
                clip: Some(local.clone()),
                opacity: 1.0,
                blend: BlendMode::Normal,
                blur: None,
            }),
            Opened::Group(group) => D::PushGroup(group.clone()),
        }
    }

    /// The command that closes this group or clip.
    fn close(&self) -> D {
        match self {
            Opened::Transform(_) => D::PopTransform,
            Opened::Clip { .. } => D::PopClip,
            Opened::ClipGroup { .. } | Opened::Group(_) => D::PopGroup,
        }
    }
}

/// The compositing properties of one layer, as the composition holds them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LayerProps {
    /// Stable identity of the layer.
    pub(crate) key: LayerKey,
    /// Layer space → parent layer space.
    pub(crate) transform: Matrix4,
    /// Content bounds in layer space.
    pub(crate) bounds: Rect,
    /// Flat or shared 3D context with the parent.
    pub(crate) plane: Plane,
    /// Back-face visibility.
    pub(crate) backface: BackfaceVisibility,
    /// Raster grid placement.
    pub(crate) grid: RasterGrid,
    /// Opacity, blend, filters, clip, masks and backdrop.
    pub(crate) effects: LayerEffects,
}

impl LayerProps {
    /// The root layer's properties: identity transform, no effects.
    pub(crate) fn root() -> Self {
        LayerProps {
            key: LayerKey::Root,
            transform: Matrix4::IDENTITY,
            bounds: Rect::default(),
            plane: Plane::Flat,
            backface: BackfaceVisibility::Visible,
            grid: RasterGrid::Target,
            effects: LayerEffects::default(),
        }
    }

    /// The composition layer of these properties with `items`.
    fn into_layer(self, items: Vec<LayerItem>) -> CompositeLayer {
        CompositeLayer {
            key: self.key,
            transform: self.transform,
            bounds: self.bounds,
            plane: self.plane,
            backface: self.backface,
            grid: self.grid,
            effects: self.effects,
            // Set by the caller of `into_composition`: the window's frame stamps the
            // kept versions (`PaintState::stamp_versions`), every other composition
            // takes fresh ones (`content_versions::stamp_fresh`).
            content_version: 0,
            items,
        }
    }
}

/// One thing of a layer, in paint order.
#[derive(Debug)]
enum Piece {
    /// Vello-drawn commands, with the key of the piece.
    Raster(RenderScene, PieceKey),
    /// An external frame or a shader.
    Item(Box<LayerItem>),
    /// A child layer.
    Layer(Box<Layer>),
    /// A canvas drawable's composed layers, placed at its command, with its key.
    Drawable(Box<DrawablePiece>, PieceKey),
}

/// A canvas drawable's composed layers: the root layer first, with layer
/// indices local to `layers`. Placed under the open transforms, it is
/// clipped by the clips open at its command.
#[derive(Debug)]
struct DrawablePiece {
    layers: Vec<CompositeLayer>,
    transform: Matrix4,
    clips: Vec<Outline>,
}

/// Whether a layer of the frame took a command not kept from the last frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LayerChange {
    /// Every command it took was kept from the last frame.
    Kept,
    /// It took a new command.
    Touched,
    /// It is not tracked (a drawable's layers, composed elsewhere).
    Untracked,
}

// xtask-allow(state): touched says a command not kept from the last frame reached it (SceneOut::touch); first names the open chunk's opener only while the chunk is non-empty; independent
/// A layer under construction: its properties, the clips its parent
/// applies, its finished pieces and the open chunk.
#[derive(Debug)]
struct Layer {
    props: LayerProps,
    clips: Vec<Outline>,
    pieces: Vec<Piece>,
    /// The groups the last split closed and the open chunk opens again: its first commands, when it
    /// draws anything.
    head: Vec<D>,
    /// The finished runs of the open chunk, between `head` and `tail`.
    chunk: RenderScene,
    /// The commands of the open chunk after its last run.
    tail: Vec<D>,
    stack: Vec<Opened>,
    space: Affine,
    /// The key of this layer as a child of its parent (the root's is unused).
    key: PieceKey,
    /// The node of the open chunk's first command (read only while the chunk is not empty).
    first: NodeId,
    /// How many pieces and items each node opened in this layer this frame.
    opened: HashMap<NodeId, u32>,
    /// A command not kept from the last frame reached the layer.
    touched: bool,
}

impl Layer {
    /// An empty open layer, keyed `key` as a child.
    fn new(props: LayerProps, clips: Vec<Outline>, key: PieceKey) -> Self {
        Layer {
            props,
            clips,
            pieces: Vec::new(),
            head: Vec::new(),
            chunk: RenderScene::default(),
            tail: Vec::new(),
            stack: Vec::new(),
            space: Affine::IDENTITY,
            key,
            first: NodeId(0),
            opened: HashMap::new(),
            touched: false,
        }
    }

    /// The key of the next piece or item `node` opens in this layer this frame.
    fn next_key(&mut self, node: NodeId) -> PieceKey {
        let slot = self.opened.entry(node).or_insert(0);
        let n = *slot;
        *slot += 1;
        PieceKey { node, n }
    }

    /// Append `command`, drawn for `node`, to the chunk, keeping the groups it opens or closes.
    fn push(&mut self, command: D, node: NodeId) {
        self.begin(node);
        match &command {
            D::PushTransform(t) => self.open(Opened::Transform(*t)),
            D::PushClip(r) => self.open(Opened::Clip {
                local: *r,
                layer: Outline::Rect(*r).transformed(self.space),
            }),
            D::PushGroup(g) => self.open(group_opened(g, self.space)),
            D::PopTransform | D::PopClip | D::PopGroup => self.close(),
            _ => {}
        }
        self.tail.push(command);
    }

    /// Append `run`, drawn for `node`, to the chunk, shared with whoever keeps it.
    fn push_run(&mut self, run: &Run, node: NodeId) {
        self.begin(node);
        self.end_run();
        self.chunk.append(&run.commands);
    }

    /// `node` draws the next command: the first one of a chunk names it.
    fn begin(&mut self, node: NodeId) {
        if self.chunk.is_empty() && self.tail.is_empty() {
            self.first = node;
        }
    }

    /// Finish the run the last commands are in, so that it can be shared.
    fn end_run(&mut self) {
        if !self.tail.is_empty() {
            self.chunk
                .push_run(Arc::new(std::mem::take(&mut self.tail)));
        }
    }

    /// Keep `opened` on the stack and move the space.
    fn open(&mut self, opened: Opened) {
        if let Opened::Transform(t) = opened {
            self.space = t.then(self.space);
        }
        self.stack.push(opened);
    }

    /// Drop the innermost open group or clip (a pop without one is ignored:
    /// Arvane's scene validation reports the unbalanced command).
    fn close(&mut self) {
        if self.stack.pop().is_some() {
            self.space = self
                .stack
                .iter()
                .fold(Affine::IDENTITY, |space, opened| match opened {
                    Opened::Transform(t) => t.then(space),
                    _ => space,
                });
        }
    }

    /// The clips open now, in layer space.
    fn clips(&self) -> Vec<Outline> {
        self.stack
            .iter()
            .filter_map(|opened| match opened {
                Opened::Clip { layer, .. } | Opened::ClipGroup { layer, .. } => Some(layer.clone()),
                _ => None,
            })
            .collect()
    }

    /// Close the open chunk into a piece (nothing when it is empty). When
    /// `reopen`, the next chunk, which the next piece follows, opens again the
    /// groups this one had open.
    fn split(&mut self, reopen: bool) {
        self.end_run();
        let next = if reopen {
            self.stack.iter().map(Opened::open).collect()
        } else {
            Vec::new()
        };
        let head = std::mem::replace(&mut self.head, next);
        let chunk = std::mem::take(&mut self.chunk);
        if chunk.is_empty() {
            return;
        }
        let closed: Vec<D> = self.stack.iter().rev().map(Opened::close).collect();
        let whole = around(head, &chunk, closed);
        let key = self.next_key(self.first);
        self.pieces.push(Piece::Raster(whole, key));
    }
}

/// `scene` between the commands `before` and `after` it.
fn around(before: Vec<D>, scene: &RenderScene, after: Vec<D>) -> RenderScene {
    let run = |commands: Vec<D>| (!commands.is_empty()).then(|| Arc::new(commands));
    run(before)
        .into_iter()
        .chain(scene.runs().iter().cloned())
        .chain(run(after))
        .collect()
}

/// The group `g` as an open entry: a clip-only group keeps its clip
/// shape, in layer space through `space`.
fn group_opened(g: &Group, space: Affine) -> Opened {
    match &g.clip {
        Some(clip) if g.opacity == 1.0 && g.blend == BlendMode::Normal && g.blur.is_none() => {
            Opened::ClipGroup {
                local: clip.clone(),
                layer: clip.transformed(space),
            }
        }
        _ => Opened::Group(g.clone()),
    }
}

/// Commands kept to be drawn again, shared with every scene that draws them: a part of a node's
/// drawing, or a lowered canvas scene. Every group they open they close.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Run {
    commands: RenderScene,
    /// The most groups and clips open at once in it.
    depth: usize,
    /// It draws pixels, whose use every frame reports (see [`holds_pixels`]).
    pixels: bool,
}

impl Run {
    /// The run of `commands`; `None` when they leave a group open or close one they did not open.
    pub(crate) fn of(commands: RenderScene) -> Option<Run> {
        let (mut open, mut depth, mut pixels) = (0_usize, 0, false);
        for command in commands.iter() {
            match command {
                D::PushTransform(_) | D::PushClip(_) | D::PushGroup(_) => open += 1,
                D::PopTransform | D::PopClip | D::PopGroup => open = open.checked_sub(1)?,
                _ => {}
            }
            depth = depth.max(open);
            pixels |= holds_pixels(command);
        }
        (open == 0).then_some(Run {
            commands,
            depth,
            pixels,
        })
    }

    /// The most groups and clips open at once in it.
    pub(crate) fn depth(&self) -> usize {
        self.depth
    }
}

/// Whether what is drawn now is recorded for the draw cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Recording {
    /// Nothing is recorded.
    Off,
    /// The commands of the open chunk are, from its run `from` on.
    On { from: usize },
    /// They were, until a layer, an item or a drawable was drawn, or a scene could not draw all of
    /// itself: that cannot be replayed.
    Spoiled,
}

/// Whether `command` draws pixels the asset store hands out for this
/// frame (an image, or a pattern that may tile one): such a command
/// is drawn afresh every frame.
fn holds_pixels(command: &D) -> bool {
    // Every variant is named: a new one must say whether it holds pixels.
    match command {
        D::Image { .. } | D::ImageSampled { .. } => true,
        D::Rect { fill, .. } | D::RoundedRect { fill, .. } | D::RoundedRectCorners { fill, .. } => {
            matches!(fill, RasterPaint::Pattern(_))
        }
        D::FillShape { paint, .. } | D::StrokeShape { paint, .. } => {
            matches!(paint, RasterPaint::Pattern(_))
        }
        D::Glyphs { fill, .. } => matches!(fill, Some(RasterPaint::Pattern(_))),
        D::StrokeRect { .. }
        | D::StrokeRoundedRectCorners { .. }
        | D::Line { .. }
        | D::Path { .. }
        | D::Shadow { .. }
        | D::PushClip(_)
        | D::PopClip
        | D::BoxShadow(_)
        | D::PushTransform(_)
        | D::PopTransform
        | D::PushGroup(_)
        | D::PopGroup => false,
    }
}

// xtask-allow(state): keeping marks the commands kept from the last frame (set_keeping); independent
/// Draw commands and composition pieces being built in paint order. The
/// open layers form a stack; the root layer is never closed.
#[derive(Debug)]
pub(crate) struct SceneOut {
    layers: Vec<Layer>,
    /// The node whose commands are drawn now.
    node: NodeId,
    owner: (NodeId, u8),
    ordinal: u32,
    recording: Recording,
    /// The next commands are kept from the last frame (not new).
    keeping: bool,
}

impl Default for SceneOut {
    fn default() -> Self {
        let root_key = PieceKey {
            node: NodeId(0),
            n: 0,
        };
        SceneOut {
            layers: vec![Layer::new(LayerProps::root(), Vec::new(), root_key)],
            node: NodeId(0),
            owner: (NodeId(0), 0),
            ordinal: 0,
            recording: Recording::Off,
            keeping: false,
        }
    }
}

impl SceneOut {
    /// The innermost open layer.
    fn top(&mut self) -> &mut Layer {
        match self.layers.last_mut() {
            Some(layer) => layer,
            None => unreachable!("invariant: the root layer is always open"),
        }
    }

    /// The innermost open layer, read.
    fn top_ref(&self) -> &Layer {
        match self.layers.last() {
            Some(layer) => layer,
            None => unreachable!("invariant: the root layer is always open"),
        }
    }

    /// The commands and items that follow are `id`'s.
    pub(crate) fn at_node(&mut self, id: NodeId) {
        self.node = id;
    }

    /// The next commands are (`true`) or are not kept from the last frame.
    pub(crate) fn set_keeping(&mut self, keeping: bool) {
        self.keeping = keeping;
    }

    /// Name the node and the draw layer (0 draw, 1 draw-over) whose child
    /// layers are numbered next.
    pub(crate) fn scope(&mut self, node: NodeId, slot: u8) {
        self.owner = (node, slot);
        self.ordinal = 0;
    }

    /// The key of the next child layer a Draw recording opens in the scope.
    pub(crate) fn next_scene_key(&mut self) -> LayerKey {
        self.spoil();
        let (node, slot) = self.owner;
        let ordinal = self.ordinal;
        self.ordinal += 1;
        LayerKey::Scene {
            node,
            slot,
            ordinal,
        }
    }

    /// Append `command` to the innermost open layer.
    pub(crate) fn push(&mut self, command: D) {
        self.touch();
        let node = self.node;
        self.top().push(command, node);
    }

    /// The next command reaches the innermost layer, which is new unless it is kept.
    fn touch(&mut self) {
        if !self.keeping {
            self.top().touched = true;
        }
    }

    /// Start recording what the next commands draw (one recording at a time).
    pub(crate) fn begin_record(&mut self) {
        debug_assert!(
            self.recording == Recording::Off,
            "invariant: one recording at a time"
        );
        let top = self.top();
        top.end_run();
        let from = top.chunk.runs().len();
        self.recording = Recording::On { from };
    }

    /// The commands drawn since `begin_record`, or `None` when they cannot be replayed: they draw
    /// pixels, or see [`Recording::Spoiled`].
    pub(crate) fn end_record(&mut self) -> Option<Run> {
        let Recording::On { from } = std::mem::replace(&mut self.recording, Recording::Off) else {
            return None;
        };
        let top = self.top();
        top.end_run();
        Run::of(top.chunk.runs().iter().skip(from).cloned().collect()).filter(|run| !run.pixels)
    }

    /// Draw the commands of `run` again.
    pub(crate) fn replay(&mut self, run: &Run) {
        if run.commands.is_empty() {
            return;
        }
        self.touch();
        let node = self.node;
        self.top().push_run(run, node);
    }

    /// What is being recorded cannot be replayed.
    pub(crate) fn spoil(&mut self) {
        if self.recording != Recording::Off {
            self.recording = Recording::Spoiled;
        }
    }

    /// Append `commands` in order.
    pub(crate) fn extend(&mut self, commands: impl IntoIterator<Item = D>) {
        for command in commands {
            self.push(command);
        }
    }

    /// The groups and clips open in the innermost layer's chunk.
    pub(crate) fn open(&self) -> usize {
        self.top_ref().stack.len()
    }

    /// The space of the innermost layer's chunk (layer space → chunk space).
    pub(crate) fn space(&self) -> Affine {
        self.top_ref().space
    }

    /// The clips open now in the innermost layer, in layer space.
    pub(crate) fn clips(&self) -> Vec<Outline> {
        self.top_ref().clips()
    }

    /// Open a child layer with `props`; its transform is taken in the
    /// innermost layer's space. Its commands follow until `close_layer`.
    pub(crate) fn open_layer(&mut self, props: LayerProps) {
        self.spoil();
        self.touch();
        let node = self.node;
        let parent = self.top();
        let clips = parent.clips();
        let space = parent.space;
        parent.split(true);
        let key = parent.next_key(node);
        let mut props = props;
        props.transform = props.transform.then(Matrix4::from_affine(space));
        self.layers.push(Layer::new(props, clips, key));
    }

    /// Close the innermost child layer, which becomes a piece of its parent.
    pub(crate) fn close_layer(&mut self) {
        self.spoil();
        if self.layers.len() < 2 {
            debug_assert!(false, "invariant: only a child layer is closed");
            return;
        }
        let Some(mut child) = self.layers.pop() else {
            return;
        };
        child.split(false);
        self.top().pieces.push(Piece::Layer(Box::new(child)));
    }

    /// Add the item that `make` builds from its key to the innermost layer, between its chunks.
    pub(crate) fn item(&mut self, make: impl FnOnce(PieceKey) -> LayerItem) {
        self.spoil();
        self.touch();
        let node = self.node;
        let top = self.top();
        top.split(true);
        let key = top.next_key(node);
        top.pieces.push(Piece::Item(Box::new(make(key))));
    }

    /// Place a canvas drawable's composed `layers` at `at` in the innermost
    /// layer's space, under its open transforms and clipped by its open
    /// clips. The root layer takes the drawable's transform.
    pub(crate) fn drawable(&mut self, layers: Vec<CompositeLayer>, at: Point) {
        self.spoil();
        self.touch();
        let node = self.node;
        let top = self.top();
        let clips = top.clips();
        let space = top.space;
        top.split(true);
        let key = top.next_key(node);
        let transform = Matrix4::translate(at.x, at.y, 0.0).then(Matrix4::from_affine(space));
        let piece = DrawablePiece {
            layers,
            transform,
            clips,
        };
        top.pieces.push(Piece::Drawable(Box::new(piece), key));
    }

    /// `scene` (in the chunk's space) inside the groups and clips open now:
    /// the coverage or the fallback of an item.
    pub(crate) fn within_open(&self, scene: RenderScene) -> RenderScene {
        let top = self.top_ref();
        around(
            top.stack.iter().map(Opened::open).collect(),
            &scene,
            top.stack.iter().rev().map(Opened::close).collect(),
        )
    }

    /// The composition of the root layer of `size` logical pixels, with
    /// its child layers numbered in paint order.
    pub(crate) fn into_composition(mut self, size: Size) -> (Composition, Vec<LayerChange>) {
        while self.layers.len() > 1 {
            self.close_layer();
        }
        let Some(mut root) = self.layers.pop() else {
            return (
                Composition {
                    layers: Vec::new(),
                    exports: Vec::new(),
                },
                Vec::new(),
            );
        };
        root.props.bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: size.width,
            height: size.height,
        };
        root.split(false);
        let mut layers = vec![LayerProps::root().into_layer(Vec::new())];
        let mut changes = vec![if root.touched {
            LayerChange::Touched
        } else {
            LayerChange::Kept
        }];
        let items = flatten(root.pieces, &mut layers, &mut changes);
        layers[0] = root.props.into_layer(items);
        (
            Composition {
                layers,
                exports: Vec::new(),
            },
            changes,
        )
    }

    /// The commands of a scene without items or child layers.
    pub(crate) fn into_scene(mut self) -> RenderScene {
        let Some(mut root) = self.layers.pop() else {
            return RenderScene::default();
        };
        root.split(false);
        let mut whole = RenderScene::default();
        for piece in root.pieces {
            match piece {
                Piece::Raster(scene, _) => whole.append(&scene),
                _ => debug_assert!(false, "invariant: a plain scene has no items or layers"),
            }
        }
        whole
    }
}

/// Append a drawable's layers to `layers` (its root first, its indices
/// moved past the ones already there) and return the item that shows it.
fn adopt(drawable: DrawablePiece, layers: &mut Vec<CompositeLayer>, key: PieceKey) -> LayerItem {
    let DrawablePiece {
        layers: mut sub,
        transform,
        clips,
    } = drawable;
    let offset = layers.len() as u32;
    for layer in &mut sub {
        for item in &mut layer.items {
            if let LayerItem::Layer { index, .. } = item {
                *index += offset;
            }
        }
    }
    if let Some(root) = sub.first_mut() {
        root.transform = transform;
    }
    layers.extend(sub);
    LayerItem::Layer {
        index: offset,
        clips,
        key,
    }
}

/// Number the layers below `pieces` into `layers` (a parent before its
/// children) and return the items of `pieces` in order.
fn flatten(
    pieces: Vec<Piece>,
    layers: &mut Vec<CompositeLayer>,
    changes: &mut Vec<LayerChange>,
) -> Vec<LayerItem> {
    pieces
        .into_iter()
        .map(|piece| match piece {
            Piece::Raster(scene, key) => LayerItem::Raster { scene, key },
            Piece::Item(item) => *item,
            Piece::Drawable(drawable, key) => {
                let item = adopt(*drawable, layers, key);
                changes.resize(layers.len(), LayerChange::Untracked);
                item
            }
            Piece::Layer(child) => {
                let Layer {
                    props,
                    clips,
                    pieces,
                    touched,
                    key,
                    ..
                } = *child;
                let index = layers.len();
                layers.push(LayerProps::root().into_layer(Vec::new()));
                changes.push(if touched {
                    LayerChange::Touched
                } else {
                    LayerChange::Kept
                });
                let items = flatten(pieces, layers, changes);
                layers[index] = props.into_layer(items);
                LayerItem::Layer {
                    index: index as u32,
                    clips,
                    key,
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    //! Role: Tests of recording and replaying a node's drawing.
    use super::*;

    /// A clip in a transform; the transform is left open.
    fn clip() -> [D; 3] {
        [
            D::PushTransform(Affine::translate(5.0, 5.0)),
            D::PushClip(Rect::new(0.0, 0.0, 10.0, 10.0)),
            D::PopClip,
        ]
    }

    /// A replayed drawing is the recorded one, not a copy, and the scene is the same as when the
    /// commands are drawn again.
    #[test]
    fn a_replay_shares_the_recorded_commands() {
        let mut out = SceneOut::default();
        out.begin_record();
        out.extend(clip());
        out.push(D::PopTransform);
        let run = out.end_record().expect("a balanced drawing is recorded");
        let holders = Arc::strong_count(&run.commands.runs()[0]);
        out.replay(&run);
        assert_eq!(Arc::strong_count(&run.commands.runs()[0]), holders + 1);

        let mut drawn = SceneOut::default();
        for _ in 0..2 {
            drawn.extend(clip());
            drawn.push(D::PopTransform);
        }
        assert_eq!(out.into_scene(), drawn.into_scene());
    }

    /// A chunk after an item opens again what was open before it; a drawing recorded there holds
    /// its own commands only.
    #[test]
    fn a_recording_after_a_split_holds_its_own_commands() {
        let mut out = SceneOut::default();
        out.extend(clip());
        out.top().split(true);
        out.begin_record();
        out.extend(clip());
        out.push(D::PopTransform);
        let run = out.end_record().expect("a balanced drawing is recorded");
        assert_eq!((run.commands.len(), run.depth), (4, 2));
        out.push(D::PopTransform);
        out.top().split(false);
        let Some(Piece::Raster(scene, _)) = out.top_ref().pieces.last() else {
            panic!("the chunk after the split is drawn");
        };
        assert_eq!(scene.len(), 6);
    }

    /// A drawing that leaves a group open, or that an item spoiled, is not recorded.
    #[test]
    fn only_a_whole_drawing_is_recorded() {
        let mut out = SceneOut::default();
        out.begin_record();
        out.extend(clip());
        assert_eq!(out.end_record(), None);
        out.push(D::PopTransform);
        out.begin_record();
        out.spoil();
        assert_eq!(out.end_record(), None);
    }
}
