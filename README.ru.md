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
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.88-orange" alt="Минимальная поддерживаемая версия Rust 1.88"></a>
</p>

<p>
  <a href="https://lipen.github.io/mathwright/ru/docs/">Документация</a> · <a href="https://lipen.github.io/mathwright/ru/playground/">Playground</a> · <a href="https://lipen.github.io/mathwright/ru/docs/explanation/extensions/">Расширения</a> · <a href="https://lipen.github.io/mathwright/ru/docs/explanation/comparison/">Сравнение</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

Mathwright это детерминированный движок вёрстки математики на Rust.
Он превращает TeX, Typst math, MathML Core, UnicodeMath, OMML и AST JSON в один канонический Math IR, верстает формулы по таблицам OpenType `MATH` выбранного вами шрифта и отдаёт результат в SVG, PDF, PNG, командах Canvas или MathML Core.
Каждый хост получает одну и ту же вёрстку, одинаковые структурированные ошибки и побайтово идентичный вывод.

<p align="center">
<a href="#почему-mathwright">Почему</a> · <a href="#конвейер">Конвейер</a> · <a href="#быстрый-старт">Быстрый старт</a> · <a href="#playground">Playground</a> · <a href="#галерея">Галерея</a> · <a href="#встраивание">Встраивание</a> · <a href="#входные-форматы">Входные форматы</a> · <a href="#сравнение">Сравнение</a> · <a href="#область-применения">Область применения</a> · <a href="#документация">Документация</a>
</p>

## Почему Mathwright?

<table>
<tr>
<td width="50%" valign="top">
<strong>Вёрстка как в издательстве</strong><br>
Метрики, варианты и растяжимые сборки берутся из таблиц OpenType <code>MATH</code> зарегистрированного шрифта, без приближения через CSS и системного fallback.
</td>
<td width="50%" valign="top">
<strong>Детерминизм по построению</strong><br>
Одинаковые вход, опции, байты шрифта и версия вёрстки дают побайтово одинаковые <code>Scene</code> и PDF на любой платформе, готовые к кэшированию и регрессионным тестам.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>Один движок, все цели</strong><br>
SVG, PDF, PNG и Canvas рисуют одну Scene в единицах <code>em</code>, а MathML Core экспортируется из Math IR для доступности и поиска.
</td>
<td width="50%" valign="top">
<strong>Работает там, где ваше приложение</strong><br>
Скомпилированное ядро на Rust приводит в действие CLI, Rust, C и C++, JVM, Swift, Android, OpenHarmony, Node.js, браузерный WASM и MCP с явными лимитами и структурированными ошибками.
</td>
</tr>
</table>

## Конвейер

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/pipeline-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/pipeline-light.svg">
  <img src="website/assets/readme/pipeline-light.svg" alt="Конвейер Mathwright: входные форматы, frontend-адаптеры, Math IR, вёрстка OpenType MATH, Scene, SVG, PDF, PNG, Canvas и MathML Core." width="820">
</picture>
</div>

Синтаксис входа заканчивается на границе frontend-а.
Всё после Math IR не зависит от формата.

## Быстрый старт

CLI `mathwright` требует Rust 1.88+ и содержит Latin Modern Math.

```sh
cargo install mathwright-cli --locked
mathwright render '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}' --display --svg out.svg --png out.png --pdf out.pdf --mathml out.mml
mathwright render 'binom(a, b)' --format typst-math --display --svg binom.svg
mathwright parse '\frac{a+b}{c}' --json
```

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/formula-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="website/assets/readme/formula-light.svg">
  <img src="website/assets/readme/formula-light.svg" alt="Результат первой команды: сумма i в квадрате от 1 до n равна n на n плюс 1 на 2n плюс 1, делённым на 6" width="360">
</picture>
</div>

Результат первой команды, отрендеренный встроенным Latin Modern Math.

- Другие входы: `--format mathml`, `unicodemath`, `omml`, `ast-json`
- Другие шрифты: `--font fonts/STIXTwoMath-Regular.otf`
- Макросы преамбулы: `--preamble preamble.tex` с `\newcommand`, `\def` и `\DeclareMathOperator`, а также engine-scoped `setPreamble` во всех API хостов
- Руководства: [CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) и [поверхность для агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/)

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/">
  <img src="website/assets/readme/playground.png" alt="Playground Mathwright с исходником, превью, SVG, PNG, PDF, MathML, IR и Scene." width="760">
</a>
</div>

