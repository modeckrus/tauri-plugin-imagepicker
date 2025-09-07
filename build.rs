const COMMANDS: &[&str] = &["pick_camera_image", "open_dialer"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .ios_path("ios")
        .build();
}
