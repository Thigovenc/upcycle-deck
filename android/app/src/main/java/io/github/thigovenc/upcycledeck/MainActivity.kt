package io.github.thigovenc.upcycledeck

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.content.Intent
import android.graphics.Rect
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
import android.webkit.JavascriptInterface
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
 * Once paired, [AgentFinder] finds the PC even if its address changed.
 */
class MainActivity : Activity() {

    private val prefs by lazy { getSharedPreferences("upcycle", Context.MODE_PRIVATE) }
    private var webView: WebView? = null
    private var shown: Target? = null
    private var trustDialog: AlertDialog? = null
    private var finder: AgentFinder? = null

    /** The search screen is open. The finder itself only runs while the app is in front. */
    private var searching = false
    private var resumed = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // A desk panel stays on while the app is open.
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)

        val paired = pairedAgent()
        if (paired != null) showSearch() else showSetup(prefs.getString(KEY_ADDRESS, null), null)
    }

    private fun pairedAgent(): Target? {
        val address = prefs.getString(KEY_ADDRESS, null)?.let(AgentAddress::normalize) ?: return null
        val fingerprint = prefs.getString(KEY_FINGERPRINT, null) ?: return null
        return if (prefs.contains(KEY_KEY)) Target(address, fingerprint) else null
    }

    /** The agent to show. [fingerprint] is null until the person confirms it; [code] is set when pairing. */
    private class Target(val base: String, var fingerprint: String?, val code: String? = null) {
        /** The open page came with the right certificate, so the code or the key may be sent. */
        var verified = false
    }

    // ------------------------------------------------------------------ setup screen

    private fun showSetup(prefill: String?, message: String?) {
        leaveScreen()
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

    // ------------------------------------------------------------------ search screen

    /** Opens the panel as soon as the paired PC answers, now or hours from now. */
    private fun showSearch() {
        leaveScreen()
        setContentView(R.layout.activity_search)
        hideSystemBars()
        // The PC usually answers at once; don't flash this screen for that.
        findViewById<View>(R.id.search).run {
            alpha = 0f
            animate().alpha(1f).setStartDelay(600).start()
        }
        findViewById<Button>(R.id.search_pair).setOnClickListener {
            showSetup(prefs.getString(KEY_ADDRESS, null), null)
        }
        searching = true
        if (resumed) startFinder()
    }

    private fun startFinder() {
        val agent = pairedAgent() ?: return
        finder = AgentFinder(
            this,
            agent.base,
            agent.fingerprint!!,
            onFound = { base -> showPanel(Target(base, agent.fingerprint)) },
            onOther = { findViewById<TextView>(R.id.search_hint)?.setText(R.string.setup_other_pc) },
        ).also { it.start() }
    }

    private fun stopFinder() {
        finder?.stop()
        finder = null
    }

    // ------------------------------------------------------------------ panel

    @SuppressLint("SetJavaScriptEnabled")
    private fun showPanel(target: Target) {
        val base = target.base
        leaveScreen()
        val view = WebView(this).apply {
            setBackgroundColor(getColor(R.color.retro_bg))
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.mediaPlaybackRequiresUserGesture = false
            addJavascriptInterface(PanelHost(target), "UpcycleApp")
            webViewClient = object : WebViewClient() {
                override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
                    if (view !== webView || !request.isForMainFrame) return
                    if (target.code == null) {
                        showSearch()
                    } else {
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
                        remember(target)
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
                            refuseOtherPc(target)
                        }
                    }
                }

                // Keep the panel inside the app; anything else opens nowhere.
                override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean =
                    !request.url.toString().startsWith("$base/")
            }
        }
        webView = view
        shown = target
        setContentView(view)
        hideSystemBars()
        keepEdgeSwipes(view)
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
            else -> refuseOtherPc(target)
        }
    }

    private fun refuseOtherPc(target: Target) {
        if (target.code == null) showSearch() else showSetup(target.base, getString(R.string.setup_other_pc))
    }

    /** What the panel can call, as `window.UpcycleApp`. */
    private inner class PanelHost(private val target: Target) {
        @JavascriptInterface
        fun connectionLost() = runOnUiThread {
            if (webView != null && shown === target && target.verified) showSearch()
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

    /** The panel opened: keep the address that worked and the key, so the next start needs nothing. */
    private fun remember(target: Target) {
        val key = CookieManager.getInstance().getCookie(target.base).orEmpty().split("; ")
            .firstOrNull { it.startsWith("$KEY_COOKIE=") }?.substringAfter('=') ?: return
        // The cable is always tried, so keep the network address for when it is unplugged.
        val known = pairedAgent()?.takeIf { it.fingerprint == target.fingerprint }?.base
        val address = if (target.base == AgentAddress.USB && known != null) known else target.base
        prefs.edit()
            .putString(KEY_ADDRESS, address)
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

    private fun leaveScreen() {
        searching = false
        stopFinder()
        shown = null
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

    /**
     * A swipe between pages often starts at the edge, where Android 10+ would take it as Back.
     * Back still works there after swiping up from the bottom, which shows the system bars.
     */
    private fun keepEdgeSwipes(view: View) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return
        view.addOnLayoutChangeListener { v, _, _, _, _, _, _, _, _ ->
            v.systemGestureExclusionRects = listOf(Rect(0, 0, v.width, v.height))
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
        if (hasFocus && (webView != null || searching)) hideSystemBars()
    }

    // ------------------------------------------------------------------ lifecycle

    /** Back from the panel or the search goes to the pairing screen; back from there closes the app. */
    @Deprecated("Still the simplest hook for a plain Activity on API 24+")
    override fun onBackPressed() {
        if (webView != null || searching) {
            showSetup(prefs.getString(KEY_ADDRESS, null), null)
        } else {
            @Suppress("DEPRECATION")
            super.onBackPressed()
        }
    }

    override fun onResume() {
        super.onResume()
        resumed = true
        if (searching && finder == null) startFinder()
        webView?.onResume()
    }

    override fun onPause() {
        resumed = false
        stopFinder()
        webView?.onPause()
        super.onPause()
    }

    override fun onDestroy() {
        leaveScreen()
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
