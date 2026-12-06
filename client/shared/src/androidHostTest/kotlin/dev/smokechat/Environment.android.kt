package dev.smokechat

actual fun environmentVariable(name: String): String? = System.getenv(name)
