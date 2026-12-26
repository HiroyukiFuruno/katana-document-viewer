use super::{
    Artifact, BTreeSet, CachedArtifactOutput, DEFAULT_LINE_HEIGHT, MAX_CACHED_OUTPUTS,
    MarkdownSource, PreviewBuilderCache, PreviewConfig, PreviewOutput, PreviewOutputFactory,
    ViewerStateEngine,
};

impl PreviewBuilderCache {
    pub(super) fn reconfigure(
        output: &PreviewOutput,
        source: &MarkdownSource,
        config: &PreviewConfig,
    ) -> PreviewOutput {
        let mut next = output.clone();
        next.surface = None;
        PreviewOutputFactory::apply_config(&mut next, config);
        next.content_height = Self::estimated_content_height(source, config);
        next.state =
            ViewerStateEngine::snapshot(&next.input, next.content_height, next.scroll_offset);
        next
    }

    pub(super) fn reconfigure_with_cached_artifacts(
        fallback: PreviewOutput,
        source: &MarkdownSource,
        config: &PreviewConfig,
        cached_outputs: Vec<&CachedArtifactOutput>,
    ) -> PreviewOutput {
        let mut next = fallback;
        for artifact in Self::merged_artifacts(cached_outputs) {
            if !next
                .input
                .artifacts
                .iter()
                .any(|existing| existing.manifest.id == artifact.manifest.id)
            {
                next.input.artifacts.push(artifact);
            }
        }
        Self::reconfigure(&next, source, config)
    }

    pub(super) fn merged_artifacts(cached_outputs: Vec<&CachedArtifactOutput>) -> Vec<Artifact> {
        let mut seen = BTreeSet::new();
        let mut artifacts = Vec::new();
        for cached in cached_outputs {
            for artifact in &cached.output.input.artifacts {
                if seen.insert(artifact.manifest.id.0.clone()) {
                    artifacts.push(artifact.clone());
                }
            }
        }
        artifacts
    }

    #[cfg(test)]
    pub(super) fn cached_artifact_count(&self) -> usize {
        self.artifact_outputs
            .iter()
            .flat_map(|cached| {
                cached
                    .output
                    .input
                    .artifacts
                    .iter()
                    .map(|artifact| artifact.manifest.id.0.clone())
            })
            .collect::<BTreeSet<_>>()
            .len()
    }

    pub(super) fn estimated_content_height(source: &MarkdownSource, config: &PreviewConfig) -> f32 {
        let line_height = config.line_height.unwrap_or(DEFAULT_LINE_HEIGHT);
        let line_count = source.content.lines().count().max(1) as f32;
        line_count * line_height + config.viewport.height.max(0.0)
    }

    pub(super) fn push_bounded<T>(entries: &mut Vec<T>, entry: T) {
        entries.push(entry);
        while entries.len() > MAX_CACHED_OUTPUTS {
            entries.remove(0);
        }
    }
}
