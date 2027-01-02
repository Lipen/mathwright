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

Первая команда рисует формулу выше со встроенным Latin Modern Math, а последняя экспортирует нативный фрагмент Office Math.
Используйте `--format` для `typst-math`, `mathml`, `unicodemath`, `asciimath`, `omml` или `ast-json`, `--font` для выбора другого шрифта OpenType MATH и `--preamble` для ограниченных макросов TeX.
[Руководство по CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) описывает JSON, вывод для агентов и проверочные команды.

## Возможности

- **Вёрстка по шрифту:** Mathwright читает высоту оси, толщину линеек, масштаб индексов, варианты разделителей и рецепты растяжения из OpenType `MATH`, никогда не подставляет системный шрифт для математики, сообщает об отсутствующем глифе типизированной ошибкой и шейпит `\text{}` в упорядоченной цепочке текстовых шрифтов.
- **Одна Scene, много выходов:** вёрстка в единицах `em` питает SVG, PDF, PNG и RGBA, команды Canvas и MathML Core, а TeX, UnicodeMath, OMML и `speech/1` экспортируются из того же Math IR с явными потерями.
- **Интеграция с документами:** `<mathwright-formula>` рисует незавершённые TeX и Typst math, отдаёт детерминированную геометрию `measurements/1` и диапазоны исходника, умеет выделять канонический TeX и гидрирует декларативный shadow DOM, отрендеренный через `@mathwright/wasm/ssr`.
- **Детерминизм и ограничения:** однопоточная вёрстка на `f64` даёт побайтово идентичные Scene, ключ кэша включает шрифт, преамбулу, лимиты и версию вёрстки, профили `default` и `untrusted` ограничивают недоверенный ввод, а каждый хост отдаёт структурированную диагностику с диапазонами исходника и `capabilities/1`.
- **Расширяемость:** свои плагины `NamedFrontend` и `RenderBackend`, преамбулы TeX на уровне движка или запроса, опциональный перенос display-строк и разбиваемые `inline-fragments/1` с явными `\nobreak` и `\allowbreak`.

## Платформы

