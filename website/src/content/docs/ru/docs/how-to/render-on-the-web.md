---
title: "Как отрисовывать формулы Mathwright в вебе?"
description: "Крейт mathwright-wasm собирает браузерный пакет через wasm-bindgen и публикует его как @mathwright/wasm."
---

Крейт `mathwright-wasm` собирает браузерный пакет с помощью wasm-bindgen и публикует его как `@mathwright/wasm`.
Пакет предоставляет команды отрисовки путей для Canvas, самодостаточный SVG и пиксели straight RGBA.

<figure class="mw-shot">
  <img src="/mathwright/assets/docs/playground.png" alt="Веб-плейграунд Mathwright с формулой, отрисованной через браузерный WASM-пакет" />
  <figcaption>Веб-плейграунд без установки запускает тот же движок через `@mathwright/wasm`.</figcaption>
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

Проверка размера в CI требует не более 2.5 MiB в распакованном виде и не более 900 KiB в gzip.
После wasm-opt размер составляет менее 2,2 MiB без сжатия и менее 850 KiB в gzip.

Отдавайте `mathwright_wasm.js` и `mathwright_wasm_bg.wasm` из одного каталога или позвольте сборщику выпустить `.wasm`-ассет.

## Использование из Node.js

Для Node.js, Electron или серверного JavaScript установите нативный N-API-пакет вместо `@mathwright/wasm`.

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

console.log(engine.renderSvg("\\frac{a+b}{c}", { display: true }, 32));
```

`@mathwright/core` выбирает готовый платформенный пакет для Linux x64, Linux arm64, macOS x64, macOS arm64 или Windows x64.
Пакет `mathwright` без scope реэкспортирует тот же API.

## Инициализация и регистрация шрифта

```js
import init, { MathwrightEngine } from "@mathwright/wasm";

await init();
const engine = new MathwrightEngine();
const fontBytes = new Uint8Array(await (await fetch("/fonts/latinmodern-math.otf")).arrayBuffer());
const id = engine.registerFont("lm-math", fontBytes);
engine.setDefaultMathFont(id);
```

В пакет входят `mathwright_wasm.js`, `mathwright_wasm_bg.wasm`, оба файла объявлений и README.
Манифест подготовленного пакета содержит имя `@mathwright/wasm` и версию рабочего пространства.

Сборка WASM не содержит данных шрифта.
Хост должен загрузить или вложить шрифт OpenType MATH и передать его байты. `registerFont` автоматически делает шрифт шрифтом по умолчанию, если его ещё нет. `registerTextFont(name, bytes)` регистрирует текстовый шрифт для набора `\text{}`.

## Задайте TeX-преамбулу

`engine.setPreamble(text)` компилирует и атомарно заменяет активную ограниченную TeX-преамбулу одного движка.
Пустая строка очищает её, некорректная преамбула сохраняет прежнее состояние, а неудачная компиляция бросает `MathwrightError` со смещением разбора внутри текста преамбулы.
Преамбула влияет только на TeX-вход, а повторная установка той же преамбулы сохраняет кэш вёрстки.

```js
engine.setPreamble("\\newcommand{\\R}{\\mathbb{R}}");
const svg = engine.renderSvg("\\R", { display: true }, 32);
engine.setPreamble("");
```

## Отрисуйте SVG

```js
const svg = engine.renderSvg("\\frac{a+b}{c}", { display: true }, 32);
document.getElementById("preview").innerHTML = svg;
```

Возвращаемая строка представляет собой полный элемент `<svg>` с `<title>` и `role="img"`.
Он работает внутри `<img>`, в Shadow DOM и при политиках санитайзера, разрешающих только пути и прямоугольники.

## Рисуйте на Canvas с Path2D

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
    ctx.lineWidth = item.strokeWidth ?? 1;
    ctx.stroke(path);
  }
}
```

Команды используют координаты в пикселях устройства, где y растёт вниз от левого верхнего угла.
Каждая строка `d` содержит только команды `M`, `L`, `Q`, `C` и `Z`.
Передайте необязательную hex-строку `color` в `opts`, чтобы переопределить цвет элементов без явного цвета. `sceneToCommands`, `renderRgba` и `renderPdf` учитывают эту опцию, а SVG сохраняет наследование `currentColor`.

## Отрисуйте пиксели RGBA

```js
const image = engine.renderRgba("\\frac{a}{b}", { display: false }, 24);
const pixels = new Uint8ClampedArray(image.data);
const imageData = new ImageData(pixels, image.width, image.height);
canvas.getContext("2d").putImageData(imageData, 0, 0);
```

Буфер представляет собой `ArrayBuffer` с байтами straight RGBA.
Кодирование PNG намеренно оставлено браузеру через `canvas.toBlob`.

## Отрисуйте векторный PDF

```js
const pdf = engine.renderPdf("\\frac{a}{b}", { display: true }, 24);
const blob = new Blob([pdf], { type: "application/pdf" });
const url = URL.createObjectURL(blob);
```

