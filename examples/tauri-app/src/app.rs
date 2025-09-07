use leptos::logging::{error, warn};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

#[derive(Serialize, Deserialize)]
struct PickCameraImageArgs {}

#[derive(Serialize, Deserialize)]
struct PickCameraImageResponse {
    #[serde(rename = "imageData")]
    image_data: String,
}

#[component]
pub fn App() -> impl IntoView {
    let (image_data, set_image_data) = signal(Option::<String>::None);
    let (is_picking_image, set_is_picking_image) = signal(false);

    let pick_camera_image = move |_| {
        spawn_local(async move {
            set_is_picking_image.set(true);

            let payload = PickCameraImageArgs {};
            let args =
                serde_wasm_bindgen::to_value(&serde_json::json!({ "payload": payload })).unwrap();

            match invoke("plugin:imagepicker|pick_camera_image", args).await {
                result => match serde_wasm_bindgen::from_value::<PickCameraImageResponse>(result) {
                    Ok(response) => {
                        set_image_data.set(Some(response.image_data));
                    }
                    Err(e) => {
                        error!("Failed to parse response: {:?}", e);
                    }
                },
            }

            set_is_picking_image.set(false);
        });
    };

    let open_dialer = move |_| {
        spawn_local(async move {
            let phone_number = "1234567890";
            let args = serde_wasm_bindgen::to_value(
                &serde_json::json!({ "payload": { "phoneNumber": phone_number } }),
            )
            .unwrap();

            match invoke("plugin:imagepicker|open_dialer", args).await {
                result => match serde_wasm_bindgen::from_value::<serde_json::Value>(result) {
                    Ok(_) => {
                        warn!("Dialer opened successfully");
                    }
                    Err(e) => {
                        error!("Failed to parse response: {:?}", e);
                    }
                },
            }
        });
    };

    view! {
        <main class="container">
            <h1>"Tauri Plugin Imagepicker Demo"</h1>

            <div class="row">
                <a href="https://tauri.app" target="_blank">
                    <img src="public/tauri.svg" class="logo tauri" alt="Tauri logo"/>
                </a>
                <a href="https://docs.rs/leptos/" target="_blank">
                    <img src="public/leptos.svg" class="logo leptos" alt="Leptos logo"/>
                </a>
            </div>
            <p>"Click on the Tauri and Leptos logos to learn more."</p>

            <div class="camera-section">
                <h2>"Camera Image Picker"</h2>
                <button
                    type="button"
                    on:click=pick_camera_image
                    disabled=move || is_picking_image.get()
                >
                    {move || if is_picking_image.get() { "Picking Image..." } else { "Pick Camera Image" }}
                </button>

                {move || {
                    if let Some(img_data) = image_data.get() {
                        view! {
                            <div class="image-container">
                                <h3>"Selected Image:"</h3>
                                <img
                                    src=format!("data:image/jpeg;base64,{}", img_data)
                                    alt="Captured from camera"
                                    style="max-width: 300px; max-height: 300px; border: 1px solid #ccc; margin-top: 10px;"
                                />
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <p>"No image selected"</p>
                        }.into_any()
                    }
                }}
            </div>

            <div class="dialer-section">
                <h2>"Open Dialer"</h2>
                <button
                    type="button"
                    on:click=open_dialer
                >
                    "Open Dialer"
                </button>
            </div>
        </main>
    }
}
