---
title: "Встроить Mathwright в Android-приложение"
description: "Использование Android AAR Mathwright из Kotlin или Java поверх C ABI через JNI, конвертация Bitmap и шрифты из AssetManager."
---

Android-хост это тонкая Kotlin/Java-обёртка над C ABI Mathwright.
Он упаковывает `libmathwright_ffi.so` под Android ABI и предоставляет публичный API из пакета `org.mathwright.android`.
JNI-экспорты живут в `crates/mathwright-ffi/src/android_jni.rs` за возможностью `jni`, поэтому хост переиспользует существующий крейт с разрешённым `unsafe` и не меняет символы C ABI.
В Kotlin или Java нет парсера, движка вёрстки или рендерера.
См. [нативные хосты и веб-рендерер](../../explanation/platform-adapters/) для мобильных макетов и границы нативного встраивания.

## Требования и поддерживаемые ABI

- Минимальный Android API 24 при compile SDK 36 и build tools 36.0.0.
- Android NDK 27.3.13750724.
- Gradle 9.9.4 и Android Gradle Plugin 9.5.3.
- Java 17 для сборки Gradle и никаких runtime-зависимостей Java кроме платформы Android.
- Rust-таргеты `aarch64-linux-android` и `x86_64-linux-android`.
- Поддерживаемые ABI: `arm64-v8a` для устройств и `x86_64` для эмулятора.
- Версия AAR читается из корневого `Cargo.toml`, поэтому `just bump` автоматически обновляет версию Gradle-артефакта.

## Установите Android-тулчейн

Установите Android command-line tools в `$ANDROID_HOME/cmdline-tools/latest`.
Добавьте путь к SDK и каталоги инструментов в профиль оболочки, чтобы `android`, `adb` и Gradle находили их в новых терминалах:

```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH"
```

Обновите command-line tools до последней версии и установите нужные пакеты SDK через Android CLI:

```sh
android sdk update cmdline-tools/latest
android sdk install platforms/android-36
android sdk install build-tools/36.0.0
android sdk install platform-tools
android sdk install ndk/27.3.13750724
```

Команда `android sdk list` показывает установленные пакеты.

## Сборка AAR без Android Studio

Установите Rust-таргеты один раз:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
```

Соберите release AAR, запустите локальные unit-тесты и проверьте архив:

```sh
cd android
./gradlew :mathwright:testDebugUnitTest :mathwright:assembleRelease :mathwright:verifyAar
```

Gradle-сборка компилирует `mathwright-ffi` с `--locked --release --features jni` через clang-линкеры NDK и тот же `Cargo.lock`, что и остальные FFI-сборки.
Архив пишется в `android/mathwright/build/outputs/aar/mathwright-android-<version>-release.aar` и включает оба ABI.
Он содержит `classes.jar`, `AndroidManifest.xml`, `jni/arm64-v8a/libmathwright_ffi.so`, `jni/x86_64/libmathwright_ffi.so`, правила ProGuard для потребителей, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` и `META-INF/mathwright-version.properties`.
Опциональный Compose AAR в `android/mathwright-compose/build/outputs/aar/mathwright-compose-<version>-release.aar` содержит `classes.jar`, `AndroidManifest.xml`, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` и `META-INF/mathwright-version.properties` без JNI-библиотек.
Release AAR прикладываются к GitHub Releases и также собираются локально. `tools/check_android_aar.py` проверяет записи архива, список классов, типы машин ELF, символы JNI, версию и отсутствие запросов разрешений. `tools/check_android_surface.py` держит `ErrorCode`, `NativeBridge` и Rust JNI-экспорты согласованными с `include/mathwright.h`.

`demos/android/` это эталонное приложение, которое использует release AAR как внешние файловые зависимости. Оно разделено на четыре вкладки: Gallery показывает статичные отрендеренные образцы для оценки векторной графики и раскладки, Reader демонстрирует выделяемые абзацы `MathText`, кнопка Listen в шапке которых открывает свёрнутую нижнюю шторку, раскрывающуюся в плеер `TextToSpeech` и настройки голосов, а также действия с формулами, Playground это офлайн-песочница с display- и живым инлайн-превью `MathText`, примерами под формат с приоритетом TeX, настройками экспорта и действиями с формулами, а About объясняет демку и ведет к проекту. Тапы по абзацам управляют ридером только после открытия через Listen. Правила метрик смотрите в разделе [Формулы внутри абзацев](../compose-formulas-in-paragraphs/):

```sh
cd android && ./gradlew :mathwright:assembleRelease :mathwright-compose:assembleRelease
cd ../demos/android && ./gradlew assembleDebug
```

## Добавьте AAR в Android-приложение

Скопируйте release AAR в каталог `libs/` модуля приложения.

```sh
mkdir -p app/libs
cp android/mathwright/build/outputs/aar/mathwright-android-<version>-release.aar \
  app/libs/mathwright-android.aar
