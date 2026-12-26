use super::*;

#[test]
fn asset_job_streams_partial_scene_before_completion() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = temp_markdown_fixture(
        "tmp/streaming-diagrams.md",
        "\
```mermaid
graph TD
  A --> B
```

```mermaid
graph TD
  C --> D
```",
    )?;
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![fixture],
        },
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1280, 720);
    storybook.update_scene(1280, 720)?;
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;

    assert!(scene.asset_request_count >= 2);
    assert!(node_role_count(scene.tree.root(), "media-pending") >= 2);

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut saw_partial = false;
    let mut saw_complete = false;
    while Instant::now() < deadline {
        if storybook.apply_asset_job()? {
            let scene = storybook.scene.as_ref().ok_or("scene missing")?;
            if storybook.asset_job.is_some() {
                saw_partial = true;
                assert!(scene.loaded_asset_count + scene.failed_asset_count >= 1);
                assert!(scene.asset_request_count >= 1);
            } else {
                saw_complete = true;
                assert_eq!(0, scene.asset_request_count);
                break;
            }
        }
        std::thread::yield_now();
    }

    assert!(
        saw_partial,
        "asset job did not stream an intermediate scene"
    );
    assert!(saw_complete, "asset job did not complete before deadline");
    Ok(())
}

#[test]
fn active_asset_job_key_survives_scroll_change() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/drawio/basic/03-basic-flow.drawio"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;
    let stale_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing")?
        .key()
        .clone();

    storybook.scroll_y = 1200.0;
    let current_key = asset_key_for_fixture_scroll(
        &storybook,
        "katana/drawio/basic/03-basic-flow.drawio",
        storybook.scroll_y,
    );
    assert_eq!(stale_key, current_key);

    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let _changed = storybook.apply_asset_job()?;
        if let Some(job) = storybook.asset_job.as_ref() {
            assert_eq!(&current_key, job.key());
        } else {
            return Ok(());
        }
        std::thread::yield_now();
    }

    Err("asset job did not complete after scroll changed".into())
}

#[test]
fn interaction_setting_toggles_preserve_pending_asset_job() -> Result<(), Box<dyn std::error::Error>>
{
    for field in [
        StorybookSettingsField::Hover,
        StorybookSettingsField::Selection,
        StorybookSettingsField::ImageControls,
        StorybookSettingsField::DiagramControls,
        StorybookSettingsField::CodeControls,
    ] {
        let mut storybook = StorybookWindow::new(
            StorybookArgs::default(),
            catalog_with("katana/sample_diagrams.md"),
            PreviewBuilder::default(),
        );
        storybook.update_frame_size(1000, 900);
        storybook.update_scene(1000, 900)?;
        let before_key = storybook
            .asset_job
            .as_ref()
            .ok_or("asset job missing before settings toggle")?
            .key()
            .clone();

        assert!(storybook.apply_settings_field(field, 1000, 900)?);

        let after_key = storybook
            .asset_job
            .as_ref()
            .ok_or("interaction setting toggle must not drop pending asset job")?
            .key()
            .clone();
        assert_eq!(
            before_key, after_key,
            "interaction setting toggle must keep the same asset job key: {field:?}"
        );
    }
    Ok(())
}
