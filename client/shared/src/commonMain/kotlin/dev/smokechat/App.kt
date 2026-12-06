package dev.smokechat

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.ktor.client.HttpClient
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.launch

/** Pantalla provisional para comprobar la conexión con un server. */
@Composable
fun App() {
    val client = remember { createHttpClient() }
    DisposableEffect(client) { onDispose { client.close() } }
    val scope = rememberCoroutineScope()
    var url by remember { mutableStateOf("http://localhost:8080") }
    var status by remember { mutableStateOf("Sin conectar") }
    var busy by remember { mutableStateOf(false) }

    MaterialTheme(if (isSystemInDarkTheme()) darkColorScheme() else lightColorScheme()) {
        Surface(Modifier.fillMaxSize()) {
            Column(
                Modifier.safeDrawingPadding().padding(24.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                Text("SmokeChat", style = MaterialTheme.typography.headlineMedium)
                OutlinedTextField(
                    value = url,
                    onValueChange = { url = it },
                    label = { Text("Server") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                Button(
                    enabled = !busy,
                    onClick = {
                        scope.launch {
                            busy = true
                            status = "Conectando…"
                            status = describeCheck(client, url)
                            busy = false
                        }
                    },
                ) { Text("Conectar") }
                Text(status)
            }
        }
    }
}

private suspend fun describeCheck(client: HttpClient,url: String): String = try {
    val check = client.checkServer(url)
    "Conectado. Latido: ${check.ping.inWholeMilliseconds} ms"
} catch (e: TimeoutCancellationException) {
    "El server no responde"
} catch (e: CancellationException) {
    throw e
} catch (e: Exception) {
    "Error: ${e.message ?: e::class.simpleName}"
}
