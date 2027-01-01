---
title: "Как встроить Mathwright в приложение на Rust?"
description: "Создайте один Engine на процесс или на воркер сервиса."
---

## Добавьте зависимость

Добавьте фасадный крейт в `Cargo.toml`.
Возможности `svg` и `pdf` включены по умолчанию, а `raster` добавляет вывод PNG/RGBA.

```toml
[dependencies]
mathwright = { version = "0.13", features = ["svg", "pdf", "raster"] }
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

`Engine::layout` возвращает `LayoutOutput { scene, model, diagnostics, ... }` с предупреждениями в результате.
Регистрация шрифта обновляет отпечаток кэша и удаляет устаревшие записи.
Повреждённый файл возвращает `MathwrightError::Font` и не меняет состояние движка.
`Engine::fonts_report()` возвращает отчёт `fonts/1` с ролями, fingerprints, метриками, покрытием и позициями fallback.

## Добавьте текстовые шрифты для `\text{}`

Зарегистрируйте текстовый шрифт, если нужен охват прозы внутри `\text{}`, например кириллица, греческий или CJK.
Текстовые шрифты имеют роль `text` и не требуют таблицы `MATH`.

```rust
let text_bytes: Arc<[u8]> = Arc::from(std::fs::read("fonts/lmroman10-regular.otf").unwrap());
let text_font = engine.register_text_font("lmroman", text_bytes)?;
engine.set_default_text_font(text_font)?;
```

Добавьте упорядоченные fallback-шрифты для других письменностей.

```rust
engine.add_text_font_fallback(cyrillic_font)?;
engine.set_text_font_fallbacks(&[greek_font, symbol_font])?;
```

Fallback работает по кластерам HarfRust вдоль упорядоченной цепочки.
Кластер, не покрытый ни одним текстовым шрифтом, использует `.notdef` и выдаёт предупреждение `text_missing_glyph` с кластером и списком проверенных идентификаторов шрифтов.
Математические глифы никогда не используют эту цепочку и по-прежнему возвращают фатальный `MissingGlyph`.
Когда текстовый шрифт не выбран, `\text{}` откатывается к math-шрифту по умолчанию.

## Сверстайте формулы

```rust
let output = engine.layout(r"\lim_{x \to 0} \frac{\sin x}{x} = 1", LayoutOptions { display: true })?;
for warning in &output.warnings {
    eprintln!("warning: {}", warning.message);
}
```

Для формата, преамбулы и лимитов на запрос используйте `RequestOptions`, а операции с вёрсткой принимают `LayoutRequestOptions`, который добавляет `WrapOptions` с шириной и `WrapAlign`.

```rust
use mathwright::{InputFormat, LayoutRequestOptions, WrapAlign, WrapOptions};

let request = LayoutRequestOptions::new()
    .with_format(InputFormat::Tex)
    .with_display(true)
    .with_preamble("\\newcommand{\\R}{\\mathbb{R}}")
    .with_wrap(WrapOptions::from_em(16.0).unwrap().with_align(WrapAlign::Left));
let output = engine.layout_request(r"\R".as_bytes(), &request)?;
```

`RequestOptions` покрывает parse, validate, export и speech, а `LayoutRequestOptions` добавляет `WrapOptions` для layout, inspect, measure и частичной вёрстки. Ключ кэша включает байты входа, формат, флаг display, ширину и выравнивание переноса, fingerprint преамбулы, эффективные лимиты, версию вёрстки и fingerprint шрифтов.
Масштаб и цвет применяются во время рендеринга и не входят в ключ вёрстки.
Request-scoped преамбулы не меняют состояние движка и не очищают общий кэш.

## Вёрстка незавершённого ввода

Частичная вёрстка включается явно через `Engine::layout_partial` и `Engine::layout_partial_request`.
Поддерживаются только явные `InputFormat::Tex` и `InputFormat::TypstMath`.

```rust
use mathwright::{InputFormat, LayoutOptions};

let partial = engine.layout_partial(b"\\frac{a}{", InputFormat::Tex, LayoutOptions::default())?;
if !partial.complete {
    for part in &partial.incomplete {
        eprintln!("{}: {}", part.code, part.message);
    }
}
```

Строгая вёрстка запускается первой, поэтому полный ввод использует строгий результат и путь кэша.
Неполный ввод возвращает `PartialLayoutOutput` с `output`, `complete` и `incomplete` маркерами.
Каждый `IncompletePart` несёт стабильный код, сообщение и необязательный byte span.
Восстановление затрагивает только незавершённые конструкции в конце ввода, настоящие ошибки и лимиты остаются ошибками.

## Speech-план и English fallback

Опциональная feature `speech` включает `mathwright-speech` через фасад.
`to_speech_document` превращает любой валидный `MathIrDocument` в нейтральное дерево `speech/1`.
`to_english_text` печатает базовую английскую строку для отладки и простых хостов.

```toml
[dependencies]
mathwright = { version = "0.13", features = ["speech"] }
```

```rust
use mathwright::{Limits, parse_tex_ir, to_english_text, to_speech_document};

