---
title: Входные форматы
description: Сравнение TeX, Typst math, MathML Core, UnicodeMath и AST JSON.
---

Mathwright поддерживает пять входных форматов и приводит их к одному каноническому `MathIrDocument`.
Каждый фронтенд реализует трейт `Frontend` из `mathwright-input` и не зависит от шрифтов, вёрстки, Scene и платформ.

| Формат | Идентификатор | Точка входа | Примечание |
| --- | --- | --- | --- |
| Подмножество TeX | `tex` | `TexFrontend` | Эталонный вход и основа проверок совместимости |
| Подмножество Typst math | `typst-math` | `TypstMathFrontend` | Закрытое подмножество Typst math |
| AST JSON | `ast-json` | `AstJsonFrontend` | Версионированная программная обёртка |
| MathML Core | `mathml` | `MathMlFrontend` | Подмножество presentation MathML |
| UnicodeMath | `unicodemath` | `UnicodeMathFrontend` | Компактный UnicodeMath и ASCII-алиасы |

Формат выбирается явно в Rust через `InputFormat` и в CLI через `--format`.
В режиме `auto` распознаются только однозначные маркеры: при неопределённости возвращается ошибка `auto_format_ambiguous`, без угадывания.

## Контракт ошибок

Ошибка фронтенда содержит стабильный код `code`, понятное сообщение, необязательные `span` и `path`, а также выбранный формат.
Байтовые смещения указывают на исходный буфер.

<a id="loss-matrix"></a>

## Матрица потерь

| Формат | Класс потери | Код | Причина |
| --- | --- | --- | --- |
| `tex` | нет | нет | Неподдерживаемые конструкции считаются ошибками |
| `ast-json` | нет | нет | Неизвестные поля вне extensions считаются ошибками |
| `mathml` | `approximated_hint` | `approx_hint` | Именованная `linethickness`, корневой `mathvariant` |
| `mathml` | `dropped_attribute` | `dropped_attribute` | `rowalign`, объединение ячеек, неиспользуемые подсказки `<mo>` |
| `unicodemath` | `approximated_hint` | `approx_hint` | ASCII-алиасы `<=`, `>=`, `!=`, `->`, `<-`, `=>` и `*` |
| `typst-math` | нет | нет | Неподдерживаемые конструкции и опции считаются ошибками |

## Следующий шаг

Полный справочник с таблицами символов TeX и Typst math, описанием ошибок и матрицей потерь появится здесь после переноса документации.
