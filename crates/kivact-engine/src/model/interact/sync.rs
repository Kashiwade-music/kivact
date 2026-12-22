//! Role: Dispatches pending changes to derived work, once per commit or input.
//!
//! Model::sync is the only invalidation dispatcher. It retargets state
//! styles, rebuilds changed layout styles, derives touched paint and
//! assets, reports cached failures, and invalidates paint and accessibility.
//! Pending measurement and layout requests survive until the layout pass.
//! Font registration answers immediately; asset polling records changes
//! for sync. The private commit boundary delivers queued events after
//! layout and after releasing the model borrow.
//!
//! Writes, input, ticks, resizes and finished assets all record into the
//! one `Changes`, and all reach derived work through this one dispatch, in
//! this order: the state style transitions and the frame requested for
//! them, the leaving subtrees that stopped moving, the final layout styles
//! of the changed nodes and their dirty chains, registered fonts (every
//! text, text input and measured leaf is measured again and its input lines
//! split again), the paint metrics (`LayerTraits`) and image assets of the touched
//! nodes, the assets of the changed scene layers, the cached image
//! failures, then the redraw, restack and ink of the paint list, the
//! accessibility rebuild (`a11y::state`) and the editors' sessions to
//! report.
//!
//! Invariants:
//! - Facts are derived from the typed props where they are needed, never
//!   copied out of them.
//! - A change to one node walks no whole tree: only touched nodes are
//!   derived again, and only the changed layers of a scene are read.
//! - [`Model::settle`] syncs first, lays out only when something asks for
//!   it, with the usual skip of unchanged content (`Measure::measures_same`),
//!   records the geometry it changed in `Changes`, runs the debug layout
//!   lint, then syncs again to dispatch that geometry.

use crate::contract::{HostEvent, NodeType, SyncRecord};
use crate::lower::AssetEvent;
use crate::model::Model;
use crate::model::changes::{Dirty, Dispatched, Geometry};
use crate::paint::state::LayerTraits;
use kivact_types::{NodeId, Size};

/// Whether settling performed pending layout and geometry work.
pub(crate) enum Settled {
    Kept,
    Updated,
}

impl Model {
    /// The window was resized.
    pub(crate) fn set_viewport(&mut self, window: Size) {
        if self.viewport != window {
            self.forget_origins();
            self.viewport = window;
            if let Some(root) = self.tree.root() {
                self.a11y.subtree(root);
            } else {
                self.a11y.invalidate();
            }
            self.changes
                .layout
                .insert(crate::model::changes::LayoutReasons::STYLE);
            self.changes
                .layout
                .insert(crate::model::changes::LayoutReasons::PASS);
            for id in self.input_ids() {
                self.changes.mark(id, Dirty::CARET);
            }
            if let Some(root) = self.tree.root() {
                self.changes.mark(root, Dirty::REPORT);
            }
        }
    }

    /// The measured content of `id` changed outside its own props (an
    /// image finished loading, a registered font changed its text, a
    /// controlled value moved the caret): the next [`Model::layout`]
    /// measures it again.
    pub(crate) fn remeasure(&mut self, id: NodeId) {
        if self.tree.contains(id) {
            self.changes.mark(id, Dirty::MEASURE);
            if self.edits_input(id) {
                self.changes.mark(id, Dirty::CARET);
            }
            self.changes
                .layout
                .insert(crate::model::changes::LayoutReasons::PASS);
        }
    }

    /// Whether the next [`Model::layout`] has work to do.
    pub(crate) fn needs_layout(&self) -> bool {
        self.changes
            .layout
            .contains(crate::model::changes::LayoutReasons::PASS)
    }

    pub(crate) fn invalidate_paint(&mut self) {
        self.changes.paint = true;
        self.forget_draws();
    }

    /// Every kept drawing is drawn again (the host repaints everything:
    /// scale, surface, reduced motion).
    pub(crate) fn forget_draws(&mut self) {
        for (_, slot) in self.paint.draw_owners.get_mut().drain() {
            self.slots.draws[slot].set(None);
        }
    }

