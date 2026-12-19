use super::*;
#[test]
fn image_controls_have_rendered_frame_hits_for_all_actions()
-> Result<(), Box<dyn std::error::Error>> {
    for fixture in direct_image_fixtures() {
        let scene = MediaControlFrameSupport::build_image_fixture_scene(fixture, true)?;
        let canvas = MediaControlFrameSupport::render_image_fixture_scene_with_action_hover(
            fixture, &scene, true, None,
        );
        let hits = MediaControlFrameSupport::image_action_hits(&scene)?;
        let by_command = command_map(hits)?;

        for command in ["fit", "open", "copy", "reveal-in-os", "zoom-in", "zoom-out"] {
            let hit = by_command.get(command).ok_or_else(|| {
                std::io::Error::other(format!("{fixture} missing image command: {command}"))
            })?;
            assert_eq!(28, hit.hit.rect.width, "{fixture} {command} width");
            assert_eq!(28, hit.hit.rect.height, "{fixture} {command} height");
            assert_visible_hit_pixel(&canvas, hit, fixture, command);
        }
        assert_eq!(
            6,
            by_command.len(),
            "{fixture} unexpected image control count"
        );
        assert!(
            scene.image_surface_count > 0,
            "{fixture} direct image scene must render an image surface"
        );
        assert_raster_image_pixels_when_applicable(&canvas, fixture, by_command.values());
    }
    Ok(())
}

#[test]
fn image_and_code_controls_hover_draws_kuc_preset_border() -> Result<(), Box<dyn std::error::Error>>
{
    assert_image_hover(true)?;
    assert_image_hover(false)?;
    assert_code_hover(true)?;
    assert_code_hover(false)
}

fn assert_image_hover(dark: bool) -> Result<(), Box<dyn std::error::Error>> {
    let scene = MediaControlFrameSupport::build_image_fixture_scene(DEFAULT_IMAGE_FIXTURE, dark)?;
    let sidebar =
        MediaControlFrameSupport::render_image_fixture_sidebar(DEFAULT_IMAGE_FIXTURE, &scene, dark);
    let normal = MediaControlFrameSupport::render_image_fixture_scene_with_action_hover_and_sidebar(
        DEFAULT_IMAGE_FIXTURE,
        &scene,
        dark,
        None,
        &sidebar,
    );
    for action_hit in MediaControlFrameSupport::image_action_hits(&scene)? {
        let hovered =
            MediaControlFrameSupport::render_image_fixture_scene_with_action_hover_and_sidebar(
                DEFAULT_IMAGE_FIXTURE,
                &scene,
                dark,
                Some(&action_hit.hit.action.target),
                &sidebar,
            );
        assert_hover_pixel(&normal, &hovered, &action_hit);
    }
    Ok(())
}

fn assert_code_hover(dark: bool) -> Result<(), Box<dyn std::error::Error>> {
    let scene = MediaControlFrameSupport::build_code_scene(dark)?;
    let sidebar = MediaControlFrameSupport::render_code_scene_sidebar(&scene, dark);
    let mut normal_by_scroll = BTreeMap::new();
    for action_hit in MediaControlFrameSupport::code_action_hits(&scene)? {
        assert_eq!("copy-code", action_hit.command);
        super::super::layout_tests::assert_fractional_control_extent(
            &action_hit.command,
            action_hit.hit.rect.width,
            "width",
        );
        super::super::layout_tests::assert_fractional_control_extent(
            &action_hit.command,
            action_hit.hit.rect.height,
            "height",
        );
        let scroll_y = scroll_for_hit(&action_hit);
        let normal = normal_by_scroll
            .entry(scroll_y.to_bits())
            .or_insert_with(|| {
                MediaControlFrameSupport::render_code_scene_with_scroll_action_hover_and_sidebar(
                    &scene, dark, scroll_y, None, &sidebar,
                )
            });
        let hovered =
            MediaControlFrameSupport::render_code_scene_with_scroll_action_hover_and_sidebar(
                &scene,
                dark,
                scroll_y,
                Some(&action_hit.hit.action.target),
                &sidebar,
            );
        assert_hover_pixel_at_scroll(normal, &hovered, &action_hit, scroll_y);
    }
    Ok(())
}
