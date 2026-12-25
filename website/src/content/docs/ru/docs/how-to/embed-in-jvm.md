---
title: "Встроить Mathwright в JVM-приложение"
description: "Java 22+ хост Mathwright для Java и Kotlin поверх C ABI через Foreign Function and Memory API."
---

JVM-хост это тонкая Java 22+ обёртка над C ABI Mathwright.
Он использует Java Foreign Function and Memory API (`java.lang.foreign`) напрямую и не добавляет JNI-прослойку, зависимость JNA или парсер и layout на Java.
Публичный API состоит из обычных Java-классов, поэтому Kotlin/JVM-приложения используют тот же jar и классы напрямую без отдельной обёртки.

## Требования и поддерживаемые платформы

- JDK 22 или новее, потому что FFM API стал финальным начиная с JDK 22.
- 64-битная платформа с нативной библиотекой `mathwright-ffi`.
- CI собирает и запускает smoke-набор на Linux x64, macOS arm64 и Windows x64.

Java-пакет называется `org.mathwright`, проект Gradle живёт в `java/`.
Версия артефакта читается из корневого `Cargo.toml` рабочего пространства.

## Сборка нативной библиотеки и JAR

Соберите библиотеку C ABI из корня репозитория, затем запустите проверки JVM:

```sh
cargo build --locked -p mathwright-ffi
cd java
./gradlew check
./gradlew jar
```

`./gradlew check` запускает smoke-набор без внешних зависимостей против настоящей нативной библиотеки. `./gradlew jar` создаёт `java/build/libs/mathwright-jvm-<version>.jar` с Java-классами, платформенной нативной библиотекой, лицензиями и `java/README.md`.
Первый срез распространяется как локальный или CI-артефакт и не публикуется в Maven Central.

Если нативная библиотека собрана вне `target/debug`, передайте её каталог явно:

```sh
cd java
./gradlew check -Pmathwright.native.dir=/path/to/native/library/dir
```

## Использование из Gradle

Сначала соберите JAR для целевой ОС и архитектуры.
Скопируйте `java/build/libs/mathwright-jvm-<version>.jar` в каталог `libs/` приложения как `libs/mathwright-jvm.jar`.
JAR содержит Java API и нативную библиотеку для платформы, на которой он собран.

Для Java-приложения используйте такую настройку `build.gradle.kts`.

```kotlin
import org.gradle.api.tasks.JavaExec
import org.gradle.api.tasks.compile.JavaCompile

plugins {
    application
}

repositories {
    mavenCentral()
}

dependencies {
    implementation(files("libs/mathwright-jvm.jar"))
}

java {
    sourceCompatibility = JavaVersion.VERSION_22
    targetCompatibility = JavaVersion.VERSION_22
}

tasks.withType<JavaCompile>().configureEach {
    options.release.set(22)
}

application {
    mainClass.set("org.example.Main")
}

tasks.named<JavaExec>("run") {
    jvmArgs("--enable-native-access=ALL-UNNAMED")
}
```

Для Kotlin/JVM-приложения используйте плагин Kotlin и ориентируйтесь на JVM 22.

```kotlin
import org.gradle.api.tasks.JavaExec
import org.gradle.api.tasks.compile.JavaCompile
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    kotlin("jvm") version "2.2.10"
    application
}

repositories {
    mavenCentral()
}

dependencies {
    implementation(files("libs/mathwright-jvm.jar"))
}

java {
    sourceCompatibility = JavaVersion.VERSION_22
    targetCompatibility = JavaVersion.VERSION_22
}

tasks.withType<JavaCompile>().configureEach {
    options.release.set(22)
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_22)
    }
}

application {
    mainClass.set("MainKt")
}

tasks.named<JavaExec>("run") {
    jvmArgs("--enable-native-access=ALL-UNNAMED")
}
```

