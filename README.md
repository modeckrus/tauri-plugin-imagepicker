# Tauri Plugin Imagepicker

A Tauri v2 plugin for picking images from camera using system intents on mobile platforms.

## Features

- 📱 **Mobile-first**: Designed specifically for Android and iOS mobile applications
- 📸 **Camera Integration**: Pick images directly from device camera using system intents
- 🔒 **No Permissions Required**: Uses system intents, no need for camera permissions in your app
- 📦 **Base64 Output**: Returns image data as base64 encoded string for easy handling
- 🎯 **Simple API**: Single command interface for camera image picking
- ✅ **Working Implementation**: Fully functional Android implementation with proper activity lifecycle handling

## Supported Platforms

- ✅ **Android**: Uses `MediaStore.ACTION_IMAGE_CAPTURE` intent with dedicated camera activity for proper lifecycle handling
- 🚧 **iOS**: Planned for future implementation
- ❌ **Desktop**: Not supported (mobile-only plugin)

## Installation

Add the plugin to your Tauri project:

```bash
# Add to Cargo.toml
cargo add tauri-plugin-imagepicker

# Install JavaScript API
npm install tauri-plugin-imagepicker-api
```

## Setup

### Rust Integration

Add the plugin to your Tauri application in `src/lib.rs`:

```rust
use tauri_plugin_imagepicker;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_imagepicker::init())
        // ... other plugins
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### Permissions Configuration

Add the plugin permissions to your capabilities file:

**For desktop and mobile (`src-tauri/capabilities/default.json`):**
```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Capability for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "opener:default",
    "imagepicker:default"
  ]
}
```

**Or create a separate mobile capabilities file (`src-tauri/capabilities/mobile.json`):**
```json
{
  "$schema": "../gen/schemas/mobile-schema.json",
  "identifier": "mobile",
  "description": "Capability for mobile platforms",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "imagepicker:default"
  ]
}
```

### Android Configuration

For Android support, you need to add the following to your Android manifest. This is automatically handled when using Tauri's build system, but if you need to customize it:

**Add to `android/app/src/main/AndroidManifest.xml` (inside `<manifest>` tag):**
```xml
<!-- Required for Android 11+ to query camera apps -->
<queries>
    <intent>
        <action android:name="android.media.action.IMAGE_CAPTURE" />
    </intent>
</queries>
```

**Note:** The plugin automatically registers its camera activity in the manifest, so no additional activity declarations are needed.

## Integration Guide for Tauri + Leptos

This section provides step-by-step instructions for integrating the imagepicker plugin into a Tauri application using Leptos frontend.

### 1. Project Setup

First, create a new Tauri project or use an existing one:

```bash
cargo create-tauri-app --template leptos my-camera-app
cd my-camera-app
```

### 2. Add Plugin Dependencies

**Add to `src-tauri/Cargo.toml`:**
```toml
[dependencies]
tauri-plugin-imagepicker = { git = "https://github.com/your-repo/tauri-plugin-imagepicker" }
# ... other dependencies
```

**Add to frontend `Cargo.toml`:**
```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde-wasm-bindgen = "0.6"
wasm-bindgen = "0.2"
# ... other leptos dependencies
```

### 3. Configure Tauri Plugin

**Update `src-tauri/src/lib.rs`:**
```rust
use tauri_plugin_imagepicker;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_imagepicker::init())
        // ... other plugins
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### 4. Frontend Implementation

**Create a camera component (`src/camera.rs`):**
```rust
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
pub fn CameraImagePicker() -> impl IntoView {
    let (image_data, set_image_data) = signal(Option::<String>::None);
    let (is_picking_image, set_is_picking_image) = signal(false);
    let (error_message, set_error_message) = signal(Option::<String>::None);

    let pick_camera_image = move |_| {
        spawn_local(async move {
            set_is_picking_image.set(true);
            set_error_message.set(None);

            let payload = PickCameraImageArgs {};
            let args = serde_wasm_bindgen::to_value(&serde_json::json!({ "payload": payload })).unwrap();

            match invoke("plugin:imagepicker|pick_camera_image", args).await {
                result => match serde_wasm_bindgen::from_value::<PickCameraImageResponse>(result) {
                    Ok(response) => {
                        set_image_data.set(Some(response.image_data));
                        set_error_message.set(None);
                    }
                    Err(e) => {
                        set_error_message.set(Some(format!("Failed to pick image: {:?}", e)));
                    }
                },
            }

            set_is_picking_image.set(false);
        });
    };

    view! {
        <div class="camera-picker">
            <h2>"Camera Image Picker"</h2>
            
            <button
                type="button"
                on:click=pick_camera_image
                disabled=move || is_picking_image.get()
                class="camera-button"
            >
                {move || if is_picking_image.get() { "Picking Image..." } else { "Pick Camera Image" }}
            </button>

            {move || {
                if let Some(error) = error_message.get() {
                    view! {
                        <div class="error-message">
                            <p style="color: red;">{error}</p>
                        </div>
                    }.into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}

            {move || {
                if let Some(img_data) = image_data.get() {
                    view! {
                        <div class="image-container">
                            <h3>"Captured Image:"</h3>
                            <img
                                src=format!("data:image/jpeg;base64,{}", img_data)
                                alt="Captured from camera"
                                style="max-width: 300px; max-height: 300px; border: 2px solid #ccc; border-radius: 8px; margin-top: 10px;"
                            />
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <p>"No image captured yet"</p>
                    }.into_any()
                }
            }}
        </div>
    }
}
```

