package dev.smokechat.spike

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != Intent.ACTION_BOOT_COMPLETED || !Settings(context).enabled) return
        try {
            ConnectionService.start(context)
            Log.i("Spike", "arranque: servicio iniciado")
        } catch (e: IllegalStateException) {
            // Android 15 también envía este aviso al salir del estado "forzar detención", y ahí
            // no siempre permite iniciar el servicio. Hay que abrir la app y pulsar Iniciar.
            Log.w("Spike", "arranque: el sistema no permite iniciar el servicio", e)
        }
    }
}
