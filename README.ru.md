# Mathwright

[English](README.md) | **Русский**

[![CI](https://github.com/Lipen/mathwright/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/Lipen/mathwright/actions/workflows/ci.yml) [![site](https://img.shields.io/badge/site-GitHub%20Pages-2f81f7)](https://lipen.github.io/mathwright/ru/) [![docs.rs](https://img.shields.io/docsrs/mathwright)](https://docs.rs/mathwright) [![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-4c1)](LICENSE-MIT) [![crates.io](https://img.shields.io/crates/v/mathwright.svg)](https://crates.io/crates/mathwright) [![npm](https://img.shields.io/npm/v/%40mathwright%2Fcore.svg)](https://www.npmjs.com/package/@mathwright/core) [![MSRV](https://img.shields.io/badge/MSRV-1.88-orange)](Cargo.toml)

**Движок на Rust для детерминированной вёрстки математики.**

Mathwright принимает TeX, Typst math, MathML Core, UnicodeMath, OMML или AST JSON, строит канонический Math IR, верстает формулы по OpenType MATH в детерминированные Scene для SVG, PDF, PNG и Canvas и сериализует доступный MathML Core из того же Math IR.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/formula-light.svg" alt="Отрендеренная формула: сумма i в квадрате от i равно 1 до n равна n умножить на n плюс 1 умножить на 2n плюс 1 делить на 6" width="420">
</picture>

## Что внутри

| Область | Что даёт |
|---|---|
| Входы | Подмножество TeX, Typst math, MathML Core, UnicodeMath, OMML и AST JSON сводятся в один канонический Math IR. |
| Вёрстка | Константы OpenType `MATH`, варианты и сборки глифов задают виртуальную модель, метрики и Scene в единицах `em`. |
| Вывод | SVG, векторный PDF, PNG/RGBA и команды Canvas рендерят одну детерминированную Scene, а доступный MathML Core сериализуется из канонического Math IR. |
| Хосты | Rust, C ABI, Swift/Apple, JVM, Android, CLI/WASI, браузерный WASM, Node.js, OpenHarmony и MCP используют один движок и общие коды ошибок. |
| Детерминизм | Одинаковый вход, опции, байты шрифта и версия layout дают побайтово одинаковую Scene и одинаковый PDF. |
| Строгость | Неподдерживаемый синтаксис возвращает структурированную ошибку с кодом и байтовым смещением вместо молча сломанной формулы. |

## Быстрый старт

Соберите CLI и отрендерите первую формулу.
CLI содержит встроенный Latin Modern Math, поэтому внешний шрифт не нужен.
Установите бинарник командой `cargo install mathwright-cli --locked`, чтобы вызывать `mathwright` вне репозитория.

```sh
cargo build
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg out.svg
cargo run -p mathwright-cli -- render '\sum_{i=1}^{n} i^2' --display --pdf out.pdf
cargo run -p mathwright-cli -- render 'root(3, x)' --format typst-math --display --svg root.svg
cargo run -p mathwright-cli -- parse '\frac{a+b}{c}' --json
```

Для остальных форматов передайте `--format mathml`, `--format unicodemath`, `--format omml` или `--format ast-json`.
Чтобы переключить шрифт, используйте `--font fonts/STIXTwoMath-Regular.otf`.
JSON-команды используют конверт `agent-response/1` с артефактами, хэшами и структурированной диагностикой.
Тонкий stdio-хост `mathwright-mcp` открывает те же операции MCP-клиентам.
Полное описание команд есть в [руководстве по CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) и [руководстве для агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/).

## Конвейер

```mermaid
flowchart LR
    Inputs["TeX / Typst math / MathML / UnicodeMath / OMML / AST JSON"] --> Frontends["Фронтенды"]
    Frontends --> IR["Math IR"]
    IR --> Layout["Вёрстка по OpenType MATH"]
    Layout --> Scene["Scene в em"]
    Layout --> Model["Виртуальная модель и метрики"]
    Scene --> Outputs["SVG / PDF / PNG / Canvas"]
    IR --> MathML["MathML Core"]
```

## Сравнение

| Проект | Основная роль | Сильные стороны | Ограничения |
|---|---|---|---|
| MathJax | Браузерная и Node.js DOM-ориентированная вёрстка математики | Широкое покрытие TeX/MathML/AsciiMath, вывод CHTML/SVG, экосистема speech и Explorer | Рендеринг и метрики опираются на браузер и DOM-адаптер, крупный JS-рантайм, детерминированная независимая от устройства геометрия не является контрактом движка |
| KaTeX | Синхронный JavaScript-рендерер TeX | Очень быстрый веб-рендеринг, небольшой API, вывод HTML/CSS и MathML | Раскладка зависит от CSS и шрифтов браузера, подмножество TeX, нет нативных хостов и конвейера Scene/PDF/PNG |
| Typst | Компилятор документов на Rust с математическим режимом | Современный синтаксис, интегрированный вывод PDF/SVG документов | Компилятор документов, а не библиотека с несколькими входами, Math IR и Scene |
| LaTeX / TeX | Полная вёрстка документов и экосистема макросов | Самое широкое покрытие пакетов и макросов, высокая типографская точность | Полный документный инструментарий, а не лёгкое встраиваемое ядро формул, Mathwright не является полным LaTeX |
| MathML Core | Веб-разметка семантической математики и браузерный рендеринг | Стандартная семантика, точки доступности, нативные браузерные стили | Раскладка и шрифты зависят от браузера, нет детерминированного кросс-платформенного API Scene/PDF/PNG |
| MathLive | Интерактивный веб-редактор формул | Визуальное редактирование, экранная клавиатура, работа с LaTeX/MathML | UI редактора, а не бэкенд вёрстки и рендеринга |

MathJax и KaTeX сильнее для богатых DOM-страниц в браузере, Typst и LaTeX для авторских документов, а MathLive для интерактивного ввода.
Mathwright нацелен на хосты, которым нужно детерминированное ядро формул в Rust, нативных, мобильных, C, Node, WASM, CLI или PDF-пайплайнах.
Подробные компромиссы см. в [сравнении Mathwright](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/).

## Примеры рендера

Каждая формула ниже отрендерена из TeX движком Mathwright со встроенным шрифтом Latin Modern Math.

| Результат | Исходник TeX |
| --- | --- |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Отрендеренная формула: дробь a плюс b делить на c равна корню из x в квадрате плюс y в квадрате"></picture> | `\frac{a+b}{c} = \sqrt{x^2 + y^2}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg" alt="Отрендеренная формула: биномиальный коэффициент из n по k равен n факториал делить на k факториал умножить на n минус k факториал"></picture> | `\binom{n}{k} = \frac{n!}{k!(n-k)!}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg" alt="Отрендеренная формула: матрица два на два с элементами a, b, c, d в скобках"></picture> | `\begin{pmatrix} a & b \\ c & d \end{pmatrix}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/integral-light.svg" alt="Отрендеренная формула: интеграл от 0 до бесконечности e в степени минус x в квадрате dx равен корню из pi делить на 2"></picture> | `\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/limit-light.svg" alt="Отрендеренная формула: предел при x стремящемся к 0 от sin x делить на x равен 1"></picture> | `\lim_{x \to 0} \frac{\sin x}{x} = 1` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/styles-light.svg" alt="Отрендеренная формула: R в степени n отображается в C и f с шапочкой равно вектору v"></picture> | `\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}` |

## Использование из Rust

Фасад `mathwright` реэкспортирует парсер, провайдер шрифтов, движок вёрстки, типы Scene и включённые рендереры.
Добавьте зависимость из crates.io командой `cargo add mathwright --features raster` или в `Cargo.toml`.

```toml
[dependencies]
mathwright = { version = "0.3", features = ["svg", "pdf", "raster"] }
```

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new();
    let data: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf")?);
    let font = engine.register_math_font("latin-modern", data)?;
    engine.set_default_math_font(font)?;
    let output = engine.layout(r"\int_0^1 x^2\,dx", LayoutOptions { display: true })?;
    println!("width = {} em", output.scene.width);
    Ok(())
}
```

## Использование из npm

Установите нативный пакет Node.js или браузерный WASM-пакет.

```sh
npm install @mathwright/core
npm install @mathwright/wasm
```

Отрендерите формулу из Node.js нативным addon-ом.

```js
const fs = require("node:fs");
const { MathwrightEngine } = require("@mathwright/core");

const engine = new MathwrightEngine({ cacheEntries: 16 });
const font = fs.readFileSync("fonts/latinmodern-math.otf");
const fontId = engine.registerFont("lm-math", font);
engine.setDefaultMathFont(fontId);

const svg = engine.renderSvg(
  "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
  { display: true },
  32,
);
console.log(svg);
```

`@mathwright/core` - нативный пакет для Node.js с готовыми платформенными пакетами для `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, `darwin-arm64` и `win32-x64-msvc`.
Пакет `mathwright` без scope - тонкий bridge, реэкспортирующий `@mathwright/core`.
Пример для браузерного `@mathwright/wasm` находится в разделе [WebAssembly](#webassembly).
Матрица пакетов и порядок публикации описаны в [Publish npm packages](https://lipen.github.io/mathwright/ru/docs/contributing/publish-npm/).

## Использование из JVM

JVM-хост рассчитан на Java 22+ с Foreign Function and Memory API и загружает нативную библиотеку из `mathwright.native.library`, `MATHWRIGHT_NATIVE_LIBRARY` или упакованного classpath-ресурса.
Соберите нативную библиотеку командой `cargo build --locked -p mathwright-ffi`, а хост упакуйте через `cd java && ./gradlew jar`.
Скопируйте `java/build/libs/mathwright-jvm-<version>.jar` в приложение как `libs/mathwright-jvm.jar`.
Для Gradle добавьте `implementation(files("libs/mathwright-jvm.jar"))`, цель JVM 22 и `--enable-native-access=ALL-UNNAMED` в run-задачу.
Публичный API состоит из обычных Java-классов и работает из Java и Kotlin.

### Java

```java
import java.nio.file.Files;
import java.nio.file.Path;
import org.mathwright.*;

public final class RenderFormula {
    public static void main(String[] args) throws Exception {
        try (MathwrightEngine engine = new MathwrightEngine()) {
            byte[] font = Files.readAllBytes(Path.of("fonts/latinmodern-math.otf"));
            int fontId = engine.registerFont("latinmodern", font);
            engine.setDefaultMathFont(fontId);
            String svg = engine.renderSvg(
                    "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
                    LayoutOptions.DISPLAY,
                    new SvgOptions(32.0, 0x000000FF));
            System.out.println(svg);
        }
    }
}
```

### Kotlin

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
            "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
            LayoutOptions.DISPLAY,
            SvgOptions(32.0, 0x000000FF),
        )
        println(svg)
    }
}
```

JVM-срез предоставляет SVG, RGBA, команды Canvas, разбор, инспекцию, измерение, валидацию, лимиты и capabilities.
См. [Встроить в JVM](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/) для настройки Gradle, правил загрузки и деталей API.

## Использование через C ABI

`mathwright-ffi` собирает статическую и разделяемую библиотеки со сгенерированным заголовком `include/mathwright.h`.
C, C++ и другие FFI-хосты используют эту границу, включая обёртки Swift, Android и JVM.
Соберите её командой `cargo build --release -p mathwright-ffi`.
Линкуйте с `-I include -L target/release -lmathwright_ffi` или используйте настройку CMake из руководства по C ABI.

```c
#include <mathwright.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    mw_engine_options_t engine_opts = {0};
    engine_opts.struct_size = sizeof(engine_opts);
    engine_opts.abi_version = MW_ABI_VERSION;
    mw_engine_t *engine = mw_engine_create(&engine_opts);
    if (!engine) return 2;

    FILE *file = fopen("fonts/latinmodern-math.otf", "rb");
    if (!file) return 2;
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    rewind(file);
    uint8_t *font = malloc((size_t)size);
    fread(font, 1, (size_t)size, file);
    fclose(file);

    uint32_t font_id = 0;
    if (mw_engine_register_font(engine, "lm-math", font, (size_t)size, &font_id) != MW_OK) {
        fprintf(stderr, "%s\n", mw_last_error());
        return 1;
    }
    mw_engine_set_default_math_font(engine, font_id);

    mw_layout_options_t layout = {0};
    layout.struct_size = sizeof(layout);
    layout.flags = MW_LAYOUT_DISPLAY;
    mw_scene_t *scene = NULL;
    if (mw_engine_layout(engine, "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}", &layout, &scene) != MW_OK) {
        fprintf(stderr, "%s\n", mw_last_error());
        return 1;
    }

    mw_render_options_t render = {0};
    render.struct_size = sizeof(render);
    render.px_per_em = 32.0;
    render.rgba_color = 0x000000FFu;
    char *svg = NULL;
    if (mw_render_svg(scene, &render, &svg) == MW_OK) {
        puts(svg);
        mw_buf_free((uint8_t *)svg, strlen(svg) + 1);
    }

    mw_scene_destroy(scene);
    free(font);
    mw_engine_destroy(engine);
    return 0;
}
```

Буферы, возвращённые библиотекой, освобождаются через `mw_buf_free`, а дескрипторы через `mw_scene_destroy` и `mw_engine_destroy`.
См. [Встроить через C ABI](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/) для структур опций, потоков, panics и правил памяти.

## Использование на Apple, Android и OpenHarmony

Каждая платформенная обёртка сохраняет один движок и коды ошибок за нативным API языка.
См. руководства хостов для упаковки, загрузки и лимитов.

### Apple

Добавьте распакованный каталог пакета как локальный Swift Package в Xcode или как `.package(path: "../Mathwright")` в `Package.swift`, затем подключите продукт `Mathwright` к цели и добавьте `fonts/latinmodern-math.otf` в Copy Bundle Resources.

```swift
import Foundation
import Mathwright

