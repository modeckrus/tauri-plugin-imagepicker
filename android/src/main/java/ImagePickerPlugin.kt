package com.modeck.imagepicker

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.provider.MediaStore
import android.util.Base64
import android.util.Log
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import app.tauri.plugin.Invoke
import java.io.ByteArrayOutputStream

@InvokeArg
class PickCameraImageArgs {
    // No additional arguments needed for camera intent
}

@InvokeArg
class OpenDialerArgs {
    lateinit var phoneNumber: String
}

class CameraActivity : Activity() {
    companion object {
        const val CAMERA_REQUEST_CODE = 1001
        var pendingCallback: ((Bitmap?) -> Unit)? = null

        fun startCamera(context: Context, callback: (Bitmap?) -> Unit) {
            pendingCallback = callback
            val intent = Intent(context, CameraActivity::class.java)
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            context.startActivity(intent)
        }
    }

    override fun onResume() {
        super.onResume()

        val cameraIntent = Intent(MediaStore.ACTION_IMAGE_CAPTURE)
        if (cameraIntent.resolveActivity(packageManager) != null) {
            startActivityForResult(cameraIntent, CAMERA_REQUEST_CODE)
        } else {
            pendingCallback?.invoke(null)
            finish()
        }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)

        if (requestCode == CAMERA_REQUEST_CODE) {
            var bitmap: Bitmap? = null

            if (resultCode == RESULT_OK && data != null) {
                bitmap = data.extras?.get("data") as? Bitmap
            }

            pendingCallback?.invoke(bitmap)
            pendingCallback = null
            finish()
        }
    }
}

@TauriPlugin
class ImagepickerPlugin(private val activity: Activity): Plugin(activity) {
    companion object {
        private const val TAG = "ImagepickerPlugin"
    }

    @Command
    fun pickCameraImage(invoke: Invoke) {
        try {
            Log.d(TAG, "Starting camera capture...")

            CameraActivity.startCamera(activity) { bitmap ->
                if (bitmap != null) {
                    try {
                        Log.d(TAG, "Bitmap received, converting to base64...")
                        val base64Image = bitmapToBase64(bitmap)

                        val ret = JSObject()
                        ret.put("imageData", base64Image)
                        invoke.resolve(ret)
                        Log.d(TAG, "Image processed successfully")
                    } catch (e: Exception) {
                        Log.e(TAG, "Error processing camera image", e)
                        invoke.reject("Error processing camera image: ${e.message}")
                    }
                } else {
                    Log.w(TAG, "Camera operation cancelled or failed")
                    invoke.reject("Camera operation cancelled or failed")
                }
            }
        } catch (e: Exception) {
            Log.e(TAG, "Error picking camera image", e)
            invoke.reject("Error picking camera image: ${e.message}")
        }
    }

    @Command
    fun openDialer(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(OpenDialerArgs::class.java)
            val phoneNumber = args.phoneNumber

            Log.d(TAG, "Opening dialer with phone number: $phoneNumber")

            val dialIntent = Intent(Intent.ACTION_DIAL)
            dialIntent.data = android.net.Uri.parse("tel:$phoneNumber")
            dialIntent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)

            val resolveInfoList = activity.packageManager.queryIntentActivities(dialIntent, 0)
            if (resolveInfoList.isNotEmpty()) {
                Log.d(TAG, "Available apps for ACTION_DIAL: ${resolveInfoList.map { it.activityInfo.packageName }}")
                activity.startActivity(dialIntent)

                val ret = JSObject()
                ret.put("success", true)
                invoke.resolve(ret)
                Log.d(TAG, "Dialer opened successfully")
            } else {
                Log.w(TAG, "No dialer app available. Checked apps: ${resolveInfoList.map { it.activityInfo.packageName }}")
                invoke.reject("No dialer app available")
            }
        } catch (e: Exception) {
            Log.e(TAG, "Error opening dialer", e)
            invoke.reject("Error opening dialer: ${e.message}")
        }
    }

    private fun bitmapToBase64(bitmap: Bitmap): String {
        val outputStream = ByteArrayOutputStream()
        bitmap.compress(Bitmap.CompressFormat.JPEG, 90, outputStream)
        val imageBytes = outputStream.toByteArray()
        return Base64.encodeToString(imageBytes, Base64.DEFAULT)
    }
}
