import java.io.File
import java.util.zip.ZipEntry
import java.util.zip.ZipFile
import java.util.zip.ZipOutputStream
import org.gradle.api.GradleException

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


val finalizeAar = tasks.register("finalizeAar") {
    group = "build"
    description = "Adds README, licenses and version metadata to the Compose release AAR."
    dependsOn("bundleReleaseAar")
    doLast {
        val aarDirectory = layout.buildDirectory.dir("outputs/aar").get().asFile
        val aar = aarDirectory.listFiles { file -> file.name.endsWith("-release.aar") }
            ?.maxByOrNull { it.lastModified() }
            ?: throw GradleException("Compose release AAR not found in ${aarDirectory.absolutePath}")
        val temporary = File(aar.parentFile, aar.name + ".tmp")
        ZipOutputStream(temporary.outputStream()).use { output ->
            ZipFile(aar).use { zip ->
                for (entry in zip.entries()) {
                    if (entry.name in setOf(
                            "README.md",
                            "LICENSE-MIT",
                            "LICENSE-APACHE",
                            "META-INF/mathwright-version.properties",
                        )
                    ) {
                        continue
                    }
                    val copy = ZipEntry(entry.name)
                    copy.time = entry.time
                    if (entry.isDirectory) {
                        copy.method = ZipEntry.STORED
                        copy.size = 0
                        copy.compressedSize = 0
                        copy.crc = 0
                    }
                    output.putNextEntry(copy)
                    if (!entry.isDirectory) {
                        zip.getInputStream(entry).use { it.copyTo(output) }
                    }
                    output.closeEntry()
                }
            }
            fun addFile(name: String, file: File) {
                if (!file.isFile) {
                    throw GradleException("Required Compose AAR payload is missing: ${file.absolutePath}")
                }
                output.putNextEntry(ZipEntry(name))
                file.inputStream().use { it.copyTo(output) }
                output.closeEntry()
            }
            addFile("README.md", File(projectDir, "README.md"))
            addFile("LICENSE-MIT", File(repoRoot, "LICENSE-MIT"))
            addFile("LICENSE-APACHE", File(repoRoot, "LICENSE-APACHE"))
            output.putNextEntry(ZipEntry("META-INF/mathwright-version.properties"))
            output.write("version=$mathwrightVersion\n".toByteArray())
            output.closeEntry()
        }
        if (!aar.delete() || !temporary.renameTo(aar)) {
            throw GradleException("Failed to replace ${aar.absolutePath} with finalized Compose AAR")
        }
    }
}

tasks.matching { it.name == "assembleRelease" }.configureEach {
    finalizedBy(finalizeAar)
}

tasks.register("verifyAar") {
    group = "verification"
    description = "Checks the finalized Compose AAR contains classes, manifest, README, licenses and version metadata."
    dependsOn(finalizeAar)
    doLast {
        val aarDirectory = layout.buildDirectory.dir("outputs/aar").get().asFile
        val aar = aarDirectory.listFiles { file -> file.name.endsWith("-release.aar") }
            ?.maxByOrNull { it.lastModified() }
            ?: throw GradleException("Compose release AAR not found in ${aarDirectory.absolutePath}")
        val expectedEntries = setOf(
            "AndroidManifest.xml",
            "classes.jar",
            "README.md",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "META-INF/mathwright-version.properties",
        )
        val entries = ZipFile(aar).use { zip ->
            zip.entries().asSequence().map { it.name }.toSet()
        }
        val missing = expectedEntries - entries
        if (missing.isNotEmpty()) {
            throw GradleException("Compose AAR is missing entries: ${missing.sorted().joinToString(", ")}")
        }
        println("composeAar=${aar.absolutePath} size=${aar.length()}")
    }
}
