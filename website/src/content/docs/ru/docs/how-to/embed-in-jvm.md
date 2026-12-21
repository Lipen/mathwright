---
title: "Встроить Mathwright в JVM-приложение"
description: "Java 22+ хост Mathwright поверх C ABI через Foreign Function and Memory API."
---

JVM-хост это тонкая Java 22+ обёртка над C ABI Mathwright.
Он использует Java Foreign Function and Memory API (`java.lang.foreign`) напрямую и не добавляет JNI-прослойку, зависимость JNA или парсер и layout на Java.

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

    String parsed = engine.parse("tex", "\\frac{a+b}{c}");
    String validated = engine.validate("tex", "\\frac{a+b}{c}");
    String inspected = engine.inspect("tex", "\\frac{a+b}{c}", true);
    String measured = engine.measure("tex", "\\frac{a+b}{c}", true);
    String capabilities = engine.capabilities();
}
```

`MathwrightEngine` и `MathwrightScene` реализуют `AutoCloseable`. `registerFont` копирует байты шрифта в нативный движок, а `setDefaultMathFont` выбирает математический шрифт по умолчанию. `renderSvg`, `renderRgba` и `sceneToCommands` верстают TeX через `mw_engine_layout`; нейтральные к формату `parse`, `validate`, `inspect` и `measure` принимают `tex`, `typst-math`, `mathml`, `unicodemath`, `omml`, `ast-json` или `auto`. `layout` возвращает принадлежащую вызывающему `MathwrightScene` с `metrics`, `itemCount`, `serialize`, `renderSvg`, `renderRgba` и `toCommands`.
Scene держит нативную библиотеку открытой до `close()`, даже если движок закрыт раньше.

## Ошибки, лимиты и capabilities

Нативные ошибки превращаются в проверяемый `MathwrightException` с числовым статусом C ABI, стабильным `ErrorCode`, `kind`, nullable `offset`, `stage`, `format` и нативным сообщением.
Числовые коды совпадают с C ABI: неверный аргумент 1, разбор 2, неподдерживаемая конструкция 3, отсутствующий глиф 4, шрифт 5, лимит ресурсов 6, Scene 7, рендеринг 8, внутренняя ошибка 9, IR 10 и фронтенд 11. `null`-аргументы Java отклоняются до нативного вызова, а некорректные форматы, опции вёрстки и рендеринга валидирует нативный слой и возвращает общие коды.

```java
Limits active = engine.limits(); // нативный снимок всех 16 полей
Limits tight = active.withMaxInputBytes(4);
engine.setLimits(tight);
engine.clearCache();
```

`engine.limits()` читает активные лимиты из C ABI, а `engine.setLimits()` заменяет их и очищает кэш вёрстки.
Каждое поле `mw_limits_t` буквально, включая ноль, поэтому нулевое поле запрещает соответствующую работу, а не выбирает значение по умолчанию.
Это отличается от `mw_engine_options_t.max_cache_entries`, где ноль оставляет размер кэша по умолчанию. `new MathwrightEngine(new EngineOptions(17))` задаёт размер кэша при создании движка.

`capabilities()` возвращает сырой JSON-документ [`capabilities/1`](../../reference/schemas/) от хоста `c-abi`, включая входные форматы, выводы, активные лимиты, модель потоков и явные отклонения.
C ABI сейчас предоставляет вёрстку TeX и нейтральные к формату JSON-операции; PDF и PNG не входят в этот срез JVM-хоста.
JNI или JNA транспорт не добавляется; будущий транспорт сможет сохранить тот же публичный Java API.

## Тесты и соответствие C ABI

Smoke-набор покрывает поиск и ошибки загрузки библиотеки, версию и capabilities, регистрацию шрифта и вёрстку, метрики и сериализацию Scene, parse/inspect/measure/validate, SVG, RGBA и команды Canvas, лимиты, очистку кэша, некорректный UTF-8, неподдерживаемые команды, ошибки разбора, отсутствующие глифы, повторное закрытие, несколько движков, детерминизм и порядок каналов RGBA.
CI также запускает `tools/check_jvm_surface.py`, который сверяет `ErrorCode.java` со статусами `include/mathwright.h` и проверяет, что каждая сгенерированная C-функция привязана в `NativeBinding.java`.

См. [Справочник по C API](../../reference/c-api/) и [Платформенные адаптеры](../../explanation/platform-adapters/) для общего контракта.
