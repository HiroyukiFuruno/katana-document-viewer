mod artifact;
mod capability;
mod command;
#[cfg(all(coverage, not(windows)))]
mod coverage_profile;
pub(crate) mod debug_trace;
mod diagnostic;
mod document_session;
mod document_session_paged;
mod document_session_paged_metadata;
mod document_session_paged_office;
mod document_session_spreadsheet;
mod document_session_types;
mod office_conversion_key;
mod office_preflight;
mod office_preflight_archive;
mod office_preflight_eocd;
mod office_preflight_local_header;
mod office_preflight_nested;
mod office_preflight_policy;
mod office_preflight_relationships;
mod office_preflight_zip_entries;
#[cfg(test)]
mod office_preflight_zip_entries_tests;
mod office_static_adapter;
mod office_worker_constraints;
mod office_worker_entrypoint;
mod office_worker_fonts;
mod office_worker_input;
mod office_worker_monitor;
mod office_worker_output;
mod office_worker_parent;
mod office_worker_process;
mod office_worker_protocol;
mod office_worker_workspace;
mod pdf_adapter;
mod pdf_adapter_persistent;
mod pdf_adapter_worker;
mod pdf_document;
mod pdf_error;
mod pdf_outline;
mod pdf_raster_worker_entrypoint;
mod pdf_raster_worker_parent;
mod pdf_raster_worker_protocol;
mod pdf_raster_worker_reader;
mod pdf_render_cache;
mod pdf_surface;
mod persistent_cache;
mod resource_metrics;
mod source;
mod spreadsheet_artifact;
mod spreadsheet_cell_cache;
mod spreadsheet_engine;
mod spreadsheet_engine_cell;
mod spreadsheet_engine_cell_border;
mod spreadsheet_engine_sheet;
mod spreadsheet_engine_support;
mod spreadsheet_filter_command;
mod spreadsheet_filter_engine;
#[cfg(test)]
mod spreadsheet_filter_test_support;
mod spreadsheet_filter_xml;
#[cfg(test)]
mod spreadsheet_filter_xml_edge_tests;
mod spreadsheet_filter_xml_filter;
mod spreadsheet_filter_xml_merge;
mod spreadsheet_filter_xml_parser;
#[cfg(test)]
mod spreadsheet_filter_xml_tests;
mod spreadsheet_materialization_validation;
mod spreadsheet_streaming;
mod spreadsheet_streaming_cell_reader;
mod spreadsheet_streaming_cell_types;
mod spreadsheet_streaming_cells;
mod spreadsheet_streaming_sheet_metadata;
mod spreadsheet_streaming_xml;
mod spreadsheet_streaming_xml_values;
mod spreadsheet_worker_arguments;
mod spreadsheet_worker_artifact;
mod spreadsheet_worker_entrypoint;
mod spreadsheet_worker_executable;
#[cfg(target_os = "macos")]
mod spreadsheet_worker_monitor;
mod spreadsheet_worker_owner;
mod spreadsheet_worker_parent;
mod spreadsheet_worker_process;
mod spreadsheet_worker_protocol;
mod spreadsheet_worker_reader;
mod spreadsheet_worker_spawn;
#[cfg(windows)]
mod spreadsheet_worker_spawn_windows;
#[cfg(any(windows, test))]
mod spreadsheet_worker_spawn_windows_stderr;
#[cfg(test)]
mod test_worker_path;
#[cfg(any(windows, test))]
mod windows_command_line;
#[cfg(any(windows, test))]
mod windows_worker_executable;
#[cfg(windows)]
mod windows_worker_profile;

pub use artifact::{
    OfficeStaticDocumentArtifact, OfficeStaticItemArtifact, PdfDocumentArtifact, PdfPageArtifact,
    PdfPageRenderRequest, PdfPageRotation, PdfRenderedPage, PdfResourceLimitKind, PdfViewerLimits,
};
pub use cancellation::OfficeWorkerCancellation;
pub use capability::{
    ViewerCapabilities, ViewerFeature, ViewerFeatureStatus, ViewerQualityProfile,
    ViewerQualityProfileKind,
};
pub use command::{
    DocumentFitMode, DocumentViewerCommand, DocumentViewerEvent, DocumentViewerState,
    DocumentViewerStateError,
};
pub use diagnostic::{ViewerDiagnostic, ViewerDiagnosticCode, ViewerDiagnosticSeverity};
pub use document_session::DocumentSession;
pub use document_session_types::{
    DocumentFrame, DocumentSessionCommand, DocumentSessionCommandKind, DocumentSessionConfig,
    DocumentSessionError, DocumentSessionEvent, DocumentSessionInfo, ViewerDocumentFormat,
};
pub use office_preflight::{
    OfficePackagePreflight, OfficePreflightError, OfficePreflightLimits, OfficePreflightReport,
    OfficeResourceLimitKind,
};
pub use office_static_adapter::OfficeStaticViewerSession;
pub use office_worker_entrypoint::OfficeWorkerEntrypoint;
pub use office_worker_parent::{OfficeWorkerConfig, OfficeWorkerError};
mod cancellation;
pub use pdf_adapter::PdfViewerSession;
pub use pdf_error::PdfViewerError;
pub use persistent_cache::{
    PersistentCacheError, PersistentCacheOperation, PersistentDocumentCache,
    PersistentOfficeViewerSession, PersistentPdfViewerSession,
};
pub use resource_metrics::DocumentResourceSnapshot;
pub use source::{
    BinaryDocumentSource, OfficeDocumentFormat, OfficeDocumentSource, ViewerSource,
    ViewerSourceIdentity,
};
pub use spreadsheet_artifact::SpreadsheetDocumentArtifact;
pub use spreadsheet_filter_command::{
    SpreadsheetFilterCommand, SpreadsheetFilterEvent, SpreadsheetFrameMetadata,
};
pub use spreadsheet_worker_artifact::{
    SpreadsheetAutoFilterArtifact, SpreadsheetBorderSideArtifact, SpreadsheetCellArtifact,
    SpreadsheetCellBorderArtifact, SpreadsheetCellStyleArtifact, SpreadsheetCellValue,
    SpreadsheetConditionalFormattingArtifact, SpreadsheetCoordinate, SpreadsheetDataBarArtifact,
    SpreadsheetFilterColumnArtifact, SpreadsheetFilterCriterion, SpreadsheetFilterRange,
    SpreadsheetHorizontalAlignment, SpreadsheetIconArtifact, SpreadsheetMergedCellArtifact,
    SpreadsheetRatingArtifact, SpreadsheetSheetArtifact, SpreadsheetTrackArtifact,
    SpreadsheetVerticalAlignment, SpreadsheetViewerLimits,
};
pub(crate) use spreadsheet_worker_artifact::{SpreadsheetMaterializedCell, SpreadsheetOpenedSheet};
pub use spreadsheet_worker_entrypoint::SpreadsheetWorkerEntrypoint;
pub use spreadsheet_worker_parent::SpreadsheetViewerSession;
