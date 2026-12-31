//! Role: Applies client writes and records changed derived consumers.
//!
//! The writes kivact makes during a turn: each one is applied to the
//! node tree at once, recording layout invalidations for Model::sync, or
//! carried out when it is the
//! model's (focus, scroll, layout observation); a commit then checks the
//! focus once and records a private boundary. The writes only a host can carry out
//! (platform effects, frames, the window) are the caller's
//! (`host::write`).
//!
//! Invariants:
//! - Writes are trusted; local invariants use debug assertions.
//!   Writes naming unknown nodes do nothing.
//! - The hover is checked at the commit too: a hit that got hidden or
//!   left the shown modal's scope is hovered no more.
//! - The focus is checked once, at the commit, never on a half-written
//!   tree: a focused node that stopped being a tab stop (disabled, hidden
//!   by itself or an ancestor) gives the focus to the next tab stop, then
//!   a focus outside a shown modal moves into it. The one exception is
//!   the removal of the focused node, which moves the focus at once (to
//!   the next tab stop outside the removed subtree).
//! - A prop that moves boxes asks for a layout pass: layout props and
//!   `Hidden` (computed again), measured content (measured again), an
//!   overlay's `Overlay` and a new transform or z-index (placed again,
//!   reported and redrawn: `moved`).
//! - A private commit boundary follows every event its writes produced;
//!   the host delivers it only after layout and without model borrows.

use std::sync::Arc;

use crate::contract::{
    DrawableMode, HostEvent, InputFlag, NodeKind, NodeProperties, NodeType, SceneLayer,
};
use crate::mutation::Mutation;
use crate::tree::node::{LeavingRole, NodePresence, Notify};
use kivact_types::{DrawList, ElementTransform, NodeId, Point, RequestId};

use crate::model::Model;
use crate::model::changes::Dirty;
use crate::model::text::text_reach_of;
use crate::tree::node::{HostNode, layer_index};

/// How `node` takes part in its flat parent's children: `None` as a box
/// of its own, `Some(hidden)` as a Contents node whose children, unless
/// it is hidden, take its place.
fn flat_role(node: &HostNode) -> Option<bool> {
    node.is_transparent().then(|| node.hidden())
}

impl Model {
    /// Prepare this window's writes for one shared revision: check the
    /// focus once; the caller commits the revision and syncs every window.
    pub(crate) fn prepare_commit(&mut self) {
        self.tree.pack_child_orders();
        self.start_entrances();
        self.revalidate_focus();
        self.confine_focus();
        self.revalidate_hover();
        self.reveal_moved_focus();
        self.reconcile_drawables();
    }

    /// Move an attached node before a sibling (append if `None`).
    pub(crate) fn move_before(&mut self, id: NodeId, before: Option<NodeId>) {
        self.a11y.request_publication(std::iter::empty());
        self.changes.restack = true;
        if let Some(parent) = self.tree.detach(id) {
            self.stale_children_of(parent);
            self.changes.mark(parent, Dirty::LAYOUT_CHAIN);
            self.changes.outdate_viewport();
            self.changes
                .layout
                .insert(crate::model::changes::LayoutReasons::STYLE);
            self.insert(parent, id, before, false);
        }
        self.stale_fact(id);
    }

