package dev.smokechat.spike

import android.content.Context

class Settings(context: Context) {
    private val prefs = context.getSharedPreferences("settings", Context.MODE_PRIVATE)

    var url: String by stringPref("url")
    var token: String by stringPref("token")
    var device: String by stringPref("device")

    var enabled: Boolean
        get() = prefs.getBoolean("enabled", false)
        set(value) = prefs.edit().putBoolean("enabled", value).apply()

    val isComplete get() = url.isNotBlank() && token.isNotBlank() && device.isNotBlank()

    private fun stringPref(key: String) = object : kotlin.properties.ReadWriteProperty<Any?, String> {
        override fun getValue(thisRef: Any?, property: kotlin.reflect.KProperty<*>) =
            prefs.getString(key, "").orEmpty()

        override fun setValue(thisRef: Any?, property: kotlin.reflect.KProperty<*>, value: String) =
            prefs.edit().putString(key, value.trim()).apply()
    }
}
