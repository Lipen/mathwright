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

Mathwright превращает математическую запись в геометрию.
Он сводит TeX, Typst math, MathML Core, UnicodeMath, OMML или AST JSON в один канонический Math IR, верстает формулы по OpenType `MATH` и выдаёт детерминированную `Scene` для SVG, PDF, PNG и Canvas, а также доступный MathML Core из того же IR.

## Почему Mathwright

<table>
<tr>
<td width="50%" valign="top">
<strong>Детерминизм по построению</strong><br>
Одинаковые вход, опции, байты шрифта и версия вёрстки дают побайтово одинаковые Scene и PDF.
Исходные spans, структурированная диагностика, явные лимиты и golden-тесты делают результат воспроизводимым.
</td>
<td width="50%" valign="top">
<strong>Одна вёрстка, все цели</strong><br>
SVG, PDF, PNG и Canvas рендерят одну и ту же Scene в единицах <code>em</code>.
MathML Core сериализуется из канонического Math IR, а не собирается обратно из пикселей или DOM.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<strong>Шрифты под вашим контролем</strong><br>
Константы OpenType <code>MATH</code>, варианты глифов, сборки и метрики берутся из зарегистрированного вами шрифта.
Системного fallback для математических глифов и браузерных CSS-метрик в вёрстке нет.
</td>
<td width="50%" valign="top">
<strong>Ошибки вместо сломанных формул</strong><br>
Неподдерживаемый синтаксис возвращает стабильный код и байтовое смещение.
Макросы, TikZ и генерация документов намеренно остаются вне движка формул вместо половинчатой поддержки.
</td>
</tr>
</table>

## Один конвейер

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/pipeline-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://lipen.github.io/mathwright/assets/readme/pipeline-light.svg">
  <img src="https://lipen.github.io/mathwright/assets/readme/pipeline-light.svg" alt="Конвейер Mathwright: шесть входных форматов, frontend-адаптеры, Math IR, вёрстка OpenType MATH, Scene, SVG, PDF, PNG, Canvas и MathML Core." width="820">
</picture>
</div>

Синтаксис входа заканчивается на границе frontend-а.
Всё после Math IR не зависит от формата, поэтому каждый хост использует одни и те же правила вёрстки и один контракт ошибок.

## Быстрый старт

Нужен Rust 1.88 или новее.
CLI содержит встроенный Latin Modern Math, поэтому для первого рендера внешний шрифт не требуется.

```sh
cargo install mathwright-cli --locked
mathwright render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg out.svg
mathwright render '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}' --display --pdf out.pdf
mathwright render 'binom(a, b)' --format typst-math --display --svg binom.svg
mathwright parse '\frac{a+b}{c}' --json
```

