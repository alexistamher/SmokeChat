package dev.smokechat.spike

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/** Configura la prueba. También acepta `url`, `token` y `device` como extras desde adb. */
class MainActivity : Activity() {
    private val settings by lazy { Settings(this) }
    private lateinit var url: EditText
    private lateinit var token: EditText
    private lateinit var device: EditText
    private lateinit var status: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val column = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            fitsSystemWindows = true
            setPadding(48, 48, 48, 48)
        }
        fun field(label: String) = EditText(this).apply {
            hint = label
            isSingleLine = true
            column.addView(this)
        }
        fun button(label: String, action: () -> Unit) = Button(this).apply {
            text = label
            setOnClickListener { action() }
            column.addView(this)
        }
        url = field("Server (http://192.168.1.10:8080)")
        token = field("Token")
        device = field("Nombre del móvil (pixel6)")
        button("Iniciar", ::startTest)
        button("Detener", ::stopTest)
        button("Pedir exención de batería", ::requestExemption)
        status = TextView(this).also(column::addView)
        setContentView(ScrollView(this).apply { addView(column) })

        applyExtras(intent)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        applyExtras(intent)
    }

    private val refreshLoop = object : Runnable {
        override fun run() {
            refresh()
            status.postDelayed(this, 1_000)
        }
    }

    override fun onResume() {
        super.onResume()
        refreshLoop.run()
    }

    override fun onPause() {
        status.removeCallbacks(refreshLoop)
        super.onPause()
    }

    private fun applyExtras(intent: Intent) {
        intent.getStringExtra("url")?.let { settings.url = it }
        intent.getStringExtra("token")?.let { settings.token = it }
        intent.getStringExtra("device")?.let { settings.device = it }
        url.setText(settings.url)
        token.setText(settings.token)
        device.setText(settings.device)
    }

    private fun startTest() {
        settings.url = url.text.toString()
        settings.token = token.text.toString()
        settings.device = device.text.toString()
        if (!settings.isComplete) {
            android.widget.Toast.makeText(this, "Completa los tres campos", android.widget.Toast.LENGTH_LONG).show()
            return
        }
        ConnectionService.stop(this)
        settings.enabled = true
        ConnectionService.start(this)
        refresh()
    }

    private fun stopTest() {
        settings.enabled = false
        ConnectionService.stop(this)
        refresh()
    }

    @SuppressLint("BatteryLife")
    private fun requestExemption() = startActivity(
        Intent(ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName")),
    )

    private fun refresh() {
        val exempt = getSystemService(PowerManager::class.java)
            .isIgnoringBatteryOptimizations(packageName)
        status.text = buildString {
            appendLine("Servicio: ${ConnectionService.state}")
            appendLine("Exención de batería: ${if (exempt) "sí" else "no"}")
            append("Android ${Build.VERSION.RELEASE} (API ${Build.VERSION.SDK_INT}), ")
            append("${Build.MANUFACTURER} ${Build.MODEL}")
        }
    }
}
