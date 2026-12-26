use super::support::*;

#[test]
#[ignore = "requires KDV_ACCEPTANCE_FIXTURE_DIR with the supplied PPTX corpus"]
fn supplied_pptx_reuses_its_source_and_cleans_up_after_ten_cycles() -> TestResult {
    let paths = acceptance_office_fixture_paths()?
        .into_iter()
        .filter(|path| path.extension().and_then(|extension| extension.to_str()) == Some("pptx"))
        .collect::<Vec<_>>();
    if paths.is_empty() {
        return Err("no supplied PPTX fixtures found".into());
    }

    let baseline = DocumentResourceSnapshot::capture();
    for cycle in 0..SUPPLIED_PPTX_CYCLES {
        for path in &paths {
            let (source, format) = acceptance_office_source(path)?;
            assert_eq!(OfficeDocumentFormat::Pptx, format);
            let mut session = DocumentSession::open(source, config())?;
            assert_pptx_source_reuse(&mut session)?;
            session.close();
            assert_eq!(
                baseline,
                DocumentResourceSnapshot::capture(),
                "cycle {cycle}, fixture {} leaked resources",
                path.display()
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "used as the matched no-op process baseline by measure-office-first-frame.py"]
fn supplied_pptx_measurement_noop_baseline() {}
