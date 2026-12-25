---
title: "Урок: первая формула в Mathwright"
description: "В этом уроке вы соберёте CLI, отрисуете дробь в SVG и PNG, посмотрите её MathML и встроите движок в небольшую программу на Rust."
---

В этом уроке вы соберёте CLI, отрисуете дробь в SVG и PNG, посмотрите её MathML и встроите движок в небольшую программу на Rust.

## 1. Соберите рабочее пространство

```sh
cargo build --release
```

Бинарник CLI находится в `target/release/mathwright`.
Он содержит Latin Modern Math по умолчанию, поэтому путь к шрифту указывать не нужно.

## 2. Отрисуйте первую формулу в SVG

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' --display --size 32 --svg /tmp/formula.svg
```

Откройте `/tmp/formula.svg` в браузере.
SVG самодостаточен и использует только элементы `<path>` и `<rect>`.
Текст никогда не выводится как `<text>`, поэтому шрифты просмотрщика не могут изменить вёрстку.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/fraction-root-v2.svg" alt="Отрисованная формула: дробь a плюс b на c равна квадратному корню из x в квадрате плюс y в квадрате" loading="lazy" />
</figure>

## 3. Отрисуйте растровое изображение

```sh
cargo run -p mathwright-cli -- render '\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}' --display --size 40 --png /tmp/formula.png
```

PNG создаёт tiny-skia через растровый бэкенд.
Одну и ту же Scene можно отрисовать в любом размере без повторного расчёта вёрстки.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/sum-v2.svg" alt="Отрисованная формула: сумма i в квадрате от i равно 1 до n равна n умножить на n плюс 1 умножить на 2n плюс 1 делить на 6" loading="lazy" />
</figure>

## 4. Экспортируйте MathML, PDF и данные Scene

```sh
cargo run -p mathwright-cli -- render 'E = mc^2' --mathml /tmp/formula.mml --pdf /tmp/formula.pdf --scene /tmp/formula.json
```

[JSON Scene](../../reference/scene-format/) содержит идентификаторы глифов, линейки и пути в `em`.
Файл MathML представляет собой элемент MathML Core `<math>` для доступности.
PDF представляет собой самодостаточный векторный документ, пути которого совпадают с геометрией Scene.
Запустите `qpdf --check /tmp/formula.pdf`, чтобы проверить структуру файла.

## 5. Запустите эталонный корпус и визуальный отчёт

```sh
cargo run -p mathwright-cli -- golden
cargo run -p mathwright-cli -- corpus --parallel
cargo run -p mathwright-cli -- report --out /tmp/mathwright-report.html
```

`golden` сравнивает снимки Scene JSON и SVG в `tests/corpus/snapshots`. `corpus` верстает каждую формулу и сообщает количество элементов. `report` записывает самодостаточную HTML-страницу со всеми формулами для визуальной проверки.

## 6. Встройте движок в Rust

Добавьте `mathwright` в проект и один раз зарегистрируйте шрифт.

```rust
use std::sync::Arc;
use mathwright::{Engine, LayoutOptions};

fn main() -> Result<(), mathwright::MathwrightError> {
    let mut engine = Engine::new();
    let data: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf").unwrap());
    let id = engine.register_math_font("lm-math", data)?;
    engine.set_default_math_font(id)?;
    let output = engine.layout(r"\frac{a+b}{c}", LayoutOptions { display: true })?;
    println!("width = {:.3} em", output.scene.width);
    Ok(())
}
```

`output.scene` представляет собой простую структуру данных: её можно кэшировать, сериализовать или передать любому бэкенду.

## Куда двигаться дальше?

- Нужны все флаги CLI?
  Читайте [справочник по CLI](../../reference/cli/).
- Нужно проверить изменение?
  Читайте [проверку рендеринга](../../how-to/verify-rendering/).
- Нужна SVG в сервисе на Rust?
  Читайте [встраивание в Rust](../../how-to/embed-in-rust/).
- Нужен заголовок C?
  Читайте [встраивание через C ABI](../../how-to/embed-via-c-abi/).
- Нужна обёртка для C++?
  Читайте [встраивание в C++](../../how-to/embed-in-cpp/).
- Нужен виджет для браузера?
  Читайте [рендеринг в вебе](../../how-to/render-on-the-web/).
- Нужен PDF?
  Читайте [экспорт формулы в PDF](../../how-to/export-pdf/).
- Нужно настольное приложение?
  Читайте [использование настольного просмотрщика](../../how-to/use-desktop-viewer/).
- Нужен плагин для OpenHarmony?
  Читайте [встраивание в OpenHarmony](../../how-to/embed-on-openharmony/).
