use super::*;

impl<B: WorkspaceBackend> WorkspaceRuntime<B> {
    pub(in crate::app) fn toggle_tabbed(
        &mut self,
        outputs: macos::DisplayOutputs,
        cancelled: &AtomicBool,
    ) -> Result<CycleStatus, String> {
        let (focused, workspace) = self.focused_active_workspace(&outputs, cancelled, true)?;
        self.workspaces
            .deck(workspace)
            .require_split("toggling tabs in")?;
        if !self
            .workspaces
            .engine_mut(workspace)
            .toggle_tabbed(&focused)
        {
            return Err("Tabs need two or more windows in a split with no nested splits".into());
        }
        self.finish_tab_edit(&focused, workspace, &outputs, cancelled)
    }

    pub(in crate::app) fn join_tab(
        &mut self,
        direction: Direction,
        outputs: macos::DisplayOutputs,
        cancelled: &AtomicBool,
    ) -> Result<CycleStatus, String> {
        let (focused, workspace) = self.focused_active_workspace(&outputs, cancelled, true)?;
        self.workspaces
            .deck(workspace)
            .require_split("joining tabs in")?;
        // Spatial navigation prefers a neighbor in this workspace before crossing a display.
        let Some((_, target)) = self
            .spatial_target(&focused, direction, &outputs)
            .filter(|(owner, _)| *owner == workspace)
        else {
            let mut status = self.status(0, &outputs);
            status.tab_announcement =
                Some(format!("No neighboring tile {direction} on this workspace"));
            return Ok(status);
        };
        let engine = self.workspaces.engine_mut(workspace);
        let previous = engine.clone();
        if !engine.join_tab(&focused, &target) {
            return Err("Cannot join these windows into a tab group".into());
        }
        engine.remember_insertion_focus(&focused);
        let (mut status, applied) =
            self.persist_layout_edit(workspace, previous, &outputs, cancelled)?;
        if applied {
            status.tab_announcement = self.group_announcement(&focused, workspace);
        }
        Ok(status)
    }

    fn finish_tab_edit(
        &mut self,
        focused: &crate::PhysicalWindowId,
        workspace: WorkspaceId,
        outputs: &macos::DisplayOutputs,
        cancelled: &AtomicBool,
    ) -> Result<CycleStatus, String> {
        let mut status = self.relayout_persist(workspace, outputs, cancelled)?;
        if status.failed == 0 {
            status.tab_announcement = Some(
                self.group_announcement(focused, workspace)
                    .unwrap_or_else(|| "Split restored".into()),
            );
        }
        Ok(status)
    }

    fn group_announcement(
        &self,
        focused: &crate::PhysicalWindowId,
        workspace: WorkspaceId,
    ) -> Option<String> {
        let members = self.workspaces.engine(workspace).tab_windows(focused);
        let active = members.iter().position(|window| window == focused)?;
        Some(format!(
            "Windows grouped. Tab {} of {}",
            active + 1,
            members.len()
        ))
    }

    pub(in crate::app) fn cycle_tab(
        &mut self,
        outputs: macos::DisplayOutputs,
        cancelled: &AtomicBool,
        backward: bool,
    ) -> Result<CycleStatus, String> {
        let (focused, workspace) = self.focused_active_workspace(&outputs, cancelled, true)?;
        self.workspaces
            .deck(workspace)
            .require_split("switching tabs in")?;
        let tabs = self.workspaces.engine(workspace).tab_windows(&focused);
        let index = tabs
            .iter()
            .position(|window| window == &focused)
            .ok_or("Focused window is outside a tabbed container")?;
        if tabs.len() > 1 {
            let next = if backward {
                index + tabs.len() - 1
            } else {
                index + 1
            };
            self.focus_tile(
                Some(focused),
                &tabs[next % tabs.len()],
                &outputs,
                CommandOrigin::Explicit,
            )?;
        }
        Ok(self.status(0, &outputs))
    }
}
