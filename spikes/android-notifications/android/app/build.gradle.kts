plugins {
    id("com.android.application")
}

android {
    namespace = "dev.smokechat.spike"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.smokechat.spike"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "1"
    }
}

dependencies {
    implementation("com.squareup.okhttp3:okhttp:4.12.0")
}
