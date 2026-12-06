package dev.smokechat

import dev.smokechat.proto.v1.Algorithm
import dev.smokechat.proto.v1.ClientFrame
import dev.smokechat.proto.v1.MessageContent
import dev.smokechat.proto.v1.ServerFrame
import java.io.File
import kotlin.test.Test
import kotlin.test.assertContentEquals
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

/** Tramas de `proto/testdata`, que también leen las pruebas del server. */
class ReferenceFramesTest {
    private fun read(name: String) =
        File(System.getProperty("testdata"), "$name.binpb").readBytes()

    @Test
    fun clientSendMessage() {
        val bytes = read("client_send_message")
        val frame = ClientFrame.ADAPTER.decode(bytes)
        assertContentEquals(bytes, frame.encode())
        assertEquals(300, frame.request_id)
        val message = assertNotNull(frame.send_message)
        assertContentEquals(ByteArray(16) { it.toByte() }, message.message_id.toByteArray())
        val envelope = assertNotNull(message.envelope)
        assertEquals(Algorithm.ALGORITHM_NONE, envelope.algorithm)
        assertEquals("hola!", MessageContent.ADAPTER.decode(envelope.payload).text)
    }

    @Test
    fun serverEventDeleted() {
        val bytes = read("server_event_deleted")
        val frame = ServerFrame.ADAPTER.decode(bytes)
        assertContentEquals(bytes, frame.encode())
        val event = assertNotNull(frame.event)
        assertEquals(5_000_000_000, event.seq)
        assertEquals(1_796_255_422_329, event.time_ms)
        val message = assertNotNull(event.message_posted)
        assertTrue(message.deleted)
        assertNull(message.envelope)
    }
}
