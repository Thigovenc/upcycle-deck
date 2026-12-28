package io.github.thigovenc.upcycledeck

import org.junit.Assert.assertEquals
import org.junit.Test

class FingerprintTest {

    /** The agent has the same test: both sides must print the same text. */
    @Test
    fun matchesTheTextTheAgentPrints() {
        assertEquals(
            "BA78 16BF 8F01 CFEA\n4141 40DE 5DAE 2223\nB003 61A3 9617 7A9C\nB410 FF61 F200 15AD",
            Fingerprint.of("abc".toByteArray()),
        )
    }
}