let engine = try MathwrightEngine()
let font = try Data(contentsOf: URL(fileURLWithPath: "fonts/latinmodern-math.otf"))
let fontId = try engine.registerFont(name: "latinmodern", data: font)
try engine.setDefaultMathFont(fontId)

let svg = try engine.renderSvg(
    "\\frac{a+b}{c}",
    layout: .displayStyle,
    options: SvgOptions(pxPerEm: 32.0, rgbaColor: 0x000000FF)
)
print(svg)
```

См. [Встроить на Apple](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-apple/) для настройки SwiftPM и XCFramework.

### Android

Для Gradle скопируйте release AAR как `libs/mathwright-android.aar` и добавьте `implementation(files("libs/mathwright-android.aar"))` в модуль приложения.

```kotlin
import android.app.Activity
import android.graphics.Bitmap
import android.widget.ImageView
import org.mathwright.android.BitmapHelper
import org.mathwright.android.FontLoader
import org.mathwright.android.LayoutOptions
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RenderOptions

fun renderFormula(activity: Activity, imageView: ImageView) {
    val font = FontLoader.readAsset(activity.assets, "latinmodern-math.otf")
    MathwrightEngine().use { engine ->
        val fontId = engine.registerFont("latinmodern", font)
        engine.setDefaultMathFont(fontId)
        val image = engine.renderRgba(
            "\\frac{a+b}{c}",
            LayoutOptions.DISPLAY,
            RenderOptions(32.0, 0x000000FF),
        )
        val bitmap: Bitmap = BitmapHelper.toBitmap(image)
        imageView.setImageBitmap(bitmap)
    }
}
```

См. [Встроить в Android](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-android/) для AAR и настройки JNI.

### OpenHarmony

Добавьте `"mathwright-ohos": "file:../libs/mathwright-ohos.har"` в `oh-package.json5` модуля и выполните `ohpm install`.

```ts
import { MathwrightEngine } from 'mathwright-ohos';

