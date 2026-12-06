package dev.smokechat

import dev.smokechat.proto.v1.ClientFrame
import dev.smokechat.proto.v1.Error
import dev.smokechat.proto.v1.Hello
import dev.smokechat.proto.v1.Ping
import dev.smokechat.proto.v1.ServerFrame
import dev.smokechat.proto.v1.Welcome
import io.ktor.client.HttpClient
import io.ktor.client.plugins.websocket.DefaultClientWebSocketSession
import io.ktor.client.plugins.websocket.WebSockets
import io.ktor.client.plugins.websocket.webSocket
import io.ktor.websocket.Frame
import io.ktor.websocket.readBytes
import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds
import kotlin.time.TimeSource
import kotlinx.coroutines.withTimeout

const val PROTOCOL_VERSION = 1

/** Usa el motor de la plataforma: OkHttp en Android y Darwin en iOS. */
fun createHttpClient() = HttpClient { install(WebSockets) }

class ServerErrorException(val error: Error) : Exception("El server respondió ${error.code}")

class ProtocolException(message: String) : Exception(message)

data class ServerCheck(val welcome: Welcome, val ping: Duration)

/**
 * Saluda al server, espera el estado inicial y mide un latido.
 *
 * Provisional: comprueba el protocolo de extremo a extremo hasta que exista el transporte definitivo.
 */
suspend fun HttpClient.checkServer(baseUrl: String): ServerCheck = withTimeout(10.seconds) {
    var result: ServerCheck? = null
    webSocket(webSocketUrl(baseUrl)) {
        sendFrame(ClientFrame(request_id = 1, hello = Hello(protocol_version = PROTOCOL_VERSION)))
        val welcome = receiveUntil { it.welcome }
        receiveUntil { it.initial_state_complete }
        val start = TimeSource.Monotonic.markNow()
        sendFrame(ClientFrame(request_id = 2, ping = Ping()))
        receiveUntil { frame -> frame.pong?.takeIf { frame.request_id == 2L } }
        result = ServerCheck(welcome, start.elapsedNow())
    }
    result ?: throw ProtocolException("La conexión terminó antes de tiempo")
}

internal fun webSocketUrl(baseUrl: String): String {
    val url = baseUrl.trim().trimEnd('/')
    return when {
        url.startsWith("https://") -> "wss://" + url.removePrefix("https://")
        url.startsWith("http://") -> "ws://" + url.removePrefix("http://")
        else -> throw IllegalArgumentException("La dirección debe empezar por https://")
    } + "/v1/ws"
}

private suspend fun DefaultClientWebSocketSession.sendFrame(frame: ClientFrame) =
    send(Frame.Binary(fin = true, data = frame.encode()))

/** Ignora las tramas que no interesan, incluidas las de tipos que este cliente no conoce. */
private suspend fun <T : Any> DefaultClientWebSocketSession.receiveUntil(
    select: (ServerFrame) -> T?,
): T {
    for (message in incoming) {
        if (message !is Frame.Binary) throw ProtocolException("Trama no binaria")
        val frame = ServerFrame.ADAPTER.decode(message.readBytes())
        frame.error?.let { throw ServerErrorException(it) }
        select(frame)?.let { return it }
    }
    throw ProtocolException("El server cerró la conexión")
}
