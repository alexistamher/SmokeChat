import org.jetbrains.kotlin.gradle.targets.native.tasks.KotlinNativeSimulatorTest

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.android.kmp.library)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.compose.multiplatform)
    alias(libs.plugins.wire)
}

kotlin {
    jvmToolchain(17)

    android {
        namespace = "dev.smokechat.shared"
        compileSdk = libs.versions.compileSdk.get().toInt()
        minSdk = libs.versions.minSdk.get().toInt()
        withHostTestBuilder {}
    }

    listOf(iosArm64(), iosSimulatorArm64()).forEach {
        it.binaries.framework {
            baseName = "Shared"
            isStatic = true
        }
    }

    sourceSets {
        commonMain.dependencies {
            implementation(libs.compose.runtime)
            implementation(libs.compose.foundation)
            implementation(libs.compose.material3)
            implementation(libs.coroutines.core)
            implementation(libs.ktor.core)
            implementation(libs.ktor.websockets)
            implementation(libs.wire.runtime)
        }
        commonTest.dependencies {
            implementation(kotlin("test"))
            implementation(libs.coroutines.test)
        }
        androidMain.dependencies { implementation(libs.ktor.okhttp) }
        iosMain.dependencies { implementation(libs.ktor.darwin) }
    }
}

wire {
    sourcePath { srcDir("../../proto") }
    kotlin {}
}

// Las pruebas contra un server real solo se ejecutan con -PserverUrl=http://127.0.0.1:8080.
val serverUrl = providers.gradleProperty("serverUrl").orNull
tasks.withType<AbstractTestTask>().configureEach {
    if (serverUrl == null) filter.excludeTestsMatching("*RealServerTest*")
    filter.isFailOnNoMatchingTests = false
}
tasks.withType<Test>().configureEach {
    environment("SMOKECHAT_URL", serverUrl.orEmpty())
    val testdata = rootDir.resolve("../proto/testdata")
    inputs.dir(testdata)
    systemProperty("testdata", testdata.path)
    // El server no es una entrada de Gradle, así que un resultado anterior no vale.
    if (serverUrl != null) outputs.upToDateWhen { false }
}
tasks.withType<KotlinNativeSimulatorTest>().configureEach {
    // simctl pasa al simulador las variables con este prefijo, sin él.
    environment("SIMCTL_CHILD_SMOKECHAT_URL", serverUrl.orEmpty())
    if (serverUrl != null) outputs.upToDateWhen { false }
}
