use super::{
    StorybookTaskStateChangeInput, StorybookWindow, ViewerTarget, ViewerTaskControlTarget,
    ViewerTaskState, source_task_state,
};

impl StorybookWindow {
    pub(super) fn apply_task_state_command(
        &mut self,
        target: &ViewerTarget,
        task_target: Option<&ViewerTaskControlTarget>,
        state: ViewerTaskState,
    ) -> bool {
        let Some(scene) = self.scene.as_ref() else {
            return false;
        };
        let document_id = scene.document_id.clone();
        let state_id = task_target.map_or_else(
            || target.artifact_id.0.clone(),
            |target| target.state_id.clone(),
        );
        let previous_state = self
            .task_state_overrides
            .get(&state_id)
            .copied()
            .or_else(|| source_task_state(&target.source.raw.text));
        let change = StorybookTaskStateChangeInput {
            document_id: document_id.as_str(),
            target,
            previous_state,
            next_state: state,
        };
        self.task_state_overrides.insert(state_id, state);
        self.settings_state.record_task_change(change);
        self.invalidate_lazy_scene(false);
        true
    }
}
