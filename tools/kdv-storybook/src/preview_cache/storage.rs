use super::{
    CachedArtifactOutput, CachedLazyScene, CachedParsedOutput, LazySceneCacheKey, MarkdownSource,
    PreviewBuildRequest, PreviewBuilderCache, PreviewConfig, PreviewError, PreviewOutput,
    PreviewRenderEngine, PreviewScene,
};

impl PreviewBuilderCache {
    pub(crate) fn parsed_output(
        &mut self,
        engine: &PreviewRenderEngine,
        source: &MarkdownSource,
        config: &PreviewConfig,
    ) -> Result<PreviewOutput, PreviewError> {
        if let Some(index) = self
            .parsed_outputs
            .iter()
            .position(|cached| cached.matches(source))
        {
            self.parsed_hits += 1;
            let cached = &self.parsed_outputs[index];
            return Ok(Self::reconfigure(&cached.output, source, config));
        }
        self.parsed_misses += 1;
        let output = engine.render_viewer_output(source, config)?;
        Self::push_bounded(
            &mut self.parsed_outputs,
            CachedParsedOutput::new(source, &output),
        );
        Ok(output)
    }

    pub(crate) fn output_with_artifacts(
        &mut self,
        source: &MarkdownSource,
        config: &PreviewConfig,
        dark: bool,
        fallback: PreviewOutput,
    ) -> PreviewOutput {
        let theme_fingerprint = &config.theme.fingerprint;
        let cached_outputs = self
            .artifact_outputs
            .iter()
            .filter(|cached| cached.matches(source, dark, theme_fingerprint))
            .collect::<Vec<_>>();
        if cached_outputs.is_empty() {
            self.artifact_misses += 1;
            return fallback;
        }
        self.artifact_hits += 1;
        Self::reconfigure_with_cached_artifacts(fallback, source, config, cached_outputs)
    }

    pub(crate) fn store_artifacts(
        &mut self,
        source: &MarkdownSource,
        config: &PreviewConfig,
        dark: bool,
        output: &PreviewOutput,
    ) {
        Self::push_bounded(
            &mut self.artifact_outputs,
            CachedArtifactOutput::new(source, config, dark, output),
        );
    }

    pub(crate) fn lazy_scene(
        &mut self,
        source: &MarkdownSource,
        request: &PreviewBuildRequest<'_>,
    ) -> Option<PreviewScene> {
        let key = LazySceneCacheKey::new(source, request)?;
        if let Some(index) = self.lazy_scenes.iter().position(|cached| cached.key == key) {
            self.lazy_scene_hits += 1;
            return Some(self.lazy_scenes[index].scene.clone());
        }
        self.lazy_scene_misses += 1;
        None
    }

    pub(crate) fn store_lazy_scene(
        &mut self,
        source: &MarkdownSource,
        request: &PreviewBuildRequest<'_>,
        scene: &PreviewScene,
    ) {
        let Some(key) = LazySceneCacheKey::new(source, request) else {
            return;
        };
        Self::push_bounded(
            &mut self.lazy_scenes,
            CachedLazyScene {
                key,
                scene: scene.clone(),
            },
        );
    }
}
