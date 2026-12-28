---
title: "Как экспортировать формулу в векторный PDF?"
description: "Mathwright отрисовывает Scene в одностраничный PDF через крейт mathwright-pdf."
---

Mathwright отрисовывает Scene в одностраничный PDF через крейт `mathwright-pdf`.
PDF по умолчанию состоит только из путей: глифы становятся залитыми векторными контурами, линейки превращаются в прямоугольники, штрихи становятся векторными путями.
Шрифты не встраиваются, текстовые объекты не создаются, поэтому браузеры и печатные инструменты воспроизводят ту же геометрию без установленных математических шрифтов.
Флаг `--pdf-text` (или `PdfOptions.text = PdfTextMode::Text`) добавляет слой Type3 с ToUnicode и ActualText для копирования и поиска без встраивания шрифтовых программ.
Заголовок документа по умолчанию совпадает с исходным текстом TeX, а для не-ASCII символов используется шестнадцатеричная запись UTF-16BE.

## В командной строке

```sh
cargo run -p mathwright-cli -- render '\frac{a+b}{c} = \sqrt{x^2 + y^2}' \
  --display --size 32 --pdf formula.pdf
```

Для PDF параметр `--size` задаёт точки на `em`.
Размер страницы подстраивается под формулу с полями 8 пунктов.
Используйте `--scene` или `--mathml` вместе с `--pdf`, чтобы экспортировать ту же вёрстку в других формах.
`--pdf-text` работает только вместе с `--pdf`, а без него вывод остаётся побайтово тем же path-only PDF.

<figure class="mw-formula">
  <img src="/mathwright/assets/examples/fraction-root-v2.svg" alt="Отрисованная формула: дробь (a плюс b), делённая на c, равна квадратному корню из (x в квадрате плюс y в квадрате)" loading="lazy" />
</figure>

## Из Rust

```rust
use mathwright::{Color, PdfOptions, PdfTextMode, render_pdf};

let pdf: Vec<u8> = render_pdf(&output.scene, engine.fonts(), &PdfOptions {
    pt_per_em: 24.0,
    padding_pt: 12.0,
    default_color: Color::BLACK,
    background: Some(Color::rgb(255, 255, 255)),
    page_size: None,
    title: Some("Pythagorean identity".to_string()),
    precision_digits: 3,
    text: PdfTextMode::PathOnly,
})?;
std::fs::write("formula.pdf", pdf)?;
```

Укажите `page_size: Some([595.0, 842.0])` для формата A4 в пунктах.
При фиксированном размере страницы формула выравнивается по левому верхнему краю с отступом `padding_pt`.

## Из веб-плейграунда

Запустите `just playground`, чтобы собрать и обслужить подготовленную версию плейграунда.
Кнопка Download PDF в строке действий сохраняет PDF-документ, создаваемый по требованию вызовом `engine.renderPdf(tex, opts, ptPerEm)`.
Оставьте `Выделяемый текст PDF` выключенным для вывода только из путей или включите его, чтобы передать `pdfText: true` и добавить Type3-глифы с `ToUnicode` и корневым TeX `/ActualText`.

## Из настольного просмотрщика

Запустите `cargo run -p mathwright-viewer` и нажмите кнопку PDF в строке экспорта.
Просмотрщик записывает `formula.pdf` в настроенный каталог экспорта.

## Проверить результат

`qpdf --check` проверяет структуру PDF, а `pdfinfo` выводит метаданные и геометрию страницы.

```sh
qpdf --check formula.pdf
pdfinfo formula.pdf
```

Тесты крейта также автоматически запускают `qpdf --check`, если `qpdf` есть в `PATH`.

## Текстовый режим и экстракторы

Этот бэкенд рассчитан на одну формулу на страницу и выдаёт детерминированный векторный PDF.
Вывод только из путей сохраняет визуальную точность формул, а `PdfTextMode::Text` добавляет выделяемый текстовый слой.
Опция `PdfTextMode::Text` выводит ToUnicode из `Scene.text_runs` с запасным отображением из обратной cmap шрифта для непокрытых глифов и добавляет root TeX ActualText, но поведение экстракторов различается: `pdftotext` уважает ActualText, legacy PDF.js опирается на ToUnicode и игнорирует ActualText, а PyMuPDF обрабатывает ActualText нестабильно.
Для доступных формул используйте вывод MathML Core вместе с PDF и встраивайте его в документ хоста.
Для гарантированного Copy as TeX во всех браузерах дайте кнопку хоста на основе `exportText` в WASM, Node или OHOS, `getTeX()` у `<mathwright-formula>` или `to_tex_document` в Rust вместо опоры на извлечение текста из PDF.

## Встраивание в большой документ

PDF-бэкенд рисует одну формулу на одной странице.
Документный PDF-writer, который смешивает текст и множество формул, отвечает за компоновку страниц, порядок чтения, структуру tagged PDF и выделение между объектами.
Используйте `PdfTextMode::Text`, когда этот слой умеет применять `ActualText` и `ToUnicode` к формуле, или передайте корневой исходник и метаданные MathML Core в документный writer.
Mathwright даёт для такой композиции геометрию формулы, исходный текст, MathML Core, текстовые экспорты и выводы `speech/1`.
