---
title: "Как отрисовывать формулы Mathwright в вебе"
description: "Крейт mathwright-wasm собирает браузерный пакет через wasm-bindgen и публикует его как @mathwright/wasm."
---

Крейт `mathwright-wasm` собирает браузерный пакет через wasm-bindgen и публикует его как `@mathwright/wasm`.
Он предоставляет path draw commands для Canvas, самодостаточный SVG, прямые пиксели RGBA, байты PDF, MathML, отчёт о шрифтах и лимиты.

<figure class="mw-shot">
  <img src="/mathwright/assets/docs/playground.png" alt="Веб-Playground Mathwright, отрисовывающий формулу браузерным WASM-пакетом" />
  <figcaption>Веб-Playground без установки запускает тот же движок через `@mathwright/wasm`.</figcaption>
</figure>

## Установите или соберите пакет

```sh
npm install @mathwright/wasm
```

```js
import init, { MathwrightEngine } from "@mathwright/wasm";
```

Для локальной сборки выполните:

```sh
CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=true \
  wasm-pack build crates/mathwright-wasm --target web --release --out-dir pkg
```

Бюджет полной сборки в CI: не более 3 MiB raw и 1.25 MiB gzip.
Бюджет `@mathwright/wasm/slim`: не более 2.5 MiB raw и 1 MiB gzip; она сохраняет все входные форматы и убирает только PDF- и raster-бэкенды.
Элемент `<mathwright-formula>` и `@mathwright/wasm/ssr` используют slim-движок внутри.

Раздавайте `mathwright_wasm.js` и `mathwright_wasm_bg.wasm` из одного каталога или позвольте bundler-у выложить asset `.wasm`.

## Использование из Node.js

Для Node.js, Electron или серверного JavaScript установите нативный N-API пакет вместо `@mathwright/wasm`.

```sh
npm install @mathwright/core
```

```js
const fs = require("node:fs");
const { MathwrightEngine } = require("@mathwright/core");

const engine = new MathwrightEngine({ cacheEntries: 16 });
const font = fs.readFileSync("fonts/latinmodern-math.otf");
const fontId = engine.registerFont("lm-math", font);
engine.setDefaultMathFont(fontId);

console.log(engine.renderSvg("\\frac{a+b}{c}", { display: true }, 32).svg);
```

`@mathwright/core` выбирает преднастроенный платформенный пакет для Linux x64, Linux arm64, macOS x64, macOS arm64 или Windows x64.
Пакет с именем без пространства имён (`mathwright`) реэкспортирует тот же API.
Node также предоставляет `exportText(input, target, opts)` для канонического текста TeX, UnicodeMath и OMML и `speech(input, opts)` для плана `speech/1` с базовым английским текстом.

