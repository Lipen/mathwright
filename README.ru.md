# Mathwright

[English](README.md) | **Русский**

[![CI](https://github.com/Lipen/mathwright/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/Lipen/mathwright/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/mathwright.svg)](https://crates.io/crates/mathwright)
[![npm mathwright](https://img.shields.io/npm/v/mathwright.svg)](https://www.npmjs.com/package/mathwright)
[![npm @mathwright/core](https://img.shields.io/npm/v/%40mathwright%2Fcore.svg)](https://www.npmjs.com/package/@mathwright/core)
[![docs.rs](https://img.shields.io/docsrs/mathwright)](https://docs.rs/mathwright)
[![docs](https://img.shields.io/badge/docs-online-2f81f7)](https://lipen.github.io/mathwright/ru/docs/)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-4c1)](LICENSE-MIT)
[![MSRV](https://img.shields.io/badge/MSRV-1.88-orange)](Cargo.toml)

**Движок на Rust для детерминированной вёрстки математики.**

Mathwright принимает TeX, Typst math, MathML Core, UnicodeMath, OMML или AST JSON, строит канонический Math IR, верстает формулу по OpenType MATH и отдаёт один детерминированный результат в SVG, PDF, PNG, команды Canvas или доступный MathML.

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
| Вывод | SVG, векторный PDF, PNG/RGBA, команды Canvas и MathML Core строятся из одного результата вёрстки. |
| Хосты | Rust, C ABI, Swift/Apple, JVM, Android, CLI/WASI, браузерный WASM, Node.js, OpenHarmony и MCP используют один движок и общие коды ошибок. |
| Детерминизм | Одинаковый вход, опции, байты шрифта и версия layout дают побайтово одинаковую Scene и одинаковый PDF. |
| Строгость | Неподдерживаемый синтаксис возвращает структурированную ошибку с кодом и байтовым смещением вместо молча сломанной формулы. |

## Быстрый старт

Соберите CLI и отрендерите первую формулу. CLI содержит встроенный Latin Modern Math, поэтому внешний шрифт не нужен.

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

```sh
npm install @mathwright/core
npm install @mathwright/wasm
```

`@mathwright/core` - нативный пакет для Node.js с готовыми платформенными пакетами для `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, `darwin-arm64` и `win32-x64-msvc`.
Пакет `mathwright` без scope - тонкий bridge, реэкспортирующий `@mathwright/core`.
`@mathwright/wasm` содержит браузерный WASM-пакет.
Матрица пакетов и порядок публикации описаны в [Publish npm packages](https://lipen.github.io/mathwright/ru/docs/contributing/publish-npm/).

## Хосты и интеграции

| Поверхность | Точка входа | Подробности |
|---|---|---|
| Rust | Фасад `mathwright`, `mathwright-core`, `mathwright-font`, `mathwright-scene` | [Встроить в Rust](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/) |
| CLI и WASI | Бинарник `mathwright` из `mathwright-cli` | [Использовать CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) |
| Браузер | `@mathwright/wasm`, интерактивный [Playground](https://lipen.github.io/mathwright/ru/playground/) | [Рендеринг в вебе](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/) |
| Node.js | `@mathwright/core`, `mathwright`, Node WASM | [Примеры](https://lipen.github.io/mathwright/ru/docs/examples/) |
| C ABI | `include/mathwright.h`, `libmathwright_ffi` | [Встроить через C ABI](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/) |
| JVM | Java 22+ FFM-хост в `java/` | [Встроить в JVM](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/) |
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

`mathwright-wasm` экспортирует `MathwrightEngine` с регистрацией шрифтов, вёрсткой, SVG, RGBA, PDF, MathML и командами Canvas.
Браузерный бандл укладывается в CI-гейт 2.5 MiB raw и 900 KiB gzip.
Откройте [живой Playground](https://lipen.github.io/mathwright/ru/playground/) или запустите `just web-demo` локально.

<a href="https://lipen.github.io/mathwright/ru/playground/"><img src="https://lipen.github.io/mathwright/assets/readme/playground.png" alt="Playground Mathwright с отрендеренной дробью и корнем и выбранным SVG-выводом" width="760"></a>

## Синтаксис и строгость

Mathwright работает с практичным math-mode подмножеством, а не с полным TeX или Typst.
Он принимает TeX, Typst math, MathML Core, UnicodeMath, OMML и AST JSON с общими лимитами, диагностикой и source spans.
Подмножество TeX включает цветные рамки и фон, варианты зачёркивания, средние разделители, жирный курсив, продолженные и обобщённые дроби и псевдонимы угловых скобок.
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

Проект активно развивается, текущая версия 0.2.0.
Что уже сделано, см. в [CHANGELOG.md](CHANGELOG.md), а заметки об архитектуре в [website/src/content/docs/docs/explanation/architecture.mdx](website/src/content/docs/docs/explanation/architecture.mdx).

## Лицензия

Двойное лицензирование: [MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE).
Поставляемые шрифты распространяются по своим лицензиям, см. [fonts/PROVENANCE.md](fonts/PROVENANCE.md).
