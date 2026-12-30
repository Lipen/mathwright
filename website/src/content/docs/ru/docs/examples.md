---
title: "Примеры"
description: "Готовые примеры для входных форматов, рендеринга, инспекции, метрик, отладки и хостовых адаптеров."
---

У Mathwright одно ядро и много поверхностей.
На этой странице одни и те же операции показаны для CLI, Rust, C ABI, C++, WASM, Node.js и OpenHarmony, причём различия между ними не скрываются.
Для аккуратных живых примеров на `<mathwright-formula>` откройте [Живые демо](/mathwright/ru/demos/).
Для интерактивных проверок откройте [Playground](/mathwright/ru/playground/).
Для inline и display формул внутри абзацев хоста смотрите [Собирать формулы в абзацы](../how-to/compose-formulas-in-paragraphs/).

## Выберите поверхность

| Поверхность | Артефакт | Для чего подходит | Руководство |
|---|---|---|---|
| CLI | бинарник `mathwright` | Скрипты, CI, отладка и пакетные задачи | [Использовать CLI](../how-to/use-the-cli/) |
| Rust | фасад `mathwright` | Нативные приложения и сервисы | [Встроить в Rust](../how-to/embed-in-rust/) |
| C ABI | `mathwright-ffi` и `mathwright.h` | Хосты на C, JNI и FFI | [Встроить через C ABI](../how-to/embed-via-c-abi/) |
| C++ | `cpp/include/mathwright.hpp` | C++17-хосты поверх C ABI | [Встроить в C++](../how-to/embed-in-cpp/) |
| Apple Swift | пакет `Mathwright` в `apple/` | Приложения macOS и iOS | [Встроить на Apple](../how-to/embed-on-apple/) |
| Browser WASM | npm-пакет `@mathwright/wasm` | Веб-страницы и сборщики | [Рендеринг в браузере](../how-to/render-on-the-web/) |
| Node.js WASM | цель `nodejs` у `mathwright-wasm` | Серверный JavaScript без нативных бинарников | [Проверка Node](https://github.com/Lipen/mathwright/tree/master/crates/mathwright-wasm) |
| Node.js N-API | npm-пакеты `@mathwright/core` и `mathwright` | Нативный Node.js, Electron и worker threads | [Node.js N-API API](../reference/surfaces/#nodejs-n-api-api) |
| OpenHarmony | `mathwright-ohos` и HAR | Приложения на ArkTS и рендеринг в PixelMap | [Встроить в OpenHarmony](../how-to/embed-on-openharmony/) |
| Desktop | `mathwright-viewer` | Локальный предпросмотр и эксперименты с экспортом | [Десктопный просмотрщик](../how-to/use-desktop-viewer/) |

Установите npm-пакеты командой `npm install mathwright`, `npm install @mathwright/core` или `npm install @mathwright/wasm`.
Процесс публикации в npm, trusted publishing и порядок релиза описаны в разделе [Публикация npm-пакетов](../contributing/publish-npm/).

## Возможности математики и явные ограничения

Поддерживаются TeX (`tex/1`), Typst math (`typst-math/1`), UnicodeMath (`unicodemath/1`), AsciiMath (`asciimath/1`), presentation MathML Core (`mathml/1`), OMML (`omml/1`) и AST JSON (`ast-json/1`).
Неизвестные поля и неподдерживаемые конструкции TeX, Typst, AsciiMath или OMML считаются жёсткими ошибками с байтовыми смещениями и стабильными кодами.
Потери в подсказках MathML, ASCII-алиасах UnicodeMath, разбиении слов AsciiMath и визуальных свойствах OMML сообщаются как предупреждающие записи `Diagnostic` с `details.loss` и необязательным `path` верхнего уровня.
OMML принимает один отдельный XML-фрагмент `oMath` или `oMathPara` из пространства имён OOXML Math и явно сообщает о неподдерживаемых конструкциях Office.

| Вопрос | Ответ |
|---|---|
| Какие конструкции TeX поддерживаются? | [Поддерживаемый TeX](../reference/tex-subset/) |
| Какие конструкции TeX не поддерживаются? | [Явно неподдерживаемые конструкции](../reference/tex-subset/#explicitly-unsupported) |
| Какие конструкции Typst math поддерживаются? | [Поддерживаемое подмножество Typst math](../reference/typst-math-subset/) |
| Какие входные форматы существуют? | [Справочник по входным форматам](../reference/input-formats/) |
| Какие классы потерь существуют? | [Матрица потерь](../reference/input-formats/#матрица-потерь) |
| Какие ограничения действуют? | [Ошибки и лимиты](../reference/errors-and-limits/) |
| Какие коды ошибок стабильны? | [Контракт ошибок](../reference/errors-and-limits/) |

## Команды расширений TeX

Фронтенд TeX поддерживает рамки и цветной фон, варианты зачёркивания, средние разделители, жирный курсив, продолженные и обобщённые дроби и псевдонимы угловых скобок.
Примеры ниже отрисовывают эти команды через CLI.

```sh
cargo run -p mathwright-cli -- render \
  '\fbox{x+1} \quad \colorbox{#fff3bf}{\boldsymbol{x^2+y^2}}' \
  --display --svg out.svg
cargo run -p mathwright-cli -- render \
  '\left\lang \frac{a}{b} \middle| \cfrac[l]{c}{d} \right\rang' \
  --display --svg out.svg
cargo run -p mathwright-cli -- render \
  '\genfrac{(}{)}{0pt}{}{n}{k} + \bcancel{x} + \xcancel{y}' \
  --display --svg out.svg
```

Используйте `\cfrac[l|c|r]` для выравнивания продолженной дроби и `\genfrac{left}{right}{thickness}{style}{num}{den}` для управления разделителями, толщиной линии и стилем display.
Разделитель `\middle` работает только внутри `\left...\right` и в других местах возвращает ошибку `parse` с байтовым диапазоном.
Некорректные аргументы `\genfrac` возвращают `invalid_argument` или `unsupported` в зависимости от причины.

## Одна формула во всех операциях

В примерах ниже используется `\frac{a+b}{c}` и встроенный шрифт Latin Modern Math.
Каждая операция детерминирована для одних и тех же входных данных, шрифта и ограничений.

### CLI

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c}' \
  --display --svg out.svg --png out.png --pdf out.pdf \
  --mathml out.mml
cargo run -p mathwright-cli -- render '\frac{a+b}{c}' --display --json
cargo run -p mathwright-cli -- parse '\frac{a+b}{c}' --json
cargo run -p mathwright-cli -- validate '\frac{a+b}{c}' --json
cargo run -p mathwright-cli -- inspect '\frac{a+b}{c}' \
  --json --section model,diagnostics --depth 2 --limit 20
cargo run -p mathwright-cli -- measure '\frac{a+b}{c}' --json --size 24
cargo run -p mathwright-cli -- hash '\frac{a+b}{c}' --display --artifact svg --json
cargo run -p mathwright-cli -- verify --corpus --json
cargo run -p mathwright-cli -- render '{a+b}/c' --format unicodemath --json
cargo run -p mathwright-cli -- render 'root(3, x^3 + y^3)' --format typst-math --json
cargo run -p mathwright-cli -- render 'sum_(i=1)^n i^2' --format asciimath --display --svg asciimath.svg
cargo run -p mathwright-cli -- render \
  '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x+1</m:t></m:r></m:oMath>' \
  --format omml --json
cargo run -p mathwright-cli -- render \
  'overbracket(a+b) + cancel(x, cross: #true, stroke: #dc2626) + attach(y, t: 1, b: 2)' \
  --format typst-math --display --svg typst.svg
cargo run -p mathwright-cli -- capabilities --json
cargo run -p mathwright-cli -- golden --hash
```

`render --json`, `parse`, `validate`, `inspect`, `measure`, `hash`, `verify` и `capabilities --json` используют конверт [`agent-response/1`](../reference/agent-surface/). `render --inspect` проверяет ту же формулу без рендеринга. `capabilities` без `--json` печатает исходный документ [`capabilities/1`](../reference/schemas/), которым пользуются другие хосты. `golden --hash` даёт детерминированный хеш Scene для регрессионных проверок.

### Rust

```rust
use std::sync::Arc;
use mathwright::{
    Engine, InputFormat, LayoutOptions, MathwrightError, ParseOptions, RenderOptions, SvgBackend,
    SvgOptions, render_scene,
};

fn main() -> Result<(), MathwrightError> {
    let mut engine = Engine::new();
    let font = engine.register_math_font(
        "lm-math",
        Arc::from(std::fs::read("fonts/latinmodern-math.otf").expect("read Latin Modern Math")),
    )?;
    engine.set_default_math_font(font)?;

    let parsed = engine.parse_input_text(
        r"\frac{a+b}{c}",
        InputFormat::Tex,
        ParseOptions { display: true },
    )?;
    let inspected = engine.inspect_ir(&parsed.document, LayoutOptions { display: true })?;
    let measured = engine.measure_ir(&parsed.document, LayoutOptions { display: true })?;
    let output = engine.layout_ir(&parsed.document, LayoutOptions { display: true })?;
    let svg = render_scene(
        &output.scene,
        engine.fonts(),
        SvgBackend::new(SvgOptions::default()),
        &RenderOptions { px_per_em: 24.0, ..RenderOptions::default() },
    )?;
    let capabilities = engine.capabilities();
    Ok(())
}
```

Результат разбора: публичный Math IR.
Виртуальная модель и отчёт о шрифтах доступны через `Inspection`.
`Measurements` содержит inline-метрики и отпечатки.
`Capabilities` сериализуется в JSON `capabilities/1`.

### Browser WASM

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine();
const font = await fetch("fonts/latinmodern-math.otf").then((r) => r.arrayBuffer());
engine.registerFont("lm-math", new Uint8Array(font));

const opts = { display: true, format: "tex" };
const svg = engine.renderSvg("\\frac{a+b}{c}", opts, 24).svg;
const commands = engine.sceneToCommands("\\frac{a+b}{c}", opts, 24);
const parsed = engine.parse("\\frac{a+b}{c}", "tex", opts);
const inspection = engine.inspect("\\frac{a+b}{c}", "tex", opts);
const measurements = engine.measure("\\frac{a+b}{c}", "tex", opts);
const validation = engine.validate("\\frac{a+b}{c}", "tex");
const capabilities = engine.capabilities();
```

Методы рендеринга принимают необязательное поле `format` в объекте опций.
По умолчанию используется формат `tex`.
Методы `parse`, `inspect`, `measure` и `validate` принимают формат явно.
Полный список методов смотрите в разделе [Рендеринг в браузере](../how-to/render-on-the-web/).

### Потоковый веб-компонент

```html
<mathwright-formula id="answer" streaming display></mathwright-formula>
<script type="module">
  import "@mathwright/wasm/element";

  const formula = document.querySelector("#answer");
  for (const chunk of ["\\f", "rac{a+b", "}{c}"]) {
    formula.appendSource(chunk);
    await formula.render();
  }
  await formula.finishStreaming();
</script>
```

Каждый кусок рисуется через partial layout, поэтому незавершённая команда или группа остаётся на экране без ошибки и fallback.
`finishStreaming()` снимает `streaming` и выполняет строгий финальный рендер, после которого `getMathML()` и `getTeX()` возвращают финальные результаты.
Полный жизненный цикл смотрите в разделе [Использование веб-компонента](../how-to/use-web-component/), а живой пример — в [потоковой демке](/mathwright/ru/demos/stream/).

### Markdown SSR

```js
import { renderFormulaHtml } from "@mathwright/wasm/ssr";

const inline = await renderFormulaHtml("e^{i\\pi} + 1 = 0");
const display = await renderFormulaHtml("\\int_0^1 x^2\\,dx = \\frac{1}{3}", {
  display: true,
});
```

`renderFormulaHtml` возвращает хост `<mathwright-formula>` с декларативным shadow root, поэтому страница показывает формулы до загрузки JavaScript и гидрируется без первого запроса WASM или шрифта.
Рабочий пример в `examples/markdown-ssr/` превращает `$...$` и `$$...$$` в эту разметку и пропускает блоки кода.
Правила разделителей, ключи SSR и интеграцию с remark или MDX смотрите в разделе [Использовать Mathwright в Markdown и MDX](../how-to/markdown-and-mdx/).

### C ABI

```c
uint8_t *capabilities = NULL;
size_t capabilities_len = 0;
mw_engine_capabilities_json(engine, &capabilities, &capabilities_len);
mw_buf_free(capabilities, capabilities_len);

mw_request_options_t request;
mw_request_options_init(&request);
request.flags = MW_REQUEST_DISPLAY;
uint8_t *inspection = NULL;
size_t inspection_len = 0;
const char *tex = "\\frac{a+b}{c}";
mw_engine_inspect_json(
    engine, &request, (const uint8_t *)tex, strlen(tex),
    &inspection, &inspection_len);
mw_buf_free(inspection, inspection_len);
```

`mw_engine_parse_json`, `mw_engine_measure_json` и `mw_engine_validate_json` используют общую структуру `mw_request_options_t`, которая также несёт request-scoped преамбулу и необязательное переопределение лимитов.
Каждая точка входа FFI перехватывает панику и сообщает `MW_ERR_INTERNAL`.
Подробности в разделах [Встроить через C ABI](../how-to/embed-via-c-abi/), [Встроить в C++](../how-to/embed-in-cpp/) и [Справочник C API](../reference/c-api/).

### OpenHarmony

```ts
const engine = new MathwrightEngine({ cacheEntries: 16 });
engine.registerFont("lm-math", fontBytes);
const capabilities = engine.capabilities();
const inspections = engine.inspect("\\frac{a+b}{c}", "tex", { display: true });
const validation = engine.validate("\\frac{", "tex");
```

Асинхронный рендеринг RGBA не блокирует поток ArkUI.
Ошибки декодируются через `parseMathwrightError` в `{ status, kind, code, stage, message, line, column, span?, byte_span?, format?, path?, details? }` с локальным UTF-16 `span`, UTF-8 `byte_span` и объектом `details`.
Отмена `renderRgbaAsync` является ошибкой хоста с `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"`.
См. [Встроить в OpenHarmony](../how-to/embed-on-openharmony/) и [Платформенные адаптеры](../explanation/platform-adapters/).

## Метрики, отладка и агенты

### Метрики без рендеринга

Чтобы получить геометрию без загрузки бэкенда рендеринга, используйте `inspect` или `measure`.
`Inspection` включает Math IR, блоки виртуальной модели, отчёт о шрифтах, покрытие и диагностику.
`Measurements` содержит `schema_version`, явные `units`, ширину, подъём (ascent), спуск (descent), высоту, `baseline`, `ink_bounds` и `layout_fingerprint`. `measure --size 24` добавляет объект `pixels` с `units: "px"` и масштабированной геометрией.

### Отладка ошибки

При ошибке возвращается структурированная диагностика, а не только строка для человека.

| Ошибка | Куда смотреть? |
|---|---|
| Синтаксис TeX или неподдерживаемая команда | `code`, `stage`, `span`, `message` в `diagnostics` конверта |
| Схема формата или неизвестное поле | `code`, `format`, `path` и `span` в диагностике конверта |
| Превышение лимита | `details.limit_name`, `details.limit` и `details.actual` в диагностике |
| Отсутствующий глиф | `details.glyph_font`, `details.glyph_code_point` или `details.glyph_id` или `details.glyph_name`, и `details.context` в диагностике |
| Только валидация | `ValidationReport` с `valid` и диагностикой |

`capabilities` сообщает все активные лимиты и версии схем.
Добавляйте `--format auto`, только когда автоматическое определение допустимо, потому что при неоднозначном вводе возвращается `auto_format_ambiguous`.

### Рабочий процесс для агентов

Операции `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify` принимают `--json` и возвращают конверт `agent-response/1` с полями `ok`, `result`, `diagnostics`, `artifacts` и `engine`. Команды `golden`, `corpus`, `report` и `verify-font` печатают собственные форматы.
Агент может разобрать, проверить, проинспектировать, измерить, отрисовать, получить хеш и выполнить проверку без интерактивных вопросов. `verify` проверяет файл или весь корпус на ожидаемые ошибки и детерминированный вывод. `mathwright-mcp` это тонкий stdio-хост MCP поверх тех же операций и схем.
См. [Использование Mathwright из агентов](../how-to/use-mathwright-from-agents/) и [справочник поверхности для агентов](../reference/agent-surface/).
