---
title: "Разбиваемые inline-фрагменты формул"
description: "Передайте длинную inline-формулу внешнему движку абзаца как самодостаточные фрагменты с промежутками и приоритетами разрывов."
---

Движок абзаца хоста отвечает за перенос строк, выравнивание и растяжку.
Mathwright не выбирает строки абзаца, но умеет разбивать длинную inline-формулу на самодостаточные фрагменты, которые хост раскладывает по строкам.
Используйте `inlineFragments`, когда inline-формула не помещается в одну строку, а укладкой абзаца управляет хост.

Разбивается только корневой `Row`.
Дроби, радикалы, скрипты, разделители, окружения, акценты и текстовые вставки остаются атомарными, поэтому один фрагмент всё ещё может оказаться шире хоста.
Прозрачные корневые обёртки оформления вроде `\mathbf{...}` и `\color{...}{...}` разворачиваются, когда обёртка является единственным корневым атомом, поэтому корневой row всё равно разбивается.
Оформленная группа среди нескольких корневых атомов остаётся атомарной, потому что разбивается только корневой `Row`.
Хост сам решает, что делать с переполнением.
Ширина фрагмента `width` знаковая: явный отрицательный пробел вроде `\!` даёт фрагмент с отрицательной шириной, а общая `width` формулы зажимается в ноль, как в обычном layout.

## Форма результата

`inlineFragments` возвращает документ `inline-fragments/1`:

| Поле | Смысл |
|---|---|
| `width`, `ascent`, `descent` | Метрики всей формулы в корневых `em`, если поставить фрагменты последовательно |
| `fragments` | Упорядоченные самодостаточные фрагменты с локальными `width`, `ascent`, `descent`, `baseline`, необязательным source `span` и `paths` |
| `gaps` | Промежутки между соседними фрагментами с `after`, `width` и `break_before` |
| `warnings` | Нефатальные диагностики разбора и вёрстки |

JavaScript-хосты возвращают исходные `span` фрагментов в единицах UTF-16 и соответствующий `byte_span` в байтах UTF-8; C ABI и нативные JSON-результаты несут байтовые смещения UTF-8 в `span`.
Каждый путь фрагмента имеет форму элемента `draw-commands/1`: `d`, `fill`, `stroke` и `stroke_width`.
Пути заданы в корневых `em`, ось y направлена вниз от верхнего левого угла фрагмента, поэтому базовая линия находится на `baseline`, равном `ascent`.
`fill` и `stroke` содержат явный CSS hex-цвет, если у элемента Scene есть цвет, и `currentColor` для темы.
Хост умножает пути на свой `pxPerEm` и ставит верхний левый угол фрагмента в `baselineY - fragment.ascent * pxPerEm`.

`break_before` принимает значения `forbidden`, `allowed`, `good` или `priority`.
Разрыв перед верхнеуровневым отношением имеет `priority`, перед верхнеуровневым бинарным оператором имеет `good`, после неотрицательного явного `Space` имеет `allowed`.
Все остальные промежутки имеют `forbidden`.
Это намеренно отличается от штрафа TeX после отношения и оставляет операторы в начале перенесённой строки.
В TeX можно явно управлять следующей точкой разрыва: `\nobreak` запрещает её, а `\allowbreak` отмечает её как обычный допустимый разрыв.
Явная подсказка переопределяет автоматический приоритет промежутка перед следующим атомом.
Те же подсказки влияют на opt-in display-перенос.

Приоритеты разрывов не зависят от ширины абзаца и детерминированы для одного входа, шрифта, преамбулы, лимитов и версии layout.

## JavaScript

```js
const fragments = engine.inlineFragments(
  'a + b + c + d = e + f + g',
  'tex',
  { display: false },
);
```

Хост идёт по фрагментам и считает ширину текущей строки.
Когда следующий фрагмент не помещается, он выбирает промежуток, чей `break_before` подходит его политике, начинает новую строку с этого фрагмента и убирает ширину промежутка на границе строки.
Если допустимого разрыва перед переполнением нет, хост оставляет фрагмент в текущей строке или допускает горизонтальное переполнение.

```js
function breakLines(result, maxWidthEm, allowed) {
  const widths = result.fragments.map((fragment) => fragment.width);
  const gapWidths = result.gaps.map((gap) => gap.width);
  const lines = [];
  let start = 0;
  while (start < widths.length) {
    let end = start + 1;
    let width = widths[start];
    while (end < widths.length) {
      const gap = gapWidths[end - 1];
      if (width + gap + widths[end] > maxWidthEm) break;
      width += gap + widths[end];
      end += 1;
    }
    if (end === widths.length) {
      lines.push(result.fragments.slice(start));
      break;
    }
    let next = end;
    for (let candidate = end; candidate > start; candidate -= 1) {
      const gap = result.gaps[candidate - 1];
      if (allowed(gap.break_before)) {
        next = candidate;
        break;
      }
    }
    lines.push(result.fragments.slice(start, next));
    start = next;
  }
  return lines;
}
```

Живое демо доступно на `/demos/inline-fragments/` и `/ru/demos/inline-fragments/`.
В демо поверх полученных фрагментов работает небольшой paragraph-движок хоста.

## CLI и нативные хосты

Команда CLI `mathwright fragments` печатает тот же JSON-результат, а `--json` заворачивает его в `agent-response/1`.

```sh
mathwright fragments 'a + b + c + d = e' --json
```

Та же операция доступна как `inlineFragments` в WASM, Node и OpenHarmony, как `inline_fragments_json` в C++ и функция C ABI `mw_engine_inline_fragments_json`, как `inlineFragments` в JVM и Android и как `inlineFragments` в Apple Swift.
Все хосты отклоняют `wrapWidth` или `wrap_width` у этой операции, потому что fragment layout не зависит от display-переносов.
