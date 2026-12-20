---
title: Входные форматы
description: Сравнение TeX, Typst math, MathML Core, UnicodeMath и AST JSON.
---

Mathwright разбирает пять входных форматов в один канонический `MathIrDocument`.
Каждый фронтенд реализует трейт `Frontend` из `mathwright-input` и не читает шрифты, layout, Scene или платформы.

| Формат | Идентификатор | Точка входа | Примечание |
| --- | --- | --- | --- |
| Подмножество TeX | `tex` | `TexFrontend` | Эталонный вход и база conformance |
| Подмножество Typst math | `typst-math` | `TypstMathFrontend` | Закрытое подмножество Typst math |
| AST JSON | `ast-json` | `AstJsonFrontend` | Версионированная программная обёртка |
| MathML Core | `mathml` | `MathMlFrontend` | Подмножество presentation MathML |
| UnicodeMath | `unicodemath` | `UnicodeMathFrontend` | Компактный UnicodeMath и ASCII-алиасы |

Формат выбирается явно в Rust через `InputFormat` и в CLI через `--format`.
Явный режим `auto` распознаёт однозначные маркеры и возвращает `auto_format_ambiguous` вместо угадывания при неопределённости.

## Контракт ошибок

Ошибки фронтендов содержат стабильный `code`, понятное сообщение, необязательный `span`, необязательный структурный `path` и выбранный `format`.
Байтовые смещения относятся к исходному буферу.

## Следующий шаг

Полный справочник, включая таблицы символов TeX и Typst math, детали ошибок и матрицу потерь, переезжает сюда на этапе переноса контента.
