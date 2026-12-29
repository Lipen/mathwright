<div align="center">

<p><a href="README.md">English</a> | <strong>Русский</strong></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/hero-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/hero-light.svg">
  <img src="website/assets/readme/hero-light.svg" alt="Mathwright: запись на входе, геометрия на выходе." width="880">
</picture>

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
  <a href="https://lipen.github.io/mathwright/ru/demos/">Живые демо</a> ·
  <a href="https://lipen.github.io/mathwright/ru/docs/examples/">Примеры кода</a> ·
  <a href="https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/">API агентов</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

**Mathwright** это детерминированный движок вёрстки и рендеринга математики на Rust.
Он превращает TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML и AST JSON в один канонический Math IR, верстает формулы по таблицам OpenType `MATH` выбранного вами шрифта и отдаёт результат в SVG, PDF, PNG, RGBA, командах Canvas или MathML Core.
Одна и та же формула, байты шрифта, опции и версия вёрстки дают побайтово идентичный вывод на любой платформе.

## Быстрый старт

CLI `mathwright` требует Rust 1.88 или новее и содержит встроенный Latin Modern Math.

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

## Почему Mathwright

- **Типографика из шрифта.** Высота оси, толщина правил, масштаб индексов, варианты разделителей и растяжимые сборки берутся из таблицы OpenType `MATH` зарегистрированного шрифта. Математические глифы остаются строгими, а `\text{}` следует упорядоченным цепочкам текстовых шрифтов.
- **Детерминизм по построению.** Одна и та же формула, байты шрифта, опции и версия вёрстки дают идентичный вывод в каждом хосте. Ключ кэша включает шрифт, преамбулу, действующие лимиты и версию вёрстки.
- **Одна вёрстка, все выходы.** SVG, PDF только из путей или с текстовым слоем, PNG/RGBA, команды Canvas и MathML Core разделяют одну Scene. Math IR также экспортируется в TeX, UnicodeMath и OMML с явными записями потерь.
- **Встраивание куда угодно.** Одно ядро на Rust поставляется как CLI, Rust-фасад, библиотеки C и C++, JVM-библиотека, пакет Apple, библиотека Android, модуль OpenHarmony, браузерный WASM, аддон Node.js и MCP-сервер с общими лимитами, структурированными ошибками и capabilities.

Mathwright отвечает за формульный слой. Текстовые экспорты, MathML, планы `speech/1` и цели рендеринга питают документные хосты, а компоновка страниц, выделение, OCR и TTS остаются в слоях хоста.

## Конвейер

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/pipeline-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/pipeline-light.svg">
  <img src="website/assets/readme/pipeline-light.svg" alt="Конвейер Mathwright: входные форматы, frontend-адаптеры, Math IR, вёрстка OpenType MATH, Scene, SVG, PDF, PNG, Canvas и MathML Core." width="820">
</picture>
</div>

Адаптеры входных форматов заканчиваются на одном каноническом Math IR.
Вёрстка управляется шрифтом и не зависит от формата, а одна Scene питает все рендереры и экспортёры.

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/">
  <img src="website/assets/readme/playground.png" alt="Playground Mathwright с исходником, превью, SVG, PNG, PDF, MathML, IR и Scene." width="760">
</a>
</div>

