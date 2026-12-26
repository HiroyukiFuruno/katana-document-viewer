use super::*;

impl SurfaceParityScorer {
    pub(super) fn row_report(
        reference: &[u8],
        candidate: &[u8],
        width: usize,
        height: usize,
    ) -> row_alignment::RowAlignmentReport {
        let reference_background = Self::dominant_background(reference);
        let candidate_background = Self::dominant_background(candidate);
        row_alignment::RowAlignment::report(
            reference,
            candidate,
            width,
            height,
            reference_background,
            candidate_background,
        )
    }

    pub(super) fn dominant_background(rgb: &[u8]) -> [u8; RGB_CHANNELS] {
        let mut counts = BTreeMap::<[u8; RGB_CHANNELS], usize>::new();
        for pixel in rgb.as_chunks::<RGB_CHANNELS>().0 {
            let color = [pixel[0], pixel[1], pixel[2]];
            *counts.entry(color).or_insert(0) += 1;
        }
        counts
            .into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(color, _)| color)
            .unwrap_or([0, 0, 0])
    }

    pub(super) fn bounds_score(
        reference: Option<ContentBounds>,
        candidate: Option<ContentBounds>,
        width: usize,
        height: usize,
    ) -> u8 {
        match (reference, candidate) {
            (None, None) => 0,
            (Some(_), None) | (None, Some(_)) => 0,
            (Some(reference), Some(candidate)) => {
                let max_delta = reference.max_delta(candidate);
                let scale = width.max(height).max(1) as f64;
                (PERCENT_SCALE - max_delta as f64 / scale * PERCENT_SCALE)
                    .max(0.0)
                    .round()
                    .clamp(0.0, PERCENT_SCALE) as u8
            }
        }
    }
}
