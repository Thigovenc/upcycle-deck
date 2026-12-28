package io.github.thigovenc.upcycledeck

import java.security.MessageDigest

/**
 * SHA-256 of a certificate, written exactly as the agent prints it on the PC:
 * four lines of four groups, so a person can compare the two screens.
 */
object Fingerprint {
    fun of(certificate: ByteArray): String =
        format(MessageDigest.getInstance("SHA-256").digest(certificate).joinToString("") { "%02X".format(it) })

    fun format(hex: String): String = hex.chunked(4).chunked(4).joinToString("\n") { it.joinToString(" ") }
}
