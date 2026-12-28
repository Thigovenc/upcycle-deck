package io.github.thigovenc.upcycledeck

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AgentAddressTest {

    @Test
    fun addsSchemeAndDefaultPort() {
        assertEquals("https://192.168.0.10:8765", AgentAddress.normalize("192.168.0.10"))
        assertEquals("https://192.168.0.10:8765", AgentAddress.normalize("  192.168.0.10:8765 "))
    }

    @Test
    fun keepsAnExplicitPortAndDropsThePath() {
        assertEquals("https://pc.local:9000", AgentAddress.normalize("https://pc.local:9000/panel/"))
        assertEquals("https://pc.local:8765", AgentAddress.normalize("https://pc.local"))
    }

    @Test
    fun upgradesPlainHttp() {
        assertEquals("https://pc.local:9000", AgentAddress.normalize("HTTP://pc.local:9000"))
    }

    @Test
    fun rejectsThingsThatAreNotAddresses() {
        assertNull(AgentAddress.normalize(""))
        assertNull(AgentAddress.normalize("ftp://pc.local"))
        assertNull(AgentAddress.normalize("192.168.0.10:notaport"))
        assertNull(AgentAddress.normalize("192.168.0.10:70000"))
        assertNull(AgentAddress.normalize("my pc"))
    }
}