    /// Set the scene of one draw layer of `id`.
    pub(crate) fn set_scene(&mut self, id: NodeId, layer: SceneLayer, scene: Arc<DrawList>) {
        self.stale_fact(id);
        let focus = self.focused().filter(|focus| focus.node == id);
        let old_targets = if focus.is_some() {
            self.node_targets(id)
        } else {
            Vec::new()
        };
        let old = self
            .tree
            .get(id)
            .and_then(|n| n.scenes()[layer_index(layer)].as_deref());
        // Of a drawing, the accessibility tree holds only the regions.
        let regions = old.map_or(&[][..], |old| &old.regions) != scene.regions;
        let before = old.map(crate::lower::scene::scene_layers);
        // A new layer or item in the scene changes the node's layer facts;
        // a node the list does not draw may show now: the list is built again.
        // Otherwise the write forgets the node's ink (WRITTEN) and it is
        // drawn again in place.
        if before != Some(crate::lower::scene::scene_layers(&scene)) || !self.paint.lists_own(id) {
            self.changes.restack = true;
        }
        if let Some(n) = self.tree.get_mut(id) {
            n.scenes[layer_index(layer)] = Some(scene);
            self.changes.mark(id, Dirty::WRITTEN);
            if regions {
                self.a11y.node(id);
            }
        }
        // A canvas drawable's placement is read from its host's scenes, so
        // its accessibility subtree follows them.
        let roots: Vec<NodeId> = self.tree.get(id).map_or_else(Vec::new, |n| {
            self.tree
                .children_ids(n)
                .filter(|child| {
                    self.tree
                        .get(*child)
                        .and_then(|c| c.properties.drawable)
                        .is_some_and(|role| role.mode == DrawableMode::Canvas)
                })
                .collect()
        });
        for root in roots {
            self.a11y.moved(root);
        }
        if let Some(focus) = focus.filter(|f| !self.is_focus_target(*f)) {
            let start = old_targets.iter().position(|t| *t == focus).unwrap_or(0);
            let next = old_targets[start..]
                .iter()
                .chain(old_targets[..start].iter())
                .copied()
                .find(|t| self.is_focus_target(*t) && self.in_scope(t.node))
                .or_else(|| {
                    self.next_target_after(focus, |t| {
                        self.is_focus_target(t) && self.in_scope(t.node)
                    })
                });
            self.move_focus_to(next);
        }
    }

    /// Focus `id` on kivact's request and report the result.
    pub(crate) fn focus_request(
        &mut self,
        id: kivact_types::FocusTarget,
        request: RequestId,
        visible: bool,
    ) {
        let result = self.request_focus(id, visible);
        self.push(HostEvent::FocusResult {
            request,
            result: result.map_err(String::from),
        });
    }

    /// Scroll the container `id` to `offset`.
    pub(crate) fn scroll_to(&mut self, id: NodeId, offset: Point) {
        if !self.tree.contains(id) {
            return;
        }
        let moved = self.tree.set_scroll_of(id, offset);
        if moved {
            // Like a wheel or a scroll by a delta, a new offset moves the
            // content (the paint list redraws positions on `moved`).
            self.changes.moved_node(id);
            self.changes.mark(id, Dirty::SCROLLED);
            self.a11y_scrolled(id);
        }
        self.changes
            .layout
            .insert(crate::model::changes::LayoutReasons::PASS);
    }

    /// Report `LayoutChanged` for `id` while `on`; `false` when it
    /// already did.
    pub(crate) fn observe_layout(&mut self, id: NodeId, on: bool) -> bool {
        let changed = self.tree.set_observed(id, on);
        if changed && on {
            self.changes.mark(id, Dirty::REPORT);
        }
        if changed {
            self.changes
                .layout
                .insert(crate::model::changes::LayoutReasons::PASS);
        }
        changed
    }

    /// Create a detached node with its static props.
    pub(crate) fn create(&mut self, id: NodeId, kind: NodeKind) {
        self.a11y.request_publication(std::iter::empty());
        self.create_slot(id, kind);
        self.arrive(id);
        let edit = self
            .node(id)
            .and_then(|n| n.input_data())
            .map(|data| kivact_editing::EditState::new(data.value.as_deref().unwrap_or("")));
        if edit.is_some() {
            let previous = self.set_edit(id, edit);
            debug_assert!(previous.is_none());
        }
        self.changes
            .mark(id, Dirty::LAYOUT_STYLE.union(Dirty::WRITTEN));
        self.changes
            .layout
            .insert(crate::model::changes::LayoutReasons::STYLE);
        self.changes
            .layout
            .insert(crate::model::changes::LayoutReasons::PASS);
    }

    /// Store one typed property of `id` when it differs and record what it
    /// outdates. `field` finds the property (`None`: the node's kind has
    /// none).
    pub(crate) fn set_prop<T: PartialEq>(
        &mut self,
        id: NodeId,
        value: Option<T>,
        field: impl Fn(&mut NodeProperties) -> Option<&mut Option<T>>,
        mutation: Mutation,
    ) -> bool {
        self.store_prop(
            id,
            value,
            |p, value| field(p).map(|old| *old != *value),
            |p, value| {
                if let Some(old) = field(p) {
                    *old = value;
                }
            },
            mutation,
        )
    }

    /// Store the input flag `flag` of `id` as `value` when it differs and
    /// record what it outdates (as `set_prop`).
    pub(crate) fn set_input_flag(
        &mut self,
        id: NodeId,
        flag: InputFlag,
        value: bool,
        mutation: Mutation,
    ) -> bool {
        self.store_prop(
            id,
            value,
            |p, value| Some(p.input.flags.get(flag) != Some(*value)),
            |p, value| p.input.flags.set(flag, Some(value)),
            mutation,
        )
    }

