package io.github.thigovenc.upcycledeck

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.net.http.SslCertificate
import android.net.http.SslError
import android.os.Build
import android.os.Bundle
import android.view.KeyEvent
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.view.inputmethod.EditorInfo
import android.webkit.SslErrorHandler
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.EditText
import android.widget.TextView

/**
 * Asks for the agent's address once, then shows the panel full screen over TLS.
 *
 * The agent signs its own certificate, so the first connection asks the person to compare its
 * fingerprint with the one on the PC. From then on only that certificate is accepted.
 * Pairing by QR code will replace the typed address and the comparison.
 */
class MainActivity : Activity() {

    private val prefs by lazy { getSharedPreferences("upcycle", Context.MODE_PRIVATE) }
    private var webView: WebView? = null
    private var trustDialog: AlertDialog? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // A desk panel stays on while the app is open.
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)

        val saved = prefs.getString(KEY_ADDRESS, null)?.let(AgentAddress::normalize)
        if (saved != null) showPanel(saved) else showSetup(null, null)
    }

    // ------------------------------------------------------------------ setup screen

    private fun showSetup(prefill: String?, message: String?) {
        destroyWebView()
        setContentView(R.layout.activity_setup)
        showSystemBars() // needs the content view: before it, Android 11+ has no insets controller

        val address = findViewById<EditText>(R.id.address)
        val error = findViewById<TextView>(R.id.error)
        val connect = findViewById<Button>(R.id.connect)

        prefill?.let { address.setText(it.removePrefix("https://")) }
        if (message != null) {
            error.text = message
            error.visibility = View.VISIBLE
        }

        val submit = {
            val base = AgentAddress.normalize(address.text.toString())
            if (base == null) {
                error.text = getString(R.string.setup_invalid)
                error.visibility = View.VISIBLE
            } else {
                prefs.edit().putString(KEY_ADDRESS, base).apply()
                showPanel(base)
            }
        }
        connect.setOnClickListener { submit() }
        address.setOnEditorActionListener { _, actionId, event ->
            val enter = event?.keyCode == KeyEvent.KEYCODE_ENTER && event.action == KeyEvent.ACTION_DOWN
            if (actionId == EditorInfo.IME_ACTION_GO || enter) {
                submit()
                true
            } else {
                false
            }
        }
    }

    // ------------------------------------------------------------------ panel

    @SuppressLint("SetJavaScriptEnabled")
    private fun showPanel(base: String) {
        destroyWebView()
        val view = WebView(this).apply {
            setBackgroundColor(getColor(R.color.retro_bg))
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.mediaPlaybackRequiresUserGesture = false
            webViewClient = object : WebViewClient() {
                override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
                    if (view === webView && request.isForMainFrame) {
                        showSetup(base, getString(R.string.setup_unreachable, base.removePrefix("https://")))
                    }
                }

                // The network security config trusts no authority, so every certificate ends up here.
                override fun onReceivedSslError(view: WebView, handler: SslErrorHandler, error: SslError) {
                    val fingerprint = encoded(error.certificate)?.let(Fingerprint::of)
                    when {
                        view !== webView || fingerprint == null || trustDialog != null -> handler.cancel()
                        fingerprint == prefs.getString(KEY_FINGERPRINT, null) -> handler.proceed()
                        else -> askToTrust(base, fingerprint, handler)
                    }
                }

                // Keep the panel inside the app; anything else opens nowhere.
                override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean =
                    !request.url.toString().startsWith("$base/")
            }
        }
        webView = view
        setContentView(view)
        hideSystemBars()
        // Check the certificate again on every start instead of reusing an earlier answer.
        view.clearSslPreferences()
        view.loadUrl("$base/panel/")
    }

    private fun askToTrust(base: String, fingerprint: String, handler: SslErrorHandler) {
        val changed = prefs.contains(KEY_FINGERPRINT)
        trustDialog = AlertDialog.Builder(this)
            .setTitle(if (changed) R.string.trust_changed_title else R.string.trust_title)
            .setMessage(getString(if (changed) R.string.trust_changed_message else R.string.trust_message, fingerprint))
            .setCancelable(false)
            .setPositiveButton(R.string.trust_accept) { _, _ ->
                trustDialog = null
                prefs.edit().putString(KEY_FINGERPRINT, fingerprint).apply()
                handler.proceed()
            }
            .setNegativeButton(R.string.trust_refuse) { _, _ ->
                trustDialog = null
                handler.cancel()
                showSetup(base, getString(R.string.setup_untrusted))
            }
            .show()
    }

    /** The certificate's DER bytes. Before Android 10 they are only reachable through the saved state. */
    private fun encoded(certificate: SslCertificate): ByteArray? =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            certificate.x509Certificate?.encoded
        } else {
            SslCertificate.saveState(certificate)?.getByteArray("x509-certificate")
        }

    private fun destroyWebView() {
        trustDialog?.dismiss()
        trustDialog = null
        webView?.let {
            it.stopLoading()
            it.destroy()
        }
        webView = null
    }

    // ------------------------------------------------------------------ full screen

    private fun hideSystemBars() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.setDecorFitsSystemWindows(false)
            window.insetsController?.let {
                it.hide(WindowInsets.Type.systemBars())
                it.systemBarsBehavior = WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            }
        } else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = (
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                    or View.SYSTEM_UI_FLAG_FULLSCREEN
                    or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    or View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                    or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                )
        }
    }

    private fun showSystemBars() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.setDecorFitsSystemWindows(true)
            window.insetsController?.show(WindowInsets.Type.systemBars())
        } else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_VISIBLE
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus && webView != null) hideSystemBars()
    }

    // ------------------------------------------------------------------ lifecycle

    /** Back from the panel goes to the address screen; back from there closes the app. */
    @Deprecated("Still the simplest hook for a plain Activity on API 24+")
    override fun onBackPressed() {
        if (webView != null) {
            showSetup(prefs.getString(KEY_ADDRESS, null), null)
        } else {
            @Suppress("DEPRECATION")
            super.onBackPressed()
        }
    }

    override fun onResume() {
        super.onResume()
        webView?.onResume()
    }

    override fun onPause() {
        webView?.onPause()
        super.onPause()
    }

    override fun onDestroy() {
        destroyWebView()
        super.onDestroy()
    }

    private companion object {
        const val KEY_ADDRESS = "agent_address"
        const val KEY_FINGERPRINT = "agent_fingerprint"
    }
}
