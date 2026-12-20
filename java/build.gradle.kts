import java.util.Locale
import org.gradle.api.tasks.JavaExec
import org.gradle.api.tasks.compile.JavaCompile
import org.gradle.api.tasks.testing.Test

val cargoToml = providers.fileContents(layout.projectDirectory.file("../Cargo.toml")).asText.get()
val mathwrightVersion = Regex("(?m)^version\\s*=\\s*\"([^\"]+)\"")
    .find(cargoToml)
    ?.groupValues
    ?.get(1)
    ?: "0.0.0"
val abiVersion = Regex("""(?m)^#define\s+MW_ABI_VERSION\s+(\d+)""")
    .find(layout.projectDirectory.file("../include/mathwright.h").asFile.readText())
    ?.groupValues
    ?.get(1)
    ?: error("Cannot read MW_ABI_VERSION from include/mathwright.h")
val nativePlatform: String = run {
    val os = System.getProperty("os.name").lowercase(Locale.ROOT)
    val arch = System.getProperty("os.arch").lowercase(Locale.ROOT)
    val osPart = when {
        os.contains("linux") -> "linux"
        os.contains("mac") || os.contains("darwin") -> "macos"
        os.contains("windows") -> "windows"
        else -> error("Unsupported Mathwright JVM host OS: $os")
    }
    val archPart = when (arch) {
        "amd64", "x86_64" -> "x86_64"
        "aarch64", "arm64" -> "aarch64"
        else -> error("Unsupported Mathwright JVM host architecture: $arch")
    }
    "$osPart-$archPart"
}
val nativeLibraryName: String = when {
    nativePlatform.startsWith("linux") -> "libmathwright_ffi.so"
    nativePlatform.startsWith("macos") -> "libmathwright_ffi.dylib"
    nativePlatform.startsWith("windows") -> "mathwright_ffi.dll"
    else -> error("Unsupported Mathwright JVM platform: $nativePlatform")
}
val nativeDir = providers.gradleProperty("mathwright.native.dir")
    .map { layout.projectDirectory.dir(it) }
    .orElse(layout.projectDirectory.dir("../target/debug"))
val generatedResourcesDir = layout.buildDirectory.dir("generated/native-resources")

group = "org.mathwright"
version = mathwrightVersion

plugins {
    `java-library`
}

java {
    sourceCompatibility = JavaVersion.VERSION_22
    targetCompatibility = JavaVersion.VERSION_22
    withSourcesJar()
}

tasks.withType<JavaCompile>().configureEach {
    options.release.set(22)
    options.encoding = "UTF-8"
}

sourceSets.main {
    resources.srcDir(generatedResourcesDir)
}

val stageNative = tasks.register<Copy>("stageNative") {
    group = "build"
    description = "Stages the platform C ABI library into the JVM host resources."
    val sourceFile = nativeDir.map { it.file(nativeLibraryName) }.get().asFile
    doFirst {
        if (!sourceFile.isFile) {
            throw GradleException(
                "Native library not found at ${sourceFile.absolutePath}. " +
                    "Run `cargo build --locked -p mathwright-ffi` or pass " +
                    "`-Pmathwright.native.dir=<dir>`.",
            )
        }
    }
    from(sourceFile) {
        into("org/mathwright/native/$nativePlatform")
    }
    into(generatedResourcesDir)
}

tasks.processResources {
    dependsOn(stageNative)
}

tasks.jar {
    manifest {
        attributes(
            "Implementation-Title" to "Mathwright JVM host",
            "Implementation-Version" to mathwrightVersion,
            "Mathwright-ABI-Version" to abiVersion,
        )
    }
    from(layout.projectDirectory.file("../LICENSE-MIT")) {
        into("META-INF")
    }
    from(layout.projectDirectory.file("../LICENSE-APACHE")) {
        into("META-INF")
    }
    from(layout.projectDirectory.file("README.md"))
}

val jvmSmokeTest = tasks.register<JavaExec>("jvmSmokeTest") {
    group = "verification"
    description = "Runs Mathwright JVM smoke tests against the native C ABI library."
    dependsOn(tasks.named("classes"), tasks.named("processResources"), tasks.named("testClasses"))
    classpath = sourceSets.test.get().runtimeClasspath
    mainClass.set("org.mathwright.SmokeTests")
    workingDir = layout.projectDirectory.asFile
    jvmArgs("--enable-native-access=ALL-UNNAMED")
}

tasks.named<Test>("test") {
    enabled = false
}

tasks.named("check") {
    dependsOn(jvmSmokeTest)
}

tasks.named("build") {
    dependsOn(jvmSmokeTest)
}
