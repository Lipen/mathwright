---
title: "Как пользоваться CLI Mathwright?"
description: "CLI отрисовывает формулы TeX, проверяет шрифты, сверяет эталонный корпус и собирает визуальные отчёты."
---

CLI отрисовывает формулы TeX, проверяет шрифты, сверяет эталонный корпус и собирает визуальные отчёты.
Запускайте зависящие от корпуса команды из корня репозитория либо явно передавайте пути `--dir`, `--file` и `--font` при запуске установленного бинарника из другого каталога.

## Установка

Установите CLI из crates.io.

```sh
cargo install mathwright-cli --locked
```

После этого вызывайте `mathwright` напрямую вместо `cargo run -p mathwright-cli --`.
Примеры ниже используют `cargo run`, чтобы работать и из checkout репозитория.

## Отрисуйте одну формулу во все форматы

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' \
  --display --size 32 \
  --svg out.svg --png out.png --pdf out.pdf --mathml out.mml --scene out.json
```

Выходы SVG, PNG, PDF, RGBA, Canvas и MathML используют один результат разбора и вёрстки. `--scene` сериализует второй результат `layout_request`, который обычно берётся из кэша вёрстки, если кэширование не отключено.
Флаг `--json` выводит ширину, подъём, спуск, число элементов и диагностику вместо записи SVG в stdout.
Потери описываются как предупреждающие диагностики с `details.loss` и необязательным `path` верхнего уровня.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/fraction-root-v2.svg" alt="Отрисованная формула: дробь a плюс b на c равна квадратному корню из x в квадрате плюс y в квадрате" loading="lazy" />
</figure>

## Используйте другой входной формат

`--format` выбирает `tex`, `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` или явный режим `auto` и по умолчанию равен `tex`.
Выбранный формат записывается в вывод `--json` и `--inspect`.
Используйте `--profile default|untrusted`, чтобы выбрать профиль лимитов до ужесточения отдельных флагов лимитов.
`--preamble <FILE>` устанавливает TeX-преамбулу на время выполнения текущей команды.

```sh
cargo run -p mathwright-cli -- render '{a+b}/c' --format unicodemath --svg fraction.svg
cargo run -p mathwright-cli -- render \
  '<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>' \
  --format mathml --inspect
cargo run -p mathwright-cli -- render 'root(3, x^3 + y^3)' --format typst-math --inspect
cargo run -p mathwright-cli -- render 'x <= 1' --format unicodemath --json
cargo run -p mathwright-cli -- render \
  '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>' \
  --format omml --inspect
```

`--inspect` выводит канонический Math IR, виртуальную модель, отчёт о шрифтах и диагностику в JSON без рендеринга.
Таблицы поддержки, матрицу потерь и коды ошибок форматов смотрите в [справочнике по входным форматам](../../reference/input-formats/).

## Как обрабатывать штрихи и кавычки?

Кавычки оболочки защищают обратные слэши и штрихи TeX.

```sh
cargo run -p mathwright-cli -- render "f'(x) = f''(x)" --display --pdf prime.pdf
```

Обёртка `render` в Justfile по той же причине использует позиционные аргументы shell-скрипта.

```sh
just render "f'(x) = f''(x)" /tmp/prime.pdf --display --size 32
```

## Выберите шрифт и цвет

```sh
cargo run -p mathwright-cli -- render '\mathbb{R}^n' \
  --font fonts/STIXTwoMath-Regular.otf --color '#0969da' --svg styled.svg
```

Без `--font` используется встроенный шрифт Latin Modern Math.
Без `--color` пути SVG и команды Canvas используют `currentColor` темы, а PNG, RGBA и PDF рисуют чёрным.

## Запишите данные Scene

```sh
cargo run -p mathwright-cli -- render '\int_0^1 x^2\,dx' --display --scene formula.json
cargo run -p mathwright-cli -- render '\int_0^1 x^2\,dx' --display --scene formula.mwsc
```

JSON удобно просматривать, а байты postcard детерминированы и подходят для хранения и хеширования.
Определения полей смотрите в [справочнике по формату Scene](../../reference/scene-format/).

## Проверьте шрифт и соберите подмножество

```sh
cargo run -p mathwright-cli -- verify-font fonts/latinmodern-math.otf
cargo run -p mathwright-cli -- verify-font /tmp/mathwrightlm-Subset.otf \
  --corpus tests/corpus --reference fonts/latinmodern-math.otf
```

Первая команда выводит константы `MATH` и растяжимые конструкции.
Вторая сравнивает подмножество шрифта с эталоном на всех формулах корпуса и завершается с кодом 1 при любом расхождении.
Команду `pyftsubset` смотрите в разделе [проверка подмножества шрифта](../verify-font-subsets/).

## Запустите корпус и визуальный отчёт

```sh
cargo run -p mathwright-cli -- corpus --parallel
cargo run -p mathwright-cli -- report --out target/mathwright-report.html
```

Откройте `target/mathwright-report.html` в браузере, чтобы посмотреть каждую формулу как встроенный SVG.
Флаг `--limit 24` ограничит вывод небольшой выборкой.

## Обновляйте эталонные снимки осознанно

```sh
cargo run -p mathwright-cli -- golden
cargo run -p mathwright-cli -- golden --update
```

После `--update` всегда просматривайте дифф снимков.
Неожиданные визуальные изменения должно объяснять изменение вёрстки, а не слепое обновление снимков.

## Используйте рецепты Justfile

```sh
just --list
just render '\frac{a}{b}' /tmp/formula.svg --display
just render '\sum_{i=1}^{n} i' /tmp/sum.pdf --display
just report
```

Все рецепты перечислены в [справочнике рецептов Just](../../contributing/just-recipes/).
Точные флаги и коды выхода смотрите в [справочнике CLI](../../reference/cli/).
