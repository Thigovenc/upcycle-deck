package io.github.thigovenc.upcycledeck

/** What the agent's QR code says. The agent writes the same format in `console.rs`. */
data class PairingLink(val base: String, val code: String, val fingerprint: String) {
    companion object {
        private val format =
            Regex("^upcycledeck://pair\\?address=([A-Za-z0-9.:-]+)&code=([A-Z0-9]+)&cert=([0-9A-F]{64})$")

        /** Returns null for any other QR code. */
        fun parse(text: String): PairingLink? {
            val (address, code, certificate) = format.find(text)?.destructured ?: return null
            val base = AgentAddress.normalize(address) ?: return null
            return PairingLink(base, code, Fingerprint.format(certificate))
        }
    }
}
