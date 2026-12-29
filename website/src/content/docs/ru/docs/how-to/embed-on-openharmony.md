---
title: "Как встроить Mathwright в OpenHarmony?"
description: "Крейт mathwright-ohos представляет собой N-API модуль для ArkTS."
---

Крейт `mathwright-ohos` представляет собой N-API модуль для ArkTS.
Имя модуля: `mathwright_ohos`, общая библиотека: `libmathwright_ohos.so`.
Поставляемый HAR содержит библиотеки для `arm64-v8a` и `x86_64`.
Релизные архивы прикладывают `mathwright-ohos-<version>.har` к GitHub Releases.
См. [нативные хосты и веб-рендерер](../../explanation/platform-adapters/) для мобильных макетов и границы нативного встраивания.

## Собрать HAR

Установите `cargo-ohos` и SDK OpenHarmony для API 20:

```sh
cargo install cargo-ohos --locked
cargo ohos init sdk --api 20
```

`cargo ohos init sdk` скачивает компоненты SDK в `~/.cache/cargo-ohos/ohos-sdk`.
Оставьте `--components all` по умолчанию, если позже собираетесь собрать демо-HAP через `hvigor`.
Для кросс-компиляции HAR достаточно `--components native`.

Если SDK уже установлен в другом месте, укажите `OHOS_SDK_HOME` на его корневой каталог:

```sh
export OHOS_SDK_HOME="$HOME/OpenHarmony/sdk"
```

Проверьте окружение из корня репозитория:

```sh
cargo ohos env --target aarch64-unknown-linux-ohos
```

Вспомогательный скрипт собирает обе цели, готовит пакет и упаковывает его в архив `dist/mathwright-ohos.har`:

```sh
bash demos/ohos/tools/build-ohos.sh
```

Структура пакета:

```
package/
  oh-package.json5
  index.ets
  libs/index.d.ts
  libs/arm64-v8a/libmathwright_ohos.so
  libs/x86_64/libmathwright_ohos.so
```

Добавьте HAR в зависимости модуля и выполните `ohpm install` из корня проекта.

```json5
{
  "dependencies": {
    "mathwright-ohos": "file:../libs/mathwright-ohos.har"
  }
}
```

```sh
ohpm install
```

Для готового продукта исключите prebuilt-библиотеки `armeabi-v7a` в `build-profile.json5`, если продукт поставляет только проверенные ABI.

```json5
{
  "app": {
    "products": [
      {
        "name": "default",
        "compileSdkVersion": "20",
        "targetSdkVersion": "20",
        "compatibleSdkVersion": "20",
        "runtimeOS": "OpenHarmony",
        "buildOption": {
          "nativeLib": {
            "filter": {
              "excludes": ["**/armeabi-v7a/*.so"]
            }
          }
        }
      }
    ]
  }
}
```

## Минимальная страница ArkTS

Положите `fonts/latinmodern-math.otf` в `entry/src/main/resources/rawfile/fonts/` и скопируйте эту страницу в `entry/src/main/ets/pages/Index.ets`.

```ts
import common from '@ohos.app.ability.common';
import image from '@ohos.multimedia.image';
import { MathwrightEngine, parseMathwrightError } from 'mathwright-ohos';

interface FormulaPreview {
  pixels: image.PixelMap;
  width: number;
  height: number;
}

@Entry
@Component
struct FormulaPage {
  @State preview: FormulaPreview | undefined = undefined;
  @State errorText: string = '';
  private engine: MathwrightEngine | undefined = undefined;

  async aboutToAppear(): Promise<void> {
    try {
      const context = getContext(this) as common.UIAbilityContext;
      const engine = new MathwrightEngine({ cacheEntries: 256 });
      const font = await context.resourceManager.getRawFileContent('fonts/latinmodern-math.otf');
      const fontId = engine.registerFont('lm-math', font);
      engine.setDefaultMathFont(fontId);
      const result = engine.renderRgba('\\frac{a+b}{c}', { display: true }, vp2px(28));
      const pixels = await image.createPixelMap(result.data.buffer as ArrayBuffer, {
        size: { width: result.width, height: result.height },
        pixelFormat: image.PixelMapPixelFormat.RGBA_8888,
        alphaType: image.AlphaType.UNPREMUL,
        editable: false,
      });
      this.engine = engine;
      this.preview = { pixels, width: result.width, height: result.height };
    } catch (error) {
      this.errorText = parseMathwrightError(error as Error).message;
    }
  }

  aboutToDisappear(): void {
    this.engine?.dispose();
    this.engine = undefined;
  }

  build() {
    Column({ space: 12 }) {
      if (this.preview !== undefined) {
        Image(this.preview.pixels)
          .width(px2vp(this.preview.width))
          .height(px2vp(this.preview.height))
          .objectFit(ImageFit.None)
      }
      if (this.errorText.length > 0) {
        Text(this.errorText)
          .fontSize(13)
          .fontColor('#B42318')
      }
    }
    .padding(24)
    .width('100%')
    .height('100%')
  }
}
```

