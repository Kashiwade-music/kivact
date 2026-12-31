//! Role: Expand dirt using current identity, child-order, clipping and relation metadata.
//!
//! The O(N) enumeration stores IDs/hashes only. Payload construction remains
//! proportional to the expanded dirt; no accepted payload is retained here.
use super::node::{drawable, structural};
use crate::a11y::state::{Clipping, Dirt, Metadata, Payloads};
use crate::model::Model;
use crate::semantic_role;
use kivact_types as types;
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};

/// What a build changes in the accepted identity metadata, on acceptance.
pub(in crate::a11y) enum MetadataUpdate {
    /// Nothing (a payload build that clipped no row in or out).
    Keep,
    /// Only the clipping of some lists (a payload build).
    Clipping(Clipping),
    /// All of it (a metadata, complete or empty-tree build).
    Replace(Metadata),
}

/// A semantics tree built for publication and what it changes in the
/// accepted identity metadata.
pub(in crate::a11y) struct Built {
    pub(in crate::a11y) tree: arvane_protocol::SemanticsTree,
    pub(in crate::a11y) metadata: MetadataUpdate,
}

/// The identity metadata one build enumerated, with the semantic order it
/// walked.
struct Enumerated<'a> {
    metadata: &'a Metadata,
    order: &'a [types::NodeId],
}

impl Model {
    /// Independent full reference; callers isolate mutable identities and caches.
    #[cfg(all(debug_assertions, feature = "testing"))]
    pub(crate) fn build_semantics(
        &mut self,
        engine: &mut arvane_text::TextEngine,
    ) -> arvane_protocol::SemanticsTree {
        self.build_semantics_for(engine, &Dirt::Full).tree
    }

    /// Build the payloads `dirt` asks for, with what the build changes in the
    /// accepted identity metadata.
    pub(in crate::a11y) fn build_semantics_for(
        &mut self,
        engine: &mut arvane_text::TextEngine,
        dirt: &Dirt,
    ) -> Built {
        let full = *dirt == Dirt::Full;
        let Some(root) = self.tree().root() else {
            return self.build_empty_semantics();
        };
        let empty = BTreeSet::new();
        let (own, subtrees, removed) = match dirt {
            Dirt::Clean => return self.build_payloads(root, &Payloads::default(), engine),
            Dirt::Payload(payloads) => return self.build_payloads(root, payloads, engine),
            Dirt::Metadata {
                nodes,
                subtrees,
                removed,
            } => (nodes, subtrees, removed),
            Dirt::Full => (&empty, &empty, &empty),
        };
        let subtree_roots = subtrees;
        let (metadata, order) = self.build_identity_metadata();
        self.a11y.enumerated += order.len() as u64;
        let mut dirty = own.clone();
        dirty.extend(removed.iter().copied());
        dirty.extend(
            metadata
                .clipping
                .rows()
                .symmetric_difference(self.a11y.metadata.clipping.rows())
                .copied(),
        );
        for &id in &order {
            if metadata.children.get(&id) != self.a11y.metadata.children.get(&id) {
                dirty.insert(id);
            }
            if metadata.parents.get(&id) != self.a11y.metadata.parents.get(&id) {
                dirty.insert(id);
                if let Some(Some(p)) = metadata.parents.get(&id) {
                    dirty.insert(*p);
                }
            }
        }
        let enumerated = Enumerated {
            metadata: &metadata,
            order: &order,
        };
        let tree = self.build_semantics_tail(root, full, enumerated, subtree_roots, dirty, engine);
        Built {
            tree,
            metadata: MetadataUpdate::Replace(metadata),
        }
    }