**Use in your main app (`src/app.rs`):**
```rust
use leptos::prelude::*;
mod camera;
use camera::CameraImagePicker;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <main class="container">
            <h1>"My Camera App"</h1>
            <CameraImagePicker />
        </main>
    }
}
```

### 5. Build and Test

**For development:**
```bash
# Terminal 1: Start frontend dev server
trunk serve

# Terminal 2: Run Tauri in dev mode
npm run tauri android dev
```

**For production build:**
```bash
npm run tauri android build
```

### 6. Common Integration Issues

**Permission Error:**
- Ensure `imagepicker:default` is in your capabilities file
- Check that capabilities file is properly referenced in `tauri.conf.json`

**Build Errors:**
- Make sure all dependencies are added to both frontend and backend Cargo.toml
- Verify that the plugin is properly imported in `lib.rs`

**Runtime Errors:**
- Check Android device/emulator has camera functionality
- Ensure camera app is installed on the device
- Verify network connectivity if testing on emulator

## Usage

### JavaScript/TypeScript

```javascript
import { pickCameraImage } from "tauri-plugin-imagepicker-api";

// Pick an image from camera
try {
  const imageData = await pickCameraImage();
  
  // imageData is a base64 encoded string
  const imageUrl = `data:image/jpeg;base64,${imageData}`;
  
  // Display the image
  const img = document.getElementById('my-image');
  img.src = imageUrl;
  
  // Or send to server
  const response = await fetch('/api/upload', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ image: imageData })
  });
} catch (error) {
  console.error('Failed to pick image:', error);
}
```

### React Example

```jsx
import React, { useState } from 'react';
import { pickCameraImage } from "tauri-plugin-imagepicker-api";

function ImagePicker() {
  const [image, setImage] = useState(null);
  const [loading, setLoading] = useState(false);

  const handlePickImage = async () => {
    setLoading(true);
    try {
      const imageData = await pickCameraImage();
      setImage(`data:image/jpeg;base64,${imageData}`);
    } catch (error) {
      console.error('Error picking image:', error);
      alert('Failed to pick image');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div>
      <button 
        onClick={handlePickImage} 
        disabled={loading}
      >
        {loading ? 'Picking Image...' : 'Pick Camera Image'}
      </button>
      
      {image && (
        <div>
          <h3>Selected Image:</h3>
          <img 
            src={image} 
            alt="Picked from camera" 
            style={{ maxWidth: '300px', maxHeight: '300px' }}
          />
        </div>
      )}
    </div>
  );
}
```

## API Reference

### `pickCameraImage()`

Opens the device camera to capture an image.

**Returns:** `Promise<string>`
- Resolves with base64 encoded image data (JPEG format)
- Rejects if user cancels or error occurs

**Example:**
```javascript
const imageData = await pickCameraImage();
```

## How It Works

### Android Implementation

The plugin uses a dedicated `CameraActivity` that handles the camera capture process:

1. Creates a transparent activity to manage camera lifecycle
2. Launches `MediaStore.ACTION_IMAGE_CAPTURE` intent using `startActivityForResult`
3. Receives the captured image as a bitmap in `onActivityResult`
4. Converts bitmap to base64 encoded JPEG (90% quality)
5. Returns the base64 string to JavaScript via callback
6. Automatically cleans up and closes the camera activity

**Key Benefits:**
- No camera permissions required in your app manifest
- Uses the system's native camera interface
- Proper Android activity lifecycle handling
- Automatic handling of camera availability
- Compressed JPEG output for efficient transfer
- Works around Tauri plugin lifecycle limitations

### No Permissions Required

This plugin intentionally uses system intents instead of direct camera access, which means:

- ✅ No `CAMERA` permission needed in AndroidManifest.xml
- ✅ No runtime permission requests
- ✅ System handles camera access and user consent
- ✅ Works with any camera app installed on device

## Development

### Building the Plugin

```bash
# Build Rust plugin
cargo build

# Build JavaScript API
npm run build
```

### Running the Example

```bash
cd examples/tauri-app

# Install dependencies
npm install

# Run on Android
npm run tauri android dev

# Build for Android
npm run tauri android build
```

## Troubleshooting

### "Camera not available" Error

This error occurs when:
- Device has no camera hardware
- No camera app is installed to handle `ACTION_IMAGE_CAPTURE`
- Camera is being used by another app
- Android 11+ package visibility restrictions (resolved with `<queries>` in manifest)

### Image Quality

The plugin returns compressed JPEG images. The compression level is set to 90% to balance quality and file size. For different quality requirements, consider processing the image on the server side.

### Large Images

Camera images can be large. Consider:
- Implementing loading states in your UI
- Adding progress indicators for uploads
- Compressing images further if needed

## Architecture Notes

### Android Activity Lifecycle Handling

The plugin implements a custom solution to work around Tauri's plugin lifecycle limitations:

- **Problem**: Tauri plugins are initialized after the main activity reaches `RESUMED` state
- **Issue**: `ActivityResultLauncher.register()` must be called before `STARTED` state
- **Solution**: Uses a separate `CameraActivity` that can properly handle `startActivityForResult`

### Implementation Details

- `CameraActivity`: Transparent activity that launches camera and handles results
- Callback-based communication between activity and plugin
- Automatic cleanup of resources and activity lifecycle
- Error handling for edge cases (no camera, user cancellation, etc.)

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License.

## Roadmap

- [ ] iOS implementation using UIImagePickerController
- [ ] Gallery/photo library picker option
- [ ] Image compression quality options
- [ ] Multiple image selection
- [ ] Video capture support
- [ ] File-based storage option (alternative to base64)
- [ ] Image metadata preservation
- [ ] Custom camera UI integration