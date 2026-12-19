# Mathwright

Кроссплатформенный движок рендеринга математических формул (подмножество TeX) на Rust.

Mathwright разбирает TeX-математику в неизменяемое IR выражений, раскладывает её по таблице
`MATH` зарегистрированного OpenType-шрифта и выдаёт независимый от устройства **Scene v1** —
список отображаемых примитивов в единицах `em`, который референсные backend'ы превращают в
SVG, RGBA-пиксели или команды канвы.

## Зачем

- **Детерминизм**: один и тот же TeX-вход даёт побитово одинаковую Scene на всех платформах и
  архитектурах. Layout работает в `em` и не зависит от пикселей, DPI и системных шрифтов.
- **Настоящие математические шрифты**: метрики глифов, size variants, сборки (assemblies),
  italic corrections и константы читаются в рантайме из таблицы `MATH`. Захардкоженных метрик
  нет, системный fallback для математических глифов запрещён.
- **Встраиваемость**: Rust API, C ABI (непрозрачные хэндлы), N-API-модуль для OpenHarmony и
  WASM-пакет поверх одного ядра.
- **Экономичность**: типовая формула — это несколько glyph id и линеек в `em`; Scene можно
  кэшировать независимо от масштаба и цвета.

## Структура workspace

```
crates/
  mathwright-core      парсер, Expr IR, layout, Engine, лимиты
  mathwright-font      FontSet + MathFontProvider (read-fonts, skrifa, harfrust)
  mathwright-scene     схема Scene v1, сериализация postcard/JSON
  mathwright-render    трейт RenderBackend + драйвер render_scene
  mathwright-svg       самодостаточный SVG backend
  mathwright-raster    растровый backend на tiny-skia (PNG опционально)
  mathwright-ffi       C ABI + сгенерированный include/mathwright.h
  mathwright-ohos      N-API адаптер для OpenHarmony
  mathwright-wasm      WASM адаптер (wasm-bindgen)
  mathwright-cli       CLI: render, golden, verify-font, corpus
  mathwright-fontgen   генератор статических таблиц и оракул для тестов
fonts/                 поставляемые шрифты с PROVENANCE и лицензиями
tests/corpus/          корпус golden-тестов и ошибочных примеров
include/               сгенерированный C-заголовок
```

## Быстрый старт

```sh
cargo build
cargo run -p mathwright-cli -- render '\frac{a+b}{c}' --svg out.svg --font fonts/latinmodern-math.otf
```

Из Rust:

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions};

let mut engine = Engine::new();
let data: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf").unwrap());
let font = engine.register_math_font("lm-math", data).unwrap();
engine.set_default_math_font(font).unwrap();
let out = engine.layout(r"\frac{a+b}{c}", LayoutOptions::default()).unwrap();
```

## Статус

Проект в активной разработке. Что уже сделано — в `CHANGELOG.md`, правила архитектуры и
процесс работы — в `AGENTS.md`.

## Лицензия

Двойное лицензирование: MIT OR Apache-2.0. Поставляемые шрифты распространяются по своим
лицензиям (см. `fonts/PROVENANCE.md`).
