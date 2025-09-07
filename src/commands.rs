use tauri::{command, AppHandle, Runtime};

use crate::models::*;
use crate::ImagepickerExt;
use crate::Result;

#[command]
pub(crate) async fn pick_camera_image<R: Runtime>(
    app: AppHandle<R>,
    payload: PickCameraImageRequest,
) -> Result<PickCameraImageResponse> {
    app.imagepicker().pick_camera_image(payload).await
}

#[command]
pub(crate) async fn open_dialer<R: Runtime>(
    app: AppHandle<R>,
    payload: OpenDialerRequest,
) -> Result<OpenDialerResponse> {
    app.imagepicker().open_dialer(payload).await
}
