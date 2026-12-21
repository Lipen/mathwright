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

<p align="center">
<a href="#почему-mathwright">Почему</a> · <a href="#конвейер">Конвейер</a> · <a href="#быстрый-старт">Быстрый старт</a> · <a href="#playground">Playground</a> · <a href="#галерея">Галерея</a> · <a href="#встраивание">Встраивание</a> · <a href="#расширения">Расширения</a> · <a href="#сравнение">Сравнение</a> · <a href="#границы">Границы</a>
</p>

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

CLI `mathwright` требует Rust 1.88+ и содержит Latin Modern Math.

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

[Открыть Playground](https://lipen.github.io/mathwright/ru/playground/) в браузере.
Он запускает тот же WASM-движок без установки.

- Редактор формул для TeX, Typst math, MathML, UnicodeMath, OMML и AST JSON.
- Просмотр Math IR, Scene, метрик, ошибок и команд Canvas.
- Экспорт в SVG, PNG, PDF и MathML.

## Галерея

Отрендерено из TeX со встроенным Latin Modern Math.
Слева исходник TeX, справа рендер.

<table>
<tr>
<th align="left" width="45%">Исходник TeX</th>
<th align="center" width="55%">Рендер</th>
</tr>
<tr>
<td><code>\frac{a+b}{c} = \sqrt{x^2 + y^2}</code></td>
<td align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cfrac%7Ba%2Bb%7D%7Bc%7D%20%3D%20%5Csqrt%7Bx%5E2%20%2B%20y%5E2%7D">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/quadratic-light.svg" alt="Отрендеренная формула: дробь a плюс b на c равна корню из x в квадрате плюс y в квадрате" width="75%">
</picture>
</a>
</td>
</tr>
<tr>
<td><code>\binom{n}{k} = \frac{n!}{k!(n-k)!}</code></td>
<td align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cbinom%7Bn%7D%7Bk%7D%20%3D%20%5Cfrac%7Bn!%7D%7Bk!(n-k)!%7D">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg" alt="Отрендеренная формула: биномиальный коэффициент n по k" width="75%">
</picture>
</a>
</td>
</tr>
<tr>
<td><code>\begin{pmatrix} a &amp; b \\ c &amp; d \end{pmatrix}</code></td>
<td align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cbegin%7Bpmatrix%7D%20a%20%26%20b%20%5C%5C%20c%20%26%20d%20%5Cend%7Bpmatrix%7D">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/matrix-light.svg" alt="Отрендеренная формула: матрица два на два с элементами a, b, c, d в скобках" width="45%">
</picture>
</a>
</td>
</tr>
<tr>
<td><code>\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}</code></td>
<td align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cint_0%5E%5Cinfty%20e%5E%7B-x%5E2%7D%5C%2Cdx%20%3D%20%5Cfrac%7B%5Csqrt%7B%5Cpi%7D%7D%7B2%7D">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/integral-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/integral-light.svg" alt="Отрендеренная формула: интеграл от 0 до бесконечности e в степени минус x квадрат dx" width="75%">
</picture>
</a>
</td>
</tr>
<tr>
<td><code>\lim_{x \to 0} \frac{\sin x}{x} = 1</code></td>
<td align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Clim_%7Bx%20%5Cto%200%7D%20%5Cfrac%7B%5Csin%20x%7D%7Bx%7D%20%3D%201">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/limit-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/limit-light.svg" alt="Отрендеренная формула: предел при x стремящемся к 0 от sin x на x равен 1" width="75%">
</picture>
</a>
</td>
</tr>
<tr>
<td><code>\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}</code></td>
<td align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cmathbb%7BR%7D%5En%20%5Cto%20%5Cmathbb%7BC%7D%2C%20%5Cquad%20%5Cwidehat%7Bf%7D%20%3D%20%5Cvec%7Bv%7D">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/styles-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/styles-light.svg" alt="Отрендеренная формула: R в степени n отображается в C, а f с крышкой равен вектору v" width="75%">
</picture>
</a>
</td>
</tr>
</table>

