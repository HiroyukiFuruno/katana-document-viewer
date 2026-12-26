#[cfg(not(windows))]
use process_control::{ChildExt, Control};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
#[cfg(not(windows))]
use std::process::{Command, Stdio};
use std::time::Duration;
use zip::write::SimpleFileOptions;

#[cfg(windows)]
#[path = "../../src/multi_format/windows_command_line.rs"]
mod windows_command_line;
#[cfg(windows)]
#[path = "office_wrapped_title_windows_production.rs"]
mod windows_production;
#[cfg(windows)]
#[path = "office_wrapped_title_windows.rs"]
mod windows_worker;
#[path = "office_wrapped_title_environment.rs"]
mod worker_environment;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const TITLE: &str = "A centered title retains its declared size without implicit autofit";

fn title_pptx(autofit: bool, anchor: &str) -> TestResult<Vec<u8>> {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format/representative.pptx");
    let mut archive = zip::ZipArchive::new(Cursor::new(std::fs::read(input)?))?;
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let fitting = if autofit { "<a:normAutofit/>" } else { "" };
    let slide = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/><p:sp><p:nvSpPr><p:cNvPr id="2" name="Synthetic wrapped title"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="914400" y="914400"/><a:ext cx="5080000" cy="152400"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></p:spPr><p:txBody><a:bodyPr wrap="square" anchor="{anchor}" lIns="0" rIns="0" tIns="0" bIns="0">{fitting}</a:bodyPr><a:lstStyle/><a:p><a:pPr/><a:r><a:rPr sz="2600"><a:solidFill><a:srgbClr val="000000"/></a:solidFill><a:latin typeface="Arial"/></a:rPr><a:t>{TITLE}</a:t></a:r><a:endParaRPr sz="2600"/></a:p></p:txBody></p:sp></p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"#
    );
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name()?.into_owned();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        if name.starts_with("ppt/slides/slide") && name.ends_with(".xml") {
            bytes = slide.as_bytes().to_vec();
        }
        output.start_file(name, SimpleFileOptions::default())?;
        output.write_all(&bytes)?;
    }
    Ok(output.finish()?.into_inner())
}

pub(super) fn converted_pdf(autofit: bool, anchor: &str) -> TestResult<Vec<u8>> {
    converted_input_pdf(title_pptx(autofit, anchor)?)
}

fn converted_input_pdf(input: Vec<u8>) -> TestResult<Vec<u8>> {
    let directory = worker_workspace()?;
    std::fs::write(directory.path().join("input.office"), input)?;
    let worker = std::env::var_os("KDV_WRAPPED_TITLE_WORKER")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_kdv-office-worker")));
    assert_eq!(
        run_worker(&worker, directory.path())?,
        0,
        "actual worker must convert the fixture"
    );
    let response: serde_json::Value =
        serde_json::from_slice(&std::fs::read(directory.path().join("response.json"))?)?;
    assert_eq!(response["status"], "completed");
    Ok(std::fs::read(directory.path().join("output.pdf"))?)
}

#[cfg(not(windows))]
fn worker_workspace() -> TestResult<tempfile::TempDir> {
    Ok(tempfile::tempdir()?)
}
#[cfg(windows)]
fn worker_workspace() -> TestResult<tempfile::TempDir> {
    windows_worker::workspace()
}
#[cfg(windows)]
fn run_worker(worker: &Path, workspace: &Path) -> TestResult<i64> {
    windows_worker::run(worker, workspace, Duration::from_secs(45))
}
#[cfg(not(windows))]
fn run_worker(worker: &Path, workspace: &Path) -> TestResult<i64> {
    let mut command = Command::new(worker);
    command
        .arg(workspace)
        .args(["pptx", "2147483648", "46", "134217728"])
        .env_clear()
        .stdin(Stdio::null());
    #[cfg(coverage)]
    let profile = configure_worker_profile(&mut command, workspace);
    let mut child = command.spawn()?;
    let status = child
        .controlled()
        .time_limit(Duration::from_secs(45))
        .terminate_for_timeout()
        .strict_errors()
        .wait()?
        .ok_or("wrapped-title worker exceeded its existing deadline")?;
    #[cfg(coverage)]
    if let Some((workspace_file, report_file)) = profile {
        if std::fs::metadata(&workspace_file)?.len() == 0 {
            return Err("wrapped-title worker coverage profile is empty".into());
        }
        std::fs::copy(workspace_file, report_file)?;
    }
    Ok(status
        .code()
        .ok_or("wrapped-title worker terminated by a signal")?)
}

#[cfg(all(coverage, not(windows)))]
fn configure_worker_profile(
    command: &mut Command,
    workspace: &Path,
) -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);

    let mut report_file = std::env::var_os("LLVM_PROFILE_FILE")?;
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    report_file.push(format!(
        "-wrapped-{}-{sequence}.profraw",
        std::process::id()
    ));
    let workspace_file = workspace.join(format!(".coverage-wrapped-{sequence}.profraw"));
    command.env("LLVM_PROFILE_FILE", &workspace_file);
    Some((workspace_file, report_file.into()))
}

pub(super) fn representative_pdf() -> TestResult<Vec<u8>> {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fixtures/multi-format/representative.pptx");
    converted_input_pdf(std::fs::read(input)?)
}
