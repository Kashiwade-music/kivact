//! Role: Turn relations into the ones the published tree can carry.

use crate::model::Model;
use crate::model::semantics::semantic_role;
use kivact_types as types;

impl Model {
    /// Pass `visit` the nodes a relation to `target` depends on, in tree
    /// order, each with whether the relation stands for it: `target` alone
    /// when it is exposed, else `target` and the nodes inside it down to the
    /// first exposed ones.
    pub(super) fn visit_relation_target(
        &self,
        target: types::NodeId,
        mut visit: impl FnMut(types::NodeId, bool),
    ) {
        let mut pending = vec![target];
        while let Some(id) = pending.pop() {
            let Some(node) = self.node(id) else {
                visit(id, false);
                continue;
            };
            let exposed = semantic_role(node, self.slots.editors[node.index.0].is_some()).is_some();
            visit(id, exposed);
            if !exposed {
                pending.extend(self.semantic_children(id).into_iter().rev());
            }
        }
    }

    /// The published nodes a relation to `target` stands for.
    fn relation_targets(&self, target: types::SemanticsId) -> Vec<types::SemanticsId> {
        let Some(owner) = self.semantic_owner(target).filter(|id| self.attached(*id)) else {
            return Vec::new();
        };
        let mut targets = Vec::new();
        self.visit_relation_target(owner, |id, exposed| {
            if exposed {
                // An exposed owner keeps the identity the relation named,
                // which may be a scene region of it.
                targets.push(if id == owner {
                    target
                } else {
                    types::SemanticsId(id.0)
                });
            }
        });
        targets
    }

    /// Validate relationships after resolving node and region platform identities.
    pub(super) fn validate_relations(
        &self,
        source: types::FocusTarget,
        props: &mut kivact_types::Semantics<kivact_types::SemanticsId>,
    ) {
        // A relation names nodes the platform tree has: one that is gone or
        // not attached is left out. A hidden target stays, as
        // `aria-describedby` allows.
        for ids in [
            &mut props.described_by,
            &mut props.controls,
            &mut props.labelled_by,
        ] {
            if !ids.is_empty() {
                *ids = ids
                    .iter()
                    .flat_map(|target| self.relation_targets(*target))
                    .collect();
            }
        }
        // The active descendant is shown, has a role and lies inside the
        // node or inside a node it controls (the ARIA combobox pattern: a
        // text field whose list is a sibling). The controls were resolved
        // just above, so a target of a dropped relation does not count.
        props.active_descendant = props.active_descendant.filter(|native| {
            let Some(target) = self.semantic_identity(*native) else {
                return false;
            };
            let Some(node) = self.node(target.node) else {
                return false;
            };
            if !self.tree().shown(target.node) || node.role().is_none() {
                return false;
            }
            if let Some(region) = target.region
                && (node.disabled()
                    || node
                        .region(region)
                        .is_none_or(|r| r.semantics.hidden || r.semantics.disabled))
            {
                return false;
            }
            let inside = |ancestor: types::FocusTarget| match ancestor.region {
                Some(_) => target == ancestor,
                None => self.tree().is_in_subtree(target.node, ancestor.node),
            };
            inside(source)
                || props
                    .controls
                    .iter()
                    .filter_map(|c| self.semantic_identity(*c))
                    .any(inside)
        });
    }
}