```

Подключите его как файловую зависимость и оставьте `minSdk` 24 или выше.

```kotlin
android {
    compileSdk = 36
    defaultConfig {
        minSdk = 24
    }
}

dependencies {
    implementation(files("libs/mathwright-android.aar"))
}
```

AAR несёт собственный manifest и JNI-библиотеки для `arm64-v8a` и `x86_64`.
Положите `latinmodern-math.otf` в `app/src/main/assets/fonts/` и читайте его через `FontLoader.readAsset`.
Демо-приложение подключает каталог `fonts/` репозитория через `sourceSets.main.assets`, поэтому его APK содержит шрифт, а сам AAR остаётся без шрифта.

## Использование API

### Kotlin

Kotlin это основной путь интеграции в Android и вызывает тот же Java API из `org.mathwright.android`.

```kotlin
import android.app.Activity
import android.graphics.Bitmap
import android.widget.ImageView
import org.mathwright.android.FontLoader
import org.mathwright.android.LayoutOptions
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RgbaOptions

fun renderFormula(activity: Activity, imageView: ImageView) {
    val font = FontLoader.readAsset(activity.assets, "latinmodern-math.otf")
    MathwrightEngine().use { engine ->
        val fontId = engine.registerFont("latinmodern", font)
        engine.setDefaultMathFont(fontId)
        val bitmap: Bitmap = engine.renderBitmap(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            RgbaOptions(32.0, 0x000000FF),
        )
        imageView.setImageBitmap(bitmap)
    }
}
```

### Java

```java
import android.graphics.Bitmap;
import org.mathwright.android.*;

