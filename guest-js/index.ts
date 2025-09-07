import { invoke } from "@tauri-apps/api/core";

export async function pickCameraImage(): Promise<string> {
  return await invoke<{ imageData: string }>(
    "plugin:imagepicker|pick_camera_image",
    {
      payload: {},
    },
  ).then((r) => r.imageData);
}

export async function openDialer(phoneNumber: string): Promise<boolean> {
  return await invoke<{ success: boolean }>("plugin:imagepicker|open_dialer", {
    payload: { phoneNumber },
  }).then((r) => r.success);
}