Флаг `--enable-native-access=ALL-UNNAMED` убирает предупреждения FFM на JDK 24 и новее и безвреден на JDK 22.
Чтобы загрузить нативную библиотеку из другого каталога, добавьте `-Dmathwright.native.library=/path/to/libmathwright_ffi.so` в тот же `jvmArgs` или задайте `MATHWRIGHT_NATIVE_LIBRARY`.
Собирайте JAR на каждой целевой ОС и архитектуре, чтобы ресурс classpath был доступен.

## Загрузка нативной библиотеки

Загрузчик ищет библиотеку в таком порядке:

1. системное свойство `mathwright.native.library`;
2. переменная окружения `MATHWRIGHT_NATIVE_LIBRARY`;
3. ресурс classpath `org/mathwright/native/<platform>/<library>`, который упаковывает Gradle.

Идентификатор платформы использует нормализованные имена ОС и архитектуры, например `linux-x86_64`, `macos-aarch64` и `windows-x86_64`.
Имя библиотеки — `libmathwright_ffi.so`, `libmathwright_ffi.dylib` или `mathwright_ffi.dll`.
При ошибке загрузки `MathwrightLoadException` сообщает платформу, все проверенные пути и причину.
Неподдерживаемая ОС или архитектура, отсутствующий явный путь или отсутствующий ресурс classpath никогда не маскируются под ошибку разбора.

Java 24 и новее может требовать флаг JVM `--enable-native-access=ALL-UNNAMED`, чтобы убрать предупреждение restricted native access.
Gradle-задача smoke уже передаёт этот флаг.

## Использование API

### Java

```java
import java.nio.file.Files;
import java.nio.file.Path;
import org.mathwright.*;

try (MathwrightEngine engine = new MathwrightEngine()) {
    byte[] font = Files.readAllBytes(Path.of("fonts/latinmodern-math.otf"));
    int fontId = engine.registerFont("latinmodern", font);
    engine.setDefaultMathFont(fontId);

    String svg = engine.renderSvg(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            new SvgOptions(32.0, 0x000000FF));
    RgbaImage image = engine.renderRgba(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            RgbaOptions.DEFAULT);
    String commands = engine.sceneToCommands("\\frac{a+b}{c}");

    String parsed = engine.parse("\\frac{a+b}{c}", InputFormat.TEX);
    String validated = engine.validate("\\frac{a+b}{c}", InputFormat.AUTO);
    String inspected = engine.inspect("\\frac{a+b}{c}", InputFormat.TEX, true);
    String measured = engine.measure("\\frac{a+b}{c}", InputFormat.TEX, true);
    String capabilities = engine.capabilities();
}
```

### Kotlin

Kotlin/JVM вызывает те же классы без отдельной обёртки.
`AutoCloseable.use` закрывает нативный движок после блока.

```kotlin
import java.nio.file.Files
import java.nio.file.Path
import org.mathwright.LayoutOptions
import org.mathwright.MathwrightEngine
import org.mathwright.SvgOptions

fun main() {
    MathwrightEngine().use { engine ->
        val font = Files.readAllBytes(Path.of("fonts/latinmodern-math.otf"))
        val fontId = engine.registerFont("latinmodern", font)
        engine.setDefaultMathFont(fontId)

        val svg = engine.renderSvg(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            SvgOptions(32.0, 0x000000FF),
        )
        println(svg)
    }
}
```

Kotlin не требует объявлять checked-исключения для `MathwrightException`.
Перехватывайте его явно, когда нужны `code()`, `kind()`, `diagnosticCode()`, `offset()`, `stage()`, `format()`, `path()` или `detailsJson()`.

