use super::TestResult;
use super::fixtures::{fixture_with_worksheet_xml, spreadsheet_worker_package};
#[cfg(coverage)]
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn dedicated_worker_rejects_malformed_filter_catalog_inputs() -> TestResult {
    let cases = [
        b"not a ZIP".to_vec(),
        spreadsheet_worker_package(None, None, None)?,
        spreadsheet_worker_package(Some(b"<"), Some(b"<Relationships/>"), None)?,
        spreadsheet_worker_package(
            Some(
                br#"<workbook xmlns:r="urn:r"><sheets><sheet name="Data" r:id="r1"/></sheets></workbook>"#,
            ),
            Some(b"<Relationships/>"),
            None,
        )?,
        spreadsheet_worker_package(
            Some(
                br#"<workbook xmlns:r="urn:r"><sheets><sheet name="Data" r:id="r1"/></sheets></workbook>"#,
            ),
            None,
            None,
        )?,
        spreadsheet_worker_package(
            Some(
                br#"<workbook xmlns:r="urn:r"><sheets><sheet name="Data" r:id="r1"/></sheets></workbook>"#,
            ),
            Some(b"<"),
            None,
        )?,
        fixture_with_worksheet_xml(
            b"<worksheet><sheetData attr='unterminated></worksheet>",
            "direct-malformed-worksheet",
        )?
        .bytes,
        fixture_with_worksheet_xml(
            br#"<worksheet><mergeCells><mergeCell ref="A1"/></mergeCells></worksheet>"#,
            "direct-malformed-merge",
        )?
        .bytes,
        fixture_with_worksheet_xml(
            br#"<worksheet><autoFilter ref="A1:C4"><filterColumn colId="0"/></autoFilter><mergeCells><mergeCell ref="A1"/></mergeCells></worksheet>"#,
            "direct-empty-filter-column-invalid-merge",
        )?
        .bytes,
        spreadsheet_worker_package(
            Some(
                br#"<workbook xmlns:r="urn:r"><sheets><sheet name="Data" r:id="r1"/></sheets></workbook>"#,
            ),
            Some(
                br#"<Relationships><Relationship Id="r1" Target="worksheets/sheet1.xml"/></Relationships>"#,
            ),
            None,
        )?,
    ];
    for bytes in cases {
        for executable in [
            env!("CARGO_BIN_EXE_kdv-spreadsheet-worker"),
            env!("CARGO_BIN_EXE_kdv-office-worker"),
        ] {
            assert_invalid_workbook_worker(&bytes, executable)?;
        }
    }
    Ok(())
}

fn assert_invalid_workbook_worker(bytes: &[u8], executable: &str) -> TestResult {
    let workspace = tempfile::tempdir()?;
    std::fs::write(workspace.path().join("input.office"), bytes)?;
    let mut command = Command::new(executable);
    command.arg("--spreadsheet").arg(workspace.path()).args([
        "1073741824",
        "30",
        "256",
        "25000000",
        "4096",
    ]);
    #[cfg(coverage)]
    let coverage_profile = direct_worker_coverage_profile(&mut command, workspace.path());
    let status = command.status()?;
    #[cfg(coverage)]
    if let Some((workspace_profile, report_profile)) = coverage_profile {
        std::fs::copy(workspace_profile, report_profile)?;
    }
    assert_eq!(Some(70), status.code(), "worker={executable}");
    Ok(())
}

#[cfg(coverage)]
fn direct_worker_coverage_profile(
    command: &mut Command,
    workspace: &Path,
) -> Option<(PathBuf, PathBuf)> {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static PROFILE_SEQUENCE: AtomicUsize = AtomicUsize::new(0);
    let sequence = PROFILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let workspace_profile = workspace.join(format!(".coverage-direct-{sequence}.profraw"));
    let mut report_profile = std::env::var_os("LLVM_PROFILE_FILE")?;
    report_profile.push(format!(
        "-direct-spreadsheet-{}-{sequence}.profraw",
        std::process::id()
    ));
    command.env("LLVM_PROFILE_FILE", &workspace_profile);
    Some((workspace_profile, PathBuf::from(report_profile)))
}