[Откройте Playground](https://lipen.github.io/mathwright/ru/playground/), чтобы запустить тот же WASM-движок в браузере без установки.
Редактируйте TeX, Typst math, MathML, UnicodeMath, AsciiMath, OMML или AST JSON с подсветкой синтаксиса, смотрите Math IR, Scene, метрики, предупреждения и команды Canvas, а также экспортируйте SVG, PNG, PDF или MathML.
[Живые демо](https://lipen.github.io/mathwright/ru/demos/) показывают страницы с `<mathwright-formula>`, а [примеры кода](https://lipen.github.io/mathwright/ru/docs/examples/) сопоставляют операции для CLI, Rust, C ABI, WASM, Node.js и OpenHarmony.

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
mathwright = { version = "0.10", features = ["svg", "pdf", "raster"] }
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

Подпуть `@mathwright/wasm/element` предоставляет custom element `<mathwright-formula>` с request-scoped атрибутом `preamble` для ограниченных макросов TeX, каноническим методом `getTeX()`, потоковым режимом `streaming`, который рисует незавершённые куски TeX и Typst math до строгого финального рендера через `finishStreaming()`, и opt-in слоем `selectable` для копирования канонического TeX перетаскиванием по формуле.
Подпуть `@mathwright/wasm/ssr` рисует SVG, MathML, канонический TeX и разметку с декларативным shadow DOM в Node, чтобы элемент гидрировался без начального запроса WASM.
WASM, Node и OHOS выставляют `exportText` для канонического TeX, UnicodeMath и OMML, а CLI, Node и OHOS выставляют план `speech/1` с базовым английским текстом.
Кастомные фронтенды и рендереры подключаются на этапе компиляции через `NamedFrontend` и `RenderBackend`.
Готовые архивы shared-библиотек C и C++ для Linux x64/arm64, Windows x64, macOS x64/arm64 и OpenHarmony arm64/x64, а также Android AAR, пакет Apple Swift XCFramework и OpenHarmony HAR публикуются в [GitHub Releases](https://github.com/Lipen/mathwright/releases).

## Выходы

| Выход | Для чего | Поведение |
|---|---|---|
| SVG | Документация, SSR и встраивание через `<img>` | Векторные контуры глифов в `currentColor` по умолчанию или resolved-цветах с `ColorMode::Resolved` |
| PDF | Печать и вложения | Детерминированный одностраничный векторный вывод, по умолчанию только из путей. `--pdf-text` добавляет слой Type3 с ToUnicode |
| PNG / RGBA | Превью и нативные image API | Прямой sRGB RGBA8 по умолчанию с опциональной предумноженной альфой |
| Команды отрисовки | Canvas, Path2D и холсты ArkTS | `draw-commands/1` с единицами `px` или `em`, resolved или theme-цветами, viewport и отсечением |
| MathML Core | Доступность и семантический поиск | Presentation MathML, сериализованный напрямую из Math IR |
| Speech plan | Screen reader и доступные превью | Нейтральное дерево `speech/1` из Math IR и опциональный базовый English-рендерер |
| Текстовый экспорт | Копирование как TeX, диффы, уравнения Office и сценарии агентов | Детерминированный экспорт в TeX, UnicodeMath или OMML с явными записями потерь |

Mathwright верстает одну формулу за раз.
Переносы строк, компоновка страницы, нумерация уравнений и документные классы остаются в хосте.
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

Все фронтенды разделяют диагностику, исходные spans, ресурсные лимиты и один Math IR.
[Входные форматы](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/) · [Подмножество TeX](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/) · [Подмножество Typst math](https://lipen.github.io/mathwright/ru/docs/reference/typst-math-subset/) · [Расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/)

## Как Mathwright сравнивается

MathJax и KaTeX рисуют математику внутри веб-страниц, а Typst является полноценным компилятором документов.
Mathwright это движок вёрстки и рендеринга на Rust, который встраивается в браузеры, серверы и нативные приложения, вычисляет одну детерминированную Scene и экспортирует её во все цели.
[Подробное сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/) охватывает MathJax, KaTeX, Typst, LaTeX, MathML Core и MathLive.

## Документация

- [Главная документации](https://lipen.github.io/mathwright/ru/docs/) с туториалами, руководствами, справочником и объяснениями.
- [Первая формула](https://lipen.github.io/mathwright/ru/docs/tutorials/first-formula/) и [справочник CLI](https://lipen.github.io/mathwright/ru/docs/reference/cli/) для рендеринга, инспекции и проверки формул.
- [Примеры кода](https://lipen.github.io/mathwright/ru/docs/examples/) сопоставляют операции для CLI, Rust, C ABI, WASM, Node.js и OpenHarmony.
- [Поверхность для агентов](https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/) и [использование из агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/) описывают JSON-сценарии и MCP.
- [Архитектура](https://lipen.github.io/mathwright/ru/docs/explanation/architecture/), [детерминизм и производительность](https://lipen.github.io/mathwright/ru/docs/explanation/determinism-and-performance/), [расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/) и [сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/) объясняют устройство и компромиссы.
- [Встраивание в Rust](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/), [C ABI](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/), [C++](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-cpp/), [JVM](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/), [Apple](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-apple/), [Android](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-android/), [OpenHarmony](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/), [Web и Node.js](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/) и [веб-компонент](https://lipen.github.io/mathwright/ru/docs/how-to/use-web-component/).

[MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE) · [Лицензии шрифтов](fonts/PROVENANCE.md)
