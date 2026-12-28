---
title: "Собирать формулы в абзацы"
description: "Как встраивать inline и display формулы Mathwright в абзацы на HTML, Android TextView, Apple attributed strings и placeholder-ах SkParagraph."
---

Mathwright верстает одну формулу за раз.
Хост отвечает за шейпинг текста, переносы строк, выравнивание абзаца, выделение и структуру документа.
Это руководство показывает, как поместить формулу в абзац хоста, не превращая весь абзац в картинку.

## Метрики коробки формулы

Вызывайте `layout` или `measure` для формулы и читайте `width`, `ascent` и `descent` в `em`.
Умножьте эти значения на `pxPerEm` хоста.
Формула занимает прямоугольник шириной `width * pxPerEm` и высотой `(ascent + descent) * pxPerEm`.
Её базовая линия находится на `ascent * pxPerEm` ниже верхнего края.
Inline-хост выравнивает эту базовую линию с базовой линией текста и позволяет строке вырасти до ascent и descent формулы.
Display формула использует `display: true` и занимает отдельную блочную строку с переносами до и после неё.

Отрисуйте формулу в тот артефакт, который нужен хосту:

- `renderRgba` или `renderBitmap` для image span, text attachment и `Shader`-placeholder.
- `renderSvg` для HTML и документов, умеющих SVG.
- `sceneToCommands` для painter-а, который рисует прямо в layout хоста, например Skia или SkParagraph placeholder.
- `renderMathMl` или `exportText`, когда хосту нужны семантический текст или MathML рядом с нарисованной формулой.

## Веб

`<mathwright-formula>` является адаптером для inline и display формул в HTML.
Его shadow CSS выводит `vertical-align` из descent, поэтому текст сохраняет базовую линию формулы без дополнительного кода вёрстки.
Используйте inline-форму внутри абзаца, а форму с `display` как блок.

```html
<p>
  Since <mathwright-formula source="x^2 + 1 = 0"></mathwright-formula> has no real root,
  the curve never crosses the axis.
</p>

<mathwright-formula display source="\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}"></mathwright-formula>
```

Живую научную заметку с обоими вариантами смотрите в `/ru/demos/article/`, английская версия находится в `/demos/article/`.
Markdown-демка показывает тот же паттерн из исходника документа в `/ru/demos/notes/` и `/demos/notes/`.

## Android TextView

Абзацы на Android собираются через `SpannableStringBuilder` и собственную реализацию `ReplacementSpan` для каждой inline формулы.
`ReplacementSpan.getSize` сообщает ширину и заполняет `FontMetricsInt` из ascent и descent формулы.
`ReplacementSpan.draw` рисует bitmap так, что его верх находится в `baselineY - ascentPx`.

```kotlin
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.style.ReplacementSpan
import kotlin.math.roundToInt
import org.mathwright.android.LayoutOptions
import org.mathwright.android.MathwrightEngine
import org.mathwright.android.RgbaOptions

class FormulaSpan(
    private val bitmap: Bitmap,
    private val ascentPx: Int,
    private val descentPx: Int,
) : ReplacementSpan() {
    override fun getSize(
        paint: Paint,
        text: CharSequence,
        start: Int,
        end: Int,
        fm: Paint.FontMetricsInt?,
    ): Int {
        fm?.apply {
            ascent = -ascentPx
            descent = descentPx
            top = -ascentPx
            bottom = descentPx
        }
        return bitmap.width
    }

    override fun draw(
        canvas: Canvas,
        text: CharSequence,
        start: Int,
        end: Int,
        x: Float,
        top: Int,
        y: Int,
        bottom: Int,
        paint: Paint,
    ) {
        canvas.drawBitmap(bitmap, x, y - ascentPx.toFloat(), null)
    }
}

fun inlineParagraph(engine: MathwrightEngine, tex: String, textSizePx: Float): CharSequence {
    val builder = SpannableStringBuilder("The root satisfies ")
    val start = builder.length
    val span = engine.layout(tex, LayoutOptions.DEFAULT).use { scene ->
        val metrics = scene.metrics()
        val bitmap = engine.renderBitmap(
            tex,
            LayoutOptions.DEFAULT,
            RgbaOptions(textSizePx.toDouble(), 0x000000FF),
        )
        FormulaSpan(
            bitmap,
            (metrics.ascent() * textSizePx).roundToInt(),
            (metrics.descent() * textSizePx).roundToInt(),
        )
    }
    builder.append("x")
    builder.setSpan(span, start, builder.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
    builder.append(" and lies in the interval.")
    return builder
}
```

