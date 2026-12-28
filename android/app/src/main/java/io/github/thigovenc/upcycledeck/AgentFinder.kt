package io.github.thigovenc.upcycledeck

import android.annotation.SuppressLint
import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Handler
import android.os.HandlerThread
import android.os.Looper
import java.io.IOException
import java.net.InetSocketAddress
import java.net.Socket
import java.net.URI
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLSocket
import javax.net.ssl.X509TrustManager

/**
 * Looks for the paired agent until it answers: on the USB cable, at its last address and at the ones it
 * announces on the network (mDNS). An address only counts when the agent there has the paired certificate.
 *
 * Both callbacks run on the main thread. [onOther] reports an address that answered with another certificate.
 */
class AgentFinder(
    context: Context,
    private val lastBase: String,
    private val fingerprint: String,
    private val onFound: (base: String) -> Unit,
    private val onOther: () -> Unit,
) {
    private val network = context.applicationContext.getSystemService(NsdManager::class.java)
    private val main = Handler(Looper.getMainLooper())
    private val thread = HandlerThread("finder")
    private lateinit var worker: Handler
    private val name = serviceName(fingerprint)

    @Volatile private var stopped = false
    @Volatile private var service: NsdServiceInfo? = null
    @Volatile private var announced: String? = null
    @Volatile private var resolving = false

    fun start() {
        thread.start()
        worker = Handler(thread.looper)
        // Without discovery the last address is still tried.
        runCatching { network?.discoverServices(SERVICE_TYPE, NsdManager.PROTOCOL_DNS_SD, discovery) }
        worker.post(::look)
    }

    fun stop() {
        stopped = true
        runCatching { network?.stopServiceDiscovery(discovery) }
        thread.quitSafely()
    }

    private fun look() {
        for (base in setOfNotNull(AgentAddress.USB, announced, lastBase)) {
            if (stopped) return
            when (check(base)) {
                Answer.PAIRED -> {
                    main.post { if (!stopped) onFound(base) }
                    return
                }
                // Without a cable, another app on this phone may be using that port.
                Answer.OTHER -> if (base != AgentAddress.USB) main.post { if (!stopped) onOther() }
                Answer.NONE -> Unit
            }
        }
        // Ask again every time: the announced address can change too.
        service?.let(::resolve)
        worker.postDelayed(::look, RETRY_MS)
    }

    private enum class Answer { PAIRED, OTHER, NONE }

    /** Makes only the TLS handshake: nothing about this phone is sent. */
    private fun check(base: String): Answer {
        val trust = PairedCertificate(fingerprint)
        return try {
            val uri = URI(base)
            Socket().use { plain ->
                plain.connect(InetSocketAddress(uri.host, uri.port), TIMEOUT_MS)
                plain.soTimeout = TIMEOUT_MS
                val tls = SSLContext.getInstance("TLS").apply { init(null, arrayOf(trust), null) }
                (tls.socketFactory.createSocket(plain, uri.host, uri.port, true) as SSLSocket).use { it.startHandshake() }
            }
            Answer.PAIRED
        } catch (_: IOException) {
            if (trust.refused) Answer.OTHER else Answer.NONE
        }
    }

    /** Trusts one certificate, whoever signed it. */
    @SuppressLint("CustomX509TrustManager")
    private class PairedCertificate(private val fingerprint: String) : X509TrustManager {
        var refused = false

        override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) {
            if (Fingerprint.of(chain[0].encoded) != fingerprint) {
                refused = true
                throw CertificateException("Not the paired agent")
            }
        }

        override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) =
            throw CertificateException("Only servers are checked")

        override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
    }

    // NsdManager's newer replacement for these calls needs Android 14.
    @Suppress("DEPRECATION")
    private fun resolve(found: NsdServiceInfo) {
        if (resolving || stopped) return
        resolving = true
        // Old versions of Android accept one request at a time and each needs its own listener.
        val listener = object : NsdManager.ResolveListener {
            override fun onServiceResolved(info: NsdServiceInfo) {
                resolving = false
                announced = info.host?.hostAddress?.let { AgentAddress.normalize("$it:${info.port}") } ?: announced
            }

            override fun onResolveFailed(info: NsdServiceInfo, errorCode: Int) {
                resolving = false
            }
        }
        runCatching { network?.resolveService(found, listener) }.onFailure { resolving = false }
    }

    private val discovery = object : NsdManager.DiscoveryListener {
        override fun onServiceFound(info: NsdServiceInfo) {
            // A repeated name gets a suffix such as " (2)".
            if (!info.serviceName.startsWith(name)) return
            service = info
            resolve(info)
        }

        override fun onServiceLost(info: NsdServiceInfo) {
            if (info.serviceName == service?.serviceName) service = null
        }

        override fun onDiscoveryStarted(serviceType: String) = Unit
        override fun onDiscoveryStopped(serviceType: String) = Unit
        override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) = Unit
        override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) = Unit
    }

    companion object {
        private const val SERVICE_TYPE = "_upcycledeck._tcp."
        private const val TIMEOUT_MS = 2000
        private const val RETRY_MS = 2000L

        /** The agent announces itself with the same name in `mdns.rs`. */
        fun serviceName(fingerprint: String): String =
            "Upcycle Deck " + fingerprint.filterNot(Char::isWhitespace).take(8)
    }
}