- **Rust и инструменты:** фасад `mathwright` и модульные crates рабочей области, `mathwright-cli` со встроенным Latin Modern Math, `mathwright-viewer` и `mathwright-mcp`.
- **Нативные хосты:** библиотеки C ABI и header-only C++17 с пакетами CMake и pkg-config, библиотека JVM для Java 22+ и Kotlin, Swift-пакет для Apple, базовый и Compose AAR для Android с `MathBlock`, `MathText` и `MathEditor` и HAR для OpenHarmony с ArkTS.
- **Веб и Node.js:** `@mathwright/wasm` с полным входом, `/slim`, `<mathwright-formula>` и Node SSR, а также `@mathwright/core` и бридж `mathwright` для Node.js.
- Полный список артефактов, платформ и релизных архивов смотрите в [выборе пакета](https://lipen.github.io/mathwright/ru/docs/reference/packages/).

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/">
  <img src="website/assets/readme/playground.png" alt="Playground Mathwright с исходником, превью, SVG, PNG, PDF, MathML, IR и Scene." width="760">
</a>
</div>

[Откройте Playground](https://lipen.github.io/mathwright/ru/playground/), чтобы запустить WASM-движок без установки и посмотреть Math IR, Scene, метрики, предупреждения и команды Canvas.
[Живые демо](https://lipen.github.io/mathwright/ru/demos/) показывают гидратацию SSR, потоковую отрисовку, выделение, синхронизацию с исходником, сравнение с MathML, обмен форматами, перенос display-формул и разбиваемые inline-фрагменты.

## Встраивание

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

Возможности `svg` и `pdf` включены по умолчанию, `raster` добавляет PNG и RGBA, а `speech` добавляет план `speech/1` и базовый English-рендерер.
Для JavaScript установите `@mathwright/core` для Node.js или `@mathwright/wasm` для браузера.

```html
<script type="module">
  import "@mathwright/wasm/element";
</script>

<mathwright-formula display selectable source="\int_0^1 x^2\,dx"></mathwright-formula>
```

Элемент содержит Latin Modern Math и поддерживает потоковую отрисовку, выделение, синхронизацию с исходником, преамбулы запроса и `measurements/1`.
Описание хостов, SSR и интеграции с фреймворками смотрите в [пакетах](https://lipen.github.io/mathwright/ru/docs/reference/packages/), [веб-компоненте](https://lipen.github.io/mathwright/ru/docs/how-to/use-web-component/) и [Markdown и MDX](https://lipen.github.io/mathwright/ru/docs/how-to/markdown-and-mdx/).

## Выходные данные

| Выход | Что даёт |
|---|---|
| SVG | Векторные пути глифов в `currentColor` или разрешённых цветах через `ColorMode::Resolved` |
| PDF | Детерминированный одностраничный вектор, по умолчанию только пути, с опциональным текстовым слоем Type3 и `ToUnicode` |
| PNG / RGBA | Прямой sRGB RGBA8 с опциональной предумноженной альфой |
| Команды отрисовки | `draw-commands/1` для Canvas и Path2D с единицами `px` или `em`, viewport и отсечением |
| MathML Core | Presentation MathML из Math IR для доступности и семантического поиска |
| План речи | Нейтральное дерево `speech/1` из Math IR с опциональным базовым English-рендерером |
| Текстовый экспорт | Детерминированные TeX, UnicodeMath или OMML с явными записями потерь |
| Inline-фрагменты | Пути, метрики, промежутки и приоритеты разрывов `inline-fragments/1` для абзацной вёрстки хоста |

Mathwright верстает одну формулу за раз.
Опциональный `wrap-width` вместе с `display` переносит корневую display-строку по верхнеуровневым отношениям, бинарным операторам и явным пробелам, а `wrap-align` выбирает центрирование или выравнивание по левому краю.
Компоновка абзацев, нумерация уравнений и классы документов остаются в хосте.
См. [цели рендеринга](https://lipen.github.io/mathwright/ru/docs/explanation/rendering-targets/), [руководство по PDF](https://lipen.github.io/mathwright/ru/docs/how-to/export-pdf/) и [ошибки и лимиты](https://lipen.github.io/mathwright/ru/docs/reference/errors-and-limits/).

## Входные форматы

| Формат | Версия | Возможности |
|---|---|---|
| TeX | `tex/1` | Дроби, корни, индексы, матрицы, интегралы, пределы, акценты, растяжимые разделители, `\text{}`, цвета, cancel, рамки и ограниченные макросы преамбулы |
| Typst math | `typst-math/1` | Дроби, корни, индексы, матрицы, cases, акценты, cancel, текст и стили |
| MathML Core | `mathml/1` | Подмножество presentation MathML с импортом и экспортом и учётом потерь |
| UnicodeMath | `unicodemath/1` | Компактная запись с символами математики Unicode и ASCII-совместимыми псевдонимами |
| AsciiMath | `asciimath/1` | Базовое подмножество MathJax и ASCIIMathML с дробями, корнями, индексами, матрицами, акцентами и командами |
| OMML | `omml/1` | Отдельные XML-фрагменты Word и Office `oMath` и `oMathPara` |
| AST JSON | `ast-json/1` | Строгий версионированный конверт вокруг канонических узлов Math IR для программного входа |

AsciiMath доступен только явно и никогда не выбирается через `auto`.
[Входные форматы](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/) · [Подмножество TeX](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/) · [Подмножество Typst math](https://lipen.github.io/mathwright/ru/docs/reference/typst-math-subset/)

## Агенты и автоматизация

CLI и Rust API предоставляют одни и те же операции, а каждое `--json`-обращение возвращает один конверт `agent-response/1` с `ok`, `result`, `diagnostics`, `artifacts` и идентификацией движка.
`capabilities/1` сообщает публичные схемы, входы, выходы, активные лимиты, профили `default` и `untrusted`, модель потоков и детерминизм текущего хоста.
Stdio-сервер `mathwright-mcp` оборачивает те же операции, ограничивает файловые пути каталогом из `MATHWRIGHT_MCP_ROOT` и по умолчанию использует профиль `untrusted`.
Компактная карта документации для моделей лежит в [`llms.txt`](https://lipen.github.io/mathwright/llms.txt).

## Документация

- [Документация](https://lipen.github.io/mathwright/ru/docs/), [первая формула](https://lipen.github.io/mathwright/ru/docs/tutorials/first-formula/), [справочник CLI](https://lipen.github.io/mathwright/ru/docs/reference/cli/), [примеры кода](https://lipen.github.io/mathwright/ru/docs/examples/) и [поверхность для агентов](https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/).
- Руководства по встраиванию для [Rust](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/), [C ABI](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/), [C++](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-cpp/), [JVM](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/), [Apple](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-apple/), [Android](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-android/), [OpenHarmony](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/), [Web и Node.js](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/), [веб-компонента](https://lipen.github.io/mathwright/ru/docs/how-to/use-web-component/) и [десктопного просмотрщика](https://lipen.github.io/mathwright/ru/docs/how-to/use-desktop-viewer/).
- [Архитектура](https://lipen.github.io/mathwright/ru/docs/explanation/architecture/), [детерминизм и производительность](https://lipen.github.io/mathwright/ru/docs/explanation/determinism-and-performance/), [расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/), [цели рендеринга](https://lipen.github.io/mathwright/ru/docs/explanation/rendering-targets/) и [сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/).
- [MathML для доступности](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathml-for-accessibility-and-learning-platforms/) и [использование из агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/).

[MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE) · [Лицензии шрифтов](fonts/PROVENANCE.md) · [Участие в разработке](https://github.com/Lipen/mathwright/blob/master/CONTRIBUTING.md)

<p align="center"><a href="README.md">Read in English →</a></p>