let ir = parse_tex_ir(r"\lim_{x \to 0} \frac{\sin x}{x}", &Limits::default(), true)?;
let speech = to_speech_document(&ir);
let text = to_english_text(&speech);
assert!(text.contains("the limit as x approaches 0"));
```

`SpeechDocument::to_json` выдаёт `speech/1` и валидирует дерево перед сериализацией.
English-рендерер остаётся базовым reference-слоем и не заменяет SRE или MathCAT.
Хостам с локализованной речью или тонкой настройкой screen reader стоит использовать `speech/1` напрямую либо адаптировать MathML во внешнем движке.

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

`SvgOptions::default()` использует `currentColor`, а resolved-режим цвета запекает явные цвета.
Растровый бэкенд вызывается так же и требует resolved-цветов.

```rust
use mathwright::{ColorMode, RasterBackend, RasterOptions, encode_png, render_scene};

let image = render_scene(
    &output.scene,
    engine.fonts(),
    RasterBackend::new(RasterOptions::default()),
    &RenderOptions { color_mode: ColorMode::Resolved, ..opts },
)?;
let png = encode_png(&image)?;
```

Для векторного PDF включите возможность `pdf` и используйте `render_pdf`, который также требует resolved-цветов.

```rust
use mathwright::{PdfOptions, render_pdf};

let pdf = render_pdf(&output.scene, engine.fonts(), &PdfOptions {
    pt_per_em: 24.0,
    ..PdfOptions::default()
})?;
```

## Работайте с результатом без привязки к бэкенду

[Scene](../../reference/scene-format/) представляет собой внутренний список глифов, линеек и путей в `em` внутренней версии `1`.
Scene служит внутренним стыком движка и не даёт гарантий публичной совместимости payload-ов.
В коде приложения используйте `Engine::inspect`, `Engine::measure`, `measurements/1` и стандартные выводы SVG, PDF, PNG, MathML или `draw-commands/1`.
Авторы бэкендов по-прежнему могут работать с крейтом `mathwright-scene` напрямую через `serialize` и `SceneFormat`.
Используйте `mathwright_render::scene_to_commands_with_options` для `draw-commands/1` с пиксельными единицами или `em`, resolved или theme paint и необязательным culling.

## Свяжите элементы Scene с исходником

`LayoutOutput.model` содержит `scene_bindings` и `scene_group_bindings`.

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

`SourceIndex` считает строки с 1 и колонки по Unicode scalar values, а wire-spans остаются UTF-8 байтами.
Хосты с UTF-16 spans преобразуют их на своей границе.

## Настройте лимиты и кэши

```rust
use mathwright::{Limits, LimitsProfile};

engine.set_limits_profile(LimitsProfile::Untrusted);
engine.set_limits(Limits {
    max_input_bytes: 16_384,
    max_cache_entries: 512,
    ..Limits::for_profile(LimitsProfile::Untrusted)
});
```

`set_limits`, `set_limits_profile` и `clear_cache` очищают кэш вёрстки.
Каждое поле `Limits` является буквальным значением, включая ноль.
Именованные профили `default` и `untrusted` соответствуют тем же профилям, что видны в capabilities, CLI и MCP.
Регистрация шрифта, изменение цепочки fallback и смена шрифта по умолчанию меняют отпечаток и автоматически сбрасывают записи кэша.

## Обрабатывайте ошибки

Сопоставляйте вариант `MathwrightError`, чтобы отделить ошибки вызывающего кода от проблем окружения.
- `InvalidArgument` хранит сообщение.
- `Parse` хранит `message`, байтовый `offset`, `line` и `col`.
- `Unsupported` хранит имя команды и байтовое смещение.
- `MissingGlyph` хранит идентификатор шрифта, `GlyphRef` и контекст вёрстки.
- `ResourceLimit` хранит `LimitKind`, настроенный лимит и фактическое значение.
- `Frontend` хранит конкретный код, сообщение, байтовый span, путь, формат и необязательные строку и колонку.
- `Font`, `Ir`, `Scene`, `Render` и `Internal` содержат сообщение.

Преобразуйте ошибки через `error.info(Some(format))` для структурированного контракта `ErrorInfo` или `error.to_diagnostic(Some(format))` для `diagnostic/1`.
Форматируйте ошибки через `error.message()`, чтобы получить стабильные английские префиксы.
