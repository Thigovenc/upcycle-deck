package io.github.thigovenc.upcycledeck

/**
 * Turns what the person typed ("192.168.0.10", "192.168.0.10:8765", "http://pc.local:8765/panel/")
 * into the agent's base address, e.g. "http://192.168.0.10:8765". Returns null when it can't.
 */
object AgentAddress {
    const val DEFAULT_PORT = 8765
    private val hostPattern = Regex("^[A-Za-z0-9.-]+$")

    fun normalize(input: String): String? {
        var text = input.trim()
        if (text.isEmpty()) return null
        val scheme = when {
            text.startsWith("http://", ignoreCase = true) -> "http"
            text.startsWith("https://", ignoreCase = true) -> "https"
            text.contains("://") -> return null
            else -> "http"
        }
        text = text.substringAfter("://")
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
        return "$scheme://$host:$port"
    }
}