Больше образцов и команд: [Примеры](https://lipen.github.io/mathwright/ru/docs/examples/).

## Встраивание

Ниже пример через фасад Rust.
C ABI, C++, JVM, Swift, Android, OpenHarmony, Node.js, браузерный WASM и MCP оборачивают тот же движок.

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

| Поверхность | Точка входа | Руководство |
|---|---|---|
| Rust | Фасад `mathwright` и крейты workspace | [Встроить в Rust](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/) |
| CLI и WASI | `mathwright` | [CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) |
| Браузер и сборщики | `@mathwright/wasm` | [Веб](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/) |
| Node.js, Electron, сервер | `@mathwright/core` | [Node.js](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/#использование-из-nodejs) |
| JVM | Java 22+ FFM-хост | [JVM](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/) |
| C ABI | `include/mathwright.h` | [C ABI](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/) |
| C++ | `cpp/include/mathwright.hpp`, CMake config и Meson-рецепт | [C ABI и C++](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/) |
| Apple (Swift) | Swift-пакет `apple/` с XCFramework поверх C ABI | [Apple](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-apple/) |
| Android | JNI AAR | [Android](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-android/) |
| OpenHarmony | N-API HAR | [OpenHarmony](https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/) |
| Настольный просмотрщик | `mathwright-viewer` | [Просмотрщик](https://lipen.github.io/mathwright/ru/docs/how-to/use-desktop-viewer/) |
| Агенты и MCP | `mathwright-mcp` | [MCP](https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/) |

Пакет `@mathwright/wasm` предназначен для браузеров и сборщиков и запускается через асинхронный `init()`.
Пакет `@mathwright/core` является нативным N-API-модулем для Node.js, Electron и серверного JavaScript с синхронным API.
Ставить нужно один пакет под нужную среду, а не оба.

## Расширения

> **Наборы команд, а не повторение LaTeX:** профиль TeX по умолчанию является курируемым набором `amsmath`/`mathtools`.
> `TexExtensions::STRICT` оставляет базовое подмножество, а редкие команды пакетов остаются неподдерживаемыми.

Один основной символ может быть привязан к нескольким входным форматам:

| Основной символ | TeX | UnicodeMath | Typst math |
|---|---|---|---|
| `≔` | `\coloneqq` | `≔` | `≔` |
| `≕` | `\eqqcolon` | `≕` | `≕` |
| `∷` | `\dblcolon` | `∷` | `∷` |

[Расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/) · [Подмножество TeX](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/)

## Сравнение

Каждая карточка показывает сильную сторону инструмента, его ограничение и ответ Mathwright.

<table>
<tr>
<td width="50%" valign="top">
<strong>MathJax</strong><br>
<strong>Есть:</strong> DOM-вёрстка в браузере и Node.js, широкий TeX и MathML.<br>
<strong>Ограничение:</strong> метрики через DOM-адаптер, крупный JS-рантайм.<br>
<strong>MW:</strong> Rust-вёрстка без DOM, детерминированная Scene, нативные хосты и PDF.
</td>
<td width="50%" valign="top">
<strong>KaTeX</strong><br>
<strong>Есть:</strong> быстрый синхронный TeX в браузере.<br>
<strong>Ограничение:</strong> раскладка через CSS и шрифты, нет нативного или Scene-конвейера.<br>
<strong>MW:</strong> OpenType MATH из зарегистрированных шрифтов, одна Scene для веба, нативных хостов, PDF и PNG.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>Typst</strong><br>
<strong>Есть:</strong> компилятор документов со встроенной математикой.<br>
<strong>Ограничение:</strong> документный инструмент, а не многоформатное ядро формул.<br>
<strong>MW:</strong> шесть входов в Math IR и встраиваемая Scene, вёрстка документа остаётся хосту.
</td>
<td width="50%" valign="top">
<strong>LaTeX / TeX</strong><br>
<strong>Есть:</strong> полные документы, макросы и пакеты.<br>
<strong>Ограничение:</strong> полный тулчейн и макромодель, а не встраиваемый движок формул.<br>
<strong>MW:</strong> курируемое math-подмножество и наборы команд со структурированными ошибками для неподдерживаемого.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>MathML Core</strong><br>
<strong>Есть:</strong> стандартная семантика в браузерах.<br>
<strong>Ограничение:</strong> раскладка и шрифты зависят от браузера.<br>
<strong>MW:</strong> MathML сериализуется из Math IR, а геометрия живёт в детерминированной Scene.
</td>
<td width="50%" valign="top">
<strong>MathLive</strong><br>
<strong>Есть:</strong> интерфейс интерактивного редактора формул.<br>
<strong>Ограничение:</strong> редактор, а не бэкенд вёрстки и рендеринга.<br>
<strong>MW:</strong> движок вёрстки и рендеринга без собственного интерфейса для редактора.
</td>
</tr>
</table>

MathJax остаётся сильнее для богатых DOM-страниц.
Mathwright нацелен на детерминированные конвейеры формул.
[Подробное сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/)

## Границы

> **Граница ответственности:** Mathwright верстает одну формулу за раз.
> Переносы строк, вёрстка абзаца и документные классы остаются хосту.

- TeX, Typst math, MathML Core, UnicodeMath, OMML и AST JSON разделяют лимиты, диагностику и исходные spans.
- Typst math `typst-math-subset/3` и UnicodeMath `unicodemath-subset/2` включают `≔`, `≕` и `∷`.
- Неподдерживаемый синтаксис возвращает стабильный код ошибки и байтовое смещение.
- Макросы TeX, `.sty`, TikZ, документные классы и исполнение кода не входят в движок.

[Входные форматы](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/) · [Ошибки и лимиты](https://lipen.github.io/mathwright/ru/docs/reference/errors-and-limits/)

## Документация и проверки

Документация следует Diátaxis и делится на туториалы, руководства, справочник и объяснения.

| Что нужно | С чего начать |
|---|---|
| Попробовать формулы в браузере | [Playground](https://lipen.github.io/mathwright/ru/playground/) |
| Отрендерить первую формулу | [Первая формула](https://lipen.github.io/mathwright/ru/docs/tutorials/first-formula/) |
| Использовать CLI или API агента | [CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) · [Поверхность для агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/) |
| Встроить в хост | [Rust](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/) · [C ABI](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/) · [JVM](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/) · [Node.js](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/) |
| Проверить поддерживаемый синтаксис | [Входные форматы](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/) · [Подмножество TeX](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/) · [Typst math](https://lipen.github.io/mathwright/ru/docs/reference/typst-math-subset/) |
| Понять внутренности | [Архитектура](https://lipen.github.io/mathwright/ru/docs/explanation/architecture/) · [Расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/) · [Сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/) |

Локальные проверки:

```sh
just check-all
just docs-check
```

[MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE) · [лицензии шрифтов](fonts/PROVENANCE.md)
