<div align="center">

<a href="https://lipen.github.io/mathwright/ru/">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/hero-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/hero-light.png">
    <img src="website/assets/readme/hero-light.png" alt="Баннер Mathwright: Typeset once, render anywhere, с формулой интеграла Гаусса" width="860">
  </picture>
</a>

<p>
  <a href="https://github.com/Lipen/mathwright/actions/workflows/ci.yml"><img src="https://github.com/Lipen/mathwright/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI"></a>
  <a href="https://lipen.github.io/mathwright/ru/"><img src="https://img.shields.io/badge/site-online-2f81f7" alt="Сайт документации"></a>
  <a href="https://docs.rs/mathwright"><img src="https://img.shields.io/docsrs/mathwright" alt="Документация docs.rs"></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-4c1" alt="Лицензия MIT OR Apache-2.0"></a>
</p>
<p>
  <a href="https://crates.io/crates/mathwright"><img src="https://img.shields.io/crates/v/mathwright.svg" alt="Версия на crates.io"></a>
  <a href="https://www.npmjs.com/package/@mathwright/core"><img src="https://img.shields.io/npm/v/%40mathwright%2Fcore.svg" alt="Версия @mathwright/core на npm"></a>
  <a href="https://www.npmjs.com/package/@mathwright/wasm"><img src="https://img.shields.io/npm/v/%40mathwright%2Fwasm.svg" alt="Версия @mathwright/wasm на npm"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.88-orange" alt="Минимальная поддерживаемая версия Rust 1.88"></a>
</p>

<p>
  <a href="https://lipen.github.io/mathwright/ru/docs/">Документация</a> ·
  <a href="https://lipen.github.io/mathwright/ru/playground/">Playground</a> ·
  <a href="https://lipen.github.io/mathwright/ru/demos/">Живые демо</a><br>
  <a href="https://lipen.github.io/mathwright/ru/docs/examples/">Примеры кода</a> ·
  <a href="https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/">API агентов</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

**Mathwright** это движок детерминированной вёрстки и обмена математикой на Rust.
Он разбирает TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML и AST JSON в один канонический Math IR, верстает формулы по таблицам OpenType `MATH` выбранного вами шрифта и рисует SVG, PDF, PNG, RGBA и команды Canvas из одной Scene.
Тот же Math IR экспортируется в MathML Core, TeX, UnicodeMath, OMML и нейтральный план `speech/1`.
Движку не нужны браузер, установка LaTeX, системные шрифты или метрики шрифтов платформы.
Одна и та же формула, байты шрифта, опции и версия вёрстки дают побайтово идентичный вывод на Linux, macOS, Windows, Android, iOS, OpenHarmony и в WebAssembly.
Проект также поставляет CLI, привязки для десктопа, мобильных платформ, веба и агентов, элемент `<mathwright-formula>`, Playground и документацию на двух языках.

## Быстрый старт

