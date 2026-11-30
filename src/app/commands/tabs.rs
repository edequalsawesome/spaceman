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
        let mut status = self.relayout_persist(workspace, &outputs, cancelled)?;
        if status.failed == 0 {
            let members = self.workspaces.engine(workspace).tab_windows(&focused);
            status.tab_announcement = Some(
                members
                    .iter()
                    .position(|window| window == &focused)
                    .map_or_else(
                        || "Split restored".to_owned(),
                        |active| {
                            format!("Windows grouped. Tab {} of {}", active + 1, members.len())
                        },
                    ),
            );
        }
        Ok(status)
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
