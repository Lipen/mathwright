---
title: Первая формула
description: Отрендерить формулу TeX в SVG через CLI Mathwright.
---

Этот короткий урок проводит формулу от исходного текста до векторного SVG со встроенным шрифтом Latin Modern Math.

## Отрендерить формулу

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --svg formula.svg
```

CLI содержит Latin Modern Math, поэтому команда работает из свежего checkout без отдельной настройки шрифтов.
Результат представляет собой самодостаточный SVG, пути которого получены из той же Scene, что используют PDF, PNG и Canvas.

## Другой входной формат

Флаг `--format` выбирает один из пяти фронтендов.

```sh
cargo run -p mathwright-cli -- render 'root(3, x^3 + y^3)' --format typst-math --display --svg typst-root.svg
cargo run -p mathwright-cli -- render '{a+b}/c' --format unicodemath --display --svg fraction.svg
```

Неподдерживаемый синтаксис возвращает стабильный код, байтовое смещение и понятное сообщение вместо частичного дерева.

## Что дальше

- Прочитайте [справочник по входным форматам](../../reference/input-formats/) о подмножестве и кодах ошибок.
- Откройте [Playground](../../../../playground/), чтобы сравнить TeX и Typst math в браузере.