    /// `id` and every node below it draw again: an inherited text color
    /// changed with `id`'s state.
    pub(crate) fn forget_draws_below(&mut self, id: NodeId) {
        let mut stack = vec![id];
        while let Some(x) = stack.pop() {
            if let Some(n) = self.tree.get(x) {
                self.slots.draws[n.index.0].set(None);
                stack.extend(self.tree.children_ids(n));
            }
        }
    }

    /// The nodes a transition moves this sync (a prop's transition too, not
    /// only a state style's): their facts are derived again, and whether
    /// their look changed what their list steps are made of.
    fn relook_moving(&mut self, changes: &Dispatched) -> bool {
        let mut relook = false;
        for id in changes.marked(Dirty::REDRAW) {
            if self.motion.get(id).is_none() {
                continue;
            }
            self.stale_fact(id);
            let children: Vec<NodeId> = self.tree.flat_children(id).collect();
            for child in children {
                self.stale_fact(child);
            }
            relook |= self.relooked(id);
        }
        relook
    }

    /// Whether `id`'s look changed what its list steps are made of since
    /// the list was built; a node the list did not record changes it.
    pub(crate) fn relooked(&self, id: NodeId) -> bool {
        let Some(n) = self.node(id) else {
            return false;
        };
        let Some(listed) = self.paint.listed_look(id) else {
            return true;
        };
        let now = LayerTraits::now(self, id, n);
        if self.motion.moves_layer(id) || self.layout_motion_transform(id).is_some() {
            // A moving layer applies its opacity itself: only the other facts count.
            let steady = |look: LayerTraits| LayerTraits {
                opacity: 1.0,
                ..look
            };
            steady(now).stacking() != steady(listed).stacking()
        } else {
            now.stacking() != listed.stacking()
        }
    }

    /// Whether a state of `id` (or its transition) colors the text below it.
    pub(crate) fn colors_text_below(&self, id: NodeId) -> bool {
        self.node(id)
            .and_then(|n| n.states())
            .is_some_and(|s| s.deltas().any(|d| d.text_color.is_some()))
            || self.motion.get(id).is_some_and(|a| a.colors_text(|| true))
    }

    /// A font file was registered: every text, text input and measured
    /// leaf (which may measure text) is measured and drawn again (the
    /// engine discarded its shaping caches).
    pub(crate) fn fonts_added(&mut self) {
        self.changes.fonts = true;
    }

    /// Measure every text and input again after the fonts changed.
    fn remeasure_for_fonts(&mut self) {
        let texts: Vec<NodeId> = self
            .tree
            .iter()
            .filter(|(_, n)| {
                (n.kind() == NodeType::Text || self.slots.editors[n.index.0].is_some())
                    || n.measure().is_some()
            })
            .map(|(id, _)| id)
            .collect();
        for id in texts {
            // New fonts can change fallback: an input's lines (painted and
            // measured) are shaped again.
            if let Some(slot) = self.tree.nodes.index_of(id)
                && let Some(editor) = self.slots.editors[slot.0].as_mut()
            {
                editor.lines = Default::default();
                editor.measure_lines = Default::default();
            }
            self.a11y.payload(id);
            self.remeasure(id);
        }
    }

