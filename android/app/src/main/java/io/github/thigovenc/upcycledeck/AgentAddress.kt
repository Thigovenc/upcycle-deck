package io.github.thigovenc.upcycledeck

/**
 * Turns what the person typed ("192.168.0.10", "192.168.0.10:8765", "https://pc.local:8765/panel/")
 * into the agent's base address, e.g. "https://192.168.0.10:8765". Returns null when it can't.
 * The result is always HTTPS: the agent speaks nothing else, and older versions of the app saved "http://".
 */
object AgentAddress {
    const val DEFAULT_PORT = 8765

    /** Leads to the PC while a USB cable is plugged in: the agent sets it up (`adb.rs`). */
    const val USB = "https://127.0.0.1:8765"
    private val hostPattern = Regex("^[A-Za-z0-9.-]+$")

    fun normalize(input: String): String? {
        var text = input.trim()
        if (text.isEmpty()) return null
        if (text.contains("://")) {
            val scheme = text.substringBefore("://").lowercase()
            if (scheme != "http" && scheme != "https") return null
            text = text.substringAfter("://")
        }
        val authority = text.substringBefore('/')
        if (authority.isEmpty()) return null

        val host: String
        val port: Int
        if (authority.contains(':')) {
            host = authority.substringBeforeLast(':')
            port = authority.substringAfterLast(':').toIntOrNull() ?: return null
        } else {
            host = authority
            port = DEFAULT_PORT
        }
        if (!hostPattern.matches(host) || port !in 1..65535) return null
        return "https://$host:$port"
    }
}
