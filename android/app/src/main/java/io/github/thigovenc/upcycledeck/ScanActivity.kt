@file:Suppress("DEPRECATION") // The first camera API is the one that works the same on every old phone.

package io.github.thigovenc.upcycledeck

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.ImageFormat
import android.hardware.Camera
import android.os.Bundle
import android.os.Handler
import android.os.HandlerThread
import android.os.Looper
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.TextView
import kotlin.math.max

/** Shows the camera until it sees the agent's QR code, then returns its text in [EXTRA_TEXT]. */
class ScanActivity : Activity(), SurfaceHolder.Callback {

    private val main = Handler(Looper.getMainLooper())
    private lateinit var surface: SurfaceView
    private lateinit var hint: TextView
    private var decoder: HandlerThread? = null
    private var camera: Camera? = null
    private var surfaceReady = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        setContentView(R.layout.activity_scan)
        surface = findViewById(R.id.camera)
        hint = findViewById(R.id.scan_hint)
        findViewById<View>(R.id.scan_cancel).setOnClickListener { finish() }
        surface.holder.addCallback(this)
        if (savedInstanceState == null && !allowed()) {
            requestPermissions(arrayOf(Manifest.permission.CAMERA), 0)
        }
    }

    private fun allowed() = checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, results: IntArray) {
        if (allowed()) start() else hint.setText(R.string.scan_denied)
    }

    override fun onResume() {
        super.onResume()
        start()
    }

    override fun onPause() {
        stop()
        super.onPause()
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        surfaceReady = true
        start()
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) = Unit

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        surfaceReady = false
        stop()
    }

    private fun start() {
        if (camera != null || !surfaceReady || !allowed()) return
        try {
            val id = backCamera() ?: return hint.setText(R.string.scan_no_camera)
            open(id)
        } catch (_: Exception) { // Camera drivers fail in many ways: busy, disabled, broken.
            stop()
            hint.setText(R.string.scan_no_camera)
        }
    }

    private fun backCamera(): Int? {
        val info = Camera.CameraInfo()
        val ids = 0 until Camera.getNumberOfCameras()
        return ids.firstOrNull {
            Camera.getCameraInfo(it, info)
            info.facing == Camera.CameraInfo.CAMERA_FACING_BACK
        } ?: ids.firstOrNull()
    }

    private fun open(id: Int) {
        val camera = Camera.open(id).also { this.camera = it }
        val parameters = camera.parameters
        // Enough detail for the code without making an old processor suffer.
        val size = parameters.supportedPreviewSizes.filter { it.width <= 1280 }.maxByOrNull { it.width * it.height }
            ?: parameters.previewSize
        parameters.setPreviewSize(size.width, size.height)
        parameters.previewFormat = ImageFormat.NV21
        val focus = parameters.supportedFocusModes.orEmpty()
        listOf(Camera.Parameters.FOCUS_MODE_CONTINUOUS_PICTURE, Camera.Parameters.FOCUS_MODE_CONTINUOUS_VIDEO)
            .firstOrNull { it in focus }?.let { parameters.focusMode = it }
        camera.parameters = parameters

        // The activity is always in portrait.
        val info = Camera.CameraInfo().also { Camera.getCameraInfo(id, it) }
        val front = info.facing == Camera.CameraInfo.CAMERA_FACING_FRONT
        val degrees = if (front) (360 - info.orientation) % 360 else info.orientation
        camera.setDisplayOrientation(degrees)
        if (degrees % 180 == 0) fill(size.width, size.height) else fill(size.height, size.width)

        camera.setPreviewDisplay(surface.holder)
        val thread = HandlerThread("qr").also { it.start() }
        decoder = thread
        val worker = Handler(thread.looper)
        // A single buffer: the next frame only arrives after this one was examined.
        camera.addCallbackBuffer(ByteArray(size.width * size.height * ImageFormat.getBitsPerPixel(ImageFormat.NV21) / 8))
        camera.setPreviewCallbackWithBuffer { frame, source ->
            worker.post {
                val text = QrDecoder.decode(frame, size.width, size.height)
                main.post { if (source === this.camera) examined(source, frame, text) }
            }
        }
        camera.startPreview()
        hint.setText(R.string.scan_hint)
        if (parameters.focusMode == Camera.Parameters.FOCUS_MODE_AUTO) refocus(camera)
    }

    private fun examined(camera: Camera, frame: ByteArray, text: String?) {
        if (text == null) {
            camera.addCallbackBuffer(frame)
        } else if (PairingLink.parse(text) == null) {
            hint.setText(R.string.scan_other)
            camera.addCallbackBuffer(frame)
        } else {
            setResult(RESULT_OK, Intent().putExtra(EXTRA_TEXT, text))
            finish()
        }
    }

    private fun refocus(camera: Camera) {
        if (camera !== this.camera) return
        runCatching { camera.autoFocus(null) }
        main.postDelayed({ refocus(camera) }, 2000)
    }

    /** Covers the screen without stretching the picture. */
    private fun fill(width: Int, height: Int) {
        val parent = surface.parent as View
        val scale = max(parent.width.toFloat() / width, parent.height.toFloat() / height)
        val params = surface.layoutParams as FrameLayout.LayoutParams
        params.width = (width * scale).toInt()
        params.height = (height * scale).toInt()
        surface.layoutParams = params
    }

    private fun stop() {
        camera?.let {
            it.setPreviewCallbackWithBuffer(null)
            it.stopPreview()
            it.release()
        }
        camera = null
        decoder?.quit()
        decoder = null
    }

    companion object {
        const val EXTRA_TEXT = "text"
    }
}
