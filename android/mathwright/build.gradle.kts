import java.io.File
import java.util.Locale
import java.util.zip.ZipEntry
import java.util.zip.ZipFile
import java.util.zip.ZipOutputStream
import org.gradle.api.GradleException
import org.gradle.api.tasks.Copy
import org.gradle.api.tasks.Exec

val repoRoot = rootProject.projectDir.parentFile
val cargoToml = File(repoRoot, "Cargo.toml").readText()
val mathwrightVersion = Regex("(?m)^version\\s*=\\s*\"([^\"]+)\"")
    .find(cargoToml)
    ?.groupValues
    ?.get(1)
    ?: error("Cannot read workspace version from ${File(repoRoot, "Cargo.toml").absolutePath}")
val minSdkVersion = 24
val ndkVersionString = "27.3.13750724"
val abiVersion = Regex("""(?m)^#define\s+MW_ABI_VERSION\s+(\d+)""")
    .find(File(repoRoot, "include/mathwright.h").readText())
    ?.groupValues
    ?.get(1)
    ?: error("Cannot read MW_ABI_VERSION from include/mathwright.h")
val abiTargets = listOf(
    "arm64-v8a" to "aarch64-linux-android",
    "x86_64" to "x86_64-linux-android",
)
val abiNames = abiTargets.map { it.first }
val fontFile = File(repoRoot, "fonts/latinmodern-math.otf")

plugins {
    id("com.android.library")
}

base {
    archivesName.set("mathwright-android-$mathwrightVersion")
}

val generatedJniLibs = layout.buildDirectory.dir("generated/jniLibs")

val hostOs = System.getProperty("os.name").lowercase(Locale.ROOT)
val ndkHostTag = when {
    hostOs.contains("linux") -> "linux-x86_64"
    hostOs.contains("mac") || hostOs.contains("darwin") -> "darwin-x86_64"
    hostOs.contains("windows") -> "windows-x86_64"
    else -> throw GradleException("Unsupported Android NDK host OS: $hostOs")
}
val ndkDir = androidComponents.sdkComponents.sdkDirectory
    .map { it.dir("ndk/$ndkVersionString") }
val ndkToolchainBin = ndkDir.map {
    it.dir("toolchains/llvm/prebuilt/$ndkHostTag/bin")
}

val buildHostNative = tasks.register<Exec>("buildHostNative") {
    group = "build"
    description = "Builds the host JNI library for local JVM unit tests."
    workingDir(repoRoot)
    commandLine("cargo", "build", "--locked", "-p", "mathwright-ffi", "--features", "jni")
    outputs.upToDateWhen { false }
}

val nativeLibraries = tasks.register("buildAndroidNative") {
    group = "build"
    description = "Cross-compiles mathwright-ffi with JNI for the supported Android ABIs."
}

val prepareNativeLibs = tasks.register("prepareNativeLibs") {
    group = "build"
    description = "Cleans the generated Android jniLibs staging directory."
    doLast {
        generatedJniLibs.get().asFile.deleteRecursively()
        generatedJniLibs.get().asFile.mkdirs()
    }
}

for ((abi, target) in abiTargets) {
    val suffix = abi.replace("-", "").replace("_", "")
    val build = tasks.register<Exec>("buildNative${suffix.replaceFirstChar { it.uppercase(Locale.ROOT) }}") {
        group = "build"
        description = "Cross-compiles mathwright-ffi with JNI for $abi."
        workingDir(repoRoot)
        val clang = File(ndkToolchainBin.get().asFile, "${target}${minSdkVersion}-clang")
        doFirst {
            if (!clang.isFile) {
                throw GradleException(
                    "Android NDK clang not found: ${clang.absolutePath}. " +
                        "Install NDK $ndkVersionString with sdkmanager.",
                )
            }
        }
        val targetEnv = target.uppercase(Locale.ROOT).replace('-', '_')
        environment("CARGO_TARGET_${targetEnv}_LINKER", clang.absolutePath)
        environment(
            "CARGO_TARGET_${targetEnv}_RUSTFLAGS",
            "-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384",
        )
        environment("CC_$target", clang.absolutePath)
        environment("AR_$target", File(clang.parentFile, "llvm-ar").absolutePath)
        environment("RANLIB_$target", File(clang.parentFile, "llvm-ranlib").absolutePath)
        commandLine(
            "cargo",
            "build",
            "--locked",
            "--release",
            "-p",
            "mathwright-ffi",
            "--features",
            "jni",
            "--target",
            target,
        )
        outputs.upToDateWhen { false }
    }
    val stage = tasks.register<Copy>("stageNative${suffix.replaceFirstChar { it.uppercase(Locale.ROOT) }}") {
        group = "build"
        description = "Stages libmathwright_ffi.so for $abi."
        dependsOn(build, prepareNativeLibs)
        from(File(repoRoot, "target/$target/release/libmathwright_ffi.so"))
        into(File(generatedJniLibs.get().asFile, abi))
    }
    nativeLibraries.configure {
        dependsOn(stage)
    }
}

