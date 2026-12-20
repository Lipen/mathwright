---
title: Первая формула
description: Отрендерить формулу TeX в SVG через CLI Mathwright.
---

В этом коротком уроке мы соберём формулу из исходного текста в векторный SVG со встроенным шрифтом Latin Modern Math.

## Собрать SVG из формулы

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg formula.svg
```

CLI уже содержит Latin Modern Math, поэтому команда работает сразу после клонирования репозитория, без настройки шрифтов.
Получается самодостаточный SVG: его контуры построены из той же Scene, что используется для PDF, PNG и Canvas.

## Другой входной формат

Флаг `--format` выбирает один из пяти входных форматов.

```sh
cargo run -p mathwright-cli -- render 'root(3, x^3 + y^3)' --format typst-math --display --svg typst-root.svg
cargo run -p mathwright-cli -- render '{a+b}/c' --format unicodemath --display --svg fraction.svg
```

Неподдерживаемый синтаксис возвращает стабильный код, байтовое смещение и понятное сообщение вместо частичного дерева.

## Что дальше

- В [справочнике по входным форматам](../../reference/input-formats/) описаны поддерживаемые конструкции и коды ошибок.
- Откройте [Playground](../../../../playground/), чтобы сравнить TeX и Typst math в браузере.