byte[] font = FontLoader.readAsset(getAssets(), "latinmodern-math.otf");
try (MathwrightEngine engine = new MathwrightEngine()) {
    int fontId = engine.registerFont("latinmodern", font);
    engine.setDefaultMathFont(fontId);

    String svg = engine.renderSvg(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            new SvgOptions(32.0, 0x000000FF));
    Bitmap bitmap = engine.renderBitmap(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            new RgbaOptions(32.0, 0x000000FF));
    String commands = engine.sceneToCommands("\\frac{a+b}{c}");

    String parsed = engine.parse("\\frac{a+b}{c}", InputFormat.TEX);
    String validated = engine.validate("\\frac{a+b}{c}", InputFormat.AUTO);
    String inspected = engine.inspect("\\frac{a+b}{c}", InputFormat.TEX, true);
    String measured = engine.measure("\\frac{a+b}{c}", InputFormat.TEX, true);
    String speech = engine.speech("\\frac{a+b}{c}", RequestOptions.DEFAULT);
    Capabilities capabilities = engine.capabilities();
}
```

`speech(input, options)` возвращает `{ text, document, warnings }`, где `document` это нейтральный план [`speech/1`](../../reference/schemas/), а `text` это базовый английский reference-текст.
Метод не синтезирует аудио и не выбирает голос; хост передаёт текст в `TextToSpeech` или использует `document` с собственным речевым движком.
`speechResult(input, options)` возвращает типизированный `SpeechResult`, а `SpeechHelper` владеет одним экземпляром Android `TextToSpeech`, ставит реплики в очередь до завершения инициализации, перечисляет голоса движка через `availableVoices`, выбирает их через `setVoice`, применяет `setSpeechRate` и сообщает о результате в главном потоке.

`MathwrightEngine` и `MathwrightScene` реализуют `AutoCloseable`, а повторные вызовы `close()` безопасны.
Закрытые движки и Scene отклоняют дальнейшее использование через `IllegalStateException`.
`setPreamble(String)` компилирует и атомарно заменяет engine-scoped TeX-преамбулу, а опции запроса несут request-scoped преамбулы и опциональные display `wrapWidth`/`wrapAlign` только для операций с вёрсткой. Пустая строка очищает её, а встроенный NUL завершается ошибкой `ErrorCode.INVALID_ARGUMENT`.
Scene держит собственные нативные шрифты, поэтому продолжает рисовать после закрытия движка. `layout` возвращает принадлежащую вызывающему `MathwrightScene` с `metrics`, `itemCount`, `serialize`, `warningsJson`, `renderSvg`, `renderRgba` и `toCommands`. `renderSvg`, `renderRgba`, `renderBitmap` и `sceneToCommands` это удобные методы поверх вёрстки TeX. `parse`, `validate`, `inspect` и `measure` принимают `RequestOptions`, у `inspect` есть перегрузка с `InspectOptions` для фильтрации, все по умолчанию используют `InputFormat.TEX`, а `InputFormat.AUTO` включает автоопределение.
`addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` управляют текстовым fallback и отчётом `fonts/1`.
К публичным типам также относятся `EngineOptions`, `Limits`, `LimitsProfile`, `RequestOptions`, `InspectOptions`, `SceneMetrics`, `SceneFormat`, `MathwrightException`, `MathwrightLoadException`, `FontLoader` и `BitmapHelper`.
`FormulaSpan` рисует формулу в выделяемом `TextView`, а `FormulaSpan.create(...)` выполняет вёрстку, ограничение размера и рендер bitmap под размер текста.
`FormulaActions` предоставляет конвертацию, буфер обмена, экспорт PNG/SVG, intent-хелперы шаринга и chooser, а `FormulaExportOptions` настраивает фон, разрешение и поля. Манифест AAR объявляет `MathwrightFileProvider` с authority `${applicationId}.mathwright.provider` для шаринга изображений.

## Compose-компоненты и действия с формулами

`mathwright-compose` это опциональный AAR поверх базового Android-хоста с `MathBlock`, инлайн `MathText` и `MathEditor`.
`MathText(selectable = true)` оборачивает текст в `SelectionContainer`. В Compose 1.11 нет публичного хука копирования для inline-контента, поэтому плейсхолдеры формул доступны через `onFormulaLongClick`, а действия с формулами в Reader открываются долгим нажатием через `FormulaActionSheet`.
Формулы рисуются путями Compose из `draw-commands/1`, поэтому остаются векторно-чёткими в светлой, тёмной и динамической теме без WebView.
Базовый AAR при этом не получает Compose-зависимость.
Расширенное приложение `demos/android/` подключает оба AAR и организовано вокруг четырех ролей: Gallery показывает статичные отрендеренные образцы, Reader демонстрирует инлайн- и display-формулы с выделяемым текстом `MathText`, а кнопка Listen в шапке открывает свёрнутую нижнюю шторку с управлением чтением вслух и выбором голоса, и действиями с формулами, Playground это офлайн-песочница, связывающая редактор с display- и живым инлайн-превью, примерами под формат, настройками экспорта и действиями с формулами, а About объясняет демку и ведет к проекту.
Долгое нажатие на образец Gallery или нажатие на иконку Playground загружает эту формулу в Playground, а Reader рисует инлайн- и display-формулы, оставляет выделение текста через `MathText(selectable = true)` и открывает чтение вслух из свёрнутой нижней шторки с переключением абзацев, диалогом скорости со слайдером и быстрыми пресетами, диалогом выбора и поиска голосов Android TextToSpeech и обработкой кнопки Назад, которая сначала закрывает шторку. Долгое нажатие на формулу открывает `FormulaActionSheet`. Закрытие шторки кнопкой Назад при остановленном чтении возвращает тапы и выделение текста к обычному поведению.
Playground по умолчанию открывается в TeX, не фокусирует редактор и не поднимает клавиатуру, а при смене формата заменяет нетронутый пример тем же понятием на новом языке.
Компактный конвертер Quick Formula открывается из `ACTION_SEND`, `ACTION_PROCESS_TEXT` и плитки Quick Settings, а Playground делится PNG, SVG, TeX, UnicodeMath и MathML напрямую и показывает те же действия в меню долгого нажатия.

Демка также принимает формулы из других приложений через `ACTION_PROCESS_TEXT` и `ACTION_SEND`, предлагает плитку Quick Settings и делится PNG, SVG или TeX через системный лист Android.
Компактная политика форматов оставляет TeX основным текстовым форматом, прячет UnicodeMath и MathML за прогрессивным раскрытием, оставляет OMML в API хоста, но не в основном мобильном UI, и использует PNG как основной формат картинки для шаринга.
Внешний ввод разбирается с request-scoped лимитами `untrusted`, а приложение не делает сетевых запросов.

## Шрифты и конвертация Bitmap

`FontLoader.readAsset(AssetManager, String)` читает шрифт из assets приложения, `FontLoader.readFile(File)` и `FontLoader.readPath(String)` читают файлы приложения, а `registerFont` также принимает массивы байтов.
Движок копирует байты шрифта при регистрации, поэтому вызывающий может освободить буферы после вызова.
Отсутствующий asset или файл завершается `IOException`, а неизвестный идентификатор шрифта или повреждённая таблица шрифта возвращает `ErrorCode.FONT`. Отсутствующий математический глиф возвращает `ErrorCode.MISSING_GLYPH`.
Latin Modern Math лежит в assets инструментальных тестов и демо-приложения, но не внутри AAR.

Растровый вывод Mathwright хранится как прямой RGBA в `RgbaImage` с положительными шириной и высотой и точной длиной `width * height * 4` байт.
`BitmapHelper.toBitmap` создаёт `ARGB_8888` bitmap и упаковывает каждый пиксель как `(alpha << 24) | (red << 16) | (green << 8) | blue`, а `renderBitmap` вызывает его напрямую.
Инструментальный тест проверяет порядок красного и синего каналов на однотонных пикселях и на отрисованной красной формуле.

## Ошибки, лимиты, capabilities и потоки

Нативные ошибки превращаются в проверяемый `MathwrightException` со `status`, `code`, `stage`, spans, необязательными `format`, `path`, картой details, `line`, `column` и нативным сообщением.
Числовые коды идут от неверного аргумента 1 до фронтенда 11 и io 12, без общего кода отмены.
JNI передаёт структурированные поля ошибки без разбора текста сообщения.
Точки входа JNI перехватывают паники Rust и переводят их в `ErrorCode.INTERNAL`, а нулевые и закрытые дескрипторы отклоняются понятными сообщениями о неверном аргументе.
Ошибки загрузки библиотеки, несовпадение версии и несовпадение ABI бросают `MathwrightLoadException` с ожидаемым именем библиотеки и поддерживаемыми ABI.

```java
Limits active = engine.limits();
Limits tight = active.withMaxInputBytes(4);
engine.setLimits(tight);
engine.clearCache();
```

`engine.limits()` читает нативный снимок всех 16 полей `mw_limits_t`, `setLimits()` заменяет их и очищает кэш вёрстки, а каждое поле буквально включая ноль. `defaultLimits()`, `resetLimits()`, `setLimitsProfile(LimitsProfile)` и `limitsForProfile(LimitsProfile)` выставляют значения по умолчанию и именованные профили. `capabilities()` возвращает JSON-документ [`capabilities/1`](../../reference/schemas/) с хостом `android-jni`, выводами, активными лимитами, профилями лимитов, моделью потоков и флагом детерминизма.
Все общие вызовы C ABI, доступные хосту, выставлены на Android.
Android-хост предоставляет SVG, RGBA, `draw-commands/1`, fonts, Scene, MathML, канонические текстовые экспорты и вывод `speech/1`.
Обёртки синхронизируют вызовы одного дескриптора движка, независимые движки работают параллельно, а нативный движок реализует `Send + Sync`.
Хост не делает сетевых запросов, а манифест AAR не запрашивает разрешения.

## Тесты и CI

Локальные unit-тесты JVM покрывают capabilities, шрифты, вёрстку, сериализацию и жизненный цикл Scene, parse/inspect/measure/validate, SVG, RGBA, команды Canvas, лимиты, управление кэшем, неверные дескрипторы, некорректный UTF-8, неподдерживаемые команды, отсутствующие глифы, несколько движков и детерминизм.
Для этих тестов собирается host-библиотека JNI командой `cargo build --locked -p mathwright-ffi --features jni`.
Инструментальные тесты на эмуляторе Android покрывают загрузку AAR и нативной библиотеки, шрифты из байтов, `AssetManager` и файлов, порядок каналов Bitmap, отсутствие сетевого разрешения, жизненный цикл, ошибки и детерминированные результаты.
Ночной CI запускает unit-тесты, сборку release AAR, проверки AAR и поверхности и сборку демо.
Еженедельный и ручной Android-эмуляторный workflow запускает инструментальные smoke-тесты на `x86_64` с образом API 30 `default` в программном режиме TCG, потому что стандартные hosted Linux runners не предоставляют `/dev/kvm`.
Обе библиотеки `arm64-v8a` и `x86_64` кросс-собираются, линкуются с выравниванием страниц 16 КБ и проверяются внутри AAR, а эмуляционный smoke проверяет Java API, загрузку JNI и каналы Bitmap от начала до конца.

См. [Справочник по C API](../../reference/c-api/) и [Платформенные адаптеры](../../explanation/platform-adapters/) для общего контракта.
