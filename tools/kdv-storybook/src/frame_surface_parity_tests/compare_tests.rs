use super::*;

impl SurfaceParitySupport {
    pub(super) fn assert_fixtures(fixtures: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
        if let Ok(selected) = std::env::var("KDV_STORYBOOK_SURFACE_PARITY_FIXTURE") {
            for fixture in selected
                .split(',')
                .map(str::trim)
                .filter(|it| !it.is_empty())
            {
                Self::assert_fixture(fixture)?;
            }
            return Ok(());
        }
        for fixture in fixtures {
            Self::assert_fixture(fixture)?;
        }
        Ok(())
    }

    pub(super) fn assert_fixture(fixture: &str) -> Result<(), Box<dyn std::error::Error>> {
        let rendered = SurfaceParitySupport::render_fixture(fixture, false)?;
        let surface = rendered
            .scene
            .surface
            .as_ref()
            .ok_or("loaded preview scene did not expose export surface")?;
        let preview = SurfaceParitySupport::preview_rgba(&rendered.canvas, surface.height);
        let report = SurfaceParityScorer::report(
            &surface.rgba,
            &preview,
            surface.width as usize,
            surface.height as usize,
        );
        if let Ok(directory) = std::env::var("KDV_STORYBOOK_SURFACE_DUMP_DIR") {
            SurfaceDump::write_pair(
                std::path::Path::new(&directory),
                fixture,
                SurfaceDumpImage::new(
                    &surface.rgba,
                    surface.width as usize,
                    surface.height as usize,
                ),
                SurfaceDumpImage::new(&preview, surface.width as usize, surface.height as usize),
            )?;
        }
        if report.score >= MINIMUM_SURFACE_SCORE {
            return Ok(());
        }
        let reference_bounds = SurfaceParitySupport::content_bounds(
            &surface.rgba,
            surface.width as usize,
            surface.height as usize,
        );
        let preview_bounds = SurfaceParitySupport::content_bounds(
            &preview,
            surface.width as usize,
            surface.height as usize,
        );
        let reference_first = SurfaceParitySupport::first_content_sample(
            &surface.rgba,
            surface.width as usize,
            surface.height as usize,
        );
        let preview_first = SurfaceParitySupport::first_content_sample(
            &preview,
            surface.width as usize,
            surface.height as usize,
        );
        let preview_right = SurfaceParitySupport::first_content_on_right_edge(
            &preview,
            surface.width as usize,
            surface.height as usize,
        );
        let preview_bottom = SurfaceParitySupport::first_content_on_bottom_edge(
            &preview,
            surface.width as usize,
            surface.height as usize,
        );
        let preview_after_reference_bottom = SurfaceParitySupport::first_content_after_y(
            &preview,
            surface.width as usize,
            surface.height as usize,
            reference_bounds.map_or(0, |bounds| bounds.max_y.saturating_add(1)),
        );
        let right_target = preview_right
            .and_then(|sample| SurfaceParitySupport::target_at(&rendered.scene, sample.y));
        let bottom_target = preview_bottom
            .and_then(|sample| SurfaceParitySupport::target_at(&rendered.scene, sample.y));
        let after_reference_target = preview_after_reference_bottom
            .and_then(|sample| SurfaceParitySupport::target_at(&rendered.scene, sample.y));
        let right_node = right_target.as_ref().and_then(|target| {
            SurfaceParitySupport::ui_node_sample(&rendered.scene, &target.node_id)
        });
        let last_target = SurfaceParitySupport::last_target(&rendered.scene);
        let code_nodes = SurfaceParitySupport::ui_nodes_by_role(&rendered.scene, "code");
        let table_nodes = SurfaceParitySupport::ui_nodes_by_role(&rendered.scene, "table");
        let accordion_nodes =
            SurfaceParitySupport::ui_nodes_by_role(&rendered.scene, "html-accordion");
        let accordion_body_nodes =
            SurfaceParitySupport::ui_nodes_by_role(&rendered.scene, "html-accordion-body");
        let row_loss_targets = SurfaceParitySupport::row_loss_targets(
            &rendered.scene,
            &report.reference_row_loss_bands,
        );
        let table_row_theme = rendered.scene.theme.color("table-row-background");
        let table_header_theme = rendered.scene.theme.color("table-header-background");

        assert!(
            report.score >= MINIMUM_SURFACE_SCORE,
            "{fixture} storybook surface score {}/{} average={} content={} row={} row_ref_to_preview={} row_preview_to_ref={} row_loss_targets={:?} surface_height={} content_height={} table_row_theme={:?} table_header_theme={:?} reference={:?} preview={:?} reference_first={:?} preview_first={:?} preview_right={:?} preview_bottom={:?} preview_after_reference_bottom={:?} right_target={:?} bottom_target={:?} after_reference_target={:?} last_target={:?} right_node={:?} code_nodes={:?} table_nodes={:?} accordion_nodes={:?} accordion_body_nodes={:?}",
            report.score,
            MINIMUM_SURFACE_SCORE,
            report.average_score,
            report.content_score,
            report.row_score,
            report.reference_to_candidate_row_score,
            report.candidate_to_reference_row_score,
            row_loss_targets,
            surface.height,
            rendered.scene.content_height,
            table_row_theme,
            table_header_theme,
            reference_bounds,
            preview_bounds,
            reference_first,
            preview_first,
            preview_right,
            preview_bottom,
            preview_after_reference_bottom,
            right_target,
            bottom_target,
            after_reference_target,
            last_target,
            right_node,
            code_nodes,
            table_nodes,
            accordion_nodes,
            accordion_body_nodes
        );
        Ok(())
    }
}