Для остальных форматов используйте `--format mathml`, `--format unicodemath`, `--format omml` или `--format ast-json`.
Добавьте `--font fonts/STIXTwoMath-Regular.otf`, чтобы переключить математический шрифт.
JSON-команды возвращают конверт `agent-response/1` с артефактами, SHA-256 хэшами и диагностикой.
Полное описание команд есть в [руководстве по CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) и [руководстве для агентов](https://lipen.github.io/mathwright/ru/docs/how-to/use-mathwright-from-agents/).

## Попробуйте в браузере

<div align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://lipen.github.io/mathwright/assets/readme/playground.png">
  <img src="https://lipen.github.io/mathwright/assets/readme/playground.png" alt="Playground Mathwright с рендером формулы и инструментами для исходника, SVG, PNG, PDF, MathML, IR и Scene." width="760">
</picture>
</a>
</div>

[Playground](https://lipen.github.io/mathwright/ru/playground/) запускает тот же WASM-движок, что и документация, и показывает рядом исходник, SVG, PNG, PDF, MathML, AST JSON, разобранный IR и детали вёрстки.

## Галерея

Каждая формула ниже отрендерена из TeX движком Mathwright со встроенным шрифтом Latin Modern Math.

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
  <img src="https://lipen.github.io/mathwright/assets/readme/binomial-light.svg" alt="Отрендеренная формула: биномиальный коэффициент n choose k равен n факториал, делённое на k факториал умножить на n минус k факториал" width="100%">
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
  <img src="https://lipen.github.io/mathwright/assets/readme/integral-light.svg" alt="Отрендеренная формула: интеграл от 0 до бесконечности e в степени минус x квадрат dx равен корню из pi делённому на 2" width="100%">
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

На странице [Примеры](https://lipen.github.io/mathwright/ru/docs/examples/) собраны дополнительные отрендеренные образцы и запускаемые команды для всех входных форматов.

## Встраивание

Фасад `mathwright` реэкспортирует входные адаптеры, провайдер шрифтов, движок вёрстки, типы Scene и включённые рендереры.
Добавьте его командой `cargo add mathwright --features raster` или подключите фасад напрямую.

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
<td><code>mathwright</code>, <code>mathwright-core</code>, <code>mathwright-font</code>, <code>mathwright-scene</code></td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-rust/">Встроить в Rust</a></td>
</tr>
<tr>
<td>CLI и WASI</td>
<td>Бинарник <code>mathwright</code> из <code>mathwright-cli</code></td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/">Использовать CLI</a></td>
</tr>
<tr>
<td>Node.js</td>
<td><code>@mathwright/core</code>, <code>mathwright</code>, Node WASM</td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/examples/">Примеры</a></td>
</tr>
<tr>
<td>Браузерный WASM</td>
<td><code>@mathwright/wasm</code>, <a href="https://lipen.github.io/mathwright/ru/playground/">Playground</a></td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/render-on-the-web/">Рендеринг в вебе</a></td>
</tr>
<tr>
<td>JVM</td>
<td>Java 22+ FFM-хост в <code>java/</code> для Java и Kotlin</td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-in-jvm/">Встроить в JVM</a></td>
</tr>
<tr>
<td>C ABI и Swift</td>
<td><code>include/mathwright.h</code>, <code>libmathwright_ffi</code>, Swift package</td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-via-c-abi/">C ABI</a> · <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-apple/">Apple</a></td>
</tr>
<tr>
<td>Android и OpenHarmony</td>
<td>JNI AAR и <code>mathwright-ohos</code> N-API HAR</td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-android/">Android</a> · <a href="https://lipen.github.io/mathwright/ru/docs/how-to/embed-on-openharmony/">OpenHarmony</a></td>
</tr>
<tr>
<td>Desktop и агенты</td>
<td><code>mathwright-viewer</code>, <code>mathwright-agent</code>, <code>mathwright-mcp</code></td>
<td><a href="https://lipen.github.io/mathwright/ru/docs/how-to/use-desktop-viewer/">Просмотрщик</a> · <a href="https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/">Поверхность для агентов</a></td>
</tr>
</table>

## Расширения, а не TeX parity

TeX является одним из frontend-ов, а не определением движка.
Профиль TeX по умолчанию является curated battery Mathwright с выбранными командами `amsmath` и `mathtools`, а `TexExtensions::STRICT` оставляет только базовое подмножество.
Внутренний реестр расширений описывает символы, шаблоны и layout-цели один раз и связывает их с несколькими синтаксисами.

| Основной символ | TeX | UnicodeMath | Typst math |
|---|---|---|---|
| `≔` | `\coloneqq` | `≔` | `≔` |
| `≕` | `\eqqcolon` | `≕` | `≕` |
| `∷` | `\dblcolon` | `∷` | `∷` |

Mathwright может опускать редкие команды пакетов, менять дефолты или добавлять собственные layout- и semantic-примитивы, если это лучше служит современным сценариям.
Слоистая архитектура, встроенный WASM playground и план package adapters описаны в [Расширениях](https://lipen.github.io/mathwright/ru/docs/explanation/extensions/).

## Сравнение

| Проект | Основная роль | Сильные стороны | Ограничения |
|---|---|---|---|
| MathJax | Браузерная и Node.js DOM-ориентированная вёрстка математики | Широкое покрытие TeX, MathML и AsciiMath, вывод CHTML и SVG, экосистема speech и Explorer | Рендеринг и метрики опираются на браузер и DOM-адаптер, крупный JS-рантайм, детерминированная независимая от устройства геометрия не является контрактом движка |
| KaTeX | Синхронный JavaScript-рендерер TeX | Очень быстрый веб-рендеринг, небольшой API, вывод HTML/CSS и MathML | Раскладка зависит от CSS и шрифтов браузера, подмножество TeX, нет нативных хостов и конвейера Scene, PDF и PNG |
| Typst | Компилятор документов на Rust с математическим режимом | Современный синтаксис, интегрированный вывод PDF и SVG документов | Компилятор документов, а не библиотека с несколькими входами, Math IR и Scene |
| LaTeX / TeX | Полная вёрстка документов и экосистема макросов | Самое широкое покрытие пакетов и макросов, высокая типографская точность | Полный документный инструментарий, а не лёгкое встраиваемое ядро формул, Mathwright не является полным LaTeX |
| MathML Core | Веб-разметка семантической математики и браузерный рендеринг | Стандартная семантика, точки доступности, нативные браузерные стили | Раскладка и шрифты зависят от браузера, нет детерминированного кросс-платформенного API Scene, PDF и PNG |
| MathLive | Интерактивный веб-редактор формул | Визуальное редактирование, экранная клавиатура, ввод LaTeX и MathML | UI редактора, а не бэкенд вёрстки и рендеринга |

MathJax и KaTeX сильнее для богатых DOM-страниц в браузере, Typst и LaTeX для авторских документов, а MathLive для интерактивного ввода.
Mathwright нацелен на хосты, которым нужно детерминированное ядро формул в Rust, нативных, мобильных, C, Node.js, WASM, CLI или PDF-пайплайнах.
Подробные компромиссы см. в [сравнении Mathwright](https://lipen.github.io/mathwright/ru/docs/explanation/comparison/).

## Строгость и границы

- **Одна формула за раз:** Переносы строк, компоновка абзаца и нумерация документов остаются хосту и используют метрики `measure` или `layout`.
- **Шесть входных форматов:** TeX, Typst math, MathML Core, UnicodeMath, OMML и AST JSON разделяют лимиты, диагностику и исходные spans.
- **Практичные подмножества:** Профиль TeX включает рамки и фон, варианты отмены, разделители и выбранные команды математических пакетов.
- **Версионированные подмножества Typst и UnicodeMath:** Typst math имеет версию `typst-math-subset/3`, UnicodeMath имеет версию `unicodemath-subset/2` и общие символы отношений `≔`, `≕` и `∷`.
- **Структурированные ошибки:** Неподдерживаемые команды и конструкции возвращают стабильный код, байтовое смещение и детали диагностики вместо молча сломанной формулы.
- **Явные лимиты:** Размер входа, глубина рекурсии, число узлов, записи source map, размер сетки и размер вывода ограничены на каждом хосте.
- **Вне области намеренно:** Полные макросы TeX, загрузка `.sty`, TikZ, документные классы и произвольное исполнение кода не входят в движок.

Точные правила и коды ошибок смотрите в [форматах входа](https://lipen.github.io/mathwright/ru/docs/reference/input-formats/), [подмножестве TeX](https://lipen.github.io/mathwright/ru/docs/reference/tex-subset/), [подмножестве Typst math](https://lipen.github.io/mathwright/ru/docs/reference/typst-math-subset/) и [ошибках и лимитах](https://lipen.github.io/mathwright/ru/docs/reference/errors-and-limits/).

## Документация и проверки

Полная документация доступна на русском по адресу [lipen.github.io/mathwright/ru/docs/](https://lipen.github.io/mathwright/ru/docs/) и на английском по адресу [lipen.github.io/mathwright/docs/](https://lipen.github.io/mathwright/docs/).
Начните с [первой формулы](https://lipen.github.io/mathwright/ru/docs/tutorials/first-formula/), [руководства по CLI](https://lipen.github.io/mathwright/ru/docs/how-to/use-the-cli/) или [архитектуры](https://lipen.github.io/mathwright/ru/docs/explanation/architecture/).

```sh
just check-all
just docs-check
just docs-serve
```

Запустите `just ci`, чтобы запустить CI на `master` и следить за прогоном через GitHub CLI.

<details>
<summary><strong>Структура workspace</strong></summary>

| Область | Крейты |
|---|---|
| Ядро | `mathwright-ir`, `mathwright-input`, `mathwright-font`, `mathwright-model`, `mathwright-core`, `mathwright-scene`, `mathwright-render` |
| Бэкенды рендеринга | `mathwright-svg`, `mathwright-pdf`, `mathwright-raster` |
| Хосты и инструменты | `mathwright`, `mathwright-agent`, `mathwright-ffi`, `mathwright-wasm`, `mathwright-node`, `mathwright-ohos`, `mathwright-cli`, `mathwright-mcp`, `mathwright-viewer` |
| Шрифтовые инструменты | `mathwright-fontgen` |

</details>

## Статус и лицензия

Текущий релиз: `0.4.0`.
Список изменений есть в [CHANGELOG.md](CHANGELOG.md), детали дизайна в [заметках об архитектуре](https://lipen.github.io/mathwright/ru/docs/explanation/architecture/).
Двойная лицензия: [MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE).
Встроенные шрифты сохраняют собственные лицензии, см. [fonts/PROVENANCE.md](fonts/PROVENANCE.md).
