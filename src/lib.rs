use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::Imagepicker;
#[cfg(mobile)]
use mobile::Imagepicker;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the imagepicker APIs.
pub trait ImagepickerExt<R: Runtime> {
    fn imagepicker(&self) -> &Imagepicker<R>;
}

impl<R: Runtime, T: Manager<R>> crate::ImagepickerExt<R> for T {
    fn imagepicker(&self) -> &Imagepicker<R> {
        self.state::<Imagepicker<R>>().inner()
    }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("imagepicker")
        .invoke_handler(tauri::generate_handler![
            commands::pick_camera_image,
            commands::open_dialer
        ])
        .setup(|app, api| {
            #[cfg(mobile)]
            let imagepicker = mobile::init(app, api)?;
            #[cfg(desktop)]
            let imagepicker = desktop::init(app, api)?;
            app.manage(imagepicker);
            Ok(())
        })
        .build()
}