## Зарегистрировать шрифты rawfile

Положите шрифт в `resources/rawfile/fonts/latinmodern-math.otf`.
Прочитайте его один раз при запуске через `getRawFileContent`.

```ts
import common from '@ohos.app.ability.common';
import { MathwrightEngine } from 'mathwright-ohos';

const context = getContext(this) as common.UIAbilityContext;
const engine = new MathwrightEngine({ cacheEntries: 256 });
const font = await context.resourceManager.getRawFileContent('fonts/latinmodern-math.otf');
const id = engine.registerFont('lm-math', font);
engine.setDefaultMathFont(id);
```

Конструктор принимает явный объект параметров, потому что необязательные аргументы N-API вызывают проблемы совместимости с ROM. `registerFont` выбирает шрифт по умолчанию, если математический шрифт ещё не зарегистрирован.

`engine.setPreamble(text)` компилирует и атомарно заменяет engine-scoped TeX-преамбулу одного движка.
Пустая строка очищает её, некорректная преамбула сохраняет предыдущее состояние, а встроенный NUL становится обычной ошибкой разбора.
Преамбула влияет только на TeX-вход.
Опции запроса принимают request-scoped `preamble` без изменения состояния движка и очистки общего кэша.
Удобные опции по умолчанию используют `format: tex`, а `auto` нужно передавать явно.

`engine.limits()`, `engine.setLimits(limits)`, `engine.defaultLimits()`, `engine.resetLimits()` и `engine.limitsProfiles()` выставляют контракт лимитов из 16 полей и профили `default` и `untrusted`.
Каждое поле лимитов буквально, включая ноль.
`engine.fonts()` возвращает отчёт `fonts/1`, а `engine.addTextFontFallback(id)`, `engine.setTextFontFallbacks(ids)` и `engine.clearTextFontFallbacks()` управляют цепочкой текстового fallback для `\text{}`.
Непокрытый текстовый кластер даёт предупреждение `text_missing_glyph` с `.notdef`, а отсутствующий математический глиф остаётся фатальной ошибкой `MissingGlyph`.
Предупреждения возвращаются рядом с результатами вёрстки и отрисовки, а draw commands используют `draw-commands/1` с `units`, `paint` и `stroke_width`.

`engine.exportText(input, target, opts)` возвращает канонический TeX, UnicodeMath или OMML как `{ text, format, losses, warnings }`, а `engine.speech(input, opts)` возвращает `{ text, document, warnings }` с планом `speech/1` и базовым английским текстом.
Оба метода принимают опции запроса и по умолчанию разбирают `tex`.

## Показать формулы как PixelMap

```ts
const pxPerEm = vp2px(24);
const info = engine.layout(tex, { display: true });
const result = engine.renderRgba(tex, { display: true }, pxPerEm);
const pixels = await image.createPixelMap(result.data.buffer as ArrayBuffer, {
  size: { width: result.width, height: result.height },
  pixelFormat: image.PixelMapPixelFormat.RGBA_8888,
  alphaType: image.AlphaType.UNPREMUL,
  editable: false,
});
```

`renderRgba` возвращает прямые байты RGBA в `Uint8Array`.
Передайте `result.data.buffer` в `createPixelMap` и всегда указывайте `PixelMapPixelFormat.RGBA_8888`.
Не переиспользуйте PixelMap и не изменяйте его на месте, потому что ArkUI `Image` не замечает изменений.
Создавайте новый PixelMap при каждой повторной отрисовке.

## Встроенные формулы с ImageSpan

Поместите `ImageSpan` внутрь `Text`, чтобы ArkUI сам занимался переносами строк.
Смещение базовой линии вычислите по метрикам `layout()`.

```ts
Text() {
  Span('Inline: ')
  ImageSpan(pixelMap)
    .width(px2vp(result.width))
    .height(px2vp(result.height))
    .verticalAlign(ImageSpanAlignment.BASELINE)
    .baselineOffset(px2vp(info.descent * pxPerEm))
}
```

Базовая линия формулы находится на `ascent` ниже верхнего края и на `descent` выше нижнего края.
Подъём изображения на `descent` выравнивает базовую линию формулы с базовой линией текста.