    /// Store one property of `id` when `differs` says the value differs
    /// (`None`: the node's kind has no such property) and record what it
    /// outdates; `store` writes the value, once.
    fn store_prop<V>(
        &mut self,
        id: NodeId,
        value: V,
        differs: impl Fn(&mut NodeProperties, &V) -> Option<bool>,
        store: impl FnOnce(&mut NodeProperties, V),
        mut mutation: Mutation,
    ) -> bool {
        let animate_text = mutation.has(Mutation::TEXT) && self.tree.attached(id);
        let Some(node) = self.tree.get_mut(id) else {
            return false;
        };
        let role = mutation.has(Mutation::STYLE).then(|| flat_role(node));
        let visibility = mutation
            .has(Mutation::STYLE)
            .then(|| (node.hidden(), node.visibility_hidden()));
        if differs(&mut node.properties, &value) != Some(true) {
            return false;
        }
        if mutation.has(Mutation::READ_ONLY) {
            // Commit preedit while the previous read-only policy still applies.
            self.edit_input(id, |e| {
                e.unmark();
            });
            let node = self
                .tree
                .get_mut(id)
                .expect("invariant: input edit keeps node");
            store(&mut node.properties, value);
        } else if mutation.has(Mutation::PAINT) || mutation.has(Mutation::STATES) {
            let old_place = node
                .paint()
                .map_or((ElementTransform::NONE, 0), |p| (p.transform, p.z_index));
            let old_states = node.states().is_some_and(crate::tree::states_place);
            // A node with state styles is drawn with the deltas of its
            // states: what its list steps are made of is read from the paint
            // they give (the others from the base paint, `Model::derive`).
            let styled = mutation.has(Mutation::STATES) || node.states().is_some();
            let before = styled.then(|| self.paint_stacking(id));
            self.prepare_state_motion(id);
            let node = self
                .tree
                .get_mut(id)
                .expect("invariant: state preparation keeps node");
            store(&mut node.properties, value);
            let moved = if mutation.has(Mutation::PAINT) {
                old_place
                    != node
                        .paint()
                        .map_or((ElementTransform::NONE, 0), |p| (p.transform, p.z_index))
            } else {
                old_states || node.states().is_some_and(crate::tree::states_place)
            };
            if moved {
                mutation.insert(Mutation::PLACED);
            }
            if before.is_some_and(|before| before != self.paint_stacking(id)) {
                mutation.insert(Mutation::RESTACK);
            }
        } else if animate_text {
            self.prepare_state_motion(id);
            let node = self
                .tree
                .get_mut(id)
                .expect("invariant: text transition preparation keeps node");
            store(&mut node.properties, value);
        } else {
            store(&mut node.properties, value);
        }
        if role.is_some_and(|was| self.tree.get(id).is_some_and(|n| flat_role(n) != was)) {
            self.reflattened(id);
        }
        if visibility.is_some_and(|was| {
            self.tree
                .get(id)
                .is_none_or(|n| (n.hidden(), n.visibility_hidden()) != was)
        }) {
            // The whole subtree is drawn (or not) with it.
            self.stale_subtree_facts(id);
        }
        self.changed(id, mutation);
        true
    }

    /// `id` started or stopped being a Contents node, or a Contents node
    /// was hidden or shown: the children its flat parent lays out and
    /// draws changed.
    fn reflattened(&mut self, id: NodeId) {
        self.tree.forget_flat_through(id);
        self.changes.restack = true;
        self.changes
            .layout
            .insert(crate::model::changes::LayoutReasons::STYLE);
        if let Some(parent) = self.tree.get(id).and_then(|n| self.tree.flat_parent(n)) {
            self.stale_fact(parent);
            self.changes.mark(parent, Dirty::LAYOUT_CHAIN);
            self.changes.regroup(parent);
            self.a11y.node(parent);
        }
        self.stale_fact(id);
    }