`MathwrightEngine` и `MathwrightScene` реализуют `AutoCloseable`. `registerFont` копирует байты шрифта в нативный движок, а `setDefaultMathFont` выбирает математический шрифт по умолчанию. `registerFont(name, Path)` читает файлы шрифтов напрямую. `addTextFontFallback`, `setTextFontFallbacks`, `clearTextFontFallbacks` и `fonts()` управляют текстовым fallback и отчётом `fonts/1`. `renderSvg`, `renderRgba` и `sceneToCommands` верстают TeX через C ABI. Нейтральные к формату `parse`, `validate`, `inspect` и `measure` принимают `RequestOptions` и `InspectOptions` и по умолчанию используют `InputFormat.TEX`, а `InputFormat.AUTO` включает автоопределение. `layout` возвращает принадлежащую вызывающему `MathwrightScene` с `metrics`, `itemCount`, `serialize`, `warningsJson`, `traceJson`, `hitTest`, `selectionRects`, `renderSvg`, `renderRgba` и `toCommands`. `setPreamble(String)` компилирует и атомарно заменяет engine-scoped TeX-преамбулу, а опции запроса несут request-scoped преамбулы. Пустая строка очищает engine-преамбулу, а некорректная преамбула сохраняет прежнее состояние и бросает `MathwrightException` с `ErrorCode.FRONTEND`.
Scene держит нативную библиотеку открытой до `close()`, даже если движок закрыт раньше.

## Ошибки, лимиты и capabilities

Нативные ошибки превращаются в проверяемый `MathwrightException`, заполненный из структурированного нативного снимка: числовой статус C ABI, `ErrorCode`, `kind`, `diagnosticCode`, непустой `stage`, локальные UTF-16 `offset` и `span`, `byteSpan`, необязательные `format`, `path`, `detailsJson`, строка, колонка, типизированные поля лимита и глифа и нативное сообщение.
Числовые коды совпадают с C ABI: неверный аргумент 1, разбор 2, неподдерживаемая конструкция 3, отсутствующий глиф 4, шрифт 5, лимит ресурсов 6, Scene 7, рендеринг 8, внутренняя ошибка 9, IR 10, фронтенд 11 и io 12. Общего кода отмены нет. `null`-аргументы Java отклоняются до нативного вызова, а некорректные форматы и неверные опции запроса, вёрстки и рендеринга валидирует нативный слой и возвращает общие коды.
Локальные UTF-16 смещения и стадии получаются преобразованием нативного снимка, а не разбором текста сообщения.

```java
Limits active = engine.limits(); // нативный снимок всех 16 полей
Limits tight = active.withMaxInputBytes(4);
engine.setLimits(tight);
engine.clearCache();
```

`engine.limits()` читает активные лимиты из C ABI, а `engine.setLimits()` заменяет их и очищает кэш вёрстки.
`defaultLimits()`, `resetLimits()`, `setLimitsProfile(LimitsProfile)` и `limitsForProfile(LimitsProfile)` выставляют те же значения по умолчанию и именованные профили, что и остальные хосты.
Каждое поле `mw_limits_t` буквально, включая ноль, поэтому нулевое поле запрещает соответствующую работу, а не выбирает значение по умолчанию.
`Limits.max_cache_entries` управляет размером кэша вёрстки.

`capabilities()` возвращает сырой JSON-документ [`capabilities/1`](../../reference/schemas/) от хоста `c-abi`, включая входные форматы, выводы, операции, активные лимиты, профили лимитов, модель потоков и явные отклонения.
C ABI предоставляет format-aware вёрстку, SVG, RGBA, `draw-commands/1`, trace, fonts, MathML и операции Scene.
JVM-хост связывает эти операции через Foreign Function and Memory API.

## Тесты и соответствие C ABI

Smoke-набор покрывает поиск и ошибки загрузки библиотеки, версию и capabilities, регистрацию шрифта и вёрстку, метрики и сериализацию Scene, parse/inspect/measure/validate, SVG, RGBA и команды Canvas, лимиты, очистку кэша, некорректный UTF-8, неподдерживаемые команды, ошибки разбора, отсутствующие глифы, повторное закрытие, несколько движков, детерминизм и порядок каналов RGBA.
CI также запускает `tools/check_jvm_surface.py`, который сверяет `ErrorCode.java` со статусами `include/mathwright.h` и проверяет, что каждая сгенерированная C-функция привязана в `NativeBinding.java`.

См. [Справочник по C API](../../reference/c-api/) и [Платформенные адаптеры](../../explanation/platform-adapters/) для общего контракта.