## Инициализация и регистрация шрифтов

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine();
const fontBytes = new Uint8Array(await (await fetch("/fonts/latinmodern-math.otf")).arrayBuffer());
const id = engine.registerFont("lm-math", fontBytes);
engine.setDefaultMathFont(id);
```

Пакет содержит полные `mathwright_wasm.js`, `mathwright_wasm_bg.wasm` и декларации в корне, slim-вариант в каталоге `slim/` и README.
Манифест подготовленного пакета имеет имя `@mathwright/wasm` и версию, равную версии рабочего пространства.
WASM-сборка не содержит данных шрифта, и хост должен получить или включить OpenType MATH шрифт и передать его байты.
`registerFont` автоматически выбирает шрифт по умолчанию, когда его ещё нет.
`registerTextFont(name, bytes)` регистрирует текстовый шрифт для `\text{}`.
`addTextFontFallback(id)`, `setTextFontFallbacks(ids)` и `clearTextFontFallbacks()` управляют упорядоченной цепочкой текстового fallback, а `fonts()` возвращает отчёт `fonts/1`.
Непокрытый текстовый кластер даёт предупреждение `text_missing_glyph` с `.notdef`, а отсутствующий математический глиф остаётся фатальной ошибкой `MissingGlyph`.

## Лимиты и профили

`engine.limits()` возвращает активные лимиты ресурсов из 16 полей, `defaultLimits()` возвращает скомпилированные значения по умолчанию, `limitsProfiles()` возвращает профили `default` и `untrusted`, `setLimits(limits)` примешивает частичное переопределение к активным лимитам, а `resetLimits()` восстанавливает значения по умолчанию.
Каждое поле лимитов буквально, включая ноль.
Опции запроса принимают частичное переопределение `limits` на один вызов без изменения лимитов движка.
Для недоверенного входа сначала выполните validate с выбранным профилем, затем отрисовывайте с той же политикой.

## Установка TeX-преамбулы

`engine.setPreamble(text)` компилирует и атомарно заменяет ограниченную TeX-преамбулу, область действия которой ограничена одним движком.
Пустая строка очищает её, некорректная преамбула сохраняет предыдущее состояние, а провал компиляции бросает `MathwrightError` со смещением разбора внутри текста преамбулы.
Преамбула влияет только на TeX-вход, а повторная установка той же преамбулы сохраняет кэш вёрстки.
Опции запроса принимают поле `preamble` на один вызов без изменения состояния движка и очистки общего кэша.

```js
engine.setPreamble("\\newcommand{\\R}{\\mathbb{R}}");
const { svg } = engine.renderSvg("\\R", { display: true }, 32);
engine.setPreamble("");
```

## Отрисовка SVG

```js
const result = engine.renderSvg("\\frac{a+b}{c}", { display: true }, 32);
document.getElementById("preview").innerHTML = result.svg;
```

`renderSvg` возвращает `{ svg, warnings }`.
Строка SVG является полным элементом `<svg>` с `<title>` и `role="img"`.
Она работает внутри `<img>`, Shadow DOM и политик санитайзера, разрешающих только пути и прямоугольники.
SVG по умолчанию использует `currentColor`, когда цвет не задан.
Передайте `colorMode: "resolved"` с hex-строкой `color`, чтобы зафиксировать явные цвета.

## Рисование на Canvas через Path2D

```js
const commands = engine.sceneToCommands("\\int_0^1 x^2\\,dx", { display: false }, 24);
ctx.clearRect(0, 0, commands.width, commands.height);
for (const item of commands.items) {
  const path = new Path2D(item.d);
  if (item.fill) {
    ctx.fillStyle = item.fill;
    ctx.fill(path);
  }
  if (item.stroke) {
    ctx.strokeStyle = item.stroke;
    ctx.lineWidth = item.stroke_width ?? 1;
    ctx.stroke(path);
  }
}
```

`sceneToCommands` возвращает канонический `draw-commands/1` со snake_case полями `schema_version`, `units`, `paint`, `width`, `height`, `ascent`, `descent` и `items` с полями `d`, `fill`, `stroke` и `stroke_width`. `px_per_em` присутствует в режиме `px` и опускается в режиме `em`.
По умолчанию он выдаёт пиксельные координаты с осью y вниз от левого верхнего угла и resolved-цвета.
Передайте `units: "em"` и `paint: "theme"`, чтобы переиспользовать одну вёрстку при разных масштабах и темах, где цвет по умолчанию равен `currentColor`.
Передайте `cull: true` с viewport, чтобы отбросить элементы вне видимой области.
Каждая строка `d` содержит только `M`, `L`, `Q`, `C` и `Z`.

## Отрисовка пикселей RGBA

```js
const image = engine.renderRgba("\\frac{a}{b}", { display: false }, 24);
const pixels = new Uint8ClampedArray(image.data);
const imageData = new ImageData(pixels, image.width, image.height);
canvas.getContext("2d").putImageData(imageData, 0, 0);
```

`renderRgba` возвращает `{ width, height, row_stride, pixel_format, color_space, premultiplied, data, warnings }`.
Буфер данных это `ArrayBuffer` прямых sRGB RGBA8 байтов по умолчанию.
Растеризация требует resolved-цветов и отклоняет `currentColor`.
Передайте `premultiplied: true` для premultiplied alpha или явные `widthPx` и `heightPx` для фиксированных размеров растра.
Кодирование PNG намеренно оставлено браузеру через `canvas.toBlob`.

## Отрисовка векторного PDF

```js
const pdf = engine.renderPdf("\\frac{a}{b}", { display: true }, 24);
const blob = new Blob([pdf], { type: "application/pdf" });
const url = URL.createObjectURL(blob);
```

`renderPdf` возвращает `Uint8Array` с полным векторным PDF-документом и resolved-цветами.
Третий аргумент задаёт пункты на `em`.
Передайте `pdfText: true` в опциях, чтобы добавить Type3-текстовый слой с `ToUnicode` для выделения и копирования в браузере, как в `PdfTextMode::Text` в Rust. По умолчанию остаётся path-only.

## Отрисовка MathML для доступности

```js
const result = engine.renderMathMl("\\frac{a}{b}", { display: true });
document.getElementById("semantic").innerHTML = result.mathml;
```

`renderMathMl` возвращает `{ mathml, warnings }` с элементом MathML Core `<math>`, полученным из [канонического Math IR](../../reference/input-formats/).

## Экспорт канонического TeX, UnicodeMath или OMML

```js
const exported = engine.exportText("\\frac{a}{b}", "tex", { display: true });
console.log(exported.text, exported.losses, exported.warnings);
```

`exportText(input, target, opts)` принимает `tex`, `unicodemath` или `omml` и любой поддерживаемый входной формат через `opts.format`.
Он возвращает `{ text, format, losses, warnings }`, а `opts.preamble` применяет request-scoped TeX-преамбулу без изменения состояния движка.
Элемент `<mathwright-formula>` выставляет тот же канонический TeX через `getTeX()`, а `@mathwright/wasm/ssr` возвращает его как `tex` из `renderFormulaSvg`.
Это даёт хосту действие Copy as TeX, которое работает для не-TeX входа и не зависит от извлечения текста из PDF браузером.

## Измерение для inline-вёрстки

```js
const metrics = engine.layout("x^2 + 1 = 0", { display: false });
const widthPx = metrics.width * pxPerEm;
const heightPx = (metrics.ascent + metrics.descent) * pxPerEm;
const baselineFromTop = metrics.ascent * pxPerEm;
```

`layout` возвращает `{ width, ascent, descent, warnings }` в `em`.
Умножьте на `pxPerEm`, чтобы задать размер встроенного canvas или изображения.
`measure` возвращает `measurements/1` с `baseline`, `ink_bounds` и `layout_fingerprint`.
Элемент `<mathwright-formula>` отдаёт тот же результат через `await formula.measure()`.

## Отрисовка незавершённого ввода

Частичная отрисовка включается явно и поддерживает только форматы `tex` и `typst-math`.
Строгие `layout`, `renderSvg` и остальные методы сохраняют прежнее поведение.

```js
const partial = engine.layoutPartial("\\frac{a}{", { format: "tex", display: true });
const partialSvg = engine.renderSvgPartial("\\frac{a}{", { format: "tex", display: true }, 32);
if (!partialSvg.complete) {
  console.log(partialSvg.incomplete);
}
```

`layoutPartial` возвращает `{ complete, incomplete, width, ascent, descent, warnings }` в `em`.
`renderSvgPartial` возвращает `{ svg, warnings, complete, incomplete, width, ascent, descent }`, поэтому живому предпросмотру нужен один частичный layout-вызов на рендер.
Полный ввод совпадает со строгим результатом, а неполный возвращает маркеры с `code`, `message`, UTF-16 `span` и UTF-8 `byte_span`.
Восстановление затрагивает только незавершённые конструкции в конце ввода, настоящие ошибки и лимиты ресурсов по-прежнему бросают исключение.
Неполный результат отрисовывается только в SVG, поэтому действия PNG и PDF остаются недоступными до завершения ввода.
`<mathwright-formula>` использует тот же частичный путь в потоковом режиме `streaming` с кусками через `appendSource()` и строгим финальным рендером через `finishStreaming()`.
Подробности о жизненном цикле элемента и событиях смотрите в разделе [Использование веб-компонента](../use-web-component/).

## Ошибки

При сбое бросается `Error` с именем `MathwrightError`, свойствами `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, объектами `span` и `byte_span`, а также свойствами `format`, `path` и `details`, допускающими значение `null`.