    /// [`Model::set_prop`] for a boxed property: the borrowed value is
    /// compared before its box is allocated.
    pub(crate) fn set_boxed_prop<T: PartialEq>(
        &mut self,
        id: NodeId,
        value: Option<T>,
        field: impl Fn(&mut NodeProperties) -> Option<&mut Option<Box<T>>>,
        mutation: Mutation,
    ) -> bool {
        let unchanged = self
            .tree
            .get_mut(id)
            .and_then(|node| field(&mut node.properties))
            .is_some_and(|old| old.as_deref() == value.as_ref());
        if unchanged {
            return false;
        }
        self.set_prop(id, value.map(Box::new), field, mutation)
    }

    /// [`Model::set_boxed_prop`] for a property stored shared: an equal recent
    /// value of the window is reused instead of allocating another.
    pub(crate) fn set_shared_prop<T: super::recent::SharedProp>(
        &mut self,
        id: NodeId,
        value: Option<T>,
        field: impl Fn(&mut NodeProperties) -> Option<&mut Option<std::rc::Rc<T>>>,
        mutation: Mutation,
    ) -> bool {
        let unchanged = self
            .tree
            .get_mut(id)
            .and_then(|node| field(&mut node.properties))
            .is_some_and(|old| old.as_deref() == value.as_ref());
        if unchanged {
            return false;
        }
        let value = value.map(|v| T::recent(&mut self.recent).share(v));
        self.set_prop(id, value, field, mutation)
    }

    /// Record the consumers affected by one typed property change.
    pub(super) fn changed(&mut self, id: NodeId, mutation: Mutation) {
        self.invalidate_semantics(id, mutation);
        self.changes.restack |= mutation.has(Mutation::RESTACK);
        let style = mutation.has(Mutation::STYLE);
        let measure = mutation.has(Mutation::MEASURE);
        let text = mutation.has(Mutation::TEXT);
        let placed = mutation.has(Mutation::PLACED);
        let Some(index) = self.tree.nodes.index_of(id) else {
            return;
        };
        let parent = self.tree.nodes.links(index).parent;
        let moving = self.motion_moves(id);
        let old_place = self.refresh_place(id, moving);
        let n = self.tree.nodes.at(index);
        // Where it lists among its siblings and whether it moves: only a
        // change of these (and of its paint's stacking facts, `derive`)
        // builds the list again.
        self.changes.restack |= n.place != old_place;
        let stacks = parent.filter(|_| n.place.has_z());
        if style {
            let place = n.place;
            let was = old_place.positioning;
            let fixed = place.positioning == crate::tree::node::Positioning::Fixed;
            let was_fixed = was == crate::tree::node::Positioning::Fixed;
            let parent = parent.map(|index| self.tree.nodes.id_at(index));
            self.changes
                .mark(id, Dirty::LAYOUT_STYLE.union(Dirty::REPORT));
            if fixed != was_fixed {
                // It became or stopped being a layer root: its facts and its box
                // parent's facts are derived again.
                self.paint.forget_fact(id);
                self.stale_fact(id);
                if let Some(box_parent) = self.tree.get(id).and_then(|n| self.tree.flat_parent(n)) {
                    self.stale_fact(box_parent);
                }
                self.changes
                    .layout
                    .insert(crate::model::changes::LayoutReasons::STYLE);
            }
            if let Some(parent) = parent {
                if fixed != was_fixed {
                    // It moves between its parent's layout and the window's.
                    self.changes.mark(parent, Dirty::LAYOUT_CHAIN);
                    self.changes.outdate_viewport();
                }
                if place.positioning != was {
                    // Its parent draws it differently (in flow, stuck, or as a
                    // layer of its own).
                    self.changes.regroup(parent);
                    self.a11y.node(parent);
                }
            }
            if place.positioning != crate::tree::node::Positioning::Sticky && self.tree.contains(id)
            {
                self.tree.set_shift_of(id, Point::default());
            }
            self.changes
                .layout
                .insert(crate::model::changes::LayoutReasons::PASS);
        }
        if measure {
            self.changes.mark(id, Dirty::MEASURE);
            self.changes
                .layout
                .insert(crate::model::changes::LayoutReasons::PASS);
        }
        if placed {
            // A new anchor or placement moves the overlay's subtree, a new
            // transform the node's (no layout computation: origins and
            // transforms are placed live), so the geometry reports run and
            // positions are redrawn.
            self.changes
                .layout
                .insert(crate::model::changes::LayoutReasons::PASS);
            self.changes.moved_node(id);
        }
        if text {
            self.invalidate_inherited_text(id);
        }
        if let Some(parent) = stacks {
            self.tree.stacks(self.tree.nodes.id_at(parent));
        }
        if self
            .node(id)
            .is_some_and(|n| n.states().is_some_and(crate::tree::states_place))
        {
            self.a11y.moved(id);
        }
        self.changes.mark(id, Dirty::WRITTEN);
    }

