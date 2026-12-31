# Mathwright Compose host

Optional Jetpack Compose components built over the Mathwright Android AAR.

The module provides `MathBlock`, inline `MathText`, `MathEditor`, shared formula action models and `LocalMathwrightEngine`.
It contains no parser, layout engine or renderer logic and does not bundle JNI libraries.

[Android host guide](https://lipen.github.io/mathwright/docs/how-to/embed-on-android/)

## Requirements

- The base `mathwright-android-<version>-release.aar` from the Android host module.
- Compile SDK 36, minimum API 24 and Java 17.
- Compose BOM `2026.06.01` or a compatible Compose release.

## Build

```sh
cd android
./gradlew :mathwright-compose:assembleRelease
```

The archive is written to `android/mathwright-compose/build/outputs/aar/mathwright-compose-<version>-release.aar`.
Add both the base AAR and the Compose AAR to the application's `libs/` directory:

```kotlin
android {
    compileSdk = 36
    buildFeatures { compose = true }
    defaultConfig { minSdk = 24 }
}

dependencies {
    implementation(files("libs/mathwright-android.aar"))
    implementation(files("libs/mathwright-compose.aar"))
    implementation(platform("androidx.compose:compose-bom:2026.06.01"))
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.foundation:foundation")
}
```

## Usage

Provide the engine at the composition root:

```kotlin
CompositionLocalProvider(LocalMathwrightEngine provides engine) {
    MathBlock(source = "\\frac{a+b}{c}", display = true)
    MathText(
        parts = listOf(
            MathTextPart.Text("The identity "),
            MathTextPart.Formula("e^{i\\pi} + 1 = 0"),
            MathTextPart.Text(" holds."),
        ),
        selectable = true,
    )
    MathEditor(source = source, onSourceChange = { source = it })
}
```

`MathText` draws inline formulas on the text baseline with shared-baseline vector paths.
With `selectable = true`, prose can be selected and copied through Compose's selection container; formula placeholders expose `onFormulaLongClick` for formula actions and canonical TeX copying.
`MathEditor` debounces live previews and keeps the last valid preview while the source is being edited.