    /// Expand `dirty` and build the payloads; `subtree_roots` are rebuilt with
    /// everything under them, and a changed modal dirties all descendants.
    fn build_semantics_tail(
        &mut self,
        root: types::NodeId,
        full: bool,
        enumerated: Enumerated<'_>,
        subtree_roots: &BTreeSet<types::NodeId>,
        mut dirty: BTreeSet<types::NodeId>,
        engine: &mut arvane_text::TextEngine,
    ) -> arvane_protocol::SemanticsTree {
        let Enumerated { metadata, order } = enumerated;
        let modal_changed = metadata.modal != self.a11y.metadata.modal;
        // What a node inherits from its tree ancestors reaches the nodes below
        // it through the node tree's children, so a fragment (not published)
        // passes it on to its own children. Parents are visited before their
        // children.
        let mut inherited = BTreeSet::new();
        let mut stack = vec![(root, false)];
        while let Some((id, from_above)) = stack.pop() {
            let inherits = modal_changed || from_above || subtree_roots.contains(&id);
            if inherits {
                inherited.insert(id);
                dirty.insert(id);
            }
            stack.extend(
                self.tree()
                    .logical_children(id)
                    .into_iter()
                    .map(|child| (child, inherits)),
            );
        }
        self.expand_overlay_dirt(order, &inherited, &mut dirty);
        self.expand_relation_dirt(metadata, &mut dirty);
        self.invalidate_boxless_ancestors(&mut dirty);
        let nodes = self.build_dirty_nodes(root, full, &dirty, metadata, engine);
        self.a11y.constructed += nodes.len() as u64;
        let focus = self.semantics_focus(metadata.clipping.rows());
        arvane_protocol::SemanticsTree {
            root: kivact_types::SemanticsId(root.0),
            focus,
            nodes,
        }
    }
    fn build_empty_semantics(&mut self) -> Built {
        let id = match self.a11y.ids.empty_root {
            Some(root) if !self.tree.contains(types::NodeId(root.0)) => root.0,
            _ => self.next_semantics_identity(),
        };
        self.a11y.ids.empty_root = Some(types::SemanticsId(id));
        let node = structural(
            types::NodeId(id),
            Vec::new(),
            Some(kivact_types::Rect {
                x: 0.0,
                y: 0.0,
                width: self.viewport.width,
                height: self.viewport.height,
            }),
            kivact_types::Point::default(),
            kivact_types::Affine::IDENTITY,
            false,
        );
        self.a11y.constructed += 1;
        Built {
            tree: arvane_protocol::SemanticsTree {
                root: kivact_types::SemanticsId(id),
                focus: None,
                nodes: vec![node],
            },
            metadata: MetadataUpdate::Replace(Metadata {
                live: BTreeSet::from([id]),
                ..Default::default()
            }),
        }
    }
    /// Enumerate the identity and order metadata of the whole tree (a PERF-1
    /// exception). A structural change is checked by this
    /// complete comparison because no writer's notice is trusted to keep the
    /// hierarchy right; payload-only dirt never runs it.
    fn build_identity_metadata(&mut self) -> (Metadata, Vec<types::NodeId>) {
        let order = self.semantic_order();
        self.prepare_region_ids(&order);
        let clipping = self.clipping_of(&order);
        let mut metadata = Metadata {
            clipping,
            modal: self.modal(),
            ..Default::default()
        };
        for &id in &order {
            let Some(n) = self.node(id) else { continue };
            metadata.parents.insert(id, self.semantic_parent(id));
            let mut children = DefaultHasher::new();
            let mut count = 0usize;
            for child in self.semantic_children(id) {
                child.hash(&mut children);
                count += 1;
            }
            count.hash(&mut children);
            metadata.children.insert(id, children.finish());
            metadata.live.insert(id.0);
            let props = n.semantics();
            let region_props = n
                .scenes()
                .iter()
                .flatten()
                .flat_map(|s| s.regions.iter())
                .map(|r| &r.semantics);
            for props in props.into_iter().chain(region_props) {
                for target in props
                    .described_by
                    .iter()
                    .chain(&props.controls)
                    .chain(&props.labelled_by)
                    .chain(props.active_descendant.iter())
                {
                    self.visit_relation_target(target.node, |target, _| {
                        metadata.reverse.entry(target).or_default().insert(id);
                    });
                }
            }
            if semantic_role(n, self.slots.editors[n.index.0].is_some()).is_some() {
                for r in n
                    .scenes()
                    .iter()
                    .flatten()
                    .flat_map(|s| s.regions.iter())
                    .filter(|r| drawable(r.rect))
                {
                    metadata.regions.insert((id, r.id));
                    if let Some(native) = self.a11y.region_ids.get(&(id, r.id)) {
                        metadata.live.insert(*native);
                    }
                }
                if let Some(text) = props.and_then(|p| p.text.as_ref()) {
                    metadata
                        .authored
                        .extend(text.runs.iter().map(|r| (id, r.id.0)));
                }
            }
        }
        (metadata, order)
    }
    fn expand_overlay_dirt(
        &self,
        order: &[types::NodeId],
        inherited: &BTreeSet<types::NodeId>,
        dirty: &mut BTreeSet<types::NodeId>,
    ) {
        // Existing overlay placement authority also follows anchors outside a subtree.
        // Follow those existing anchor/ancestor dependencies to a fixed point,
        // including overlays anchored in other overlays; do not retain a placement graph.
        loop {
            let mut expanded = false;
            for &overlay in &self.tree.overlays {
                if let Some(anchor) = self
                    .node(overlay)
                    .and_then(|n| n.overlay())
                    .and_then(|o| o.anchor())
                    && self
                        .tree()
                        .chain(Some(anchor))
                        .iter()
                        .any(|a| inherited.contains(a) || dirty.contains(a))
                {
                    for &id in order {
                        if self.tree().is_in_subtree(id, overlay) && dirty.insert(id) {
                            expanded = true;
                        }
                    }
                }
            }
            if !expanded {
                break;
            }
        }
    }
    pub(super) fn expand_relation_dirt(
        &self,
        metadata: &Metadata,
        dirty: &mut BTreeSet<types::NodeId>,
    ) {
        // Both old and current reverse edges matter for removal and relation replacement.
        let mut queue: Vec<_> = dirty.iter().copied().collect();
        while let Some(target) = queue.pop() {
            for source in self
                .a11y
                .metadata
                .reverse
                .get(&target)
                .into_iter()
                .flatten()
                .chain(metadata.reverse.get(&target).into_iter().flatten())
            {
                if dirty.insert(*source) {
                    queue.push(*source);
                }
            }
        }
    }
    fn build_dirty_nodes(
        &mut self,
        root: types::NodeId,
        full: bool,
        dirty: &BTreeSet<types::NodeId>,
        metadata: &Metadata,
        engine: &mut arvane_text::TextEngine,
    ) -> Vec<arvane_protocol::SemanticsNode> {
        let mut nodes = Vec::new();
        let mut active = BTreeSet::new();
        let mut stack = vec![(root, types::Point::default())];
        while let Some((id, offset)) = stack.pop() {
            if full || dirty.contains(&id) {
                self.build_node(
                    id,
                    offset,
                    metadata.clipping.rows(),
                    &mut nodes,
                    &mut active,
                    engine,
                );
            }
            if self.node(id).is_some() {
                let s = self.tree().scroll_of(id);
                let below = types::Point {
                    x: offset.x + s.x,
                    y: offset.y + s.y,
                };
                stack.extend(
                    self.semantic_children(id)
                        .into_iter()
                        .rev()
                        .map(|child| (child, below)),
                );
            }
        }
        nodes
    }
}