const engine = new MathwrightEngine({ cacheEntries: 256 });
const font = await context.resourceManager.getRawFileContent('fonts/latinmodern-math.otf');
const id = engine.registerFont('lm-math', font);
engine.setDefaultMathFont(id);
const svg = engine.renderSvg('\\frac{a+b}{c}', { display: true }, vp2px(24));
```

См. [Встроить в OpenHarmony](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/) для HAR и настройки ArkTS.

## Хосты и интеграции

| Поверхность | Точка входа | Подробности |
|---|---|---|
| Rust | Фасад `mathwright`, `mathwright-core`, `mathwright-font`, `mathwright-scene` | [Встроить в Rust](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/) |
| CLI и WASI | Бинарник `mathwright` из `mathwright-cli` | [Использовать CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) |
| Браузер | `@mathwright/wasm`, интерактивный [Playground](https://lipen.github.io/mathwright/ru/playground/) | [Рендеринг в вебе](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/) |
| Node.js | `@mathwright/core`, `mathwright`, Node WASM | [Примеры](https://lipen.github.io/mathwright/ru/docs/examples/) |
| C ABI | `include/mathwright.h`, `libmathwright_ffi` | [Встроить через C ABI](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/) |
| JVM | Java 22+ FFM-хост в `java/` для Java и Kotlin | [Встроить в JVM](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/) |
| Apple | Swift-пакет с XCFramework в `apple/` | [Встроить на Apple](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-apple/) |
| Android | JNI-хост и AAR в `android/` | [Встроить в Android](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-android/) |
| OpenHarmony | N-API модуль и HAR `mathwright-ohos` | [OpenHarmony](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/) |
| Desktop | `mathwright-viewer` | [Просмотрщик](https://lipen.github.io/mathwright/ru/docs/how-to/use-desktop-viewer/) |
| Агенты и MCP | `mathwright-agent`, `mathwright-mcp` | [Agent surface](https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/) |

## Устройство workspace

| Область | Крейты |
|---|---|
| Ядро | `mathwright-ir`, `mathwright-input`, `mathwright-font`, `mathwright-model`, `mathwright-core`, `mathwright-scene`, `mathwright-render` |
| Рендер-бэкенды | `mathwright-svg`, `mathwright-pdf`, `mathwright-raster` |
| Хосты и инструменты | `mathwright`, `mathwright-agent`, `mathwright-ffi`, `mathwright-wasm`, `mathwright-node`, `mathwright-ohos`, `mathwright-cli`, `mathwright-mcp`, `mathwright-viewer` |
| Шрифтовые инструменты | `mathwright-fontgen` |

## WebAssembly

Соберите браузерный пакет с теми же настройками release, что используются в CI.

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

Отрендерите формулу в браузере тем же WASM-пакетом.

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine();
const font = new Uint8Array(
  await (await fetch("fonts/latinmodern-math.otf")).arrayBuffer(),
);
const fontId = engine.registerFont("lm-math", font);
engine.setDefaultMathFont(fontId);
const svg = engine.renderSvg(
  "\\frac{a+b}{c} = \\sqrt{x^2 + y^2}",
  { display: true },
  32,
);
document.querySelector("#preview").innerHTML = svg;
```

