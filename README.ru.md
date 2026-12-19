# Mathwright

Кроссплатформенный движок рендеринга математических формул (подмножество TeX) на Rust.

Mathwright разбирает TeX-математику в неизменяемое IR выражений и раскладывает её по таблице `MATH` зарегистрированного OpenType-шрифта.
Результат layout это независимая от устройства **Scene v1** в единицах `em`.
Референсные backend'ы превращают Scene в SVG, RGBA-пиксели или команды канвы.

## Зачем

- **Детерминизм**: один и тот же TeX-вход даёт побитово одинаковую Scene на всех платформах и архитектурах.
- **Настоящие математические шрифты**: метрики глифов, size variants, сборки, italic corrections и константы читаются из таблицы `MATH` в рантайме.
- **Встраиваемость**: Rust API, C ABI, N-API-модуль для OpenHarmony и WASM-пакет поверх одного ядра.
- **Экономичность**: типовая формула это несколько glyph id и линеек в `em`.
- **Независимость от масштаба**: Scene кэшируется отдельно от масштаба и цвета.

## Структура workspace

```
crates/
  mathwright-core      парсер, Expr IR, layout, Engine, лимиты
  mathwright-font      FontSet и MathFontProvider на read-fonts, skrifa, harfrust
  mathwright-scene     схема Scene v1, сериализация postcard и JSON
  mathwright-render    трейт RenderBackend и драйвер render_scene
  mathwright-svg       самодостаточный SVG backend
  mathwright-raster    растровый backend на tiny-skia с опциональным PNG
  mathwright-pdf       векторный PDF backend
  mathwright-viewer    desktop-просмотрщик и экспортёр на eframe
  mathwright-ffi       C ABI и сгенерированный include/mathwright.h
  mathwright-ohos      N-API адаптер для OpenHarmony
  mathwright-wasm      WASM адаптер на wasm-bindgen
  mathwright-cli       CLI: render, golden, verify-font, corpus
  mathwright-fontgen   генератор статических таблиц и оракул для тестов
fonts/                 поставляемые шрифты с PROVENANCE и лицензиями
tests/corpus/          корпус golden-тестов и ошибочных примеров
include/               сгенерированный C-заголовок
docs/                  документация по Diátaxis
```

## Быстрый старт

```sh
cargo build
cargo run -p mathwright-cli -- render '\frac{a+b}{c}' --svg out.svg
cargo run -p mathwright-cli -- render '\frac{a+b}{c}' --display --pdf out.pdf
cargo run -p mathwright-cli -- golden
cargo run -p mathwright-cli -- corpus --parallel
cargo run -p mathwright-cli -- verify-font fonts/latinmodern-math.otf
cargo run -p mathwright-cli -- report --out mathwright-report.html
```

Без флага `--font` CLI использует встроенный шрифт Latin Modern Math.
Формулы корпуса лежат в `tests/corpus`, ожидаемые ошибки в `tests/corpus/errors`.
Golden-снимки лежат в `tests/corpus/snapshots` и обновляются командой `mathwright golden --update`.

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

## WebAssembly пакет

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

Пакет экспортирует класс `MathWrightEngine` с методами `registerFont`, `layout`, `sceneToCommands`, `renderSvg` и `renderRgba`.
Размер ограничен CI-гейтом 2.5 MiB raw и 800 KiB gzip.
Инструкция по браузерному демо лежит в `web-demo/README.md`.

## Desktop-просмотрщик

```sh
cargo run -p mathwright-viewer
```

Просмотрщик показывает формулу через растровый backend и экспортирует SVG, PNG и векторный PDF.
Инструкции лежат в `docs/how-to/use-desktop-viewer.md`.

## OpenHarmony

`mathwright-ohos` это N-API модуль, который экспортирует класс `MathWrightEngine` для ArkTS.
Сборка обеих архитектур и упаковка HAR выполняются скриптом демо.

```sh
cargo install cargo-ohos --locked
export OHOS_SDK_NATIVE="$HOME/OpenHarmony/sdk/20/native"
bash ohos-demo/tools/build-ohos.sh
```

Результат лежит в `dist/mathwright-ohos.har` с библиотеками для `arm64-v8a` и `x86_64`.
Инструкции по шрифтам из rawfile, PixelMap, базовой линии ImageSpan и кодам ошибок лежат в `ohos-demo/README.md`.

## Документация

Откройте [визуальный лендинг](docs/index.md) с примерами и возможностями.
Запустите `just docs-serve`, чтобы собрать и открыть полный сайт документации на Zensical.
Запустите `just docs-check`, чтобы собрать сайт в strict-режиме и проверить все внутренние ссылки.
Запустите `just ci`, чтобы запустить CI на `master` и дождаться результата через GitHub CLI.
Учебники, how-to руководства, справочник и объяснения лежат в `docs/` и следуют Diátaxis.
Начните с `docs/tutorials/first-formula.md`, [руководства по CLI](docs/how-to/use-the-cli.md) и [проверки рендеринга](docs/how-to/verify-rendering.md).
MathML для доступности доступен через `mathwright render 'E = mc^2' --mathml out.mml` или `to_math_ml`.
Проверка подмножеств шрифтов доступна через `mathwright verify-font subset.otf --corpus tests/corpus`.
Экспорт PDF, web-playground, desktop-просмотрщик и HTML-отчёт по корпусу описаны в `docs/`.

## Статус

Проект в активной разработке.
Что уже сделано, см. в `CHANGELOG.md`.
Правила архитектуры и процесс работы, см. в `AGENTS.md`.

## Лицензия

Двойное лицензирование: MIT OR Apache-2.0.
Поставляемые шрифты распространяются по своим лицензиям, см. `fonts/PROVENANCE.md`.
