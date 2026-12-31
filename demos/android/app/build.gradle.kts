import java.io.File

val repoRoot = rootProject.projectDir.parentFile.parentFile
val cargoToml = File(repoRoot, "Cargo.toml").readText()
val mathwrightVersion = Regex("(?m)^version\\s*=\\s*\"([^\"]+)\"")
    .find(cargoToml)
    ?.groupValues
    ?.get(1)
    ?: error("Cannot read workspace version from ${File(repoRoot, "Cargo.toml").absolutePath}")
val aar = File(
    repoRoot,
    "android/mathwright/build/outputs/aar/mathwright-android-$mathwrightVersion-release.aar",
)
if (!aar.isFile) {
    error(
        "Mathwright AAR is missing at ${aar.absolutePath}. " +
            "Run `cd android && ./gradlew assembleRelease` first.",
    )
}
val composeAar = File(
    repoRoot,
    "android/mathwright-compose/build/outputs/aar/mathwright-compose-$mathwrightVersion-release.aar",
)
if (!composeAar.isFile) {
    error(
        "Mathwright Compose AAR is missing at ${composeAar.absolutePath}. " +
            "Run `cd android && ./gradlew :mathwright-compose:assembleRelease` first.",
    )
}

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "org.mathwright.demo"
    compileSdk = 36

    defaultConfig {
        applicationId = "org.mathwright.demo"
        minSdk = 24
        targetSdk = 36
        versionCode = 1
        versionName = mathwrightVersion
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
    }

    sourceSets {
        getByName("main").assets.directories.add(File(repoRoot, "fonts").absolutePath)
    }
}

dependencies {
    implementation(files(aar))
    implementation(files(composeAar))
    implementation(platform("androidx.compose:compose-bom:2026.06.01"))
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.core:core:1.18.0")
    implementation("androidx.viewpager2:viewpager2:1.1.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test:core:1.7.0")
    androidTestImplementation("androidx.test.uiautomator:uiautomator:2.3.0")
}
