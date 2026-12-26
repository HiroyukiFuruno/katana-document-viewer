use super::*;

impl SurfaceParityScorer {
    pub(super) fn dimension_score(
        reference_width: usize,
        reference_height: usize,
        candidate_width: usize,
        candidate_height: usize,
    ) -> u8 {
        let width_delta = reference_width.abs_diff(candidate_width);
        let height_delta = reference_height.abs_diff(candidate_height);
        let scale = reference_width
            .max(reference_height)
            .max(candidate_width)
            .max(candidate_height)
            .max(1) as f64;
        (PERCENT_SCALE - (width_delta + height_delta) as f64 / scale * PERCENT_SCALE)
            .max(0.0)
            .round()
            .clamp(0.0, PERCENT_SCALE) as u8
    }

    pub(super) fn average_score(reference: &[u8], candidate: &[u8]) -> u8 {
        let total_diff = reference
            .iter()
            .zip(candidate.iter())
            .map(|(left, right)| left.abs_diff(*right) as u64)
            .sum::<u64>();
        let max_diff = reference.len() as f64 * BYTE_MAX;
        (PERCENT_SCALE - total_diff as f64 / max_diff * PERCENT_SCALE).round() as u8
    }

    pub(super) fn content_score(
        reference: &[u8],
        candidate: &[u8],
        width: usize,
        height: usize,
    ) -> u8 {
        let reference_background = Self::dominant_background(reference);
        let candidate_background = Self::dominant_background(candidate);
        let reference_bounds =
            ContentBounds::collect(reference, width, height, reference_background);
        let candidate_bounds =
            ContentBounds::collect(candidate, width, height, candidate_background);
        let bounds_score = Self::bounds_score(reference_bounds, candidate_bounds, width, height);
        let preservation_score = ForegroundPreservation::score(
            reference,
            candidate,
            width,
            height,
            reference_background,
            candidate_background,
        );
        let row_report = row_alignment::RowAlignment::report(
            reference,
            candidate,
            width,
            height,
            reference_background,
            candidate_background,
        );
        bounds_score.min(preservation_score).min(row_report.score)
    }
}