    /// What a write can change in the accessibility tree. A layout style
    /// (hidden, visibility, display, overflow), an inherited disabled state,
    /// read-only and every write not marked payload-only (role, name, actions,
    /// relations, editing, a drawable role ..) may change identities, parents,
    /// regions or clipping: the metadata is enumerated again. A payload-only
    /// write (a text, a paint, state styles, a text style, an image, a
    /// placeholder) changes the node's own payload; a paint may change its clip;
    /// a new transform or placement moves its subtree.
    fn invalidate_semantics(&mut self, id: NodeId, mutation: Mutation) {
        if mutation.has(Mutation::PAYLOAD_ONLY)
            && !(mutation.has(Mutation::STYLE)
                || mutation.has(Mutation::SUBTREE)
                || mutation.has(Mutation::READ_ONLY))
        {
            self.a11y.payload(id);
        } else {
            self.a11y.node(id);
        }
        if mutation.has(Mutation::STYLE) || mutation.has(Mutation::SUBTREE) {
            self.a11y.subtree(id);
        }
        if mutation.has(Mutation::PAINT) {
            self.a11y.reclip(id);
        }
        if mutation.has(Mutation::PLACED) {
            self.a11y.moved(id);
        }
    }

    fn invalidate_inherited_text(&mut self, id: NodeId) {
        // An inherited text style: every text below measures again, and
        // every image below draws again (a monochrome one is painted in
        // the text color).
        // The resolved style of every node below is dropped here, in
        // the write: a state-motion capture of this revision reads the
        // new one (`model::text`). A text that now paints farther out
        // (its size or shadows) may show where it was culled, so the
        // list is built again; a color alone does not.
        let mut stack = vec![id];
        while let Some(x) = stack.pop() {
            let Some(n) = self.tree.get(x) else { continue };
            stack.extend(self.tree.children_ids(n));
            let (slot, kind) = (n.index.0, n.kind());
            let drawn = kind == NodeType::Text || self.slots.editors[slot].is_some();
            let before = self.slots.measure.computed_text(slot);
            self.slots.measure.forget_computed_text(slot);
            if drawn {
                self.changes.mark(x, Dirty::MEASURE.union(Dirty::REDRAW));
                self.a11y.payload(x);
                let now = text_reach_of(&self.text_props(x));
                self.changes.restack |= before.is_none_or(|b| text_reach_of(&b) != now);
            } else if kind == NodeType::Image {
                self.changes.mark(x, Dirty::REDRAW);
                self.a11y.payload(x);
            }
        }
        self.changes
            .layout
            .insert(crate::model::changes::LayoutReasons::PASS);
    }

    /// What a structural change among the children of `id` (one inserted,
    /// detached or moved) outdates: the facts of the box that lays them out,
    /// `id` itself or its nearest ancestor that is not a Contents node (the
    /// root's when `id` is detached). The other children keep their facts: a
    /// child's facts come from its own subtree, never from its siblings.
    fn stale_children_of(&mut self, id: NodeId) {
        if let Some(at) = self.tree.box_of(id).or_else(|| self.tree.root()) {
            self.paint.stale_fact(at);
        }
    }

    /// Attach or reparent a node under `parent`, before `before` (append if
    /// `None`), invalidating both its old and new ancestry.
    pub(crate) fn insert(
        &mut self,
        parent: NodeId,
        id: NodeId,
        before: Option<NodeId>,
        inherit: bool,
    ) {
        // Read inheritance before detaching: transparent roots can have cached
        // text descendants even though the root itself has no layout box.
        let inherited = inherit.then(|| self.text_props(id));
        if let Some(previous) = self.tree.detach(id) {
            self.stale_children_of(previous);
            self.changes.mark(previous, Dirty::LAYOUT_CHAIN);
            self.a11y.subtree(previous);
        }
        self.stale_fact(id);
        self.a11y.request_publication(std::iter::empty());
        self.a11y.subtree(id);
        self.changes.restack = true;
        if self.tree.insert(parent, id, before).is_none() {
            return;
        }
        // Its ancestors changed: so did the text style it inherits.
        self.forget_text_below(id);
        self.changes.mark(parent, Dirty::LAYOUT_CHAIN);
        self.changes.outdate_viewport();
        self.changes
            .layout
            .insert(crate::model::changes::LayoutReasons::STYLE);
        if inherited.is_some_and(|old| old != self.text_props(id)) {
            let mut stack = vec![id];
            while let Some(child) = stack.pop() {
                let Some(node) = self.tree.get(child) else {
                    continue;
                };
                stack.extend(self.tree.children_ids(node));
                if (node.kind() == NodeType::Text || self.slots.editors[node.index.0].is_some())
                    || node.measure().is_some()
                {
                    self.changes.mark(child, Dirty::MEASURE);
                }
                self.changes.mark(child, Dirty::REDRAW);
                self.a11y.node(child);
            }
        }
        // The attached subtree (built while detached, an overlay, or moved)
        // derives its facts again, its ancestors as they change.
        self.stale_subtree_facts(id);
        self.changes.regroup(parent);
        self.a11y.node(parent);
        self.stale_children_of(parent);
        self.changes
            .layout
            .insert(crate::model::changes::LayoutReasons::PASS);
    }

