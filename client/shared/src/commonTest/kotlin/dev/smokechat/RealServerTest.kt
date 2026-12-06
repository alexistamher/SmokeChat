package dev.smokechat

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import kotlinx.coroutines.runBlocking

expect fun environmentVariable(name: String): String?

/** Necesita un server en marcha y se activa con `-PserverUrl`. */
class RealServerTest {
    @Test
    fun exchangesFrames() = runBlocking {
        val url = environmentVariable("SMOKECHAT_URL").orEmpty()
        assertTrue(url.isNotEmpty(), "SMOKECHAT_URL no ha llegado a la prueba")
        val client = createHttpClient()
        try {
            val check = client.checkServer(url)
            assertEquals(16, check.welcome.epoch.size)
            assertEquals(200, check.welcome.limits?.max_events_per_page)
            assertTrue(check.welcome.heartbeat_interval_ms > 0)
        } finally {
            client.close()
        }
    }
}
