#[path = "support/office_wrapped_title_input.rs"]
mod input;
#[path = "support/office_wrapped_title_probe.rs"]
mod probe;

use input::{converted_pdf, representative_pdf};
use probe::{observations, paragraph_baselines, preserves_paragraph_spacing};
type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn representative_pptx_preserves_21_6pt_paragraph_baseline_advance() -> TestResult {
    let baselines = paragraph_baselines(&representative_pdf()?)?;
    assert!(
        preserves_paragraph_spacing(&baselines),
        "actual PDF baselines: {baselines:?}"
    );
    Ok(())
}

#[test]
fn paragraph_spacing_gate_rejects_compressed_actual_worker_pdf() -> TestResult {
    let bytes = representative_pdf()?;
    let original = paragraph_baselines(&bytes)?;
    assert!(preserves_paragraph_spacing(&original));
    let mut pdf = pdf_extract::Document::load_mem(&bytes)?;
    let page_id = *pdf.get_pages().get(&1).ok_or("first page is missing")?;
    let mut content = pdf_extract::content::Content::decode(&pdf.get_page_content(page_id)?)?;
    let mut changed = 0;
    for operation in &mut content.operations {
        if operation.operator != "cm" || operation.operands.len() != 6 {
            continue;
        }
        let x = f64::from(operation.operands[4].as_float()?);
        let y = f64::from(operation.operands[5].as_float()?);
        if (660.0..=900.0).contains(&x) && (y - original[2]).abs() < 0.001 {
            operation.operands[5] = pdf_extract::Object::Real((original[1] - 1.0) as f32);
            changed += 1;
        }
    }
    assert!(changed > 0, "the actual third paragraph must be moved");
    pdf.change_page_content(page_id, content.encode()?)?;
    let mut compressed = Vec::new();
    pdf.save_to(&mut compressed)?;
    let baselines = paragraph_baselines(&compressed)?;
    assert_eq!(4, baselines.len(), "all paragraphs must remain present");
    assert!(
        !preserves_paragraph_spacing(&baselines),
        "compressed PDF baselines: {baselines:?}"
    );
    Ok(())
}

#[test]
fn wrapped_title_without_autofit_keeps_26pt_in_actual_worker_pdf() -> TestResult {
    let text = observations(converted_pdf(false, "ctr")?)?;
    let mut baselines = text
        .iter()
        .map(|glyph| glyph.baseline_y_pt)
        .collect::<Vec<_>>();
    baselines.sort_by(f64::total_cmp);
    baselines.dedup_by(|left, right| (*left - *right).abs() < 1e-6);
    assert!(
        baselines.len() >= 2,
        "natural-size title must wrap into multiple physical lines"
    );
    assert!(
        text.iter()
            .all(|glyph| (glyph.height_pt - 26.0).abs() < 1e-6),
        "no-autofit text must not inherit an enclosing shrink: {text:?}"
    );
    Ok(())
}

#[test]
fn wrapped_title_with_explicit_autofit_still_shrinks_in_actual_worker_pdf() -> TestResult {
    let text = observations(converted_pdf(true, "ctr")?)?;
    assert!(
        text.iter()
            .all(|glyph| glyph.height_pt > 0.0 && glyph.height_pt < 26.0),
        "explicit autofit must remain effective: {text:?}"
    );
    Ok(())
}

#[test]
fn centered_overflow_moves_above_top_anchor_in_actual_worker_pdf() -> TestResult {
    let centered = observations(converted_pdf(false, "ctr")?)?;
    let top = observations(converted_pdf(false, "t")?)?;
    assert_eq!(centered.len(), top.len());
    assert!(
        centered
            .iter()
            .zip(&top)
            .all(|(center, top)| center.character == top.character
                && center.baseline_y_pt > top.baseline_y_pt),
        "centered overflow must retain its negative block offset"
    );
    Ok(())
}
