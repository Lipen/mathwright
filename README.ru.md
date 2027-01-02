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
  <a href="https://crates.io/crates/mathwright"><img src="https://img.shields.io/crates/v/mathwright.svg" alt="Версия на crates.io"></a>
  <a href="https://www.npmjs.com/package/@mathwright/core"><img src="https://img.shields.io/npm/v/%40mathwright%2Fcore.svg" alt="Версия @mathwright/core на npm"></a>
  <a href="https://www.npmjs.com/package/@mathwright/wasm"><img src="https://img.shields.io/npm/v/%40mathwright%2Fwasm.svg" alt="Версия @mathwright/wasm на npm"></a>
</p>

<p>
  <a href="https://lipen.github.io/mathwright/ru/docs/">Документация</a> ·
  <a href="https://lipen.github.io/mathwright/ru/playground/">Playground</a> ·
  <a href="https://lipen.github.io/mathwright/ru/demos/">Живые демо</a><br>
  <a href="https://lipen.github.io/mathwright/ru/docs/examples/">Примеры кода</a> ·
  <a href="https://lipen.github.io/mathwright/ru/docs/reference/agent-surface/">API агентов</a> ·
  <a href="https://github.com/Lipen/mathwright/blob/master/CHANGELOG.md">Changelog</a>
</p>

</div>

**Mathwright** превращает математическую разметку в детерминированную вёрстку и вывод.
Он разбирает TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML и AST JSON в один канонический Math IR, верстает формулы по таблицам OpenType `MATH` и рендерит или экспортирует их из одной Scene.
Движку не нужны браузер, LaTeX или системные шрифты.
Нейтральный план `speech/1` рассчитан на скринридеры и голосовых ассистентов.

## Быстрый старт

Нужен Rust 1.88 или новее.
В CLI встроен Latin Modern Math.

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

## Почему Mathwright

- **Один конвейер:** все входные форматы сводятся к Math IR, вёрстка по OpenType `MATH` даёт одну Scene в `em`, а SVG, PDF, PNG, Canvas, MathML и `speech/1` работают с ней.
- **Детерминизм и строгость:** одни и те же вход, шрифт и опции дают побайтово идентичный вывод на всех хостах, а математические глифы не подменяются системными шрифтами.
- **Документы:** потоковая отрисовка и SSR в `<mathwright-formula>`, выделяемый TeX в элементе, опциональный текстовый режим PDF, диапазоны исходника, перенос display-строк, ограниченные преамбулы, inline-фрагменты, профили лимитов и структурированная диагностика.

## Платформы и интеграции

| Поверхность | Пакеты и артефакты |
|---|---|
| Rust | фасад `mathwright` и crates рабочей области |
| CLI | `mathwright-cli` со встроенным Latin Modern Math |
| Desktop | нативное приложение `mathwright-viewer` |
| C | библиотека C ABI, `mathwright.h`, пакеты CMake и pkg-config в [GitHub Releases](https://github.com/Lipen/mathwright/releases) |
| C++ | header-only обёртка `mathwright.hpp` для C++17 в архивах C ABI |
| JVM | библиотека для Java 22+ и Kotlin |
| Apple | Swift-пакет для macOS 12+ и iOS 15+ |
| Android | AAR с Java/Kotlin и Compose `MathBlock`, `MathText`, `MathEditor` |
| OpenHarmony | HAR `mathwright-ohos` с N-API биндингами для ArkTS |
| Веб | `@mathwright/wasm` с полным входом, `/slim`, `<mathwright-formula>` и Node SSR |
| Node.js | нативный аддон `@mathwright/core` и бридж-пакет `mathwright` |
| Агенты | stdio-сервер `mathwright-mcp` и JSON-конверты CLI `--json` |

Все артефакты и платформы перечислены в [выборе пакета](https://lipen.github.io/mathwright/ru/docs/reference/packages/).

## Playground

<div align="center">
<a href="https://lipen.github.io/mathwright/ru/playground/">
  <img src="website/assets/readme/playground.png" alt="Playground Mathwright с исходником, превью, SVG, PNG, PDF, MathML, IR и Scene." width="760">
</a>
</div>

[Откройте Playground](https://lipen.github.io/mathwright/ru/playground/), чтобы запустить WASM-движок без установки.
[Живые демо](https://lipen.github.io/mathwright/ru/demos/) показывают SSR-гидратацию, потоковую отрисовку, выделение, синхронизацию с исходником, сравнение с MathML, обмен форматами, перенос display-строк и inline-фрагменты.

## Встраивание

```toml
[dependencies]
mathwright = { version = "0.13", features = ["svg", "pdf", "raster"] }
```

Фасад не содержит встроенного математического шрифта.
В репозитории есть `fonts/latinmodern-math.otf`.

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions, RenderOptions, SvgBackend, SvgOptions, render_scene};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new();
    let font = Arc::from(std::fs::read("fonts/latinmodern-math.otf")?);
    let id = engine.register_math_font("latin-modern", font)?;
    engine.set_default_math_font(id)?;
    let output = engine.layout(r"\int_0^1 x^2\,dx", LayoutOptions { display: true })?;
    let opts = RenderOptions { px_per_em: 24.0, ..Default::default() };
    let svg = render_scene(
        &output.scene,
        engine.fonts(),
        SvgBackend::new(SvgOptions::default()),
        &opts,
    )?;
    std::fs::write("formula.svg", svg)?;
    Ok(())
}
```

Возможности `svg` и `pdf` включены по умолчанию, `raster` добавляет PNG и RGBA, а `speech` добавляет план `speech/1`.
В браузере:

```html
<script type="module">
  import "@mathwright/wasm/element";
</script>

<mathwright-formula display selectable source="\int_0^1 x^2\,dx"></mathwright-formula>
```

См. [пакеты](https://lipen.github.io/mathwright/ru/docs/reference/packages/), [веб-компонент](https://lipen.github.io/mathwright/ru/docs/how-to/use-web-component/) и [Markdown и MDX](https://lipen.github.io/mathwright/ru/docs/how-to/markdown-and-mdx/).

## Агенты

Каждая команда CLI с `--json` возвращает конверт `agent-response/1`, а `mathwright-mcp` отдаёт те же операции по stdio.
`capabilities/1` сообщает схемы, лимиты и профили текущего хоста.
Модели могут начать с [`llms.txt`](https://lipen.github.io/mathwright/llms.txt).

MIT OR Apache-2.0 · [Лицензии шрифтов](https://github.com/Lipen/mathwright/blob/master/fonts/PROVENANCE.md) · [Участие в разработке](https://github.com/Lipen/mathwright/blob/master/CONTRIBUTING.md)
