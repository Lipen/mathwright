# Mathwright

[English](README.md) | **Русский**

[![CI](https://github.com/Lipen/mathwright/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/Lipen/mathwright/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/mathwright.svg)](https://crates.io/crates/mathwright)
[![npm mathwright](https://img.shields.io/npm/v/mathwright.svg)](https://www.npmjs.com/package/mathwright)
[![npm @mathwright/core](https://img.shields.io/npm/v/%40mathwright%2Fcore.svg)](https://www.npmjs.com/package/@mathwright/core)
[![docs.rs](https://img.shields.io/docsrs/mathwright)](https://docs.rs/mathwright)
[![docs](https://img.shields.io/badge/docs-online-2f81f7)](https://lipen.github.io/mathwright/)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-4c1)](LICENSE-MIT)
[![MSRV](https://img.shields.io/badge/MSRV-1.88-orange)](Cargo.toml)

**Математика на входе, детерминированная Scene на выходе.**
Mathwright это движок на Rust, который разбирает TeX, AST JSON, MathML Core, UnicodeMath или Typst math в канонический Math IR, выполняет layout по OpenType MATH в независимую от устройства **Scene** в единицах `em` и рендерит одну Scene в SVG, PNG, векторный PDF, команды Canvas и доступный MathML.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/formula-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/formula-light.svg" alt="Отрендеренная формула: сумма i в квадрате от i равно 1 до n равна n умножить на n плюс 1 умножить на 2n плюс 1 делить на 6" width="420">
</picture>

## Зачем

- **Пять входов, один IR**: TeX, AST JSON, MathML Core, UnicodeMath и Typst math делят один канонический Math IR и общий conformance-корпус с явными потерями и стабильными ошибками.
- **Один layout, много целей**: layout один раз собирает Scene, а SVG, PNG, векторный PDF, команды Canvas и MathML используют один результат.
- **Настоящая OpenType MATH**: высота оси, толщина линеек, масштаб скриптов, варианты глифов, сборки и italic corrections берутся из таблицы `MATH` выбранного шрифта в рантайме.
- **Детерминизм по построению**: одинаковый TeX и одинаковые шрифты дают побайтово одинаковую postcard-Scene на любой платформе и архитектуре.
- **Векторный вывод без подстановки шрифтов**: SVG и PDF содержат только пути, без встроенных шрифтов и текстовых объектов, поэтому просмотрщик не заменит глифы.
- **Встраивается куда угодно**: Rust, C ABI, CLI, WASI, браузерный WASM, Node.js WASM, Node.js N-API и OpenHarmony N-API используют один движок и коды ошибок, а браузерный бандл проходит CI-гейт размера.
- **Доступность**: MathML Core строится из дерева выражений, а SVG получает `title`, `role="img"` и `aria-label`.
- **Проверка на корпусе**: 218 формул и 32 ожидаемых ошибочных случая проходят через golden-снимки Scene и SVG, пиксельные golden-тесты, проверки PDF и сверку подмножеств шрифтов.

## Примеры рендера

Каждая формула ниже это path-only SVG, отрендеренный Mathwright со встроенным шрифтом Latin Modern Math.

| Результат рендера | Исходник TeX |
| --- | --- |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Отрендеренная формула: дробь a плюс b делить на c равна корню из x в квадрате плюс y в квадрате"></picture> | `\frac{a+b}{c} = \sqrt{x^2 + y^2}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg" alt="Отрендеренная формула: биномиальный коэффициент из n по k равен n факториал делить на k факториал умножить на n минус k факториал"></picture> | `\binom{n}{k} = \frac{n!}{k!(n-k)!}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg" alt="Отрендеренная формула: матрица два на два с элементами a, b, c, d в скобках"></picture> | `\begin{pmatrix} a & b \\ c & d \end{pmatrix}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/integral-light.svg" alt="Отрендеренная формула: интеграл от 0 до бесконечности e в степени минус x в квадрате dx равен корню из pi делить на 2"></picture> | `\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/limit-light.svg" alt="Отрендеренная формула: предел при x стремящемся к 0 от sin x делить на x равен 1"></picture> | `\lim_{x \to 0} \frac{\sin x}{x} = 1` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-dark.svg"><img src="https://lipen.github.io/mathwright/assets/readme/styles-light.svg" alt="Отрендеренная формула: R в степени n отображается в C и f с шапочкой равно вектору v"></picture> | `\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}` |

## Конвейер

Layout читает таблицу OpenType `MATH` шрифта и записывает Scene в `em`, а рендереры применяют только масштаб, цвет и параметры бэкенда.

```mermaid
flowchart LR
    Inputs["TeX, AST JSON, MathML, UnicodeMath, Typst math"] --> Frontends["Входные фронтенды"]
    Frontends --> IR["Канонический Math IR"]
    IR --> Layout["Layout и OpenType MATH"]
    Layout --> Scene["Scene в em"]
    Layout --> Model["Виртуальная модель и метрики"]
    Scene --> SVG["SVG"]
    Scene --> PNG["PNG и RGBA"]
    Scene --> PDF["Векторный PDF"]
    Scene --> Commands["Canvas и Path2D"]
    IR --> MathML["MathML Core"]
```

## Быстрый старт

Установите свежий Rust (MSRV 1.88) и запустите CLI из корня репозитория.

```sh
cargo build
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg out.svg
cargo run -p mathwright-cli -- render '\sum_{i=1}^{n} i^2' --display --pdf out.pdf
cargo run -p mathwright-cli -- render '\int_0^1 x^2\,dx' --display --png out.png
cargo run -p mathwright-cli -- render 'E = mc^2' --mathml out.mml
cargo run -p mathwright-cli -- render '{a+b}/c' --format unicodemath --inspect
cargo run -p mathwright-cli -- render '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>' --format mathml
cargo run -p mathwright-cli -- render 'root(3, x)' --format typst-math --inspect
cargo run -p mathwright-cli -- parse '\frac{a+b}{c}' --json
cargo run -p mathwright-cli -- inspect '\frac{a+b}{c}' --json --section model,diagnostics
cargo run -p mathwright-cli -- measure '\frac{a+b}{c}' --json --size 24
cargo run -p mathwright-cli -- verify --corpus --json
```

JSON-команды используют конверт `agent-response/1` с артефактами, хэшами и структурированной диагностикой.
Тонкий stdio-хост `mathwright-mcp` открывает те же операции MCP-клиентам.
CLI содержит встроенный Latin Modern Math, поэтому первый рендер не требует внешнего шрифта.
См. [руководство для агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/) и [справочник agent surface](https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/).
Передайте `--font fonts/STIXTwoMath-Regular.otf`, чтобы переключиться на STIX Two Math.
Основные проверки и демо собраны в Justfile.

```sh
just check-all
just render '\frac{a+b}{c}' out.svg --display
just render '\sum_{i=1}^{n} i^2' out.pdf --display
just report
just web-demo
```

## Использование из npm

```sh
npm install mathwright
npm install @mathwright/core
npm install @mathwright/wasm
```

`@mathwright/core` это основной нативный Node.js пакет с готовыми платформенными пакетами для `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, `darwin-arm64` и `win32-x64-msvc`.
`mathwright` это тонкий bridge без scope, который реэкспортирует ту же поверхность.
`@mathwright/wasm` содержит браузерный WASM-пакет.
Порядок публикации и настройки trusted publishing описан в [Publish npm packages](https://lipen.github.io/mathwright/ru/docs/contributing/publish-npm/).

## Использование из Rust

Фасадный крейт реэкспортирует парсер, провайдер шрифтов, движок layout, типы Scene и включённые рендеры.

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

## Выводы и адаптеры

Workspace держит каждую поверхность в отдельном крейте, а layout и работу со шрифтами делят `mathwright-core` и `mathwright-font`.

| Цель | Крейт | Точка входа |
| --- | --- | --- |
| Входные фронтенды | `mathwright-input` | контракт `Frontend`, TeX, AST JSON, MathML, UnicodeMath, Typst math, отчёт о потерях |
| Node.js N-API | крейт `mathwright-node` | npm `@mathwright/core`, платформенные пакеты и bridge `mathwright` |
| Math IR | `mathwright-ir` | `MathIrDocument`, валидация, JSON-схема |
| Виртуальная модель | `mathwright-model` | `VirtualModel`, метрики шрифтов и покрытие |
| Scene | `mathwright-scene` | внутренний display list layout, postcard (`MWSC`) или JSON |
| SVG | `mathwright-svg` | `render_scene` с `SvgBackend`, флаг CLI `--svg` |
| RGBA и PNG | `mathwright-raster` | `RasterBackend`, `encode_png`, флаг CLI `--png` |
| Векторный PDF | `mathwright-pdf` | `render_pdf`, флаг CLI `--pdf` |
| Canvas и Path2D | `mathwright-render` | `scene_to_commands`, WASM `sceneToCommands`, C `mw_scene_to_commands` |
| MathML Core | `mathwright-core` | `to_math_ml_document`, флаг CLI `--mathml` |
| Rust API | `mathwright` | тонкий фасад с реэкспортами core, font, scene и опциональных рендер-API |
| Agent surface | `mathwright-agent` | конверты, артефакты, хэширование и общие операции с опциональными фичами `svg`, `pdf`, `raster` |
| C ABI | `mathwright-ffi` | `include/mathwright.h` и `libmathwright_ffi` |
| Браузер | крейт `mathwright-wasm` | npm `@mathwright/wasm` с `MathwrightEngine` на `wasm-bindgen` |
| OpenHarmony | `mathwright-ohos` | N-API-модуль и упаковка HAR |
| Desktop | `mathwright-viewer` | просмотрщик на eframe с экспортом SVG, PNG и PDF |
| CLI | `mathwright-cli` | `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `verify`, `hash`, `golden`, `corpus`, `report` |
| MCP-хост | `mathwright-mcp` | тонкий stdio JSON-RPC адаптер над общими agent-операциями |
| Оракул шрифтов | `mathwright-fontgen` | генератор статических таблиц и тестовый оракул |

## Подмножество TeX

Mathwright работает с math-mode TeX, а не с полной TeX-дистрибуцией.
Поддерживаются дроби, корни, скрипты, пределы, растяжимые разделители, акценты, матричные и выравнивающие окружения, шейпинг `\text{}`, стили шрифтов, цвета и размеры.
Неподдерживаемые команды возвращают `MathwrightError::Unsupported` с именем команды и байтовым смещением вместо сломанной формулы.
Макросы, TikZ, нумерация и файловые или URL-команды намеренно вне подмножества.
Полный список, матрица потерь и коды ошибок лежат в [справочнике по входным форматам](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/), [справочнике по TeX-подмножеству](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/) и [справочнике по Typst math](https://lipen.github.io/mathwright/ru/docs/reference/typst-math-subset/).

## Интеграции

### WebAssembly

`mathwright-wasm` экспортирует `MathwrightEngine` с регистрацией шрифтов, layout, SVG, RGBA, PDF, MathML и командами отрисовки.

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

Браузерный бандл укладывается в CI-гейт 2.5 MiB raw и 800 KiB gzip.
Откройте [живую песочницу](https://lipen.github.io/mathwright/ru/playground/) или запустите `just web-demo` локально.
Подробности в [руководстве по рендерингу на веб](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/).

<a href="https://lipen.github.io/mathwright/ru/playground/"><img src="https://lipen.github.io/mathwright/assets/readme/playground.png" alt="Песочница Mathwright с отрендеренной дробью и корнем и выбранным SVG-выводом" width="760"></a>

### Desktop-просмотрщик

`cargo run -p mathwright-viewer` открывает живой растровый предпросмотр и экспортирует SVG, PNG и векторный PDF.
Управление и headless-заметки описаны в [руководстве по desktop-просмотрщику](https://lipen.github.io/mathwright/ru/docs/how-to/use-desktop-viewer/).

### OpenHarmony

`mathwright-ohos` экспортирует `MathwrightEngine` в ArkTS через N-API.
Соберите обе архитектуры и упакуйте HAR скриптом демо.

```sh
cargo install cargo-ohos --version 0.3.7 --locked
export OHOS_SDK_NATIVE="$HOME/OpenHarmony/sdk/20/native"
bash ohos-demo/tools/build-ohos.sh
```

Результат лежит в `dist/mathwright-ohos.har` с библиотеками для `arm64-v8a` и `x86_64`.
Загрузка шрифтов из rawfile, рендер в PixelMap, базовая линия ImageSpan и коды ошибок описаны в [руководстве по OpenHarmony](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/).

## Документация

Полная документация опубликована на [lipen.github.io/mathwright/ru/docs/](https://lipen.github.io/mathwright/ru/docs/), английская версия доступна на [lipen.github.io/mathwright/docs/](https://lipen.github.io/mathwright/docs/).
Она следует Diátaxis и содержит учебники, практические руководства, справочник и объяснения.
Начните с [первой формулы](https://lipen.github.io/mathwright/ru/docs/tutorials/first-formula/), [руководства по CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) или [справочника по TeX-подмножеству](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/).
Локальные проверки и документация собраны в Just.

```sh
just docs-serve
just docs-check
just check-all
```

Запустите `just ci`, чтобы запустить CI на `master` и дождаться результата через GitHub CLI.

## Статус

Проект в активной разработке версии 0.2.0.
Что уже сделано, см. в [CHANGELOG.md](CHANGELOG.md), а заметки об архитектуре в [website/src/content/docs/docs/explanation/architecture.mdx](website/src/content/docs/docs/explanation/architecture.mdx).

## Лицензия

Двойное лицензирование: [MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE).
Поставляемые шрифты распространяются по своим лицензиям, см. [fonts/PROVENANCE.md](fonts/PROVENANCE.md).
