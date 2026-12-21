<div align="center">

<p><a href="README.md">English</a> | <strong>Русский</strong></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/hero-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/hero-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/hero-light.svg" alt="Mathwright: запись на входе, геометрия на выходе." width="880">
</picture>

<p>
  <a href="https://github.com/Lipen/mathwright/actions/workflows/ci.yml"><img src="https://github.com/Lipen/mathwright/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI"></a>
  <a href="https://lipen.github.io/mathwright/ru/"><img src="https://img.shields.io/badge/site-GitHub%20Pages-2f81f7" alt="site"></a>
  <a href="https://docs.rs/mathwright"><img src="https://img.shields.io/docsrs/mathwright" alt="docs.rs"></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-4c1" alt="license"></a>
  <a href="https://crates.io/crates/mathwright"><img src="https://img.shields.io/crates/v/mathwright.svg" alt="crates.io"></a>
  <a href="https://www.npmjs.com/package/@mathwright/core"><img src="https://img.shields.io/npm/v/%40mathwright%2Fcore.svg" alt="npm"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.88-orange" alt="MSRV"></a>
</p>

<p>
  <a href="https://lipen.github.io/mathwright/ru/docs/">Документация</a> · <a href="https://lipen.github.io/mathwright/ru/playground/">Playground</a> · <a href="https://lipen.github.io/mathwright/ru/docs/explanation/extensions/">Расширения</a> · <a href="https://lipen.github.io/mathwright/ru/docs/explanation/comparison/">Сравнение</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

Детерминированная вёрстка математики на Rust.
Шесть входных форматов -> канонический Math IR -> вёрстка по OpenType `MATH` -> одна `Scene` -> SVG, PDF, PNG, Canvas и доступный MathML.

## Почему Mathwright

<table>
<tr>
<td width="50%" valign="top">
<strong>Детерминированный вывод</strong><br>
Одинаковые вход, опции, байты шрифта и версия вёрстки дают побайтово одинаковые Scene и PDF.
</td>
<td width="50%" valign="top">
<strong>Одна вёрстка, все цели</strong><br>
SVG, PDF, PNG и Canvas рендерят одну Scene в единицах <code>em</code>.
MathML сериализуется из Math IR.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>OpenType MATH и явные шрифты</strong><br>
Метрики, варианты и сборки берутся из зарегистрированного шрифта, без системного fallback.
</td>
<td width="50%" valign="top">
<strong>Ошибки и лимиты</strong><br>
Неподдерживаемый синтаксис возвращает стабильный код и байтовое смещение.
Ресурсные лимиты заданы на каждом хосте.
</td>
</tr>
</table>

## Конвейер

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/pipeline-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/pipeline-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/pipeline-light.svg" alt="Конвейер Mathwright: шесть входных форматов, frontend-адаптеры, Math IR, вёрстка OpenType MATH, Scene, SVG, PDF, PNG, Canvas и MathML Core." width="820">
</picture>
</div>

Синтаксис входа заканчивается на границе frontend-а.
Всё после Math IR не зависит от формата.

## Быстрый старт

Rust 1.88+.
CLI содержит Latin Modern Math.

```sh
cargo install mathwright-cli --locked
mathwright render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg out.svg
mathwright render '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}' --display --pdf out.pdf
mathwright render 'binom(a, b)' --format typst-math --display --svg binom.svg
mathwright parse '\frac{a+b}{c}' --json
```

Другие входы: `--format mathml`, `unicodemath`, `omml`, `ast-json`.
Другие шрифты: `--font fonts/STIXTwoMath-Regular.otf`.
См. [CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) и [поверхность для агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/).

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/playground.png">
  <img src="https://lipen.github.io/mathwright/assets/readme/playground.png" alt="Playground Mathwright с исходником, превью, SVG, PNG, PDF, MathML, IR и Scene." width="760">
</picture>
</a>
</div>

