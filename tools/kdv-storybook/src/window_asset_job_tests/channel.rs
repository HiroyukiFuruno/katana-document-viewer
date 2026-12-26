use super::*;

#[test]
fn cancelled_asset_job_send_failure_is_normal_discard() {
    let cancel_token = std::sync::atomic::AtomicBool::new(true);

    assert!(!super::super::StorybookAssetJob::should_log_send_failure(
        &cancel_token
    ));
    assert_eq!(
        None,
        super::super::StorybookAssetJob::send_failure_log_message(
            &cancel_token,
            "sending on a closed channel"
        )
    );
}

#[test]
fn active_asset_job_send_failure_is_reported() {
    let cancel_token = std::sync::atomic::AtomicBool::new(false);

    assert!(super::super::StorybookAssetJob::should_log_send_failure(
        &cancel_token
    ));
    assert_eq!(
        Some(
            "[kdv-storybook] asset job result send failed: sending on a closed channel".to_string()
        ),
        super::super::StorybookAssetJob::send_failure_log_message(
            &cancel_token,
            "sending on a closed channel"
        )
    );
}

#[test]
fn cancelled_asset_job_discards_closed_channel_build_error() {
    let cancel_token = std::sync::atomic::AtomicBool::new(true);
    let (sender, receiver) = mpsc::channel();
    drop(receiver);

    let result = super::super::StorybookAssetJob::send_build_error(
        &sender,
        &cancel_token,
        "sending on a closed channel".to_string(),
    );

    assert!(result.is_ok());
    assert_eq!(
        None,
        super::super::StorybookAssetJob::send_failure_log_message(
            &cancel_token,
            "sending on a closed channel"
        )
    );
}

#[test]
fn active_asset_job_reports_closed_channel_build_error() {
    let cancel_token = std::sync::atomic::AtomicBool::new(false);
    let (sender, receiver) = mpsc::channel();
    drop(receiver);

    let result = super::super::StorybookAssetJob::send_build_error(
        &sender,
        &cancel_token,
        "sending on a closed channel".to_string(),
    );

    assert!(result.is_ok());
    assert_eq!(
        Some(
            "[kdv-storybook] asset job result send failed: sending on a closed channel".to_string()
        ),
        super::super::StorybookAssetJob::send_failure_log_message(
            &cancel_token,
            "sending on a closed channel"
        )
    );
}

#[test]
fn asset_job_keeps_non_channel_build_error_for_receiver() -> Result<(), mpsc::RecvError> {
    let cancel_token = std::sync::atomic::AtomicBool::new(false);
    let (sender, receiver) = mpsc::channel();

    let send_result = super::super::StorybookAssetJob::send_build_error(
        &sender,
        &cancel_token,
        "failed to render svg".to_string(),
    );
    assert!(
        send_result.is_ok(),
        "non channel build errors must be sent to the host"
    );

    assert_eq!(
        receiver.recv()?.err().as_deref(),
        Some("failed to render svg")
    );
    Ok(())
}

#[test]
fn asset_job_classifies_closed_storybook_channel_as_channel_close() {
    assert!(super::super::StorybookAssetJob::is_channel_close_error(
        "sending on a closed channel"
    ));
}

#[test]
fn asset_job_classifies_closed_asset_worker_channel_as_channel_close() {
    assert!(super::super::StorybookAssetJob::is_channel_close_error(
        "asset worker receiver disconnected"
    ));
}

#[test]
fn asset_job_keeps_render_error_as_reportable_error() {
    assert!(!super::super::StorybookAssetJob::is_channel_close_error(
        "failed to render svg"
    ));
}
