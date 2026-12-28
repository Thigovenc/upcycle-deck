package io.github.thigovenc.upcycledeck

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.content.Intent
import android.net.Uri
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
import android.webkit.CookieManager
import android.webkit.SslErrorHandler
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.EditText
import android.widget.TextView

/**
 * Pairs with the agent once, then shows its panel full screen over TLS.
 *
 * The QR code on the PC carries the address, a one-time code and the fingerprint of the agent's
 * certificate. Without a camera the first two are typed and the person compares the fingerprint.
 * The code is exchanged for a key, kept here and sent only to the PC with that certificate.
 */
class MainActivity : Activity() {

    private val prefs by lazy { getSharedPreferences("upcycle", Context.MODE_PRIVATE) }
    private var webView: WebView? = null
    private var trustDialog: AlertDialog? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // A desk panel stays on while the app is open.
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)

        val address = prefs.getString(KEY_ADDRESS, null)?.let(AgentAddress::normalize)
        val fingerprint = prefs.getString(KEY_FINGERPRINT, null)
        if (address != null && fingerprint != null && prefs.contains(KEY_KEY)) {
            showPanel(Target(address, fingerprint))
        } else {
            showSetup(address, null)
        }
    }

    /** The agent to show. [fingerprint] is null until the person confirms it; [code] is set when pairing. */
    private class Target(val base: String, var fingerprint: String?, val code: String? = null) {
        /** The open page came with the right certificate, so the code or the key may be sent. */
        var verified = false
    }

    // ------------------------------------------------------------------ setup screen

    private fun showSetup(prefill: String?, message: String?) {
        destroyWebView()
        setContentView(R.layout.activity_setup)
        showSystemBars() // needs the content view: before it, Android 11+ has no insets controller

        val address = findViewById<EditText>(R.id.address)
        val code = findViewById<EditText>(R.id.code)
        val error = findViewById<TextView>(R.id.error)
        val connect = findViewById<Button>(R.id.connect)

        prefill?.let { address.setText(it.removePrefix("https://")) }
        if (message != null) {
            error.text = message
            error.visibility = View.VISIBLE
        }

        val submit = {
            val base = AgentAddress.normalize(address.text.toString())
            val typed = code.text.toString().filter(Char::isLetterOrDigit)
            if (base == null || typed.isEmpty()) {
                error.setText(if (base == null) R.string.setup_invalid else R.string.setup_no_code)
                error.visibility = View.VISIBLE
            } else {
                showPanel(Target(base, null, typed))
            }
        }
        findViewById<Button>(R.id.scan).setOnClickListener {
            startActivityForResult(Intent(this, ScanActivity::class.java), 0)
        }
        connect.setOnClickListener { submit() }
        code.setOnEditorActionListener { _, actionId, event ->
            val enter = event?.keyCode == KeyEvent.KEYCODE_ENTER && event.action == KeyEvent.ACTION_DOWN
            if (actionId == EditorInfo.IME_ACTION_GO || enter) {
                submit()
                true
            } else {
                false
            }
        }
    }

    @Deprecated("Still the simplest hook for a plain Activity on API 24+")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        val link = data?.getStringExtra(ScanActivity.EXTRA_TEXT)?.let(PairingLink::parse) ?: return
        showPanel(Target(link.base, link.fingerprint, link.code))
    }

    // ------------------------------------------------------------------ panel

    @SuppressLint("SetJavaScriptEnabled")
    private fun showPanel(target: Target) {
        val base = target.base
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

                override fun onReceivedHttpError(
                    view: WebView,
                    request: WebResourceRequest,
                    response: WebResourceResponse,
                ) {
                    if (view === webView && request.isForMainFrame && target.verified && target.code != null) {
                        showSetup(base, getString(R.string.setup_refused))
                    }
                }

                override fun onPageFinished(view: WebView, url: String) {
                    if (view !== webView) return
                    if (!target.verified) {
                        verify(target, view)
                    } else if (url.startsWith("$base/panel/")) {
                        view.visibility = View.VISIBLE
                        if (target.code != null) remember(target)
                    }
                }

                // The network security config trusts no authority, so every certificate ends up here.
                override fun onReceivedSslError(view: WebView, handler: SslErrorHandler, error: SslError) {
                    val fingerprint = encoded(error.certificate)?.let(Fingerprint::of)
                    when {
                        view !== webView || fingerprint == null || trustDialog != null -> handler.cancel()
                        fingerprint == target.fingerprint -> handler.proceed()
                        target.fingerprint == null -> askToTrust(target, fingerprint, handler::proceed, handler::cancel)
                        else -> {
                            handler.cancel()
                            showSetup(base, getString(R.string.setup_other_pc))
                        }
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
        // The first page holds and receives no secret: its certificate is checked before any is sent.
        view.visibility = View.INVISIBLE
        CookieManager.getInstance().removeAllCookies { if (view === webView) view.loadUrl("$base/pair") }
    }

    /**
     * The WebView does not report a certificate again on a connection it reuses from an earlier attempt,
     * so being asked in onReceivedSslError is not enough: look at the certificate the page came with.
     */
    private fun verify(target: Target, view: WebView) {
        val fingerprint = view.certificate?.let(::encoded)?.let(Fingerprint::of)
        when {
            fingerprint == null -> showSetup(target.base, getString(R.string.setup_untrusted))
            fingerprint == target.fingerprint -> {
                target.verified = true
                openPanel(target, view)
            }
            target.fingerprint == null -> askToTrust(target, fingerprint, { verify(target, view) }, {})
            else -> showSetup(target.base, getString(R.string.setup_other_pc))
        }
    }

    private fun openPanel(target: Target, view: WebView) {
        val base = target.base
        if (target.code != null) {
            view.loadUrl("$base/pair?code=${target.code}&name=${Uri.encode(Build.MODEL)}")
        } else {
            val key = prefs.getString(KEY_KEY, null)
            CookieManager.getInstance().setCookie(base, "$KEY_COOKIE=$key; Path=/; Secure; HttpOnly; SameSite=Strict")
            view.loadUrl("$base/panel/")
        }
    }

    /** The agent accepted the code: keep the key it answered with, so the next start needs nothing. */
    private fun remember(target: Target) {
        val key = CookieManager.getInstance().getCookie(target.base).orEmpty().split("; ")
            .firstOrNull { it.startsWith("$KEY_COOKIE=") }?.substringAfter('=') ?: return
        prefs.edit()
            .putString(KEY_ADDRESS, target.base)
            .putString(KEY_FINGERPRINT, target.fingerprint)
            .putString(KEY_KEY, key)
            .apply()
    }

    private fun askToTrust(target: Target, fingerprint: String, accept: () -> Unit, refuse: () -> Unit) {
        trustDialog = AlertDialog.Builder(this)
            .setTitle(R.string.trust_title)
            .setMessage(getString(R.string.trust_message, fingerprint))
            .setCancelable(false)
            .setPositiveButton(R.string.trust_accept) { _, _ ->
                trustDialog = null
                target.fingerprint = fingerprint
                accept()
            }
            .setNegativeButton(R.string.trust_refuse) { _, _ ->
                trustDialog = null
                refuse()
                showSetup(target.base, getString(R.string.setup_untrusted))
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
            it.clearSslPreferences()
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
        const val KEY_KEY = "agent_key"

        /** The agent's name for the cookie that carries the key. */
        const val KEY_COOKIE = "upcycle_key"
    }
}