[Playground](https://lipen.github.io/mathwright/ru/playground/) запускает тот же WASM-движок с исходником, превью, IR, метриками и экспортом.

## Галерея

TeX, встроенный Latin Modern Math.

<table>
<tr>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Отрендеренная формула: дробь a плюс b на c равна корню из x в квадрате плюс y в квадрате" width="100%">
</picture>
</td>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg" alt="Отрендеренная формула: биномиальный коэффициент n choose k" width="100%">
</picture>
</td>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg" alt="Отрендеренная формула: матрица два на два с элементами a, b, c, d в скобках" width="70%">
</picture>
</td>
</tr>
<tr>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/integral-light.svg" alt="Отрендеренная формула: интеграл от 0 до бесконечности e в степени минус x квадрат dx" width="100%">
</picture>
</td>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/limit-light.svg" alt="Отрендеренная формула: предел при x стремящемся к 0 от sin x на x равен 1" width="100%">
</picture>
</td>
<td align="center" width="33%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/styles-light.svg" alt="Отрендеренная формула: R в степени n отображается в C, а f с крышкой равен вектору v" width="100%">
</picture>
</td>
</tr>
</table>

Больше образцов и команд: [Примеры](https://lipen.github.io/mathwright/ru/docs/examples/).

## Встраивание

```toml
[dependencies]
mathwright = { version = "0.4", features = ["svg", "pdf", "raster"] }
```

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new();
    let font = Arc::from(std::fs::read("fonts/latinmodern-math.otf")?);
    let font_id = engine.register_math_font("latin-modern", font)?;
    engine.set_default_math_font(font_id)?;

    let output = engine.layout(r"\int_0^1 x^2\,dx", LayoutOptions { display: true })?;
    println!("width = {} em", output.scene.width);
    Ok(())
}
```

<table>
<tr>
<th align="left">Поверхность</th>
<th align="left">Точка входа</th>
<th align="left">Руководство</th>
</tr>
<tr>
<td>Rust</td>
<td>Фасад <code>mathwright</code> и крейты workspace</td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/">Встроить в Rust</a></td>
</tr>
<tr>
<td>CLI и WASI</td>
<td><code>mathwright</code></td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/">CLI</a></td>
</tr>
<tr>
<td>Node.js и браузер</td>
<td><code>@mathwright/core</code>, <code>@mathwright/wasm</code></td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/">Web</a></td>
</tr>
<tr>
<td>JVM</td>
<td>Java 22+ FFM-хост</td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/">JVM</a></td>
</tr>
<tr>
<td>C ABI и Swift</td>
<td><code>include/mathwright.h</code>, Swift package</td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/">C ABI</a> · <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-apple/">Apple</a></td>
</tr>
<tr>
<td>Android и OpenHarmony</td>
<td>JNI AAR, N-API HAR</td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-android/">Android</a> · <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/">OpenHarmony</a></td>
</tr>
<tr>
<td>Desktop и агенты</td>
<td><code>mathwright-viewer</code>, <code>mathwright-mcp</code></td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/use-desktop-viewer/">Просмотрщик</a> · <a href="https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/">MCP</a></td>
</tr>
</table>

## Расширения

TeX является одним из frontend-ов.
Профиль TeX по умолчанию - curated battery `amsmath`/`mathtools`, а `TexExtensions::STRICT` оставляет базовое подмножество.
Это не LaTeX parity: редкие команды пакетов остаются неподдерживаемыми.

| Основной символ | TeX | UnicodeMath | Typst math |
|---|---|---|---|
| `≔` | `\coloneqq` | `≔` | `≔` |
| `≕` | `\eqqcolon` | `≕` | `≕` |
| `∷` | `\dblcolon` | `∷` | `∷` |

[Расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/) · [Подмножество TeX](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/)

## Сравнение

| Проект | Сильная сторона | Главное ограничение |
|---|---|---|
| MathJax | DOM-вёрстка в браузере и Node.js, широкий TeX и MathML | Метрики через DOM-адаптер, крупный JS-рантайм |
| KaTeX | Быстрый синхронный TeX в браузере | Раскладка через CSS и шрифты, нет нативного или Scene-пайплайна |
| Typst | Документы со встроенной математикой | Компилятор документов, а не multi-input движок формул |
| LaTeX / TeX | Полные документы и макросы | Полный тулчейн, а не встраиваемое ядро формул |
| MathML Core | Стандартная семантика в браузерах | Раскладка и шрифты зависят от браузера |
| MathLive | Интерактивное редактирование формул | UI редактора, а не backend вёрстки и рендеринга |

[Подробное сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/)

## Границы

- Одна формула за раз: переносы строк и вёрстка абзаца остаются хосту.
- TeX, Typst math, MathML Core, UnicodeMath, OMML и AST JSON разделяют лимиты, диагностику и исходные spans.
- Typst math `typst-math-subset/3` и UnicodeMath `unicodemath-subset/2` включают `≔`, `≕` и `∷`.
- Неподдерживаемый синтаксис возвращает стабильный код ошибки и байтовое смещение.
- Макросы TeX, `.sty`, TikZ, документные классы и исполнение кода не входят в движок.

[Входные форматы](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/) · [Ошибки и лимиты](https://lipen.github.io/mathwright/ru/docs/reference/errors-and-limits/)

## Документация и проверки

[Русский](https://lipen.github.io/mathwright/ru/docs/) · [English](https://lipen.github.io/mathwright/docs/) · [Архитектура](https://lipen.github.io/mathwright/ru/docs/explanation/architecture/)

```sh
just check-all
just docs-check
```

<details>
<summary><strong>Workspace</strong></summary>

| Область | Крейты |
|---|---|
| Ядро | `mathwright-ir`, `mathwright-input`, `mathwright-font`, `mathwright-model`, `mathwright-core`, `mathwright-scene`, `mathwright-render` |
| Рендеринг | `mathwright-svg`, `mathwright-pdf`, `mathwright-raster` |
| Хосты | `mathwright`, `mathwright-agent`, `mathwright-ffi`, `mathwright-wasm`, `mathwright-node`, `mathwright-ohos`, `mathwright-cli`, `mathwright-mcp`, `mathwright-viewer` |
| Шрифты | `mathwright-fontgen` |

</details>

Релиз `0.4.0` · [CHANGELOG](CHANGELOG.md) · [MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE) · [лицензии шрифтов](fonts/PROVENANCE.md)