CLI `mathwright` требует Rust 1.88 или новее и содержит встроенный Latin Modern Math.
Чтобы посмотреть движок без установки, откройте [Playground](https://lipen.github.io/mathwright/ru/playground/) или выберите одно из [живых демо](https://lipen.github.io/mathwright/ru/demos/).

```sh
cargo install mathwright-cli --locked
mathwright render '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}' \
  --display --svg out.svg --png out.png --pdf out.pdf --mathml out.mml
mathwright render 'binom(a, b)' --format typst-math --display --svg binom.svg
mathwright parse '\frac{a+b}{c}' --json
mathwright export '\frac{a+b}{c}' --to omml
```

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/formula-light.svg">
  <img src="website/assets/readme/formula-light.svg" alt="Результат первой команды: сумма i в квадрате от 1 до n равна n на n плюс 1 на 2n плюс 1, делённым на 6" width="360">
</picture>
</div>

Первая команда рисует формулу выше со встроенным Latin Modern Math.
Последняя команда экспортирует нативный фрагмент Office Math для Word и Office.
Используйте `--format` для `typst-math`, `mathml`, `unicodemath`, `asciimath`, `omml` или `ast-json`, `--font` для выбора другого шрифта OpenType MATH и `--preamble` для ограниченных макросов TeX.
[Руководство по CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) описывает JSON, вывод для агентов и проверочные команды.

## Что отличает Mathwright

### Шрифт задаёт вёрстку

Mathwright читает высоту оси, толщину линеек, масштаб индексов, варианты разделителей и рецепты растяжения из таблицы OpenType `MATH` зарегистрированного шрифта.
У движка нет собственных жёстко заданных метрик глифов, и он никогда не подставляет системный шрифт для математики.
Отсутствующий математический глиф даёт типизированную ошибку, а `\text{}` шейпит по кластерам в упорядоченной цепочке текстовых шрифтов и сообщает о непокрытых символах предупреждением.

### Одна Scene, все выходы

Вёрстка остаётся в единицах `em` и ничего не знает о пикселях, платформах, файлах шрифтов или путях.
SVG, растровый рендерер, PDF и Canvas получают одну Scene и сами меняют направление оси и раскрашивают геометрию, поэтому каждый выход описывает одну формулу.
MathML Core сериализуется из Math IR, а TeX, UnicodeMath и OMML экспортируются из Math IR с явными записями потерь.

### Детерминизм как часть API

Одна формула, байты шрифта, опции и версия вёрстки дают побайтово идентичный вывод на каждом поддерживаемом хосте.
Ключ кэша включает отпечаток шрифта, отпечаток преамбулы, действующие лимиты и версию вёрстки, поэтому строгий запрос никогда не переиспользует более мягкий результат.
Вёрстка использует детерминированную арифметику `f64` в одном потоке, а отсутствующий математический глиф приводит к ошибке вместо тихой подмены формулы.

### Поток, SSR и выделение в одном теге

`<mathwright-formula>` рисует незавершённые TeX и Typst math, пока по нему приходят куски.
`appendSource()` верстает каждый префикс, `getIncomplete()` показывает открытые конструкции, а `finishStreaming()` завершает работу строгим финальным рендером.
Тот же элемент умеет включать выделяемый слой с каноническим TeX, отдавать детерминированную геометрию `measurements/1` через `measure()` и гидрироваться из декларативного shadow DOM, отрендеренного через `@mathwright/wasm/ssr`, без первого запроса WASM или шрифта.
Для страниц Markdown и MDX формулы можно заранее отрендерить на этапе сборки через `@mathwright/wasm/ssr` и дать тому же элементу их гидрировать, как показано в разделе [Markdown и MDX](https://lipen.github.io/mathwright/ru/docs/how-to/markdown-and-mdx/).

### Хосты, а не обёртки

Одно ядро на Rust поставляется как CLI, Rust-фасад, C ABI, header-only C++, JVM-библиотека, Apple Swift-пакет, Android AAR, OpenHarmony HAR, браузерный WASM, аддон Node.js и stdio MCP-сервер.
Каждая поверхность отдаёт структурированную диагностику, общие коды статуса, профили лимитов и версионированный документ `capabilities/1`.

Mathwright отвечает за формульный слой.
Текстовые экспорты, MathML, планы `speech/1` и цели рендеринга питают документные хосты, а компоновка страниц, выделение, OCR и TTS остаются в слоях хоста.

## Покрытие платформ

| Платформа | Артефакт | Подробности |
|---|---|---|
| Rust | Фасад `mathwright` и crates рабочей области | crates.io, MSRV 1.88, edition 2024 и опциональные возможности `svg`, `pdf`, `raster` и `speech` |
| CLI | `mathwright-cli` со встроенным Latin Modern Math | crates.io, 16 команд для рендеринга, инспекции, экспорта, speech, проверки, golden-снимков, отчётов по корпусу и JSON для агентов |
| C и C++ | Общая библиотека C ABI, сгенерированный `mathwright.h` и header-only обёртка C++17 | GitHub Releases для Linux x64 и arm64, Windows x64, macOS x64 и arm64, OpenHarmony arm64 и x64, а также пакеты CMake и pkg-config |
| JVM | Библиотека для Java 22+ поверх Foreign Function and Memory API | один JAR для Java и Kotlin с нативной библиотекой под каждую платформу, CI на Linux x64, macOS arm64 и Windows x64 |
| Apple | Swift-пакет с `MathwrightFFI.xcframework` | macOS 12+ и iOS 15+, Swift 5.9 и встроенный Latin Modern Math |
| Android | AAR `org.mathwright.android` и опциональный AAR `mathwright-compose` | API 24+, arm64-v8a и x86_64, Java и Kotlin, `MathBlock`, `MathText`, `MathEditor` и TTS-помощник Reader в демке |
| OpenHarmony | HAR `mathwright-ohos` с модулем N-API | ArkTS, arm64-v8a и x86_64 |
| Браузер | `@mathwright/wasm` с полным входом, `/slim`, `/element` и `/ssr` | элемент `<mathwright-formula>` несёт Latin Modern Math, TypeScript-декларации, потоковую отрисовку и гидратацию |
| Node.js | Нативный аддон `@mathwright/core` и бридж `mathwright` | Node.js 18+, Linux x64 и arm64, macOS x64 и arm64, Windows x64 и пять платформенных пакетов |
| Десктоп | `mathwright-viewer` | десктопное приложение на eframe с экспортом SVG, PNG и PDF |
| Агенты | `mathwright-mcp` и CLI `--json` | stdio JSON-RPC, `agent-response/1`, ограничение путей и профиль `untrusted` |

## Конвейер

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/pipeline-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/pipeline-light.svg">
  <img src="website/assets/readme/pipeline-light.svg" alt="Конвейер Mathwright: семь входных форматов сходятся в Math IR, затем геометрия проходит через вёрстку OpenType MATH и Scene к SVG, PDF, PNG и Canvas, а семантика экспортируется напрямую из Math IR в MathML Core, TeX, UnicodeMath, OMML и speech/1." width="820">
</picture>
</div>

Адаптеры входных форматов заканчиваются на одном каноническом Math IR с общей диагностикой и диапазонами исходника.
Вёрстка читает данные OpenType `MATH`, хранит id глифов, линейки и пути в единицах `em` и не зависит от формата и платформы.
Все рендереры и экспортёры получают одну структуру, поэтому SVG, PDF и кадр Canvas описывают одну геометрию.

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/">
  <img src="website/assets/readme/playground.png" alt="Playground Mathwright с исходником, превью, SVG, PNG, PDF, MathML, IR и Scene." width="760">
</a>
</div>

[Откройте Playground](https://lipen.github.io/mathwright/ru/playground/), чтобы запустить WASM-движок без установки.
Редактируйте TeX, Typst math, MathML, UnicodeMath, AsciiMath, OMML или AST JSON с подсветкой синтаксиса, смотрите Math IR, Scene, метрики, предупреждения и команды Canvas, а также экспортируйте SVG, PNG, PDF или MathML.

Одиннадцать живых демо показывают публичный веб-компонент и API фрагментов в настоящих страницах:

- [Научная заметка](https://lipen.github.io/mathwright/ru/demos/article/) заранее рендерит формулы в декларативном shadow DOM и гидрируется без первого запроса WASM или шрифта.
- [Галерея формул](https://lipen.github.io/mathwright/ru/demos/formulas/) переключает запись формулы на лету, сохраняя вёрстку.
- [Исследователь квадратного уравнения](https://lipen.github.io/mathwright/ru/demos/explorer/) обновляет формулы и SVG-график ползунками.
- [Формула переживает поток](https://lipen.github.io/mathwright/ru/demos/stream/) рисует незавершённые куски TeX и Typst без мигания ошибками.
- [Математика в Markdown](https://lipen.github.io/mathwright/ru/demos/notes/) пересобирает строчные и выключные формулы прямо при вводе.
- [Выделяемый текст](https://lipen.github.io/mathwright/ru/demos/text/) отдаёт канонический TeX, копируемый MathML и текстовый слой PDF.
- [Формула, связанная с исходником](https://lipen.github.io/mathwright/ru/demos/sync/) связывает символы формулы с точными диапазонами TeX в обе стороны.
- [MathML рядом с рендером](https://lipen.github.io/mathwright/ru/demos/mathml/) сравнивает детерминированный SVG с нативным MathML браузера и отдаёт копируемый MathML Core.
- [Одна формула, много форматов](https://lipen.github.io/mathwright/ru/demos/formats/) экспортирует один TeX-исходник в канонический TeX, UnicodeMath, OMML и MathML и показывает все потери и предупреждения.
- [Переполнение display-формулы](https://lipen.github.io/mathwright/ru/demos/overflow/) сравнивает горизонтальную прокрутку, масштабирование и перенос строк широкой формулы в колонке изменяемой ширины.
- [Разбиваемые inline-фрагменты](https://lipen.github.io/mathwright/ru/demos/inline-fragments/) передают длинную inline-формулу небольшому paragraph-движку хоста как фрагменты, промежутки и приоритеты разрывов.

[Примеры кода](https://lipen.github.io/mathwright/ru/docs/examples/) сопоставляют операции для CLI, Rust, C ABI, WASM, Node.js и OpenHarmony.

### Галерея

Отрендерено из TeX со встроенным Latin Modern Math.
Нажмите на рендер, чтобы открыть формулу в [Playground](https://lipen.github.io/mathwright/ru/playground/).

| Рендер | Исходник TeX |
|---|---|
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cfrac%7Ba%2Bb%7D%7Bc%7D%20%3D%20%5Csqrt%7Bx%5E2%20%2B%20y%5E2%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/fraction-root-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/fraction-root-light.svg"><img src="website/assets/readme/fraction-root-light.svg" alt="Отрендеренная формула: дробь a плюс b на c равна корню из x в квадрате плюс y в квадрате" width="220"></picture></a> | `\frac{a+b}{c} = \sqrt{x^2 + y^2}` |
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cbinom%7Bn%7D%7Bk%7D%20%3D%20%5Cfrac%7Bn!%7D%7Bk!(n-k)!%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/binomial-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/binomial-light.svg"><img src="website/assets/readme/binomial-light.svg" alt="Отрендеренная формула: биномиальный коэффициент n по k равен n факториал делить на k факториал умножить на n минус k факториал" width="220"></picture></a> | `\binom{n}{k} = \frac{n!}{k!(n-k)!}` |
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cbegin%7Bpmatrix%7D%20a%20%26%20b%20%5C%5C%20c%20%26%20d%20%5Cend%7Bpmatrix%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/matrix-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/matrix-light.svg"><img src="website/assets/readme/matrix-light.svg" alt="Отрендеренная формула: матрица два на два с элементами a, b, c, d в скобках" width="150"></picture></a> | `\begin{pmatrix} a & b \\ c & d \end{pmatrix}` |
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cint_0%5E%5Cinfty%20e%5E%7B-x%5E2%7D%5C%2Cdx%20%3D%20%5Cfrac%7B%5Csqrt%7B%5Cpi%7D%7D%7B2%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/integral-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/integral-light.svg"><img src="website/assets/readme/integral-light.svg" alt="Отрендеренная формула: интеграл от 0 до бесконечности e в степени минус x квадрат dx равен корню из pi делить на 2" width="220"></picture></a> | `\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}` |
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Clim_%7Bx%20%5Cto%200%7D%20%5Cfrac%7B%5Csin%20x%7D%7Bx%7D%20%3D%201"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/limit-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/limit-light.svg"><img src="website/assets/readme/limit-light.svg" alt="Отрендеренная формула: предел при x стремящемся к 0 от sin x на x равен 1" width="220"></picture></a> | `\lim_{x \to 0} \frac{\sin x}{x} = 1` |
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cmathbb%7BR%7D%5En%20%5Cto%20%5Cmathbb%7BC%7D%2C%20%5Cquad%20%5Cwidehat%7Bf%7D%20%3D%20%5Cvec%7Bv%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/styles-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/styles-light.svg"><img src="website/assets/readme/styles-light.svg" alt="Отрендеренная формула: R в степени n отображается в C, а f с крышкой равен вектору v" width="220"></picture></a> | `\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}` |

## Встраивание

<p>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/"><img src="website/assets/readme/badges/ru/rust.svg" alt="Rust"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/"><img src="website/assets/readme/badges/ru/cli.svg" alt="CLI"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/"><img src="website/assets/readme/badges/ru/c-abi.svg" alt="C ABI"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-cpp/"><img src="website/assets/readme/badges/ru/cpp.svg" alt="C++"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/use-desktop-viewer/"><img src="website/assets/readme/badges/ru/desktop.svg" alt="Десктоп"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/"><img src="website/assets/readme/badges/ru/browser.svg" alt="Браузер"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/#использование-из-nodejs"><img src="website/assets/readme/badges/ru/node.svg" alt="Node.js"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/"><img src="website/assets/readme/badges/ru/jvm.svg" alt="JVM"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-apple/"><img src="website/assets/readme/badges/ru/apple.svg" alt="Apple"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-android/"><img src="website/assets/readme/badges/ru/android.svg" alt="Android"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/"><img src="website/assets/readme/badges/ru/openharmony.svg" alt="OpenHarmony"></a>
  <a href="https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/"><img src="website/assets/readme/badges/ru/agents.svg" alt="Агенты и MCP"></a>
</p>

Rust-фасад даёт прямой доступ к движку, а все остальные хосты оборачивают то же ядро.

```toml
[dependencies]
mathwright = { version = "0.13", features = ["svg", "pdf", "raster"] }
```

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions, RenderOptions, SvgBackend, SvgOptions, render_scene};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new();
    let font = Arc::from(std::fs::read("fonts/latinmodern-math.otf")?);
    let font_id = engine.register_math_font("latin-modern", font)?;
    engine.set_default_math_font(font_id)?;

    let output = engine.layout(r"\int_0^1 x^2\,dx", LayoutOptions { display: true })?;
    let svg = render_scene(
        &output.scene,
        engine.fonts(),
        SvgBackend::new(SvgOptions::default()),
        &RenderOptions { px_per_em: 24.0, ..RenderOptions::default() },
    )?;
    std::fs::write("formula.svg", svg)?;
    Ok(())
}
```

Возможности `svg` и `pdf` включены по умолчанию, `raster` добавляет PNG и RGBA, а `speech` добавляет нейтральный план `speech/1` и базовый English-рендерер.
Для JavaScript установите нативный аддон Node.js или браузерный пакет WASM.

```sh
npm install @mathwright/core   # Нативный аддон Node.js
npm install @mathwright/wasm   # Браузерный WASM
```

Полный список npm-пакетов, Rust-крейтов, готовых архивов и платформенных хостов смотрите на странице [Выбор пакета](https://lipen.github.io/mathwright/ru/docs/reference/packages/).

### Веб-компонент

Подпуть `@mathwright/wasm/element` предоставляет custom element `<mathwright-formula>` со встроенным шрифтом Latin Modern Math.

- **Текстовые шрифты:** `text-font-url` принимает упорядоченную цепочку текстовых шрифтов для `\text{}` и текстовых команд, независимо от math-шрифта.
- **Преамбула:** request-scoped атрибут `preamble` принимает ограниченные TeX-макросы.
- **Потоковый режим:** `appendSource()`, `render()`, `getIncomplete()` и `finishStreaming()` рисуют незавершённые TeX и Typst math до строгой финальной отрисовки.
- **Выделение:** opt-in слой `selectable` копирует канонический TeX с настраиваемым режимом `copy`.
- **Синхронизация с исходником:** opt-in режим `source-sync` испускает `mathwright-source-hover` и `mathwright-source-pick`, а `getSourceRegions()` и `highlightSource()` связывают символы формулы с точными диапазонами TeX.
- **Измерения:** `await formula.measure()` возвращает детерминированную геометрию `measurements/1`.
- **Канонический TeX:** `getTeX()` возвращает канонический TeX.

Импортируйте `@mathwright/wasm/element` один раз из сборщика или раздайте каталог пакета и импортируйте `./vendor/mathwright/element.js` в обычной HTML-странице.

```html
<script type="module">
  import "./vendor/mathwright/element.js";
</script>

<mathwright-formula display selectable source="\int_0^1 x^2\,dx"></mathwright-formula>
```

```js
const formula = document.createElement("mathwright-formula");
formula.display = true;
formula.streaming = true;
document.body.append(formula);

for (const chunk of ["\\f", "rac{a+b", "}{c}"]) {
  formula.appendSource(chunk);
  await formula.render();
}
await formula.finishStreaming();
```

### SSR и браузерный API

- `@mathwright/wasm/ssr` экспортирует `renderFormulaSvg` и `renderFormulaHtml`, которые в Node отдают SVG, MathML, канонический TeX и декларативный shadow DOM, чтобы формула гидрировалась без первого запроса WASM или шрифта.
- Полный браузерный API предоставляет `renderSvgPartial`, `layoutPartial`, `renderRgba` и `renderPdf` с opt-in опцией `pdfText`.
- `@mathwright/wasm/slim` сохраняет все входные форматы и API SVG, MathML, draw commands и экспорта текста без PDF- и raster-бэкендов; `<mathwright-formula>` и `@mathwright/wasm/ssr` используют его внутри.

### Экспорт и релизы

- WASM, Node и OHOS предоставляют `exportText` для канонического TeX, UnicodeMath и OMML.
- Rust, C ABI, C++, JVM, Android, Apple, WASM, Node, OHOS и CLI предоставляют `inlineFragments` для самодостаточных разбиваемых inline-фрагментов с промежутками и приоритетами разрывов.
- CLI, Node, OHOS, C ABI, C++, JVM, Android и Apple отдают план `speech/1` с базовым английским текстом.
- Кастомные фронтенды и рендереры подключаются на этапе компиляции через `NamedFrontend` и `RenderBackend`.
- Готовые архивы shared-библиотек C и C++ для Linux x64/arm64, Windows x64, macOS x64/arm64 и OpenHarmony arm64/x64 публикуются в [GitHub Releases](https://github.com/Lipen/mathwright/releases).
- Там же публикуются Android AAR, пакет Apple Swift XCFramework и OpenHarmony HAR.

## Выходы

| Выход | Для чего | Поведение |
|---|---|---|
| SVG | Документация, SSR и встраивание через `<img>` | Векторные контуры глифов в `currentColor` по умолчанию или resolved-цветах с `ColorMode::Resolved` |
| PDF | Печать и вложения | Детерминированный одностраничный векторный вывод, по умолчанию только из путей. `--pdf-text` или `pdfText` добавляет слой Type3 с ToUnicode |
| PNG / RGBA | Превью и нативные image API | Прямой sRGB RGBA8 по умолчанию с опциональной предумноженной альфой |
| Команды отрисовки | Canvas, Path2D и холсты ArkTS | `draw-commands/1` с единицами `px` или `em`, resolved или theme-цветами, viewport и отсечением |
| MathML Core | Доступность и семантический поиск | Presentation MathML, сериализованный напрямую из Math IR |
| Speech plan | Screen reader и доступные превью | Нейтральное дерево `speech/1` из Math IR и опциональный базовый English-рендерер |
| Текстовый экспорт | Копирование как TeX, диффы, уравнения Office и сценарии агентов | Детерминированный экспорт в TeX, UnicodeMath или OMML с явными записями потерь |
| Inline-фрагменты | Укладка абзаца на стороне хоста | Самодостаточные пути, метрики, промежутки и приоритеты разрывов в `inline-fragments/1` |

Mathwright верстает одну формулу за раз.
Опциональный `wrap-width` вместе с `display` переносит корневой display-row по верхнеуровневым отношениям, бинарным операторам и явным пробелам; `wrap-align` выбирает центрирование или выравнивание строк по левому краю, а каждый хост выставляет эти опции как `wrapWidth`/`wrapAlign`, `wrap_width`/`wrap_align` или `WrapOptions`.
Компоновка абзацев, нумерация уравнений и документные классы остаются в хосте.
См. [цели рендеринга](https://lipen.github.io/mathwright/ru/docs/explanation/rendering-targets/), [руководство по PDF](https://lipen.github.io/mathwright/ru/docs/how-to/export-pdf/) и [ошибки и лимиты](https://lipen.github.io/mathwright/ru/docs/reference/errors-and-limits/).

## Входные форматы

| Формат | Версия | Возможности |
|---|---|---|
| TeX | `tex/1` | Практическое math-подмножество с дробями, корнями, индексами, матрицами, интегралами, пределами, акцентами, растяжимыми разделителями, `\text{}`, цветами, cancel, рамками и ограниченными макросами преамбулы |
| Typst math | `typst-math/1` | Дроби, корни, индексы, матрицы, cases, акценты, cancel, текст и стили |
| MathML Core | `mathml/1` | Подмножество presentation MathML с импортом и экспортом и учётом потерь |
| UnicodeMath | `unicodemath/1` | Компактная запись с символами математики Unicode и ASCII-совместимыми псевдонимами |
| AsciiMath | `asciimath/1` | Базовое подмножество MathJax и ASCIIMathML: дроби, корни, индексы, матрицы, акценты и команды |
| OMML | `omml/1` | Отдельные XML-фрагменты Word и Office `oMath` и `oMathPara` |
| AST JSON | `ast-json/1` | Строгий версионированный конверт вокруг канонических узлов Math IR для программного входа |

Все фронтенды разделяют диагностику, диапазоны исходника, ресурсные лимиты и один Math IR.
AsciiMath доступен только явно и никогда не выбирается через `auto`.
[Входные форматы](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/) · [Подмножество TeX](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/) · [Подмножество Typst math](https://lipen.github.io/mathwright/ru/docs/reference/typst-math-subset/) · [Расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/)

## Агенты и автоматизация

CLI и Rust API предоставляют одни и те же операции, а каждое `--json`-обращение возвращает один конверт `agent-response/1` с `ok`, `result`, `diagnostics`, `artifacts` и идентификацией движка.
`capabilities/1` сообщает публичные схемы, входы, выходы, активные лимиты, профили `default` и `untrusted`, модель потоков и детерминизм текущего хоста.
Stdio-сервер `mathwright-mcp` оборачивает те же операции, ограничивает файловые пути каталогом из `MATHWRIGHT_MCP_ROOT` и по умолчанию использует профиль `untrusted`.
Компактная карта документации для моделей лежит в [`llms.txt`](https://lipen.github.io/mathwright/llms.txt).

## Инструменты и качество

В репозитории есть не только библиотека движка.

| Область | Что входит |
|---|---|
| Интерактив | Playground, 11 живых демо, примеры галереи и документация на английском и русском |
| Примеры и интеграции | Примеры кода для всех хостов, пример Markdown SSR с переиспользуемым плагином `remarkMathwright`, C++ смоук-проекты для CMake и Meson и Android-демка |
| Контракты | Опубликованные JSON Schema для публичных контрактов, `capabilities/1`, `agent-response/1`, `measurements/1`, `fonts/1`, `inline-fragments/1`, `draw-commands/1` и `speech/1` |
| Автоматизация | JSON-конверты CLI, MCP-сервер, `llms.txt`, SHA-256-метаданные артефактов, golden-снимки и проверка подмножеств шрифтов |
| Надёжность | Фаззинг, бенчмарки Criterion, модель жизненного цикла Stateright, проверки Kani для чистых предикатов и общих проб лимитов и проверки Miri для выбранных контрактных тестов |
| Релизный конвейер | CI на Linux, macOS и Windows и публикация в crates.io, npm, C ABI-архивах, Android AAR, Apple-пакете, OpenHarmony HAR и GitHub Releases |

## Как Mathwright сравнивается

| Проект | Основная задача | Чем отличается Mathwright |
|---|---|---|
| MathJax | Широкий TeX, MathML и AsciiMath через DOM-адаптеры браузера | У Mathwright нет зависимости от DOM или шрифтов браузера. Он верстает в Rust и отдаёт одну Scene в SVG, PDF, PNG, Canvas и MathML. |
| KaTeX | Быстрый синхронный HTML- и CSS-рендеринг для веб-страниц | Mathwright это нативный движок с детерминированной геометрией вместо CSS-вёрстки и метрик шрифтов браузера. |
| Typst | Полноценный компилятор документов с современным синтаксисом математики | Mathwright это формульный слой: одно общее IR, семь входных форматов и множество выходов для любого хоста. |
| LaTeX и TeX | Полная вёрстка документов и экосистема макросов | Mathwright поддерживает math-mode TeX, ограниченную преамбулу и выбранные команды `amsmath` и `mathtools`, но не классы документов и пакеты. |
| MathML Core | Веб-стандарт семантической разметки математики | Mathwright принимает и отдаёт MathML Core, а также даёт детерминированную геометрию SVG, PDF, PNG и Canvas. |
| MathLive | Интерактивный веб-редактор формул | MathLive редактирует выражения. Mathwright верстает и рисует их за небольшим встраиваемым API. |

[Подробное сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/) охватывает MathJax, KaTeX, Typst, LaTeX, MathML Core и MathLive.

## Документация

- [Главная документации](https://lipen.github.io/mathwright/ru/docs/) с туториалами, руководствами, справочником и объяснениями.
- [Первая формула](https://lipen.github.io/mathwright/ru/docs/tutorials/first-formula/) и [справочник CLI](https://lipen.github.io/mathwright/ru/docs/reference/cli/) для рендеринга, инспекции и проверки формул.
- [Живые демо](https://lipen.github.io/mathwright/ru/demos/) с научной заметкой, галереей формул, исследователем квадратного уравнения, потоковой формулой, Markdown-заметками, выделяемым текстом, синхронизацией с исходником, сравнением с MathML и обменом форматами.
- [Примеры кода](https://lipen.github.io/mathwright/ru/docs/examples/) сопоставляют операции для CLI, Rust, C ABI, WASM, Node.js и OpenHarmony.
- [Поверхность для агентов](https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/) и [использование из агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/) описывают JSON-сценарии и MCP.
- [Архитектура](https://lipen.github.io/mathwright/ru/docs/explanation/architecture/), [детерминизм и производительность](https://lipen.github.io/mathwright/ru/docs/explanation/determinism-and-performance/), [расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/) и [сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/) объясняют устройство и компромиссы.
- [Встраивание в Rust](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/), [C ABI](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/), [C++](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-cpp/), [JVM](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/), [Apple](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-apple/), [Android](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-android/), [OpenHarmony](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/), [Web и Node.js](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/), [веб-компонент](https://lipen.github.io/mathwright/ru/docs/how-to/use-web-component/) и [Markdown и MDX](https://lipen.github.io/mathwright/ru/docs/how-to/markdown-and-mdx/).
- [MathML для доступности и учебных платформ](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathml-for-accessibility-and-learning-platforms/) описывает fallback на `<math>` без JavaScript, семантику для экранных дикторов и заметки про Moodle, STACK и учебные платформы.

[MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE) · [Лицензии шрифтов](fonts/PROVENANCE.md) · [Участие в разработке](https://github.com/Lipen/mathwright/blob/master/CONTRIBUTING.md)

<p align="center"><a href="README.md">Read in English →</a></p>