[Открыть Playground](https://lipen.github.io/mathwright/ru/playground/) в браузере.
Он запускает тот же WASM-движок без установки.

- Редактор формул с подсветкой синтаксиса для TeX, Typst math, MathML, UnicodeMath, OMML и AST JSON.
- Просмотр Math IR, Scene, метрик, ошибок и команд Canvas.
- Экспорт в SVG, PNG, PDF и MathML.

## Галерея

Отрендерено из TeX со встроенным Latin Modern Math.
Нажмите на рендер, чтобы открыть формулу в [Playground](https://lipen.github.io/mathwright/ru/playground/).

| Рендер | Исходник TeX |
|---|---|
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cfrac%7Ba%2Bb%7D%7Bc%7D%20%3D%20%5Csqrt%7Bx%5E2%20%2B%20y%5E2%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/fraction-root-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/fraction-root-light.svg"><img src="website/assets/readme/fraction-root-light.svg" alt="Отрендеренная формула: дробь a плюс b на c равна корню из x в квадрате плюс y в квадрате" width="220"></picture></a> | `\frac{a+b}{c} = \sqrt{x^2 + y^2}` |
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cbinom%7Bn%7D%7Bk%7D%20%3D%20%5Cfrac%7Bn!%7D%7Bk!(n-k)!%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/binomial-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/binomial-light.svg"><img src="website/assets/readme/binomial-light.svg" alt="Отрендеренная формула: биномиальный коэффициент n по k" width="220"></picture></a> | `\binom{n}{k} = \frac{n!}{k!(n-k)!}` |
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cbegin%7Bpmatrix%7D%20a%20%26%20b%20%5C%5C%20c%20%26%20d%20%5Cend%7Bpmatrix%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/matrix-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/matrix-light.svg"><img src="website/assets/readme/matrix-light.svg" alt="Отрендеренная формула: матрица два на два с элементами a, b, c, d в скобках" width="150"></picture></a> | `\begin{pmatrix} a & b \\ c & d \end{pmatrix}` |
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cint_0%5E%5Cinfty%20e%5E%7B-x%5E2%7D%5C%2Cdx%20%3D%20%5Cfrac%7B%5Csqrt%7B%5Cpi%7D%7D%7B2%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/integral-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/integral-light.svg"><img src="website/assets/readme/integral-light.svg" alt="Отрендеренная формула: интеграл от 0 до бесконечности e в степени минус x квадрат dx" width="220"></picture></a> | `\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}` |
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Clim_%7Bx%20%5Cto%200%7D%20%5Cfrac%7B%5Csin%20x%7D%7Bx%7D%20%3D%201"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/limit-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/limit-light.svg"><img src="website/assets/readme/limit-light.svg" alt="Отрендеренная формула: предел при x стремящемся к 0 от sin x на x равен 1" width="220"></picture></a> | `\lim_{x \to 0} \frac{\sin x}{x} = 1` |
| <a href="https://lipen.github.io/mathwright/ru/playground/?format=tex&amp;source=%5Cmathbb%7BR%7D%5En%20%5Cto%20%5Cmathbb%7BC%7D%2C%20%5Cquad%20%5Cwidehat%7Bf%7D%20%3D%20%5Cvec%7Bv%7D"><picture><source media="(prefers-color-scheme: dark)" srcset="website/assets/readme/styles-dark.svg"><source media="(prefers-color-scheme: light)" srcset="website/assets/readme/styles-light.svg"><img src="website/assets/readme/styles-light.svg" alt="Отрендеренная формула: R в степени n отображается в C, а f с крышкой равен вектору v" width="220"></picture></a> | `\mathbb{R}^n \to \mathbb{C}, \quad \widehat{f} = \vec{v}` |

Больше живых примеров и команд: [Примеры](https://lipen.github.io/mathwright/ru/examples/) и [примеры кода](https://lipen.github.io/mathwright/ru/docs/examples/).

## Встраивание

Rust-фасад предоставляет прямой доступ к движку.
Все остальные хосты оборачивают тот же движок с теми же ошибками и лимитами:
Кастомные входные форматы и бэкенды отрисовки можно подключать как compile-time Rust-плагины через `NamedFrontend` и `RenderBackend`.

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

```toml
[dependencies]
mathwright = { version = "0.6", features = ["svg", "pdf", "raster"] }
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

Возможности `svg` и `pdf` включены по умолчанию, а `raster` добавляет PNG и RGBA.
Установите JavaScript-пакеты через `npm install @mathwright/core` для Node.js или `npm install @mathwright/wasm` для браузеров.
Подпуть `@mathwright/wasm/element` добавляет декларативный custom element `<mathwright-formula>` для обычного HTML и страниц без фреймворка.
Элемент принимает request-scoped атрибут `preamble` для ограниченных TeX-макросов. Подпуть `@mathwright/wasm/ssr` рисует SVG и разметку с декларативным shadow DOM в Node, а браузерный элемент гидрирует её без начального запроса WASM.
Готовые архивы shared-библиотек C и C++ публикуются в GitHub Releases для Linux x64/arm64, Windows x64, macOS x64/arm64 и OpenHarmony arm64/x64.
В GitHub Releases также входят Android AAR, архив Swift-пакета с Apple XCFramework и OpenHarmony HAR.

## Входные форматы

| Формат | Что поддерживается? |
|---|---|
| TeX | Практическое math-подмножество: дроби, корни, индексы и степени, матрицы, интегралы, пределы, акценты, растяжимые разделители, `\text{}`, цвета, cancel и рамки |
| Typst math | Дроби, корни, индексы и степени, матрицы, cases, акценты, cancel, текст и стили |
| MathML Core | Подмножество presentation MathML для обмена и доступной семантики |
| UnicodeMath | Компактная запись математики Unicode и ASCII-совместимое подмножество |
| OMML | Фрагменты XML формул Word и Office |
| AST JSON | Версионированный программный конверт вокруг канонического Math IR |

Все фронтенды разделяют диагностику, исходные spans, ресурсные лимиты и один и тот же Math IR.

[Входные форматы](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/) · [TeX](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/) · [Typst math](https://lipen.github.io/mathwright/ru/docs/reference/typst-math-subset/) · [Расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/)

## Сравнение

| Инструмент | Сильная сторона | **Mathwright** |
|---|---|---|
| **MathJax** | Богатая DOM-вёрстка в браузере и Node.js с широким покрытием TeX и MathML | **Mathwright** выносит движок за пределы DOM: скомпилированная вёрстка на Rust, детерминированные Scene и нативный или PDF-вывод |
| **KaTeX** | Быстрый и лёгкий TeX для веб-страниц | **Mathwright** сочетает точную геометрию OpenType MATH с одной Scene для веба, нативных хостов, PDF и PNG |
| **Typst** | Полноценный компилятор документов с современным синтаксисом математики | **Mathwright** это сфокусированное ядро формул для встраивания в приложение: шесть входных форматов и детерминированная Scene |
| **LaTeX / TeX** | Полные документы, неограниченные макросы и пакеты | **Mathwright** даёт практическое подмножество формул с ограниченными макросами TeX-преамбулы, структурированными ошибками и предсказуемым выводом вместо полного тулчейна |
| **MathML Core** | Семантическая математика в браузерах, где вёрстку делает браузер | **Mathwright** читает и пишет MathML, но вычисляет геометрию сам в детерминированной Scene |
| **MathLive** | Интерфейс интерактивного редактора формул | **Mathwright** это headless-движок вёрстки и рендеринга, который можно поставить за ним |

**MathJax** остаётся сильнейшим выбором для богатых DOM-страниц.
**Mathwright** создан для детерминированных конвейеров формул и предсказуемого встраивания вне браузера.

[Подробное сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/)

## Область применения

Mathwright верстает одну формулу за раз.
Переносы строк, вёрстка абзацев, нумерация уравнений и документные классы остаются хосту.

- Вывод SVG и PDF по умолчанию состоит только из путей, без встроенных шрифтов и тегированного PDF; опция `--pdf-text` добавляет в PDF слой Type3 с ToUnicode и ActualText для извлечения текста.
- MathML Core сериализуется из Math IR для доступности и семантического поиска.
- Детерминированный экспорт Math IR в текст TeX и UnicodeMath поддерживает копирование как TeX, сравнение версий и сценарии агентов с явными записями потерь для приближённого синтаксиса.
- Цепочки fallback текстовых шрифтов шейпят `\text{}` по кластерам, а математические глифы остаются строгими.
- Inline-измерения `measurements/1` отдают baseline и ink bounds в `em` для вёрстки в хосте.
- Draw commands поддерживают единицы `px` и `em`, а также resolved и theme-aware цвета для масштабируемой и перекрашиваемой отрисовки в UI.
- Неподдерживаемый синтаксис возвращает стабильный код ошибки и байтовое смещение.
- Ресурсные лимиты явны в каждом хосте и включают профили `default` и `untrusted`, а также переопределение на запрос.
- Произвольное TeX-программирование, загрузка пакетов, TikZ и исполнение кода не входят в движок; ограниченные макросы преамбулы поддерживаются отдельно от формул.

[Ошибки и лимиты](https://lipen.github.io/mathwright/ru/docs/reference/errors-and-limits/)

## Документация

Документация следует Diátaxis и делится на туториалы, руководства, справочник и объяснения.

| Что нужно? | С чего начать? |
|---|---|
| Попробовать формулы в браузере | [Playground](https://lipen.github.io/mathwright/ru/playground/) |
| Отрендерить первую формулу | [Первая формула](https://lipen.github.io/mathwright/ru/docs/tutorials/first-formula/) |
| Использовать CLI или API агента | [CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) · [Поверхность для агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/) |
| Встроить в хост | [Rust](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/) · [C ABI](https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/) · [C++](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-cpp/) · [JVM](https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/) · [Node.js](https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/) · [Веб-компонент](https://lipen.github.io/mathwright/ru/docs/how-to/use-web-component/) |
| Проверить поддерживаемый синтаксис | [Входные форматы](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/) · [TeX](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/) · [Typst math](https://lipen.github.io/mathwright/ru/docs/reference/typst-math-subset/) |
| Сравнить подходы | [Сравнение](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/) |
| Проверить вывод и детерминизм | [Проверка рендеринга](https://lipen.github.io/mathwright/ru/docs/how-to/verify-rendering/) · [Детерминизм и производительность](https://lipen.github.io/mathwright/ru/docs/explanation/determinism-and-performance/) |
| Понять внутренности | [Архитектура](https://lipen.github.io/mathwright/ru/docs/explanation/architecture/) · [Расширения](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/) |

[MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE) · [лицензии шрифтов](fonts/PROVENANCE.md)
