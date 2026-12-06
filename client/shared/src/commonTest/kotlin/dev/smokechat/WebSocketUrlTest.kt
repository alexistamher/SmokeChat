package dev.smokechat

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

class WebSocketUrlTest {
    @Test
    fun keepsHostAndSecurity() {
        assertEquals("wss://chat.example/v1/ws", webSocketUrl(" https://chat.example/ "))
        assertEquals("ws://localhost:8080/v1/ws", webSocketUrl("http://localhost:8080"))
    }

    @Test
    fun rejectsOtherAddresses() {
        assertFailsWith<IllegalArgumentException> { webSocketUrl("chat.example") }
        assertFailsWith<IllegalArgumentException> { webSocketUrl("ftp://chat.example") }
    }
}
