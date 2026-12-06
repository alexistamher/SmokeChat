package dev.smokechat

import platform.Foundation.NSProcessInfo

actual fun environmentVariable(name: String): String? =
    NSProcessInfo.processInfo.environment[name] as? String
