use super::Engine;
use crate::{PhysicalWindowId, Slot, layout_tree::LayoutTree};

impl Engine {
    pub(crate) fn join_tab(
        &mut self,
        source: &PhysicalWindowId,
        target: &PhysicalWindowId,
    ) -> bool {
        let (Some(source), Some(target)) =
            (self.slot_for_window(source), self.slot_for_window(target))
        else {
            return false;
        };
        if !self.layout.join_tab(source, target) {
            return false;
        }
        self.commit_layout();
        true
    }

    pub(crate) fn flatten_layout(&mut self) -> bool {
        let flat = LayoutTree::flat(self.layout.root_axis(), self.layout.slots());
        self.reset_layout(flat)
    }

    pub(crate) fn dwindle_layout(&mut self, canvas: crate::Rect) -> bool {
        // Preserve a manual split direction until there are tiles to rearrange.
        if self.model.workspace.slots.len() < 2 {
            return false;
        }
        self.reset_layout(self.layout.dwindle(canvas))
    }

    fn reset_layout(&mut self, tree: LayoutTree) -> bool {
        if tree == self.layout {
            let Some(fit) = self.fit.as_mut().filter(|fit| fit.tree.is_some()) else {
                return false;
            };
            // A resize in an automatic grouping changes only the displayed fit.
            let reset = tree.fitted(fit.output, &fit.minimums);
            if reset == fit.tree {
                return false;
            }
            fit.tree = reset;
            self.invalidate();
            return true;
        }
        self.commit_layout_tree(tree);
        true
    }

    pub(crate) fn toggle_tabbed(&mut self, window: &PhysicalWindowId) -> bool {
        let Some(slot) = self.slot_for_window(window) else {
            return false;
        };
        if let Some(shown) = self.fit.as_ref().and_then(|fit| fit.tree.as_ref())
            && shown.sibling_windows(slot, false) != self.layout.sibling_windows(slot, false)
        {
            return false;
        }
        if self.layout.tab_members(slot).is_empty()
            && self
                .layout
                .sibling_windows(slot, false)
                .into_iter()
                .filter(|id| self.model.slot(*id).and_then(Slot::bound_window).is_some())
                .take(2)
                .count()
                < 2
        {
            return false;
        }
        if !self.layout.toggle_tabbed(slot) {
            return false;
        }
        self.commit_layout();
        true
    }
}
