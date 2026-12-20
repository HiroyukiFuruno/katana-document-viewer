use super::{CachedPage, PersistentOfficeViewerSession};
use crate::multi_format::office_worker_parent::trace::start_trace_session;
use crate::multi_format::office_worker_parent::{OfficeWorkerOutput, OfficeWorkerRunner};
use crate::multi_format::persistent_cache::{
    PersistentCacheError, PersistentDocumentCache, key::CacheKey, payload_codec::PayloadCodec,
};
use crate::multi_format::{
    OfficeDocumentSource, OfficeStaticDocumentArtifact, OfficeStaticViewerSession,
    OfficeWorkerConfig, PdfPageRenderRequest, PdfRenderedPage,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct ConversionArtifact {
    pdf: Vec<u8>,
    warnings: Vec<String>,
    diagnostics: Vec<crate::multi_format::ViewerDiagnostic>,
}

#[derive(Serialize)]
struct ConversionArtifactRef<'a> {
    pdf: &'a [u8],
    warnings: &'a [String],
    diagnostics: &'a [crate::multi_format::ViewerDiagnostic],
}

impl PersistentOfficeViewerSession {
    pub fn open(
        source: OfficeDocumentSource,
        config: OfficeWorkerConfig,
        cache: PersistentDocumentCache,
    ) -> Result<Self, PersistentCacheError> {
        Self::open_cancellable(source, config, cache, None)
    }

    pub(in crate::multi_format) fn open_cancellable(
        source: OfficeDocumentSource,
        mut config: OfficeWorkerConfig,
        cache: PersistentDocumentCache,
        token: Option<&crate::OfficeWorkerCancellation>,
    ) -> Result<Self, PersistentCacheError> {
        if let Some(token) = token {
            token.check()?;
        }
        use crate::multi_format::{OfficeDocumentFormat, OfficeWorkerError};
        if source.format == OfficeDocumentFormat::Xlsx {
            return Err(OfficeWorkerError::UnsupportedFormat(source.format).into());
        }
        config.executable = CacheKey::resolve_executable(&config.executable)?;
        let trace = start_trace_session(&source.identity);
        let _scope = trace.map(crate::multi_format::debug_trace::DebugTrace::session);
        let _open = crate::multi_format::debug_trace::DebugTrace::start("office.session_open");
        let key = CacheKey::office(&cache, &source, &config)?;
        let (output, conversion_cache_hit) =
            ConversionArtifact::output(&cache, &key, &source, &config, token)?;
        Self::validated_session(
            source,
            config,
            cache,
            key,
            output,
            conversion_cache_hit,
            trace,
        )
    }

    fn validated_session(
        source: OfficeDocumentSource,
        config: OfficeWorkerConfig,
        cache: PersistentDocumentCache,
        key: String,
        output: OfficeWorkerOutput,
        conversion_cache_hit: bool,
        trace: Option<crate::multi_format::debug_trace::TraceSession>,
    ) -> Result<Self, PersistentCacheError> {
        let pending = if conversion_cache_hit {
            None
        } else {
            Some(ConversionArtifact::encode(&output)?)
        };
        let conversion_key =
            crate::multi_format::office_conversion_key::OfficeConversionKey::new(&source, &config);
        let session =
            OfficeStaticViewerSession::from_output(source, config, output, conversion_key, trace)?;
        if let Some(bytes) = pending {
            let _save = crate::multi_format::debug_trace::DebugTrace::start("office.cache_save");
            cache.save(&key, &bytes)?;
        }
        Ok(Self {
            session,
            cache,
            key,
            conversion_cache_hit,
            raster_worker_revision: None,
        })
    }

    pub(in crate::multi_format) fn into_static_session(self) -> OfficeStaticViewerSession {
        self.session
    }

    #[must_use]
    pub const fn conversion_cache_hit(&self) -> bool {
        self.conversion_cache_hit
    }

    #[must_use]
    pub const fn artifact(&self) -> &OfficeStaticDocumentArtifact {
        self.session.artifact()
    }
}

impl ConversionArtifact {
    fn output(
        cache: &PersistentDocumentCache,
        key: &str,
        source: &OfficeDocumentSource,
        config: &OfficeWorkerConfig,
        token: Option<&crate::OfficeWorkerCancellation>,
    ) -> Result<(OfficeWorkerOutput, bool), PersistentCacheError> {
        let output = if let Some(bytes) = cache.load(key)? {
            crate::multi_format::OfficePackagePreflight::inspect(source, config.preflight_limits)
                .map_err(crate::multi_format::OfficeWorkerError::from)?;
            let artifact = Self::decode(&bytes)?;
            if artifact.pdf.len() as u64 > config.max_output_bytes {
                return Err(PersistentCacheError::Capacity);
            }
            (artifact.into_output(), true)
        } else {
            (OfficeWorkerRunner::convert(source, config, token)?, false)
        };
        if key != CacheKey::office(cache, source, config)? {
            return Err(std::io::Error::other("office worker changed during conversion").into());
        }
        Ok(output)
    }

    fn encode(output: &OfficeWorkerOutput) -> Result<Vec<u8>, PersistentCacheError> {
        PayloadCodec::encode(
            &ConversionArtifactRef {
                pdf: &[],
                warnings: &output.warnings,
                diagnostics: &output.preflight_diagnostics,
            },
            &output.pdf,
        )
    }

    fn decode(bytes: &[u8]) -> Result<Self, PersistentCacheError> {
        let (mut artifact, pdf): (Self, _) = PayloadCodec::decode(bytes)?;
        if !artifact.pdf.is_empty() {
            return Err(PersistentCacheError::Corrupt);
        }
        artifact.pdf = pdf.to_vec();
        Ok(artifact)
    }

    fn into_output(self) -> OfficeWorkerOutput {
        OfficeWorkerOutput {
            pdf: self.pdf,
            warnings: self.warnings,
            preflight_diagnostics: self.diagnostics,
        }
    }
}

#[cfg(test)]
#[path = "persistent_cache_office_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "persistent_cache_conversion_binary_tests.rs"]
mod conversion_binary_tests;

#[path = "persistent_cache_office_raster.rs"]
mod raster;