`renderPdf` возвращает `Uint8Array` с полным PDF-документом, состоящим только из путей.
Третий аргумент задаёт количество пунктов на `em`.

## Отрисуйте MathML для доступности

```js
const mathml = engine.renderMathMl("\\frac{a}{b}", { display: true });
document.getElementById("semantic").innerHTML = mathml;
```

Возвращаемая строка содержит элемент MathML Core `<math>`, построенный из [канонического Math IR](../../reference/input-formats/).

## Измерение для встроенной вёрстки

```js
const metrics = engine.layout("x^2 + 1 = 0", { display: false });
const widthPx = metrics.width * pxPerEm;
const heightPx = (metrics.ascent + metrics.descent) * pxPerEm;
const baselineFromTop = metrics.ascent * pxPerEm;
```

Возвращаемые метрики имеют вид `{ width, ascent, descent }` в `em`.
Умножьте их на `pxPerEm`, чтобы задать размер встроенного canvas или изображения.

## Ошибки

При сбое выбрасывается `Error` с именем `MathwrightError` и свойствами `status`, `kind`, `code`, `stage`, `message` и необязательными `offset`, `span`, `format`, `path` и `details`.

```js
try {
  engine.renderSvg("\\unknowncommand{x}", {}, 24);
} catch (error) {
  console.error(error.name, error.status, error.kind, error.code, error.stage, error.offset, error.message);
}
```

Значения `kind`: `invalid_argument`, `parse`, `unsupported`, `missing_glyph`, `font`, `resource_limit`, `scene`, `render`, `internal`, `ir`, `frontend`, `cancelled` и `io`.
Числовые значения `status` идут от 1 до 13 и совпадают с отображением C ABI.
Модуль также экспортирует `version()`, которая возвращает строку версии пакета.

## Выбор входного формата

Методы рендеринга принимают необязательное поле `format` в объекте опций.
По умолчанию используется формат `tex`.
Остальные значения: `typst-math`, `unicodemath`, `mathml`, `omml`, `ast-json` и `auto`.

```js
const mathml = "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>";
const svg = engine.renderSvg(mathml, { display: true, format: "mathml" }, 32);
const omml = '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x</m:t></m:r></m:oMath>';
const ommlSvg = engine.renderSvg(omml, { display: false, format: "omml" }, 32);
const unknown = engine.validate("\\frac{", "tex");
const report = engine.inspect("{a+b}/c", "unicodemath", { display: false });
```

## Инспекция, измерение и проверка без рендеринга

Класс `MathwrightEngine` предоставляет методы `capabilities()`, `parse(input, format?, opts?)`, `inspect(input, format?, opts?)`, `measure(input, format?, opts?)` и `validate(input, format?)`.
Эти методы возвращают типизированные объекты без рендеринга и используют те же лимиты и коды ошибок, что и остальные хосты. `validate` возвращает `{ valid, format, diagnostics }` и не выбрасывает исключение при некорректном входе.
`new MathwrightEngine({ cacheEntries })` настраивает кэш вёрстки, а `clearCache()` его очищает.
Сгенерированный файл деклараций включает интерфейсы возможностей, диагностики, потерь, Math IR, измерений, валидации и команд отрисовки.
Node.js использует те же типизированные объекты результатов и принимает `format` и `color` в опциях отрисовки.
Сборку того же WASM-пакета для Node.js проверяет `node-smoke.cjs` в CI.

## Попробуйте Playground

Откройте [Playground](/mathwright/ru/playground/) на сайте документации: это демо на WASM без установки.
Для локальной разработки запустите тот же Playground из репозитория.

```sh
just web-demo
```

Рецепт собирает WASM-пакет, готовит `web-demo/` вместе с `pkg/` и `fonts/` в `target/web-demo` и отдаёт только этот каталог через `python3`.
Он слушает `127.0.0.1` на свободном порту, который выбирает операционная система, и печатает URL для открытия.
Если нужен постоянный адрес, укажите порт явно: `just web-demo 8765`.
Ручной сервер работает так же после `just web-stage`.

```sh
just web-stage
python3 -u -m http.server 8765 --bind 127.0.0.1 --directory target/web-demo
```

Playground загружает Latin Modern Math и STIX Two Math из подготовленного каталога `fonts/`.
Он поддерживает шесть входных форматов и представления рендеринга SVG, Canvas, PNG и MathML, а также представления данных Parse, Inspect, Measure, Validate, Capabilities, Fonts и Exports.
Playground также даёт общую шапку с темой и языком, сгруппированные примеры с живым предпросмотром, панорамирование и масштабирование Canvas, пресеты фона PNG, частичное выделение и копирование MathML и JSON, а также скачивание PDF по запросу.
За каждым представлением и действием стоит один и тот же движок WASM.
Сборка документации на Astro готовит тот же Playground в `website/public/playground/` через `website/scripts/stage-local.mjs`.