android {
    namespace = "org.mathwright.android"
    compileSdk = 36
    ndkVersion = ndkVersionString

    defaultConfig {
        minSdk = minSdkVersion
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        consumerProguardFiles("consumer-rules.pro")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        buildConfig = false
    }

    sourceSets {
        getByName("main").jniLibs.directories.add(generatedJniLibs.get().asFile.absolutePath)
        getByName("androidTest").assets.directories.add(File(repoRoot, "fonts").absolutePath)
    }

    testOptions {
        unitTests.all {
            it.useJUnit()
            it.dependsOn(buildHostNative)
            it.systemProperty("java.library.path", File(repoRoot, "target/debug").absolutePath)
            it.systemProperty("mathwright.test.font", fontFile.absolutePath)
        }
    }
}

dependencies {
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test:runner:1.7.0")
}

tasks.named("preBuild") {
    dependsOn(nativeLibraries)
}

tasks.matching { it.name.startsWith("merge") && it.name.endsWith("JniLibFolders") }.configureEach {
    dependsOn(prepareNativeLibs, nativeLibraries)
}

val finalizeAar = tasks.register("finalizeAar") {
    group = "build"
    description = "Adds README, licenses and version metadata to the release AAR."
    dependsOn("bundleReleaseAar")
    doLast {
        val aarDirectory = layout.buildDirectory.dir("outputs/aar").get().asFile
        val candidates = aarDirectory.listFiles { file -> file.name.endsWith("-release.aar") }
            ?.sortedBy { it.lastModified() }
            .orEmpty()
        val aar = candidates.lastOrNull()
            ?: throw GradleException("Release AAR not found in ${aarDirectory.absolutePath}")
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
                    throw GradleException("Required AAR payload is missing: ${file.absolutePath}")
                }
                output.putNextEntry(ZipEntry(name))
                file.inputStream().use { it.copyTo(output) }
                output.closeEntry()
            }
            addFile("README.md", File(repoRoot, "android/README.md"))
            addFile("LICENSE-MIT", File(repoRoot, "LICENSE-MIT"))
            addFile("LICENSE-APACHE", File(repoRoot, "LICENSE-APACHE"))
            output.putNextEntry(ZipEntry("META-INF/mathwright-version.properties"))
            output.write(
                "version=$mathwrightVersion\nabiVersion=$abiVersion\nabis=${abiNames.joinToString(",")}\n".toByteArray(),
            )
            output.closeEntry()
        }
        if (!aar.delete() || !temporary.renameTo(aar)) {
            throw GradleException("Failed to replace ${aar.absolutePath} with finalized AAR")
        }
    }
}

tasks.matching { it.name == "assembleRelease" }.configureEach {
    finalizedBy(finalizeAar)
}

tasks.register("verifyAar") {
    group = "verification"
    description = "Checks the finalized AAR contains classes, JNI libraries, manifest and README."
    dependsOn(finalizeAar)
    doLast {
        val aarDirectory = layout.buildDirectory.dir("outputs/aar").get().asFile
        val aar = aarDirectory.listFiles { file -> file.name.endsWith("-release.aar") }
            ?.maxByOrNull { it.lastModified() }
            ?: throw GradleException("Release AAR not found in ${aarDirectory.absolutePath}")
        val expectedJni = abiNames.map { "jni/$it/libmathwright_ffi.so" }
        val expectedEntries = setOf(
            "AndroidManifest.xml",
            "classes.jar",
            "README.md",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "META-INF/mathwright-version.properties",
        ) + expectedJni
        val entries = ZipFile(aar).use { zip ->
            zip.entries().asSequence().map { it.name }.toSet()
        }
        val missing = expectedEntries - entries
        if (missing.isNotEmpty()) {
            throw GradleException("AAR is missing entries: ${missing.sorted().joinToString(", ")}")
        }
        println("aar=${aar.absolutePath} size=${aar.length()}")
    }
}

tasks.named("check") {
    dependsOn(buildHostNative)
}
