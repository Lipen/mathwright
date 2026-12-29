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

plugins {
    id("com.android.application")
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

    sourceSets {
        getByName("main").assets.directories.add(File(repoRoot, "fonts").absolutePath)
    }
}

dependencies {
    implementation(files(aar))
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test:runner:1.7.0")
}
