package io.github.thigovenc.upcycledeck

import org.junit.Assert.assertEquals
import org.junit.Test

class AgentFinderTest {
    /** The agent has the same test: both sides must use the same name. */
    @Test
    fun looksForTheNameTheAgentAnnounces() {
        assertEquals("Upcycle Deck BA7816BF", AgentFinder.serviceName("BA78 16BF 8F01 CFEA\n4141 40DE"))
    }
}
