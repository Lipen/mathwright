---
title: "Как встроить Mathwright в приложение на Rust?"
description: "Создайте один Engine на процесс или на воркер сервиса."
---

## Добавьте зависимость

Добавьте фасадный крейт в `Cargo.toml`.
Возможности `svg` и `pdf` включены по умолчанию, а `raster` добавляет вывод PNG/RGBA.

```toml
[dependencies]
mathwright = { version = "0.5", features = ["svg", "pdf", "raster"] }
```

Используйте шрифт OpenType MATH, например `fonts/latinmodern-math.otf` из этого репозитория или из бандла приложения.

## Зарегистрируйте шрифты один раз

Создайте один `Engine` на процесс или на воркер сервиса.
Байты шрифта хранятся в `Arc<[u8]>` и разбираются один раз при регистрации.

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions};

let mut engine = Engine::new();
let bytes: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf").unwrap());
let font = engine.register_math_font("lm-math", bytes)?;
engine.set_default_math_font(font)?;
```

`Engine::layout` возвращает `LayoutOutput { scene, warnings }`.
Регистрация шрифта обновляет отпечаток кеша и удаляет устаревшие записи.
Повреждённый файл возвращает `MathwrightError::Font` и не меняет состояние движка.

## Добавьте текстовый шрифт для `\text{}`

По умолчанию для `\text{}` используется сам математический шрифт.
Зарегистрируйте текстовый шрифт, если нужен полный охват прозы, например кириллица или CJK.

```rust
let text_bytes: Arc<[u8]> = Arc::from(std::fs::read("fonts/NotoSans-Regular.ttf").unwrap());
let text_font = engine.register_text_font("noto-sans", text_bytes)?;
engine.set_default_text_font(text_font)?;
```

Отсутствующие глифы в `\text{}` превращаются в `.notdef` с предупреждением.
Для математических глифов системная подмена шрифта не используется.

## Сверстайте формулы

```rust
let output = engine.layout(r"\lim_{x \to 0} \frac{\sin x}{x} = 1", LayoutOptions { display: true })?;
for warning in &output.warnings {
    eprintln!("warning: {}", warning.message);
}
```

Ключ кеша состоит из текста TeX, флага display, отпечатка шрифта и версии вёрстки.
Масштаб и цвет в ключ не входят, потому что координаты Scene заданы в `em`.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/limit-v2.svg" alt="Отрисованная формула: предел при x, стремящемся к 0, отношения sin x к x равен 1" loading="lazy" />
</figure>

## Отрисуйте через бэкенд

```rust
use mathwright::{RenderOptions, SvgBackend, SvgOptions, render_scene};

let opts = RenderOptions {
    px_per_em: 24.0,
    ..RenderOptions::default()
};
let svg = render_scene(&output.scene, engine.fonts(), SvgBackend::new(SvgOptions::default()), &opts)?;
```

Растровый бэкенд вызывается так же.

```rust
use mathwright::{RasterBackend, RasterOptions, encode_png, render_scene};

let image = render_scene(&output.scene, engine.fonts(), RasterBackend::new(RasterOptions::default()), &opts)?;
let png = encode_png(&image)?;
```

Для векторного PDF включите возможность `pdf` и используйте `render_pdf`.

```rust
use mathwright::{PdfOptions, render_pdf};

let pdf = render_pdf(&output.scene, engine.fonts(), &PdfOptions {
    pt_per_em: 24.0,
    ..PdfOptions::default()
})?;
```

## Работайте с результатом без привязки к бэкенду

[Scene](../../reference/scene-format/) представляет собой простой список глифов, линеек и путей в `em`.
Scene служит внутренним стыком движка и не даёт гарантий публичной совместимости.
В коде приложения используйте `Engine::inspect`, `Engine::measure` и стандартные выводы SVG, PDF, PNG или MathML.
Авторы бэкендов по-прежнему могут работать с крейтом `mathwright-scene` напрямую через `serialize` и `SceneFormat`.
При создании собственного Canvas-бэкенда используйте `mathwright_render::scene_to_commands` для строк путей в пиксельных координатах.

## Свяжите элементы Scene с исходником

`LayoutOutput.model` содержит `scene_bindings` и `scene_group_bindings`, поэтому редактор может связать выбранный элемент Scene с `ModelBlock` и его исходным span.
Сама Scene не меняется и по-прежнему хранит идентификаторы глифов, линейки и пути.

```rust
use mathwright::SourceIndex;

let index = SourceIndex::new(tex);
for binding in &output.model.scene_bindings {
    let block = output.model.blocks.iter().find(|block| block.id == binding.block_id)?.clone();
    if let Some(span) = block.source_span {
        let start = index.location(span.start)?;
        println!("items {:?} -> node {:?} в {}:{}", binding.item_range, block.ir_node, start.line, start.column);
    }
}
```

`SourceIndex` считает строки с 1 и колонки по Unicode scalar values; хосты с UTF-16 смещениями должны преобразовать их до вызова `location`.

## Настройте лимиты и кеши

```rust
use mathwright::Limits;

engine.set_limits(Limits {
    max_input_bytes: 16_384,
    max_cache_entries: 512,
    ..Limits::default()
});
```

`set_limits` очищает кеш вёрстки, как и `clear_cache`.
Помимо `max_cache_entries` движок соблюдает фиксированный внутренний лимит памяти в байтах.
Регистрация шрифта и смена шрифта по умолчанию меняют отпечаток и автоматически сбрасывают записи кеша.

## Обрабатывайте ошибки

Сопоставляйте вариант `MathwrightError`, чтобы отделить ошибки вызывающего кода от проблем окружения.
- `Parse` хранит `message`, `offset`, `line` и `col`.
- `Unsupported` хранит имя команды и байтовое смещение.
- `MissingGlyph` хранит идентификатор шрифта, `GlyphRef` и контекст вёрстки.
- `ResourceLimit` хранит `LimitKind` и настроенное значение лимита.
- `Font`, `Scene`, `Render` и `Internal` содержат сообщение.

Форматируйте ошибки через `error.message()`, чтобы получить стабильные английские префиксы.
