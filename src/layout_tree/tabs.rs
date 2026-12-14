use super::{Child, LayoutTree, Node, insert_sibling};
use crate::{Axis, SlotId};

impl LayoutTree {
    pub(crate) fn has_tab_group(&self) -> bool {
        fn contains_tab_group(node: &Node) -> bool {
            match node {
                Node::Leaf(_) => false,
                Node::Split {
                    tabbed, children, ..
                } => *tabbed || children.iter().any(|child| contains_tab_group(&child.node)),
            }
        }
        contains_tab_group(&self.root)
    }

    /// Move one leaf into the target's group, or wrap the target in a new group.
    pub(crate) fn join_tab(&mut self, source: SlotId, target: SlotId) -> bool {
        if source == target || self.tab_members(target).contains(&source) {
            return false;
        }
        let Some((mut remaining, _)) = self.take_slot(source) else {
            return false;
        };
        if !join_at(&mut remaining, target, source, self.root_axis()) {
            return false;
        }
        self.root = remaining;
        true
    }

    /// Keep the split and its weights so toggling back restores its geometry.
    pub(crate) fn toggle_tabbed(&mut self, slot: SlotId) -> bool {
        toggle_parent(&mut self.root, slot)
    }

    pub(crate) fn tab_members(&self, slot: SlotId) -> Vec<SlotId> {
        self.sibling_windows(slot, true)
    }

    /// Individual windows directly sharing a tile's parent. A temporary fit
    /// may present a different group than the split that would be saved.
    pub(crate) fn sibling_windows(&self, slot: SlotId, tabbed_only: bool) -> Vec<SlotId> {
        let Some(Node::Split {
            tabbed, children, ..
        }) = parent_of_leaf(&self.root, slot)
        else {
            return Vec::new();
        };
        if tabbed_only && !*tabbed {
            return Vec::new();
        }
        children
            .iter()
            .map(|child| single_tile(&child.node))
            .collect::<Option<_>>()
            .unwrap_or_default()
    }
}

fn join_at(node: &mut Node, target: SlotId, source: SlotId, parent_axis: Axis) -> bool {
    match node {
        Node::Leaf(slot) if *slot == target => {
            *node = Node::Split {
                axis: parent_axis,
                tabbed: true,
                auto_axis: false,
                children: [target, source]
                    .map(|slot| Child {
                        weight: 1,
                        node: Node::Leaf(slot),
                    })
                    .into(),
            };
            true
        }
        Node::Leaf(_) => false,
        Node::Split { tabbed: true, .. } => insert_sibling(node, target, source),
        Node::Split { axis, children, .. } => children
            .iter_mut()
            .any(|child| join_at(&mut child.node, target, source, *axis)),
    }
}

// Dwindle keeps a manual split's direction after its other tiles leave.
// Such a split still occupies exactly one tile in its parent.
fn single_tile(node: &Node) -> Option<SlotId> {
    match node {
        Node::Leaf(id) => Some(*id),
        Node::Split { children, .. } if children.len() == 1 => single_tile(&children[0].node),
        Node::Split { .. } => None,
    }
}

fn parent_of_leaf(node: &Node, slot: SlotId) -> Option<&Node> {
    let Node::Split { children, .. } = node else {
        return None;
    };
    children
        .iter()
        .find_map(|child| match single_tile(&child.node) {
            Some(id) => (id == slot).then_some(node),
            None => parent_of_leaf(&child.node, slot),
        })
}

fn toggle_parent(node: &mut Node, slot: SlotId) -> bool {
    let Node::Split {
        tabbed, children, ..
    } = node
    else {
        return false;
    };
    if children
        .iter()
        .any(|child| single_tile(&child.node) == Some(slot))
    {
        if children.len() < 2
            || children
                .iter()
                .any(|child| single_tile(&child.node).is_none())
        {
            return false;
        }
        // Only consume the old insertion directions after validating the
        // entire group. Persisted tabs require direct leaves.
        for child in children {
            if let Some(id) = single_tile(&child.node) {
                child.node = Node::Leaf(id);
            }
        }
        *tabbed = !*tabbed;
        return true;
    }
    children
        .iter_mut()
        .any(|child| toggle_parent(&mut child.node, slot))
}
