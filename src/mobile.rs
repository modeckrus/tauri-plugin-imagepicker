use serde::de::DeserializeOwned;
use tauri::{
    plugin::{PluginApi, PluginHandle},
    AppHandle, Runtime,
};

use crate::models::*;

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_imagepicker);

// initializes the Kotlin or Swift plugin classes
pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> crate::Result<Imagepicker<R>> {
    #[cfg(target_os = "android")]
    let handle = api.register_android_plugin("com.modeck.imagepicker", "ImagepickerPlugin")?;
    #[cfg(target_os = "ios")]
    let handle = api.register_ios_plugin(init_plugin_imagepicker)?;
    Ok(Imagepicker(handle))
}

/// Access to the imagepicker APIs.
pub struct Imagepicker<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Imagepicker<R> {
    pub async fn pick_camera_image(
        &self,
        payload: PickCameraImageRequest,
    ) -> crate::Result<PickCameraImageResponse> {
        self.0
            .run_mobile_plugin("pickCameraImage", payload)
            .map_err(Into::into)
    }

    pub async fn open_dialer(
        &self,
        payload: OpenDialerRequest,
    ) -> crate::Result<OpenDialerResponse> {
        self.0
            .run_mobile_plugin("openDialer", payload)
            .map_err(Into::into)
    }
}
