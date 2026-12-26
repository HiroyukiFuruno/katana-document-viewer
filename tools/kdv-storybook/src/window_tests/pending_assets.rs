use super::*;

#[test]
fn preview_scroll_does_not_start_new_asset_job_for_completed_loaded_scene()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;
    let key = asset_key_for_scroll(&storybook, 0.0);
    let scene = storybook.scene.clone().ok_or("scene missing")?;
    storybook.loaded_asset_job_keys.push(key.clone());
    storybook
        .loaded_asset_scenes
        .push(StorybookLoadedAssetScene {
            key,
            scope_key: scene.asset_request_key.clone(),
            scene,
        });
    storybook.asset_job = None;

    assert!(storybook.apply_preview_scroll(-1.0, 900));
    storybook.start_asset_job_for_current_viewport(1000, 900);

    assert!(storybook.asset_job.is_none());
    Ok(())
}

#[test]
fn preview_scroll_keeps_pending_asset_job_identity() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/drawio/basic/03-basic-flow.drawio"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;
    let pending_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing")?
        .key()
        .clone();

    storybook.scroll_y = 1200.0;
    storybook.start_asset_job_for_current_viewport(1000, 900);

    let scrolled_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing after scroll")?
        .key()
        .clone();

    assert_eq!(pending_key, scrolled_key);
    assert_eq!(
        asset_key_for_fixture_scroll(
            &storybook,
            "katana/drawio/basic/03-basic-flow.drawio",
            1200.0
        ),
        scrolled_key
    );
    Ok(())
}

#[test]
fn interaction_setting_toggles_keep_pending_asset_job() -> Result<(), Box<dyn std::error::Error>> {
    for case in [
        InteractionSettingCase::new(StorybookSettingsField::Hover, false),
        InteractionSettingCase::new(StorybookSettingsField::Selection, true),
        InteractionSettingCase::new(StorybookSettingsField::ImageControls, true),
        InteractionSettingCase::new(StorybookSettingsField::DiagramControls, true),
        InteractionSettingCase::new(StorybookSettingsField::CodeControls, true),
    ] {
        let mut storybook = StorybookWindow::new(
            StorybookArgs::default(),
            catalog_with("katana/sample_diagrams.md"),
            PreviewBuilder::default(),
        );
        storybook.update_frame_size(1000, 900);
        storybook.update_scene(1000, 900)?;
        let pending_key = storybook
            .asset_job
            .as_ref()
            .ok_or("asset job missing")?
            .key()
            .clone();

        assert!(storybook.apply_settings_field(case.field, 1000, 900)?);

        let preserved_key = storybook
            .asset_job
            .as_ref()
            .ok_or("asset job must stay pending after interaction setting toggle")?
            .key()
            .clone();
        assert_eq!(pending_key, preserved_key, "{:?}", case.field);
        if case.rebuilds_scene {
            assert!(
                storybook.scene.is_none(),
                "interaction setting still rebuilds scene so KUC receives visible control state: {:?}",
                case.field
            );
        }
    }
    Ok(())
}

#[test]
fn click_only_text_selection_does_not_poison_scroll_redraw_path()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;

    assert!(storybook.apply_text_selection_drag_for_smoke((640.0, 240.0), (640.0, 240.0)));

    assert_eq!(
        (None, None),
        storybook.text_selection_for_tests(),
        "plain clicks must not leave an empty selection that disables cached scroll redraw"
    );
    Ok(())
}