## Доступность

`PixelMap` и `ImageSpan` сами по себе не отдают текст формулы в дерево доступности ArkUI.
Постройте доступную подпись через `engine.speech(tex, opts)` и привяжите её к компоненту, который рисует формулу.

```ts
const tex = '\\frac{a+b}{c}';
const pxPerEm = vp2px(24);
const info = engine.layout(tex, { display: true });
const result = engine.renderRgba(tex, { display: true }, pxPerEm);
const pixels = await image.createPixelMap(result.data.buffer as ArrayBuffer, {
  size: { width: result.width, height: result.height },
  pixelFormat: image.PixelMapPixelFormat.RGBA_8888,
  alphaType: image.AlphaType.UNPREMUL,
  editable: false,
});
const speechText = engine.speech(tex, { display: true }).text;

Image(pixels)
  .width(px2vp(result.width))
  .height(px2vp(result.height))
  .accessibilityText(speechText);
```

Для встроенных формул задайте `accessibilityText` на внешнем `Text`.
`ImageSpan` не выставляет атрибуты доступности в ArkUI, поэтому включите речевую подпись в доступное предложение.

```ts
Text() {
  Span('Inline formula: ')
  ImageSpan(pixels)
    .width(px2vp(result.width))
    .height(px2vp(result.height))
    .verticalAlign(ImageSpanAlignment.BASELINE)
    .baselineOffset(px2vp(info.descent * pxPerEm))
  Span(' is rendered inline.')
}
.accessibilityText(`Inline formula: ${speechText} is rendered inline.`);
```

Для локализованного или настроенного под screen reader озвучивания передайте документ `speech/1` из `engine.speech()` во внешний speech engine вместо базового английского `text`.

## Векторная отрисовка на Canvas

```ts
const commands = engine.sceneToCommands(tex, { display: false }, vp2px(20));
for (const item of commands.items) {
  const path = new Path2D(item.d);
  if (item.fill) {
    ctx.fillStyle = item.fill;
    ctx.fill(path);
  }
}
```

`sceneToCommands` возвращает координаты в пикселях устройства с осью y, направленной вниз.

## Асинхронная отрисовка и отмена

```ts
const result = await engine.renderRgbaAsync(tex, { display: true }, vp2px(24));
```

Работа выполняется в рабочем потоке через `Task` из ohos-rs.
Если набор шрифтов движка меняется до старта поставленной в очередь задачи, задача отклоняется хостовой ошибкой `MathwrightError`, где `status = 0`, `kind = "host_cancelled"`, `code = "cancelled"`, `stage = "host"`.
Такая отмена находится вне общей модели `ErrorKind` и `mw_status`.
Capabilities OHOS сообщают те же поля, что и другие хосты, а общий статус 12 остаётся `io`.

## Удобный PNG data URI

```ts
const { dataUri } = engine.renderPngDataUri(tex, { display: false }, vp2px(20));
```

Метод возвращает `{ dataUri, warnings }`, где `dataUri` это строка `data:image/png;base64,...` для источников `Image` или `ImageSpan`.

## Ошибки

Нативные ошибки это JS `Error` с именем `MathwrightError` и свойствами `status`, `kind`, `code`, `stage`, `message`, `line`, `column`, объектами `span` и `byte_span`, и необязательными свойствами `format`, `path` и объектом `details`.
Хостовая ошибка отмены остаётся вне общих видов ошибок.
Используйте `parseMathwrightError` из точки входа HAR для чтения структурированных полей и нормализации устаревших сообщений `MW:`.

```ts
import { parseMathwrightError } from 'mathwright-ohos';

try {
  engine.layout('\\unknowncommand{x}', {});
} catch (error) {
  const parsed = parseMathwrightError(error as Error);
  console.error(parsed.status, parsed.kind, parsed.code, parsed.stage, parsed.span?.start, parsed.message);
}
```

## Замечания о жизненном цикле и наборе инструментов

Не рассчитывайте на выгрузку Rust-библиотеки `.so`: эмулированный TLS в OHOS приводит к падению при `dlclose`. `dispose()` очищает кэш вёрстки, а нативный дескриптор и библиотека остаются загруженными на всё время процесса.
Исключите предсобранные библиотеки `armeabi-v7a` через `buildOption.nativeLib.filter.excludes`, если поставляете только две архитектуры.
Укажите в `OHOS_SDK_HOME` или `DEVECO_SDK_HOME` корень SDK, который содержит каталоги версий вроде `20/`.
Демонстрационный проект находится в `demos/ohos/` и содержит полный пример интеграции.