```js
try {
  engine.renderSvg("\\unknowncommand{x}", {}, 24);
} catch (error) {
  console.error(error.name, error.status, error.kind, error.code, error.stage, error.span, error.byte_span, error.details, error.message);
}
```

Значения `kind`: `invalid_argument`, `parse`, `unsupported`, `missing_glyph`, `font`, `resource_limit`, `scene`, `render`, `internal`, `ir`, `frontend` и `io`.
Числовые `status` идут от 1 до 12 с тем же отображением, что в C ABI, и статус 12 означает `io`.
Модуль также экспортирует `version()` и `abiVersion()`.

## Выбор входного формата

Методы рендера и запросов принимают необязательное поле `format` в опциях.
Формат по умолчанию `tex`.
Остальные значения: `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` и явный `auto`.

```js
const mathml = "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>";
const svg = engine.renderSvg(mathml, { display: true, format: "mathml" }, 32);
const omml = '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>';
const ommlSvg = engine.renderSvg(omml, { display: false, format: "omml" }, 32);
const unknown = engine.validate("\\frac{", "tex");
const report = engine.inspect("{a+b}/c", "unicodemath", { display: false });
```

## Инспекция, измерение и проверка без отрисовки

Класс `MathwrightEngine` предоставляет `capabilities()`, `parse(input, format?, opts?)`, `inspect(input, format?, opts?)`, `measure(input, format?, opts?)` и `validate(input, format?, opts?)`.
Эти методы возвращают типизированные объекты с `schema_version` без отрисовки и используют те же лимиты и коды ошибок, что и остальные хосты.
`inspect` принимает `sections`, `depth`, `limit` и `offset` через `opts` или вложенное поле `inspect`.
`validate` возвращает `{ valid, format, diagnostics }` с версией схемы вместо исключения для некорректного входа.
`new MathwrightEngine({ cacheEntries })` настраивает кэш вёрстки, а `clearCache()` сбрасывает его.
Сгенерированный файл деклараций включает интерфейсы capabilities, диагностик, Math IR, измерений, валидации, шрифтов и draw commands.
Node.js предоставляет те же типизированные формы результатов и опции запроса, но использует нативные буферы хоста, например `Uint8Array` для RGBA и `Buffer` для PDF.
Сборка того же WASM-пакета под Node.js проверяется `node-smoke.cjs` в CI.