`mathwright-wasm` экспортирует `MathwrightEngine` с регистрацией шрифтов, вёрсткой, SVG, RGBA, PDF, MathML и командами Canvas.
Браузерный бандл укладывается в CI-гейт 2.5 MiB raw и 900 KiB gzip.
Откройте [живой Playground](https://lipen.github.io/mathwright/ru/playground/) или запустите `just web-demo` локально.

<a href="https://lipen.github.io/mathwright/ru/playground/"><img src="https://lipen.github.io/mathwright/assets/readme/playground.png" alt="Playground Mathwright с отрендеренной дробью и корнем и выбранным SVG-выводом" width="760"></a>

## Синтаксис и строгость

Mathwright работает с практичным math-mode подмножеством, а не с полным TeX или Typst.
Mathwright верстает одну формулу за раз.
Перенос строк и inline-компоновка абзаца остаются на стороне хоста и используют метрики `measure` или `layout`.
Он принимает TeX, Typst math, MathML Core, UnicodeMath, OMML и AST JSON с общими лимитами, диагностикой и source spans.
Подмножество TeX включает цветные рамки и фон, варианты зачёркивания, средние разделители, жирный курсив, продолженные и обобщённые дроби и псевдонимы угловых скобок.
Профиль TeX по умолчанию также включает выбранные команды `amsmath` и `mathtools`, например `\coloneqq`, `\mathclap`, `\mathllap`, `\mathrlap`, `\xrightarrow`, `\xleftarrow` и `\xleftrightarrow`.
Подмножество Typst math версии 2 покрывает дроби, корни, индексы, разделители, матрицы с дополнениями и отступами, акценты и оболочки, угловые вложения, stretch и mid, опции отмены, стили, цвета и cramped.
Неподдерживаемые команды TeX и конструкции Typst возвращают структурированные ошибки с байтовыми смещениями вместо сломанной формулы.
Макросы, TikZ, генерация документов и загрузка пакетов намеренно вне подмножества.
OMML разбирает один отдельный XML-фрагмент Office Math с обработкой пространств имён, отклонением DTD и явными отчётами о потерях визуальных свойств Office.

Точные правила, матрица потерь и коды ошибок описаны в [справочнике по входным форматам](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/), [TeX-подмножестве](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/), [Typst math](https://lipen.github.io/mathwright/ru/docs/reference/typst-math-subset/) и [ошибках и лимитах](https://lipen.github.io/mathwright/ru/docs/reference/errors-and-limits/).

## Документация и проверки

Полная документация доступна на русском по адресу [lipen.github.io/mathwright/ru/docs/](https://lipen.github.io/mathwright/ru/docs/), английская версия по адресу [lipen.github.io/mathwright/docs/](https://lipen.github.io/mathwright/docs/).
Она следует Diátaxis и содержит учебники, практические руководства, справочник и объяснения.
Начните с [первой формулы](https://lipen.github.io/mathwright/ru/docs/tutorials/first-formula/), [руководства по CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) или [справочника по TeX-подмножеству](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/).

Локальные проверки и сборка документации собраны в Just.

```sh
just check-all
just docs-check
just docs-serve
```

Запустите `just ci`, чтобы запустить CI на `master` и дождаться результата через GitHub CLI.

## Статус

Проект активно развивается, текущая версия 0.4.0.
Что уже сделано, см. в [CHANGELOG.md](CHANGELOG.md), а заметки об архитектуре в [website/src/content/docs/docs/explanation/architecture.mdx](website/src/content/docs/docs/explanation/architecture.mdx).

## Лицензия

Двойное лицензирование: [MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE).
Поставляемые шрифты распространяются по своим лицензиям, см. [fonts/PROVENANCE.md](fonts/PROVENANCE.md).
