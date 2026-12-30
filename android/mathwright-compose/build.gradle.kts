import java.io.File

val repoRoot = rootProject.projectDir.parentFile
val cargoToml = File(repoRoot, "Cargo.toml").readText()
val mathwrightVersion = Regex("(?m)^version\\s*=\\s*\"([^\"]+)\"")
    .find(cargoToml)
    ?.groupValues
    ?.get(1)
    ?: error("Cannot read workspace version from ${File(repoRoot, "Cargo.toml").absolutePath}")

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
}

base {
    archivesName.set("mathwright-compose-$mathwrightVersion")
}

android {
    namespace = "org.mathwright.android.compose"
    compileSdk = 36

    defaultConfig {
        minSdk = 24
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
    }
}

dependencies {
    compileOnly(project(":mathwright"))
    api(platform("androidx.compose:compose-bom:2026.06.01"))
    api("androidx.compose.ui:ui")
    api("androidx.compose.foundation:foundation")
}
