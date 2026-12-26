use super::setup::*;

#[test]
fn every_worker_failure_category_has_a_stable_diagnostic() {
    let cases = [
        (
            OfficeWorkerError::Preflight(OfficePreflightError::InvalidArchive {
                reason: "invalid".to_owned(),
            }),
            ViewerDiagnosticCode::InvalidDocument,
        ),
        (
            OfficeWorkerError::UnsupportedFormat(OfficeDocumentFormat::Xlsx),
            ViewerDiagnosticCode::UnsupportedFormat,
        ),
        (
            OfficeWorkerError::WorkerUnavailable {
                executable: PathBuf::from("worker"),
                reason: "missing".to_owned(),
            },
            ViewerDiagnosticCode::WorkerUnavailable,
        ),
        (
            OfficeWorkerError::WorkerTimedOut,
            ViewerDiagnosticCode::WorkerTimedOut,
        ),
        (
            OfficeWorkerError::WorkerCrashed { status: Some(9) },
            ViewerDiagnosticCode::WorkerCrashed,
        ),
        (
            OfficeWorkerError::WorkerMemoryLimitExceeded { limit: 1 },
            ViewerDiagnosticCode::ResourceLimitExceeded,
        ),
        (
            OfficeWorkerError::OutputLimitExceeded {
                actual: 2,
                limit: 1,
            },
            ViewerDiagnosticCode::ResourceLimitExceeded,
        ),
        (
            OfficeWorkerError::Protocol {
                message: "protocol".to_owned(),
            },
            ViewerDiagnosticCode::EngineFailure,
        ),
        (
            OfficeWorkerError::EngineFailure {
                stage: "engine".to_owned(),
                message: "failure".to_owned(),
            },
            ViewerDiagnosticCode::EngineFailure,
        ),
        (
            OfficeWorkerError::Pdf(PdfViewerError::InvalidDocument),
            ViewerDiagnosticCode::EngineFailure,
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(expected, error.diagnostic().code);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn parent_memory_monitor_fails_closed_through_the_public_viewer() -> TestResult {
    let mut config = worker_config();
    config.timeout = Duration::from_secs(2);
    config.max_memory_bytes = 0;
    let result = OfficeStaticViewerSession::open(
        fixture("representative.docx", OfficeDocumentFormat::Docx)?,
        config,
    );
    let error = match result {
        Err(error) => error,
        Ok(_) => return Err("zero memory budget did not fail closed".into()),
    };
    assert_eq!(
        OfficeWorkerError::WorkerMemoryLimitExceeded { limit: 0 },
        error
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn isolated_worker_timeout_crash_and_protocol_failures_are_typed() -> TestResult {
    let cases = [
        (
            "/bin/sleep 5",
            Duration::from_millis(10),
            ViewerDiagnosticCode::WorkerTimedOut,
        ),
        (
            "workspace=\"$1\"\nprintf '%s' '{\"status\":\"completed\",\"warnings\":[]}' > \"$workspace/response.json\"\nexit 9",
            Duration::from_secs(30),
            ViewerDiagnosticCode::WorkerCrashed,
        ),
        (
            "workspace=\"$1\"\nprintf '%s' 'not json' > \"$workspace/response.json\"",
            Duration::from_secs(30),
            ViewerDiagnosticCode::EngineFailure,
        ),
        (
            "workspace=\"$1\"\nprintf '%s' '{\"status\":\"completed\",\"warnings\":[]}' > \"$workspace/response.json\"\nprintf '%s' 'not a pdf' > \"$workspace/output.pdf\"",
            Duration::from_secs(30),
            ViewerDiagnosticCode::EngineFailure,
        ),
    ];

    for (body, timeout, expected) in cases {
        let (_directory, executable) = worker_script(body)?;
        let mut config = OfficeWorkerConfig::new(executable);
        config.timeout = timeout;
        let result = OfficeStaticViewerSession::open(
            fixture("representative.docx", OfficeDocumentFormat::Docx)?,
            config,
        );
        let error = match result {
            Err(error) => error,
            Ok(_) => return Err("fault worker did not fail closed".into()),
        };
        assert_eq!(expected, error.diagnostic().code);
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn isolated_worker_engine_and_output_limits_are_typed() -> TestResult {
    let cases = [
        (
            "workspace=\"$1\"\nprintf '%s' '{\"status\":\"failed\",\"stage\":\"engine\",\"message\":\"conversion failed\"}' > \"$workspace/response.json\"",
            u64::MAX,
            ViewerDiagnosticCode::EngineFailure,
        ),
        (
            "workspace=\"$1\"\nprintf '%s' '{\"status\":\"failed\",\"stage\":\"output_limit\",\"message\":\"large\"}' > \"$workspace/response.json\"",
            1,
            ViewerDiagnosticCode::ResourceLimitExceeded,
        ),
        (
            "workspace=\"$1\"\nprintf '%s' '{\"status\":\"completed\",\"warnings\":[]}' > \"$workspace/response.json\"\nprintf '%s' '%PDF-large' > \"$workspace/output.pdf\"",
            1,
            ViewerDiagnosticCode::ResourceLimitExceeded,
        ),
    ];

    for (body, max_output_bytes, expected) in cases {
        let (_directory, executable) = worker_script(body)?;
        let mut config = OfficeWorkerConfig::new(executable);
        config.max_output_bytes = max_output_bytes;
        let result = OfficeStaticViewerSession::open(
            fixture("representative.docx", OfficeDocumentFormat::Docx)?,
            config,
        );
        let error = match result {
            Err(error) => error,
            Ok(_) => return Err("fault worker did not fail closed".into()),
        };
        assert_eq!(expected, error.diagnostic().code);
    }
    Ok(())
}
