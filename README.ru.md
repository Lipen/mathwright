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
  <a href="CHANGELOG.md">Changelog</a><br>
  <a href="README.md">English</a> | Русский
</p>

</div>

**Mathwright** превращает математическую разметку в детерминированную вёрстку и вывод.
Он разбирает TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML и AST JSON в один канонический Math IR, верстает формулы по таблицам OpenType `MATH` и рендерит или экспортирует их из одной Scene.
Движку не нужны браузер, LaTeX или системные шрифты.

## Быстрый старт

Нужен Rust 1.88 или новее. В CLI встроен Latin Modern Math.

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

`--format` выбирает `typst-math`, `mathml`, `unicodemath`, `asciimath`, `omml` или `ast-json`.
`--font` подключает другой шрифт OpenType MATH, а `--preamble` принимает ограниченные макросы TeX.
Подробнее в [руководстве по CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/).

## Зачем Mathwright

- **Вёрстка по шрифту:** OpenType `MATH` задаёт метрики, индексы, дроби, радикалы и растяжимые разделители, без системного fallback для математических глифов.
- **Одна Scene, все цели:** одна геометрия в `em` питает SVG, PDF, PNG/RGBA, команды Canvas и MathML Core.
- **Детерминизм:** одна и та же формула, байты шрифта, опции и версия вёрстки дают побайтово идентичный вывод на Linux, macOS, Windows, Android, iOS, OpenHarmony и WebAssembly.
- **Безопасность для недоверенного ввода:** профили лимитов `default` и `untrusted`, диапазоны исходника, структурированная диагностика и `capabilities/1` на каждом хосте.
- **Готовность к документам:** потоковая отрисовка и SSR-гидратация в `<mathwright-formula>`, выделяемый TeX, диапазоны исходника, перенос display-строк, преамбулы и разбиваемые inline-фрагменты.
- **Расширяемость:** плагины `NamedFrontend` и `RenderBackend` и одно общее ядро за каждым хостом.

## Платформы

| Поверхность | Пакеты и артефакты |
|---|---|
| Rust | фасад `mathwright`, crates рабочей области, `mathwright-cli`, `mathwright-viewer` |
| C и C++ | библиотека C ABI, `mathwright.h`, обёртка C++17, пакеты CMake и pkg-config в [GitHub Releases](https://github.com/Lipen/mathwright/releases) |
| JVM и Apple | библиотека JVM для Java 22+ и Kotlin, Swift-пакет для macOS 12+ и iOS 15+ |
| Мобильные | Android AAR с Java/Kotlin и Compose `MathBlock`, `MathText`, `MathEditor`, плюс HAR для OpenHarmony и ArkTS |
| Веб | `@mathwright/wasm` с полным входом, `/slim`, `<mathwright-formula>` и Node SSR |
| Node.js | нативный аддон `@mathwright/core` и бридж-пакет `mathwright` |
| Агенты | stdio-сервер `mathwright-mcp` и JSON-конверты CLI `--json` |

Полный список артефактов и платформ смотрите в [выборе пакета](https://lipen.github.io/mathwright/ru/docs/reference/packages/).

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/">
  <img src="website/assets/readme/playground.png" alt="Playground Mathwright с исходником, превью, SVG, PNG, PDF, MathML, IR и Scene." width="760">
</a>
</div>

[Откройте Playground](https://lipen.github.io/mathwright/ru/playground/), чтобы запустить WASM-движок без установки.
[Живые демо](https://lipen.github.io/mathwright/ru/demos/) показывают SSR-гидратацию, потоковую отрисовку, выделение, синхронизацию с исходником, сравнение с MathML, обмен форматами, перенос display-строк и inline-фрагменты.

## Встраивание

Rust-фасад даёт прямой доступ к движку.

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

Возможности `svg` и `pdf` включены по умолчанию, `raster` добавляет PNG и RGBA, а `speech` добавляет план `speech/1`.
В JavaScript используйте `@mathwright/core` для Node.js или `@mathwright/wasm` для браузера:

```html
<script type="module">
  import "@mathwright/wasm/element";
</script>

<mathwright-formula display selectable source="\int_0^1 x^2\,dx"></mathwright-formula>
```

Элемент содержит Latin Modern Math и поддерживает потоковую отрисовку, выделение, синхронизацию с исходником, преамбулы и `measurements/1`.
См. [пакеты](https://lipen.github.io/mathwright/ru/docs/reference/packages/), [веб-компонент](https://lipen.github.io/mathwright/ru/docs/how-to/use-web-component/) и [Markdown и MDX](https://lipen.github.io/mathwright/ru/docs/how-to/markdown-and-mdx/).

## Форматы и выходы

| Направление | Форматы |
|---|---|
| Вход | TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML, AST JSON |
| Рендер | SVG, PDF, PNG/RGBA, команды Canvas |
| Семантика | MathML Core, TeX, UnicodeMath, OMML, `speech/1`, inline-фрагменты |

Перенос display-строк через `wrap-width` и `wrap-align`, ограниченные преамбулы TeX, измерения и диапазоны исходника доступны на всех хостах.
См. [входные форматы](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/), [цели рендеринга](https://lipen.github.io/mathwright/ru/docs/explanation/rendering-targets/) и [ошибки и лимиты](https://lipen.github.io/mathwright/ru/docs/reference/errors-and-limits/).

## Агенты и автоматизация

Каждая команда CLI с `--json` возвращает конверт `agent-response/1` с `ok`, `result`, `diagnostics` и `artifacts`.
`capabilities/1` сообщает схемы, лимиты, профили, модель потоков и детерминизм текущего хоста.
`mathwright-mcp` отдаёт те же операции по stdio, ограничивает пути каталогом `MATHWRIGHT_MCP_ROOT` и по умолчанию использует профиль `untrusted`.
Модели могут начать с [`llms.txt`](https://lipen.github.io/mathwright/llms.txt).

## Ссылки

- [Документация](https://lipen.github.io/mathwright/ru/docs/) · [Первая формула](https://lipen.github.io/mathwright/ru/docs/tutorials/first-formula/) · [Справочник CLI](https://lipen.github.io/mathwright/ru/docs/reference/cli/) · [Примеры кода](https://lipen.github.io/mathwright/ru/docs/examples/) · [Поверхность для агентов](https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/)
- [Rust](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/) · [C ABI](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/) · [C++](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-cpp/) · [JVM](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/) · [Apple](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-apple/) · [Android](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-android/) · [OpenHarmony](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/) · [Web и Node.js](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/) · [Веб-компонент](https://lipen.github.io/mathwright/ru/docs/how-to/use-web-component/) · [Десктоп](https://lipen.github.io/mathwright/ru/docs/how-to/use-desktop-viewer/)
- [Архитектура](https://lipen.github.io/mathwright/ru/docs/explanation/architecture/) · [Детерминизм](https://lipen.github.io/mathwright/ru/docs/explanation/determinism-and-performance/) · [Расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/) · [Цели рендеринга](https://lipen.github.io/mathwright/ru/docs/explanation/rendering-targets/) · [Сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/)
- [MathML для доступности](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathml-for-accessibility-and-learning-platforms/) · [Использование из агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/)

[MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE) · [Лицензии шрифтов](fonts/PROVENANCE.md) · [Участие в разработке](https://github.com/Lipen/mathwright/blob/master/CONTRIBUTING.md)
