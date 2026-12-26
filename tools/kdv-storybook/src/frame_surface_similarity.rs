#[path = "frame_surface_content_bounds.rs"]
mod content_bounds;
#[path = "frame_surface_foreground.rs"]
mod foreground;
#[path = "frame_surface_pixels.rs"]
mod pixels;
#[path = "frame_surface_row_alignment.rs"]
mod row_alignment;

use content_bounds::ContentBounds;
use foreground::ForegroundPreservation;
use pixels::SurfacePixels;
pub(super) use row_alignment::RowLossBand;
use std::collections::BTreeMap;

const PERCENT_SCALE: f64 = 100.0;
const BYTE_MAX: f64 = 255.0;
const RGB_CHANNELS: usize = 3;
const CONTENT_DISTANCE_THRESHOLD: u16 = 30;
const AVERAGE_SCORE_FLOOR_FOR_LAYOUT: u8 = 75;

pub(super) struct SurfaceParityScorer;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct SurfaceParityReport {
    pub(super) score: u8,
    pub(super) average_score: u8,
    pub(super) content_score: u8,
    pub(super) dimension_score: u8,
    pub(super) row_score: u8,
    pub(super) reference_to_candidate_row_score: u8,
    pub(super) candidate_to_reference_row_score: u8,
    pub(super) reference_row_loss_bands: Vec<RowLossBand>,
}

impl SurfaceParityScorer {
    pub(super) fn report(
        reference: &[u8],
        candidate: &[u8],
        width: usize,
        height: usize,
    ) -> SurfaceParityReport {
        let (reference_rgb, candidate_rgb) =
            match SurfacePixels::rgba_pair_to_rgb(reference, candidate) {
                Ok(pair) => pair,
                Err(()) => {
                    eprintln!(
                        "invalid RGBA buffer lengths: reference={}, candidate={}",
                        reference.len(),
                        candidate.len()
                    );
                    return SurfaceParityReport::default();
                }
            };
        Self::score_rgb(&reference_rgb, &candidate_rgb, width, height)
    }

    pub(super) fn report_with_dimensions(
        reference: &[u8],
        candidate: &[u8],
        reference_width: usize,
        reference_height: usize,
        candidate_width: usize,
        candidate_height: usize,
    ) -> SurfaceParityReport {
        if reference_width == candidate_width && reference_height == candidate_height {
            return Self::report(reference, candidate, reference_width, reference_height);
        }
        let width = reference_width.min(candidate_width);
        let height = reference_height.min(candidate_height);
        let reference_crop = SurfacePixels::crop_rgba(reference, reference_width, width, height);
        let candidate_crop = SurfacePixels::crop_rgba(candidate, candidate_width, width, height);
        let mut report = Self::report(&reference_crop, &candidate_crop, width, height);
        report.dimension_score = Self::dimension_score(
            reference_width,
            reference_height,
            candidate_width,
            candidate_height,
        );
        report.score = report.score.min(report.dimension_score);
        report
    }

    fn score_rgb(
        reference: &[u8],
        candidate: &[u8],
        width: usize,
        height: usize,
    ) -> SurfaceParityReport {
        if reference.is_empty() || reference.len() != candidate.len() || width == 0 || height == 0 {
            return SurfaceParityReport::default();
        }
        let average_score = Self::average_score(reference, candidate);
        let content_score = Self::content_score(reference, candidate, width, height);
        let row_report = Self::row_report(reference, candidate, width, height);
        let score = if average_score < AVERAGE_SCORE_FLOOR_FOR_LAYOUT {
            average_score
        } else {
            content_score
        };
        SurfaceParityReport {
            score,
            average_score,
            content_score,
            dimension_score: 100,
            row_score: row_report.score,
            reference_to_candidate_row_score: row_report.reference_to_candidate_score,
            candidate_to_reference_row_score: row_report.candidate_to_reference_score,
            reference_row_loss_bands: row_report.reference_loss_bands,
        }
    }
}

#[cfg(test)]
#[path = "frame_surface_similarity_tests.rs"]
mod tests;

#[path = "frame_surface_similarity/scores_tests.rs"]
mod scores;

#[path = "frame_surface_similarity/alignment_tests.rs"]
mod alignment;
