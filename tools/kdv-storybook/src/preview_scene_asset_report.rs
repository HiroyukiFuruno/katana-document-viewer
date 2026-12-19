use super::PreviewBuilder;
use katana_document_viewer::{
    Artifact, ArtifactId, PreviewAssetLoadReport, PreviewOutput, ViewerNodePlan,
};

pub(super) fn scene_asset_report(
    output: &PreviewOutput,
    plan: &ViewerNodePlan,
) -> PreviewAssetLoadReport {
    let mut report = PreviewAssetLoadReport::default();
    for request in plan
        .asset_requests
        .iter()
        .filter(|request| PreviewBuilder::loads_in_storybook_scope(request))
    {
        let Some(artifact) = artifact_for_request(output, &request.artifact_id) else {
            continue;
        };
        if artifact_failed(artifact) {
            report.failed_artifact_count += 1;
        } else {
            report.loaded_artifact_count += 1;
        }
    }
    report
}

fn artifact_for_request<'a>(
    output: &'a PreviewOutput,
    artifact_id: &ArtifactId,
) -> Option<&'a Artifact> {
    output
        .input
        .artifacts
        .iter()
        .find(|artifact| artifact.manifest.id == *artifact_id)
}

fn artifact_failed(artifact: &Artifact) -> bool {
    !artifact.manifest.diagnostics.entries.is_empty()
}
