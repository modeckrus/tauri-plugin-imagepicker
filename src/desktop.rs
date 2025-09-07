use serde::de::DeserializeOwned;
use tauri::{plugin::PluginApi, AppHandle, Runtime};

use crate::models::*;

pub fn init<R: Runtime, C: DeserializeOwned>(
    app: &AppHandle<R>,
    _api: PluginApi<R, C>,
) -> crate::Result<Imagepicker<R>> {
    Ok(Imagepicker(app.clone()))
}

/// Access to the imagepicker APIs.
pub struct Imagepicker<R: Runtime>(AppHandle<R>);

impl<R: Runtime> Imagepicker<R> {
    pub async fn pick_camera_image(
        &self,
        _payload: PickCameraImageRequest,
    ) -> crate::Result<PickCameraImageResponse> {
        // Desktop implementation not supported
        Err(crate::Error::Io(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Camera image picking is not supported on desktop",
        )))
    }

    pub async fn open_dialer(
        &self,
        _payload: OpenDialerRequest,
    ) -> crate::Result<OpenDialerResponse> {
        // Desktop implementation not supported
        Err(crate::Error::Io(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Dialer opening is not supported on desktop",
        )))
    }
}
