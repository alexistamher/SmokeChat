package dev.smokechat.spike

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.net.Network
import android.os.BatteryManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock
import android.util.Log
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.json.JSONObject
import kotlin.random.Random

/**
 * Mantiene un WebSocket abierto y notifica cada mensaje.
 *
 * El latido lo inicia el server, porque un paquete entrante puede despertar la CPU y un
 * temporizador de la app no. Una alarma vigila que siga llegando tráfico.
 *
 * Todo el estado se toca solo desde el hilo principal.
 */
class ConnectionService : Service() {
    private val main = Handler(Looper.getMainLooper())
    private val client = OkHttpClient()
    private val settings by lazy { Settings(this) }
    private val notifications by lazy { getSystemService(NotificationManager::class.java) }
    private val power by lazy { getSystemService(PowerManager::class.java) }
    private val wakeLock by lazy {
        power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "spike:message")
            .apply { setReferenceCounted(false) }
    }

    private var socket: WebSocket? = null
    private var connected = false
    private var lastTraffic = 0L
    private var heartbeatMs = 240_000L
    private var failures = 0
    private var started = false

    private val retry = Runnable { connect() }

    private val networkCallback = object : ConnectivityManager.NetworkCallback() {
        override fun onAvailable(network: Network) {
            main.post {
                Log.i(TAG, "red disponible")
                failures = 0
                connect()
            }
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        goForeground()
        if (!settings.enabled || !settings.isComplete) {
            stopSelf()
            return START_NOT_STICKY
        }
        if (!started) {
            started = true
            // Al registrarse avisa de la red actual, y eso abre la primera conexión.
            getSystemService(ConnectivityManager::class.java)
                .registerDefaultNetworkCallback(networkCallback)
        } else if (intent?.action == ACTION_WATCHDOG) {
            checkAlive()
        }
        scheduleWatchdog()
        return START_STICKY
    }

    override fun onDestroy() {
        if (started) {
            getSystemService(ConnectivityManager::class.java)
                .unregisterNetworkCallback(networkCallback)
        }
        main.removeCallbacksAndMessages(null)
        getSystemService(AlarmManager::class.java).cancel(watchdogIntent())
        socket?.cancel()
        socket = null
        if (wakeLock.isHeld) wakeLock.release()
        state = STOPPED
        super.onDestroy()
    }

    private fun connect() {
        main.removeCallbacks(retry)
        socket?.cancel()
        connected = false
        lastTraffic = SystemClock.elapsedRealtime()
        // Da tiempo a completar la conexión antes de que la CPU vuelva a dormirse.
        wakeLock.acquire(WAKE_MS)
        val request = try {
            Request.Builder()
                .url("${settings.url.trimEnd('/')}/ws/${settings.device}")
                .header("Authorization", "Bearer ${settings.token}")
                .build()
        } catch (e: IllegalArgumentException) {
            socket = null
            updateStatus("Dirección no válida")
            return
        }
        state = "conectando"
        updateStatus("Conectando…")
        socket = client.newWebSocket(request, Listener())
    }

    private fun checkAlive() {
        val silence = SystemClock.elapsedRealtime() - lastTraffic
        if (!connected || silence > heartbeatMs * 2) {
            Log.i(TAG, "vigilancia: reconectar (conectado=$connected, silencio=$silence ms)")
            connect()
        }
    }

    private fun onLost(ws: WebSocket, reason: String) {
        if (ws !== socket) return
        socket = null
        connected = false
        failures++
        val ceiling = minOf(300_000L, 1_000L shl minOf(failures, 9))
        val delay = Random.nextLong(ceiling / 2, ceiling + 1)
        Log.i(TAG, "desconectado: $reason; reintento en $delay ms")
        state = "sin conexión ($reason)"
        updateStatus("Sin conexión: $reason")
        main.postDelayed(retry, delay)
    }

    private fun handleMessage(ws: WebSocket, text: String) {
        if (ws !== socket) return
        lastTraffic = SystemClock.elapsedRealtime()
        val json = JSONObject(text)
        when (json.getString("t")) {
            "hb" -> {
                heartbeatMs = json.getLong("interval_s") * 1000
                ws.send(deviceState().put("t", "hb").toString())
            }
            "msg" -> {
                val seq = json.getLong("seq")
                // Sin notificación visible no se confirma: el objetivo es medir lo que ve el usuario.
                if (!notifyMessage(seq)) return
                ws.send(
                    deviceState().put("t", "ack").put("run", json.getLong("run"))
                        .put("seq", seq).toString(),
                )
            }
        }
    }

    private fun deviceState(): JSONObject {
        val battery = getSystemService(BatteryManager::class.java)
        return JSONObject()
            .put("battery", battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY))
            .put("charging", battery.isCharging)
            .put("idle", power.isDeviceIdleMode)
    }

    private fun notifyMessage(seq: Long): Boolean {
        if (!notifications.areNotificationsEnabled()) return false
        val notification = Notification.Builder(this, CHANNEL_MESSAGES)
            .setSmallIcon(android.R.drawable.stat_notify_chat)
            .setContentTitle("Mensaje $seq")
            .setContentText("Recibido a las ${java.time.LocalTime.now().withNano(0)}")
            .setContentIntent(openApp())
            .setAutoCancel(true)
            .build()
        // Android limita las notificaciones por app, así que se reutilizan 20 identificadores.
        notifications.notify(FIRST_MESSAGE_ID + (seq % 20).toInt(), notification)
        return true
    }

    private fun goForeground() {
        notifications.createNotificationChannel(
            NotificationChannel(CHANNEL_STATUS, "Conexión", NotificationManager.IMPORTANCE_LOW),
        )
        notifications.createNotificationChannel(
            NotificationChannel(CHANNEL_MESSAGES, "Mensajes", NotificationManager.IMPORTANCE_DEFAULT),
        )
        val text = if (connected) "Conectado" else "Iniciando…"
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(
                STATUS_ID, statusNotification(text), ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE,
            )
        } else {
            startForeground(STATUS_ID, statusNotification(text))
        }
    }

    private fun updateStatus(text: String) = notifications.notify(STATUS_ID, statusNotification(text))

    private fun statusNotification(text: String) = Notification.Builder(this, CHANNEL_STATUS)
        .setSmallIcon(android.R.drawable.stat_notify_sync)
        .setContentTitle("Prueba de notificaciones")
        .setContentText(text)
        .setContentIntent(openApp())
        .setOngoing(true)
        .build()

    private fun openApp() = PendingIntent.getActivity(
        this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE,
    )

    private fun watchdogIntent() = PendingIntent.getService(
        this, 1, Intent(this, ConnectionService::class.java).setAction(ACTION_WATCHDOG),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
    )

    private fun scheduleWatchdog() {
        getSystemService(AlarmManager::class.java).setAndAllowWhileIdle(
            AlarmManager.ELAPSED_REALTIME_WAKEUP,
            SystemClock.elapsedRealtime() + heartbeatMs * 2 + 30_000,
            watchdogIntent(),
        )
    }

    private inner class Listener : WebSocketListener() {
        override fun onOpen(webSocket: WebSocket, response: Response) {
            main.post {
                if (webSocket !== socket) return@post
                connected = true
                state = "conectado"
                failures = 0
                lastTraffic = SystemClock.elapsedRealtime()
                Log.i(TAG, "conectado")
                updateStatus("Conectado")
            }
        }

        override fun onMessage(webSocket: WebSocket, text: String) {
            wakeLock.acquire(WAKE_MS)
            main.post { handleMessage(webSocket, text) }
        }

        override fun onClosing(webSocket: WebSocket, code: Int, reason: String) {
            // No se devuelve `code`: puede ser un valor reservado, como 1005, y OkHttp lo rechaza.
            webSocket.close(1000, null)
            main.post { onLost(webSocket, "cerrado ($code)") }
        }

        override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
            val reason = response?.let { "HTTP ${it.code}" } ?: t.javaClass.simpleName
            main.post { onLost(webSocket, reason) }
        }
    }

    companion object {
        private const val TAG = "Spike"
        private const val ACTION_WATCHDOG = "watchdog"
        private const val CHANNEL_STATUS = "status"
        private const val CHANNEL_MESSAGES = "messages"
        private const val STATUS_ID = 1
        private const val FIRST_MESSAGE_ID = 100
        private const val WAKE_MS = 10_000L
        private const val STOPPED = "detenido"

        /** Estado real del servicio en este proceso, para mostrarlo en pantalla. */
        @Volatile
        var state = STOPPED
            private set

        fun start(context: Context) {
            context.startForegroundService(Intent(context, ConnectionService::class.java))
        }

        fun stop(context: Context) {
            context.stopService(Intent(context, ConnectionService::class.java))
        }
    }
}