Передайте полученный `CharSequence` в `TextView` с нужным размером текста.
Для display формулы используйте отдельный `ImageView` или блочный view, потому что `ReplacementSpan` относится к текстовой строке.
Полный Java-пример находится в `android-demo/` в файлах `MainActivity.java` и `FormulaSpan.java`.
Межстрочные интервалы и отступы блока считает хост.

## Apple attributed strings

Attributed strings в UIKit и AppKit вставляют inline формулу через `NSTextAttachment`.
`attachment.bounds` сдвигает изображение вверх на descent формулы, чтобы его базовая линия совпала с базовой линией окружающего текста.

```swift
import CoreGraphics
import UIKit
import Mathwright

func formulaAttachment(
    tex: String,
    engine: MathwrightEngine,
    pxPerEm: Double
) throws -> NSTextAttachment {
    let scene = try engine.layout(tex, options: .inline)
    let metrics = try scene.metrics()
    let image = try scene.renderRgba(
        options: RgbaOptions(pxPerEm: pxPerEm, rgbaColor: 0x000000FF)
    )
    let cgImage = try image.makeCGImage()
    let attachment = NSTextAttachment()
    attachment.image = UIImage(cgImage: cgImage)
    attachment.bounds = CGRect(
        x: 0,
        y: -metrics.descent * pxPerEm,
        width: Double(cgImage.width),
        height: Double(cgImage.height)
    )
    return attachment
}
```

Соберите `NSAttributedString` с `NSAttributedString(attachment:)` и добавьте текстовые фрагменты вокруг него.
В AppKit используйте `NSTextAttachmentCell` с `NSImage`.
SwiftUI может показать attributed string через `Text(AttributedString(attributed))` или вставить `Image(decorative: cgImage, scale: 1.0)` прямо в `Text`, если приблизительного выравнивания достаточно.
Для точной базовой линии используйте attachment.

## OpenHarmony ArkUI

ArkUI поддерживает inline формулы через `Text` и `ImageSpan`.
Масштабируйте метрики `layout` на `pxPerEm` и поднимайте span на descent формулы через `baselineOffset`.
Полный пример `Text` и `ImageSpan` вместе с доступностью смотрите в разделе [Встроить в OpenHarmony](../embed-on-openharmony/).

## SkParagraph и Flutter-хосты

SkParagraph и Flutter отвечают за шейпинг абзаца, переносы строк и геометрию placeholder-ов.
Mathwright выдаёт коробку формулы и команды её отрисовки, а не движок абзацев.

Для inline placeholder используйте эти значения:

```text
widthPx = metrics.width * pxPerEm
heightPx = (metrics.ascent + metrics.descent) * pxPerEm
baselineFromTopPx = metrics.ascent * pxPerEm
```

Создайте placeholder-run в SkParagraph с такой шириной и высотой и выравниванием по базовой линии.
Через поле смещения базовой линии API поместите базовую линию формулы на базовую линию окружающего текста.
Если API отсчитывает смещение от нижнего края placeholder, передайте `metrics.descent * pxPerEm`.
Если отсчёт идёт от верхнего края, передайте `baselineFromTopPx`.
После вёрстки абзаца найдите прямоугольник placeholder и нарисуйте формулу там через Skia и `sceneToCommands` или вставьте заранее отрисованный `renderRgba` bitmap.
Для display формулы используйте отдельный блок абзаца или линейный placeholder, а центрирование, отступы и номера уравнений оставьте хосту.

Тот же контракт подходит другим paragraph-движкам, которые принимают inline placeholder-коробки:

- измерьте одну формулу в `em`.
- масштабируйте коробку на `pxPerEm`.
- выровняйте базовую линию формулы с базовой линией текста.
- нарисуйте формулу в прямоугольнике placeholder или вставьте её как image span.
- отдайте переносы строк, bidi, выравнивание и выделение текста paragraph-движку.

Mathwright не реализует paragraph composer, Markdown-токенайзер и документный движок вёрстки.
Эти слои собирают формулы через `layout`, `measure`, `renderSvg`, `renderRgba`, `sceneToCommands` и API абзацев хоста.