    /// Dispatch pending writes and input changes into derived work once.
    pub(crate) fn sync(&mut self) {
        // Nothing to dispatch: a sync after another, or an input that changed nothing.
        if self.changes.is_clean() && !self.tree.child_orders_pending() {
            return;
        }
        let reasons = self.changes.layout.bits();
        self.retarget_frame();
        self.finish_entrances();
        self.finish_exits();
        self.tree.pack_child_orders();
        for id in self.changes.take(Dirty::LAYOUT_STYLE) {
            self.layout.rebuild_style(&self.tree, id);
        }
        for id in self.changes.take(Dirty::LAYOUT_CHAIN) {
            self.layout.invalidate_chain(&self.tree, id);
        }
        if self
            .changes
            .layout
            .take(crate::model::changes::LayoutReasons::VIEWPORT)
        {
            self.layout.invalidate_viewport();
        }
        if self
            .changes
            .layout
            .take(crate::model::changes::LayoutReasons::STYLE)
        {
            self.layout.topology_changed();
        }
        if self.changes.fonts {
            self.remeasure_for_fonts();
        }
        let mut touched: Vec<NodeId> = self.changes.touched().collect();
        for id in &touched {
            self.derive(*id);
        }
        touched.sort_unstable();
        self.report_images(&touched);
        let changes = self.changes.dispatch();
        if changes.geometry != Geometry::Kept || changes.any(Dirty::SCROLLED.union(Dirty::STUCK)) {
            self.forget_origins();
        }
        self.record_sync(reasons, &changes);
        let moved = changes.geometry != Geometry::Kept;
        let redraw = changes.paint
            || changes.fonts
            || moved
            || changes.any(Dirty::WRITTEN.union(Dirty::REDRAW).union(Dirty::SCROLLED));
        let restyled: Vec<NodeId> = changes
            .marked(Dirty::REDRAW)
            .filter(|id| self.node(*id).is_some_and(|n| n.states().is_some()))
            .collect();
        let mut relook = self.relook_moving(&changes);
        for id in &restyled {
            relook |= self.relooked(*id);
            self.stale_fact(*id);
            let children: Vec<NodeId> = self.tree.flat_children(*id).collect();
            for child in children {
                self.stale_fact(child);
            }
            if self.colors_text_below(*id) {
                self.forget_draws_below(*id);
            }
        }
        let restack = changes.restack || moved || relook;
        self.paint.outdate_paint(
            &self.tree,
            &changes,
            redraw,
            changes.fonts,
            restack,
            &self.slots.ink,
        );
        self.paint.rewalk_after(changes.marked(Dirty::SCROLLED));
        self.paint
            .outdate_draws(&self.tree, &changes, changes.fonts, &self.slots.draws);
        self.report_sessions();
    }

    /// Keep one sync record for the DevTools when the sync dispatched work
    /// and the DevTools records syncs (nothing is collected otherwise).
    fn record_sync(&self, reasons: u8, changes: &Dispatched) {
        if !self.log.syncs_recording() {
            return;
        }
        let redrawn: Vec<NodeId> = changes.marked(Dirty::REDRAW).collect();
        if reasons == 0 && redrawn.is_empty() {
            return;
        }
        self.log.sync(|| SyncRecord {
            window: self.window,
            revision: self.events.applied(),
            reasons,
            measured: Vec::new(),
            laid_out: Vec::new(),
            redrawn,
        });
    }

    /// Keep the base paint metrics derived from `id`'s props.
    fn derive(&mut self, id: NodeId) {
        let Some(n) = self.tree.get(id) else {
            return;
        };
        let look = n.paint().map_or_else(
            || crate::paint::state::LayerTraits::of(&kivact_types::PaintProps::default()),
            crate::paint::state::LayerTraits::of,
        );
        // The list is built again when what its steps are made of changed
        // (a node not derived before has no list step yet).
        let kept = self.slots.look[n.index.0].replace(look);
        if kept.is_none_or(|kept| kept.stacking() != look.stacking()) {
            self.changes.restack = true;
        }
        if kept != Some(look) {
            self.stale_fact(id);
            let children: Vec<NodeId> = self.tree.flat_children(id).collect();
            for child in children {
                self.stale_fact(child);
            }
        }
        self.index_sources(id);
    }

    /// File `id` again in the motion index from its props. A changed frame
    /// source restacks and redraws, so the next paint list refreshes it.
    fn index_sources(&mut self, id: NodeId) {
        if self.sources.file(id, self.tree.get(id)) {
            self.changes.restack = true;
            self.changes.paint = true;
        }
    }

