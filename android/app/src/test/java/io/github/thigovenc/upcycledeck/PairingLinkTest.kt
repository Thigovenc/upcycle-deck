package io.github.thigovenc.upcycledeck

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PairingLinkTest {
    private val cert = "AB12".repeat(16)

    @Test
    fun readsTheLinkTheAgentWrites() {
        val link = PairingLink.parse("upcycledeck://pair?address=192.168.0.10:8765&code=ABCD2345&cert=$cert")!!
        assertEquals("https://192.168.0.10:8765", link.base)
        assertEquals("ABCD2345", link.code)
        assertEquals(List(4) { "AB12 AB12 AB12 AB12" }.joinToString("\n"), link.fingerprint)
    }

    @Test
    fun rejectsOtherCodes() {
        assertNull(PairingLink.parse("https://example.com"))
        assertNull(PairingLink.parse("upcycledeck://pair?address=192.168.0.10&code=ABCD2345&cert=AB12"))
        assertNull(PairingLink.parse("upcycledeck://pair?address=a/b&code=ABCD2345&cert=$cert"))
        assertNull(PairingLink.parse("upcycledeck://pair?address=pc:99999&code=ABCD2345&cert=$cert"))
    }
}