## Попробуйте playground

Для готового HTML-тега смотрите [Использовать веб-компонент](../use-web-component/).
Откройте [живой Playground](/mathwright/ru/playground/) на сайте документации для WASM-демо без установки.
Для локальной разработки запустите тот же playground из репозитория.

```sh
just playground
```

Рецепт собирает WASM-пакет, готовит `playground/` с `pkg/` и `fonts/` в `target/playground` и раздаёт только этот каталог через `python3`.
Он слушает `127.0.0.1` на свободном порту, выбранном операционной системой, и печатает URL для открытия.
Передайте явный порт через `just playground 8765`, когда нужен стабильный адрес.

Playground загружает Latin Modern Math и STIX Two Math из подготовленного каталога `fonts/`.
Он предоставляет семь входных форматов и режимы отрисовки SVG, Canvas, PNG и MathML, а также представления данных Parse, Inspect, Measure, Validate, Capabilities, Fonts и Exports.
Страница Playground на сайте Astro оборачивает то же тело в общий заголовок сайта с переключателями темы и языка.
Сгруппированные примеры с живыми превью, панорамирование и масштаб Canvas, пресеты фона PNG, частичное выделение, копирование MathML и JSON и загрузка PDF по запросу живут в общем `demo.mjs`.
Каждое представление и действие использует один и тот же WASM-движок.
Сборка Astro готовит `demo.mjs`, `playground.css`, WASM-пакет и шрифты в `website/public/playground/` через `website/scripts/stage-local.mjs`.
