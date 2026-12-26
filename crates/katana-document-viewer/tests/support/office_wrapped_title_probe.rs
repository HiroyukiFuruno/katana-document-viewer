use std::f64;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const TITLE: &str = "A centered title retains its declared size without implicit autofit";

#[derive(Debug)]
pub(super) struct GlyphObservation {
    pub(super) character: String,
    pub(super) height_pt: f64,
    pub(super) baseline_x_pt: f64,
    pub(super) baseline_y_pt: f64,
}

#[derive(Default)]
struct GlyphProbe(Vec<GlyphObservation>);

impl pdf_extract::OutputDev for GlyphProbe {
    fn begin_page(
        &mut self,
        _: u32,
        _: &pdf_extract::MediaBox,
        _: Option<(f64, f64, f64, f64)>,
    ) -> Result<(), pdf_extract::OutputError> {
        Ok(())
    }
    fn end_page(&mut self) -> Result<(), pdf_extract::OutputError> {
        Ok(())
    }
    fn begin_word(&mut self) -> Result<(), pdf_extract::OutputError> {
        Ok(())
    }
    fn end_word(&mut self) -> Result<(), pdf_extract::OutputError> {
        Ok(())
    }
    fn end_line(&mut self) -> Result<(), pdf_extract::OutputError> {
        Ok(())
    }
    fn output_character(
        &mut self,
        transform: &pdf_extract::Transform,
        _: f64,
        _: f64,
        font_size: f64,
        character: &str,
    ) -> Result<(), pdf_extract::OutputError> {
        self.0.push(GlyphObservation {
            character: character.to_owned(),
            height_pt: font_size * transform.m21.hypot(transform.m22),
            baseline_x_pt: transform.m31,
            baseline_y_pt: transform.m32,
        });
        Ok(())
    }
}

pub(super) fn observations(bytes: Vec<u8>) -> TestResult<Vec<GlyphObservation>> {
    let pdf = pdf_extract::Document::load_mem(&bytes)?;
    let mut probe = GlyphProbe::default();
    pdf_extract::output_doc_page(&pdf, &mut probe, 1)?;
    let actual: String = probe
        .0
        .iter()
        .map(|glyph| glyph.character.as_str())
        .collect();
    let normalize = |text: &str| {
        text.chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>()
    };
    assert_eq!(
        normalize(&actual),
        normalize(TITLE),
        "complete title must survive the worker"
    );
    assert!(
        probe
            .0
            .iter()
            .all(|glyph| glyph.height_pt.is_finite() && glyph.baseline_y_pt.is_finite())
    );
    Ok(probe.0)
}

pub(super) fn paragraph_baselines(bytes: &[u8]) -> TestResult<Vec<f64>> {
    let pdf = pdf_extract::Document::load_mem(bytes)?;
    let mut probe = GlyphProbe::default();
    pdf_extract::output_doc_page(&pdf, &mut probe, 1)?;
    let glyphs = probe.0.iter().filter(|glyph| {
        (660.0..=900.0).contains(&glyph.baseline_x_pt)
            && (320.0..=420.0).contains(&glyph.baseline_y_pt)
    });
    let actual: String = glyphs
        .clone()
        .map(|glyph| glyph.character.as_str())
        .collect();
    let normalized: String = actual
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    assert_eq!(
        "LayoutfeaturesAbsolutepositioningEmbeddedimageJapanese日本語", normalized,
        "all four paragraphs must remain complete in the actual worker PDF"
    );
    let mut baselines = glyphs.map(|glyph| glyph.baseline_y_pt).collect::<Vec<_>>();
    baselines.sort_by(|left, right| right.total_cmp(left));
    baselines.dedup_by(|left, right| (*left - *right).abs() < 0.001);
    Ok(baselines)
}

pub(super) fn preserves_paragraph_spacing(baselines: &[f64]) -> bool {
    baselines.len() == 4
        && baselines
            .windows(2)
            .all(|pair| (19.0..=24.0).contains(&(pair[0] - pair[1])))
}