    /// Remove `id` and its whole subtree: at once, or once the exits in it
    /// end (`model::presence`).
    pub(crate) fn remove(&mut self, id: NodeId, pop_layout: bool, notify: bool) {
        let notify = if notify {
            Notify::OnComplete
        } else {
            Notify::Silent
        };
        if !self.begin_exit(id, pop_layout, notify) {
            let subtree = self.tree.subtree(id);
            self.record_departures(&subtree);
            self.transition_presence(id, NodePresence::Leaving(LeavingRole::Root { notify }));
            self.remove_now(id);
        }
    }

    /// `id` is destroyed: it leaves the motion index.
    fn forget_sources(&mut self, id: NodeId) {
        self.reported_states.remove(&id);
        self.sources.file(id, None);
    }

    /// Remove and destroy `id` and its whole subtree now.
    pub(crate) fn remove_now(&mut self, id: NodeId) {
        self.a11y.request_publication(std::iter::empty());
        self.changes.restack = true;
        let focus_lost = self.focus_in_removal(id);
        let next = if focus_lost.is_some() {
            self.next_tab_stop_outside(id)
        } else {
            None
        };
        let parent = self.tree.get(id).and_then(|n| self.tree.parent_id(n));
        // Invalidate the contributing box while the removed subtree is still
        // attached; a transparent logical parent can disappear in this sync.
        if let Some(parent) = self
            .tree
            .get(id)
            .and_then(|node| self.tree.flat_parent(node))
        {
            self.stale_fact(parent);
            self.changes.mark(parent, Dirty::LAYOUT_CHAIN);
        }
        self.changes.outdate_viewport();
        self.changes
            .layout
            .insert(crate::model::changes::LayoutReasons::STYLE);
        let notify: Vec<_> = self
            .tree
            .subtree(id)
            .into_iter()
            .filter(|gone| {
                matches!(
                    self.tree.presence_of(*gone),
                    NodePresence::Leaving(LeavingRole::Root {
                        notify: Notify::OnComplete
                    })
                )
            })
            .collect();
        for gone in self.tree.subtree(id) {
            self.forget_presence(gone);
            self.presence.sizes.remove(&gone);
        }
        let gone = self.remove_slots(id);
        for gone in gone.iter().copied() {
            if notify.contains(&gone) {
                self.push(HostEvent::ExitComplete { node: gone });
            }
            self.a11y.request_publication(std::iter::once(gone));
            let previous = self.set_edit(gone, None);
            debug_assert!(previous.is_none());
            self.changes.forget(gone);
            self.paint.forget_fact(gone);
            self.forget_sources(gone);
        }
        let gone: std::collections::HashSet<NodeId> = gone.into_iter().collect();
        self.paint.forget_missing(|x| !gone.contains(&x));
        self.assets
            .borrow_mut()
            .prune_reports(|x| !gone.contains(&x));
        self.focus.forget_missing(&self.tree);
        self.clear_removed_hits();
        self.pointer.forget_missing(&self.tree);
        if let Some(p) = parent {
            self.changes.regroup(p);
            self.a11y.node(p);
        }
        if let Some(left) = focus_lost {
            // Move the focus to the next tab stop before reporting, out of
            // the groups it was in (read before the removal).
            self.move_focus_off_removed(&left, next);
        }
        self.changes
            .layout
            .insert(crate::model::changes::LayoutReasons::PASS);
    }
}