    /// Run pending layout work, then distribute its geometry changes.
    pub(crate) fn settle(&mut self, engine: &mut arvane_text::TextEngine) -> Settled {
        self.sync();
        let settled = if self.needs_layout() {
            let remeasured: Vec<NodeId> = self.changes.marked(Dirty::MEASURE).collect();
            self.layout(engine);
            let pending = self.assets.borrow_mut().take_pending();
            for e in pending {
                match e {
                    AssetEvent::AssetFailed { node, message } => {
                        self.push(HostEvent::AssetFailed { node, message });
                    }
                }
            }
            #[cfg(debug_assertions)]
            self.lint_layout(engine, self.changes.was_laid_out(), &remeasured);
            self.sync();
            // Images measured in this pass may have finished decoding during it.
            let images: Vec<NodeId> = remeasured
                .iter()
                .copied()
                .filter(|id| self.tree.images.contains(id))
                .collect();
            self.report_images(&images);
            Settled::Updated
        } else {
            // Without a pass, the reports a write made due (a drawable's
            // geometry moved) are still taken here, not kept for the next sync.
            if self.changes.marked(Dirty::REPORT).next().is_some() {
                self.report_geometry(engine);
            }
            Settled::Kept
        };
        // The carets that moved are kept in view once the boxes are laid out.
        self.scroll_inputs(engine);
        settled
    }

    /// Take in the asset store's finished work since this window's last call
    /// (the store is shared by every window): measure again the images
    /// whose natural size changed and draw every node again (a raster at a
    /// new size may have landed, and a kept drawing made before it shows
    /// nothing), report failures. Laying out is left to the next
    /// [`Model::settle`].
    pub(crate) fn poll_assets(&mut self) {
        let (changed, failed) = self.assets.borrow_mut().poll(&mut self.assets_seen);
        if !changed && !failed {
            return;
        }
        let images: Vec<NodeId> = self.tree.images.iter().copied().collect();
        let mut resized = Vec::new();
        if changed {
            for id in &images {
                let node = self.tree.get(*id);
                let used = node.and_then(|n| self.slots.measure.natural(n.index.0));
                let image = node.and_then(|n| n.image());
                if self.assets.borrow_mut().natural_changed(image, used) {
                    self.remeasure(*id);
                    self.changes.mark(*id, Dirty::REDRAW);
                    self.a11y.payload(*id);
                    resized.push(*id);
                }
            }
            self.changes.restack = true;
            // A raster that landed changes what a node draws without changing
            // the node: every kept drawing may show the pixels of before.
            self.invalidate_paint();
        }
        self.sync();
        if failed {
            self.report_images(&images);
        } else {
            self.report_images(&resized);
        }
    }

    /// Report the loading status of the `Image` nodes among `nodes` when it
    /// changed, and their failed images once per node and asset, in the
    /// order of `nodes`.
    fn report_images(&mut self, nodes: &[NodeId]) {
        let mut assets = self.assets.borrow_mut();
        let mut reports = Vec::new();
        let mut statuses = Vec::new();
        for id in nodes {
            let Some(n) = self
                .tree
                .get_mut(*id)
                .filter(|n| n.kind() == NodeType::Image)
            else {
                continue;
            };
            let Some(asset) = n.image() else {
                continue;
            };
            let status = assets.image_status(asset);
            reports.extend(assets.check_image(*id, asset));
            if n.sent
                .get_or_insert_default()
                .image
                .update(status)
                .is_some()
            {
                statuses.push((*id, status));
            }
        }
        drop(assets);
        for (node, status) in statuses {
            self.push(HostEvent::ImageStatusChanged { node, status });
        }
        for e in reports {
            match e {
                AssetEvent::AssetFailed { node, message } => {
                    self.push(HostEvent::AssetFailed { node, message });
                }
            }
        }
    }
}
