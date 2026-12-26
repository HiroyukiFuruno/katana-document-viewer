use super::support::*;

#[test]
#[ignore = "requires KDV_ACCEPTANCE_FIXTURE_DIR with user-supplied Office documents"]
fn user_supplied_office_fixtures_open_through_the_unified_session() -> TestResult {
    let mut failures = Vec::new();
    for path in acceptance_office_fixture_paths()? {
        let (source, format) = acceptance_office_source(&path)?;
        let first_frame_started = Instant::now();
        let mut session = match DocumentSession::open(source, config()) {
            Ok(session) => session,
            Err(error) => {
                failures.push(format!("{} failed to open: {error}", path.display()));
                continue;
            }
        };
        let result = match format {
            OfficeDocumentFormat::Pptx => match assert_pptx_first_frame(&mut session) {
                Ok(()) => {
                    trace_supplied_pptx_first_frame(first_frame_started);
                    assert_pptx_source_reuse_after_first_frame(&mut session)
                }
                Err(error) => Err(error),
            },
            OfficeDocumentFormat::Xlsx => {
                let scroll = DocumentSessionCommand::Surface(DocumentSurfaceCommand::Grid(
                    DocumentGridCommand::ScrollTo { x: 320, y: 20_000 },
                ));
                session
                    .frame()
                    .and_then(|_| session.apply(scroll))
                    .and_then(|_| session.frame())
                    .map(|_| ())
                    .map_err(Into::into)
            }
            OfficeDocumentFormat::Docx => session.frame().map(|_| ()).map_err(Into::into),
        };
        if let Err(error) = result {
            failures.push(format!("{} failed to render: {error}", path.display()));
        }
        session.close();
    }
    if !failures.is_empty() {
        return Err(failures.join("\n").into());
    }
    Ok(())
}
