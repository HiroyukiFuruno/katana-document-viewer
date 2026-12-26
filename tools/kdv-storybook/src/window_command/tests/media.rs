use super::support::{media_control_button_label, media_control_target, storybook};
use crate::window_host_event::StorybookHostEvent;
use katana_document_viewer::{
    DiagramViewportState, ImageControlAction, ImageControlCommand, ViewerCommand,
    ViewerCommandFactory, ViewerMediaControlKind,
};

#[test]
fn code_copy_host_command_refreshes_scene() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook("katana/sample_basic.md");
    storybook.update_scene(1000, 900)?;
    let target = media_control_target(&storybook, ViewerMediaControlKind::Code, "copy-code")?;
    let command = ViewerCommandFactory::code_control_from_action(target.clone(), "copy-code")
        .ok_or_else(|| std::io::Error::other("missing code host command"))?;

    assert!(storybook.apply_viewer_command(&command));
    assert!(storybook.copied_code_node_ids.contains(&target.node_id.0));
    assert!(
        storybook.scene.is_none(),
        "code copy must invalidate scene so KUC receives copied state"
    );
    assert_eq!("host", storybook.last_command_label);

    storybook.update_scene(1000, 900)?;
    assert_eq!(
        "✓",
        media_control_button_label(
            &storybook,
            ViewerMediaControlKind::Code,
            "copy-code",
            &target.node_id.0,
        )?
    );
    Ok(())
}

#[test]
fn code_copy_keeps_pending_asset_job() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook("katana/sample.md");
    storybook.update_scene(1000, 900)?;
    let pending_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing")?
        .key()
        .clone();
    let target = media_control_target(&storybook, ViewerMediaControlKind::Code, "copy-code")?;
    let command = ViewerCommandFactory::code_control_from_action(target, "copy-code")
        .ok_or_else(|| std::io::Error::other("missing code host command"))?;

    assert!(storybook.apply_viewer_command(&command));

    let preserved_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job must stay pending after code copy")?
        .key()
        .clone();
    assert_eq!(pending_key, preserved_key);
    assert!(
        storybook.scene.is_none(),
        "code copy still rebuilds scene so KUC receives copied state"
    );
    Ok(())
}

#[path = "media/diagram.rs"]
mod diagram;
#[path = "media/image.rs"]
mod image;
