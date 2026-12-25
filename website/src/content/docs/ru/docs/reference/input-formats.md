---
title: "Справочник по входным форматам"
description: "Mathwright разбирает шесть версионированных входных форматов в один канонический MathIrDocument."
---

Mathwright разбирает шесть входных форматов в один канонический [`MathIrDocument`](../schemas/).
Каждый frontend реализует трейт `Frontend` из `mathwright-input`.
Трейт живёт в крейте, который зависит только от `mathwright-ir` и библиотек сериализации.
Frontend-ы никогда не читают шрифты, вёрстку, Scene или платформы.

## Идентификаторы и версии входов

Каждый входной формат имеет стабильный идентификатор вида `<format>/1`.
Версия меняется только при удалении синтаксической формы или смене её смысла.
Добавление команды, элемента или конструкции без изменения смысла существующих остаётся в пределах `/1`.

| Идентификатор формата | Версия | Статус | Точка входа | Профиль в capabilities |
|---|---|---|---|---|
| `tex` | `tex/1` | Поддерживается | `TexFrontend` | `default, strict, all` |
| `ast-json` | `ast-json/1` | Поддерживается | `AstJsonFrontend` | строгий конверт с core-узлами Math IR |
| `mathml` | `mathml/1` | Поддерживается | `MathMlFrontend` | подмножество MathML Core |
| `unicodemath` | `unicodemath/1` | Поддерживается | `UnicodeMathFrontend` | подмножество UnicodeMath и ASCII-совместимой нотации |
| `typst-math` | `typst-math/1` | Поддерживается | `TypstMathFrontend` | подмножество Typst math |
| `omml` | `omml/1` | Поддерживается | `OmmlFrontend` | отдельное подмножество OMML |
| `auto` | явный режим | Явный режим | `parse_auto` | автоматическое определение |

`omml` также принимает псевдонимы `omml-xml` и `ooxml-math`.
`mathml` принимает псевдонимы `math-ml` и `mml`, `unicodemath` принимает `unicode-math`, а `typst-math` принимает `typst`.
Выбор формата явный в Rust через `InputFormat`, в CLI через `--format` и в опциях запроса хостов.
Все удобные API и CLI по умолчанию используют `tex`, потому что TeX является эталонным авторским входом.
`auto` используется только при явном выборе.
Явный `format` никогда не запускает автоопределение, а каждый результат разбора сообщает выбранный формат.
Запросы с неподдерживаемой версией вроде `tex/2` или `typst-math/3` возвращают явную ошибку версии вместо частичного разбора.

Автоопределение проверяет форматы в фиксированном контрактном порядке `ast-json`, `mathml`, `omml`, `tex`, `typst-math`, `unicodemath`.
Побеждает первая сработавшая проверка, и результат всегда содержит выбранный формат.

| Порядок проверки | Выбранный формат | Правило |
|---|---|---|
| 1 | `ast-json` | Вход без ведущих пробелов начинается с `{` |
| 2 | `mathml` | Корневой XML-элемент это `<math>` |
| 3 | `omml` | Корневой XML-элемент это `oMath` или `oMathPara` в пространстве имён OOXML Math |
| 4 | `tex` | Вход без ведущих пробелов содержит обратный слэш control sequence |
| 5 | `typst-math` | Вход это пара `$...$` или начинается с поддерживаемого вызова Typst вроде `sqrt(...)` или `root(...)` |
| 6 | `unicodemath` | Вход содержит маркеры UnicodeMath, греческие буквы или надстрочные символы |
| нет | ошибка | Стабильный код `auto_format_ambiguous` со списком проверенных проб |

## Контракт frontend-а

`ParsedInput` содержит следующие поля.

- `schema_version` равен `parsed-input/1`.
- `format` сообщает выбранный идентификатор формата.
- `document` это провалидированный канонический `MathIrDocument`.
- `diagnostics` содержит структурированные диагностики, включая предупреждения о потерях.
- `source_map` зеркалирует каждый узел IR, который несёт span исходника.

Rust-структура `ParsedInput` также хранит производный вектор `losses` для вызовов внутри процесса, и это поле не сериализуется на проводе.
На проводе каждая явная потеря это предупреждающий `Diagnostic` с `details.loss` и необязательным `path` верхнего уровня.

Каждый frontend сообщает `FrontendCapabilities` с поддерживаемыми версиями, именем профиля, поддерживаемыми конструкциями, известными неподдерживаемыми конструкциями, политикой неизвестных атрибутов, словарём кодов потерь, лимитом входных байтов и лимитом глубины.
Эти значения попадают в `capabilities.inputs` вместе с активной версией формата.
TeX-профили `default`, `strict` и `all` это профили одной версии формата `tex/1`, а не разные версии.
`ParseOptions` несёт флаг `display` корня, а request-scoped TeX-преамбулы приходят через общие опции запроса.
`InputLimits` ограничивает входные байты, глубину рекурсии парсера, число узлов IR, глубину IR, размер source map и размеры сетки.
Frontend-ы не выделяют неограниченные структуры сверх этих лимитов.

## Семантика NodeKind и presentation hints

`NodeKind` описывает математический смысл, `Presentation` описывает общие подсказки отображения, а геометрия вёрстки живёт в layout-примитивах.
Такое разделение освобождает семантический IR от TeX-специфичных имён полей.
`Fraction` несёт только семантику числителя и знаменателя.
Видимость линии, толщина и display-стиль хранятся в `Presentation.bar`, `Presentation.thickness` и `Presentation.display`.
Биномиальные коэффициенты выражаются как `Fenced(Fraction)` с `Presentation.bar = false` на этапе lowering frontend-а, а `Fraction` больше не хранит левый и правый разделители.
`Grid` сохраняет семантические `kind`, `columns`, `rows` и `augment`, а промежутки строк и столбцов и направление cases хранятся в `Presentation.row_gap`, `Presentation.column_gap` и `Presentation.reverse`.
`Strike` сохраняет семантическое зачёркнутое тело, а длина диагонали, инверсия, перекрестие, угол, ширина и цвет хранятся в `Presentation`.
`Fenced` и `Delimiter` сохраняют структуру разделителей, а подсказки растяжения и размера хранятся в `Presentation.stretch`, `Presentation.delimiter_size`, `Presentation.size` и `Presentation.horizontal`.
`Text` хранит текст, а стиль shaping хранится в `Presentation.text_style` и необязательных стилевых узлах.
`Accent`, `Brace`, `Over`, `Under` и `Attach` сохраняют вложения, а подсказки геометрии и масштаба хранятся в `Presentation`.
`Style`, `SizeMode` и `Color` остаются явными узлами для TeX-совместимого наследования стиля, а другие виды узлов не дублируют эти подсказки в семантических полях.
`extensions` хранит только редкие данные конкретного frontend-а или layout, не общие для двух и более frontend-ов, и каждое пространство имён документировано.
Новый `NodeKind` не добавляется, если конструкцию можно выразить композицией, presentation hints, layout-примитивами или пространством имён расширений.

Каждый семантический узел, для которого исходный формат даёт позицию, несёт `span` и соответствующую запись `source_map`.
Унаследованные или синтезированные узлы явно определяют свой span от родительского узла, и у каждого frontend-а есть тесты полноты source map.
`SourceIndex` переводит UTF-8 байтовое смещение в 1-based строку и колонку по скалярным значениям Unicode.

## Модель диагностики и потерь

Все ошибки frontend-ов используют `diagnostic/1` со стабильным `code`, `stage`, `severity`, `message`, необязательными байтовым `span`, 1-based `line` и `column`, необязательными `format` и `path`, и структурированным `details`.
Данные команды, лимита ресурса и отсутствующего глифа живут в `details`, включая `command`, `limit_name`, `limit`, `actual`, `glyph_font`, `glyph_code_point` или `glyph_id` или `glyph_name`, и `context`.
Байтовые смещения относятся к исходному буферу входа.
Пути AST JSON, MathML и OMML используют косую черту как JSON Pointer или путь элемента.

Классы потерь зафиксированы контрактом.

| Класс | Значение |
|---|---|
| `unsupported_construct` | Конструкцию нельзя представить, и она отклоняется |
| `dropped_attribute` | Распознанный атрибут не представлен в Math IR |
| `approximated_hint` | Подсказка или псевдоним заменены нейтральным приближением |
| `defaulted_style` | Отсутствующий стиль получает детерминированное значение по умолчанию |
| `text_fallback` | Конструкция сводится к тексту с явным предупреждением |
| `extension_ignored` | Неизвестное расширение игнорируется по правилам формата |

Неподдерживаемые конструкции по умолчанию являются ошибками.
Приближение с потерей допускается только с явной записью потери и предупреждающей диагностикой.
Потеря становится предупреждающим `Diagnostic` со `stage` `input`, `severity` `warning`, выбранным `format`, `details.loss` с классом потери и `path` верхнего уровня при наличии структурированного пути.

## TeX

TeX-frontend принимает версию `tex/1` и поддерживает практическое подмножество, описанное в [справочнике по TeX](../tex-subset/).
Профиль `default` включает выбранные привязки `amsmath` и `mathtools`, `strict` оставляет только базовое подмножество, а `all` включает все встроенные привязки, включая opt-in declarations.
Неизвестные команды и окружения возвращают `MathwrightError::Unsupported` с именем команды и байтовым смещением.
Новые TeX-конструкции сохраняют spans исходника в Math IR и записях source map.
TeX-макросы, пакеты, файловый ввод и примитивы программирования TeX явно не поддерживаются.
Ограниченные преамбулы с `\newcommand`, `\renewcommand`, `\providecommand`, последовательными параметрами `\def` и `\DeclareMathOperator` передаются через опции запроса или преамбулу движка.
Внутренний AST TeX-парсера остаётся приватным для крейта `mathwright-input` и никогда не становится публичным Math IR.

## AST JSON

AST JSON это программный вход со строгой схемой `ast-json/1`.
Он оборачивает канонические узлы Math IR в конверт, где неизвестные поля на уровне конверта, узла, presentation, span и kind запрещены, если они не находятся внутри `extensions`.

```json
{
  "input_schema": "ast-json/1",
  "display": false,
  "expression": {
    "id": 0,
    "kind": {
      "type": "fraction",
      "numerator": {
        "id": 1,
        "kind": { "type": "identifier", "text": "a", "variant": "normal", "role": "ordinary" }
      },
      "denominator": {
        "id": 2,
        "kind": { "type": "identifier", "text": "b", "variant": "normal", "role": "ordinary" }
      }
    },
    "presentation": { "bar": true }
  },
  "source_map": [],
  "diagnostics": [],
  "metadata": { "display": false },
  "extensions": {}
}
```

Конверт требует `input_schema` и `expression` и поддерживает необязательные `display`, `source_map`, `diagnostics`, `metadata` и `extensions`.
`display` в строгой схеме это boolean или `null`.
Каждый узел требует `id` и `kind` и принимает необязательные `presentation`, `span` и `extensions`.
Presentation hints используют общие поля `Presentation`, перечисленные выше.
Неподдерживаемые версии конверта возвращают `ast_json_unsupported_version`.
Неизвестные поля возвращают `ast_json_unknown_field` с JSON-путём, а некорректный JSON возвращает `ast_json_syntax` с байтовым смещением.
Версия входной схемы `ast-json/1` независима от версии схемы Math IR [`math-ir/1`](../schemas/).

## Подмножество MathML Core

MathML-frontend принимает presentation-элементы MathML Core и преобразует их в нейтральные узлы Math IR и presentation hints.
Он не реализует CSS, JavaScript, DOM-события, внешние ресурсы, DTD-сущности или content MathML.

| Элемент | Отображение |
|---|---|
| `math` | Корневой `Row`, `display` в metadata и presentation hints корня |
| `mrow` | `Row`, fenced-шаблоны становятся `Fenced`, `Grid` или биномиальным `Fenced(Fraction)` |
| `mi` | `Identifier`, многосимвольный normal `mi` становится `OperatorName` |
| `mn` | `Number` |
| `mo` | `Operator`, `LargeOperator` или `Delimiter` |
| `mtext` | `Text` |
| `mspace` | `Space` |
| `mfrac` | `Fraction` с `Presentation.bar`, `Presentation.thickness` и `Presentation.display`, scriptlevel оборачивает `SizeMode`, а совпадающие `numalign` и `denalign` задают `Presentation.align` |
| `msqrt` | `Radical` без степени |
| `mroot` | `Radical` со степенью |
| `msup`, `msub`, `msubsup` | `Scripts` с автоматическим размещением сторон |
| `munder`, `mover`, `munderover` | `Scripts`, `Over`, `Under` или `Accent` в зависимости от базы и атрибутов |
| `mtable`, `mtr`, `mtd` | `Grid` с видами matrix, array, cases или aligned и промежутками `Presentation` |
| `semantics`, `annotation` | `Group` с сохранённым расширением `mathml.annotation` |
| `mstyle` | `Frame` для `mathbackground`, `SizeMode`, `Color` или `Style` |
| `mphantom` | `Phantom` |
| `mpadded` | `Smash` при нулевой высоте или глубине |
| `mmultiscripts` | `Attach` с парами postscript и prescript, включая `<none/>` и пустые слоты скриптов |
| `menclose` | `Frame` для `box`, `Strike` для `updiagonalstrike`, `downdiagonalstrike` и их комбинации, а `updowndiagonalstrike` как legacy-псевдоним для обоих |

Поддерживаемые атрибуты: `mathvariant`, `displaystyle`, `scriptlevel`, `stretchy`, `symmetric`, `largeop`, `movablelimits`, `accent`, `accentunder`, `linethickness`, `columnalign`, `rowalign`, `numalign`, `denalign`, `fence`, `separator`, `lspace`, `rspace`, `form`, `width`, `height`, `depth`, `notation`, `encoding`, `display`, `mathcolor`, `mathbackground` и `xmlns`.
Совпадающая пара `numalign` и `denalign` отображается в выравнивание дроби, а несовпадающий или односторонний атрибут сообщает `dropped_attribute`.
Внутренние `<mo fence="true" stretchy="true">` внутри fenced `<mrow>` становятся средними разделителями `Fenced`.
Неизвестные элементы возвращают `mathml_unknown_element`.
Неизвестные атрибуты возвращают `mathml_unknown_attribute`.
Некорректный XML, неизвестные сущности и неподдерживаемые объявления возвращают стабильные коды `mathml_*` с байтовыми смещениями.
Именованные толщины линий возвращают `approx_hint`, а проигнорированное выравнивание строк или метаданные оператора возвращают `dropped_attribute`.

## Подмножество OMML

OMML-frontend разбирает один отдельный XML-фрагмент, корнем которого является `m:oMath` или `m:oMathPara` в пространстве имён OOXML Math `http://schemas.openxmlformats.org/officeDocument/2006/math`.
Идентификатор формата `omml`, версия `omml/1`, а `InputFormat::parse` также принимает `omml-xml` и `ooxml-math`.
Принимается любой префикс или пространство имён по умолчанию, когда URI совпадает.
Объявления пространств имён на корне и вложенных элементах нормализуются без изменения байтовых spans.
XML-декларация, пробелы, комментарии и инструкции обработки до и после корня игнорируются.
DTD-объявления, объявления сущностей, внешние сущности и сетевой доступ отклоняются с `omml_unsupported`.
Некорректный XML, несогласованные закрывающие теги, дублирующиеся атрибуты и необъявленные префиксы возвращают `omml_syntax`.
Корректный корень в другом пространстве имён возвращает `omml_unsupported`.
Корень в пространстве имён OMML, который не является `oMath` или `oMathPara`, возвращает `omml_invalid_structure`.
Корень `m:oMathPara` ставит `metadata.display` в `true`, а голый `m:oMath` использует `ParseOptions.display`.
Параграф может содержать один `m:oMath`, а несколько дочерних `m:oMath` объединяются в один ряд с потерей `dropped_document_hint`.
Автоопределение выбирает `omml` только для однозначного корня `oMath` или `oMathPara` в пространстве имён OMML и никогда не угадывает `omml` для обычного XML.

| Элемент OMML | Отображение в Math IR |
|---|---|
| `m:oMath`, `m:oMathPara` | Корневой `Row`, `display` в metadata и возможная потеря абзаца |
| `m:e`, `m:num`, `m:den`, `m:sub`, `m:sup`, `m:deg`, `m:fName`, `m:lim` | `Row` аргумента с возможной потерей ведущего `m:argPr` и необязательной подсказкой `m:ctrlPr` |
| `m:r`, `m:t`, `m:rPr` | `Identifier`, `Number`, `Operator`, `LargeOperator`, `OperatorName` или `Text` со стилем run |
| `m:f`, `m:fPr`, `m:num`, `m:den` | `Fraction` с подсказками линии, толщины и display в `Presentation` и явными потерями для неподдерживаемых форм линии |
| `m:sSup`, `m:sSub`, `m:sSubSup`, `m:sPre` | `Scripts`, размещение pre-script сообщается как потеря |
| `m:rad`, `m:radPr`, `m:deg`, `m:degHide` | `Radical` с необязательной степенью |
| `m:d`, `m:dPr`, `m:begChr`, `m:endChr`, `m:sepChr`, `m:grow` | `Fenced` или `Grid` с разделителями матрицы вокруг `m:m` |
| `m:nary`, `m:naryPr`, `m:chr`, `m:limLoc`, `m:subHide`, `m:supHide`, `m:grow` | `LargeOperator` и `Scripts` с последующим операндом |
| `m:func`, `m:fName`, `m:limLow`, `m:limUpp`, `m:argPr` | Ряд из имени функции и операнда, `Scripts` с принудительными лимитами или `Under` и `Over` |
| `m:acc`, `m:accPr`, `m:bar`, `m:barPr`, `m:groupChr`, `m:groupChrPr` | `Accent`, `Brace` для поддерживаемых символов группы |
| `m:box`, `m:borderBox`, `m:phant`, `m:phantPr` | Тело, `Frame` или `Phantom` с визуальными потерями для лишних свойств |
| `m:m`, `m:mr`, `m:e` | `Grid` с `GridKind::Matrix` и необязательными выравниваниями столбцов `m:mcs` |
| `m:eqArr`, `m:e` | `Grid` с `GridKind::Aligned` и одной ячейкой на строку уравнения |

Свойства run отображают значения `m:sty` `p`, `b`, `i` и `bi` в обычный, жирный, курсив и жирный курсив.
Значения `m:scr` `roman`, `script`, `fraktur`, `double-struck`, `sans-serif` и `monospace` отображаются в `MathVariant`, а комбинации без точного варианта сообщают `approximated_style`.
`m:nor` и `m:lit` выдают `Text` со стилем жирного, курсива или моно через `Presentation.text_style`.
`m:brk`, `m:aln` и `m:ctrlPr` сообщаются как `dropped_document_hint`.
Форматирование WordprocessingML `w:rPr` внутри OMML-run или свойства принимается только как потеря `dropped_document_hint`.
Неизвестные атрибуты и визуальные свойства, не влияющие на смысл, сообщаются как `dropped_visual_property`.
Каждый порождённый узел IR несёт байтовый span в исходном XML, когда присутствует элемент, и каждый узел со span имеет запись source map.
Неизвестные символы внутри `m:t` возвращают `omml_unsupported` вместо угадывания.

### Правила map-or-reject для OMML

| Элемент OMML | Решение | Отображение в Math IR | Потери и ошибки |
|---|---|---|---|
| `m:groupChr` | Отображается для поддерживаемых символов и позиций | `Accent` с `StretchAbove` или `StretchBelow` для скобок и оболочек либо `Brace` для фигурных скобок сверху или снизу | Неизвестный `m:chr`, неподдерживаемый `m:pos` и неподдерживаемый `m:vertJc` возвращают `omml_unsupported`, визуальные отличия дают `dropped_visual_property` |
| `m:limLow` | Отображается | `Scripts` с `LimitsPlacement::Forced` и подстрочным скриптом для операторов либо `Under` с ролью базы для обычных баз | Неверное число аргументов возвращает `omml_invalid_structure`, визуальные подсказки дают `dropped_visual_property` |
| `m:limUpp` | Отображается | `Scripts` с `LimitsPlacement::Forced` и надстрочным скриптом для операторов либо `Over` с ролью базы для обычных баз | Те же правила структуры и потерь, что у `m:limLow` |
| `m:bar` | Отображается | `Accent` с `Overline` для `pos="top"` и `Underline` для `pos="bot"` | Неизвестный `m:barPr/m:pos` возвращает `omml_invalid_property`, визуальные подсказки дают `dropped_visual_property` |
| `m:borderBox` | Отображается с явными потерями | `Frame` вокруг тела | Отступы, фон, толщина и другие визуальные свойства вне `Frame` записываются как `dropped_visual_property`, варианты зачёркивания возвращают `omml_unsupported` |
| `m:eqArr` | Отображается | `Grid` с `GridKind::Aligned`, каждый `m:e` становится одной строкой с одной ячейкой | Свойства выравнивания и промежутков такие как `baseJc` дают `dropped_visual_property`, а неверная структура возвращает `omml_invalid_structure` |
| Неизвестный элемент OMML | Отклоняется | Нет | `omml_unsupported` с байтовым span и без угадывания |

Тип дроби `m:type` отображает `bar` в `Presentation.bar = true`, `noBar` в `Presentation.bar = false`, `skw` в прямую линию с потерей, а `lin` в приближение без линии с потерей.
N-арный `m:limLoc` по умолчанию равен `undOvr`, явный `undOvr` принудительно ставит лимиты сверху и снизу, явный `subSup` подавляет их, а отсутствующее значение использует автоматическое размещение с `limits_default = true`, при этом скрытые `m:subHide` и `m:supHide` удаляют соответствующий скрипт.
Разделители `begChr` и `endChr` принимают пустые значения для невидимых разделителей, а `grow="0"` выбирает разделитель фиксированного размера.
Число столбцов и выравнивания `m:mcs` заполняют `Grid.columns`, а подсказки промежутков и заглушек дают потери.
Phantom `show` по умолчанию включён, поэтому отсутствующий `m:show` оставляет базу видимой как группу.
Когда `m:show` выключен, отсутствие нулевых флагов даёт скрытый `Phantom` полного размера, один `zeroWid` даёт `PhantomMode::Vertical`, а оба `zeroAsc` с `zeroDesc` дают `PhantomMode::Horizontal`.
Комбинация всех нулей, частичное вертикальное скрытие и `transp` приближаются с явными потерями, когда Math IR не может представить точные размеры.
Пустые аргументы, отсутствующие обязательные дочерние элементы и неверный порядок детей возвращают `omml_invalid_structure`.
Ошибки лимитов IR или валидации возвращают `resource_limit` с контекстом OMML или `omml_ir_invalid`.
Диагностики OMML используют коды `omml_syntax`, `omml_invalid_structure`, `omml_unsupported`, `omml_invalid_property` и `omml_ir_invalid` со стадией `input`, форматом `omml` и байтовыми spans.
Коды потерь OMML: `dropped_visual_property`, `approximated_style` и `dropped_document_hint`.

## Подмножество UnicodeMath

UnicodeMath принимает версию `unicodemath/1` как компактный вход для чатов, заметок и вывода моделей.
Поддерживаемое подмножество описано ниже и намеренно меньше полного UnicodeMath.

| Конструкция | Синтаксис | Math IR |
|---|---|---|
| ASCII-буквы | `x`, `abc` | Односимвольные идентификаторы курсивом, разделяются, если не имя функции |
| Греческие буквы | `α`, `π` | Идентификаторы с обычным вариантом |
| Цифры | `1`, `2` | Один узел `Number` на цифру |
| Бинарные и отношенческие операторы | `+`, `−`, `-`, `=`, `≤`, `→`, `×`, `·` | `Operator` с нейтральной ролью |
| Символы отношений расширения | `≔`, `≕`, `∷` | `Operator` с ролью `Relation` из встроенной батареи mathtools |
| ASCII-псевдонимы | `<=`, `>=`, `!=`, `->`, `<-`, `=>`, `*` | Нормализованный символ плюс потеря `approx_hint` |
| Группировка | `{a+b}` | Невидимая группирующая `Row` |
| Дроби | `{a+b}/c`, `a/b` | `Fraction` с `Presentation.bar = true`, операнды заворачиваются в ряды |
| Скрипты | `x_i^2`, `x^{n+1}`, `x₁²`, `x⁰⁻¹` | `Scripts`, верхние и нижние индексы Unicode нормализуются в ASCII |
| Радикалы | `√x`, `√(x+1)`, `√[3]{x}` | `Radical`, подкоренное выражение в скобках поглощает группирующие скобки |
| Скобки | `(a+b)`, `[a+b]`, `|x|` | `Fenced` с автоматическими разделителями |
| Крупные операторы | `∑`, `∏`, `∐`, `∫`, `∬`, `∭`, `∮` | `LargeOperator` |
| Имена функций и пределов | `sin`, `cos`, `log`, `lim`, `max`, `det` и подобные | `OperatorName` |
| Матрицы | `■(a&b@c&d)` | `Grid` с `GridKind::Matrix` |

`/` связывает сильнее аддитивных операторов.
Цепочки дробей вроде `a/b/c` возвращают `unicodemath_ambiguous` и требуют явных фигурных скобок.
Деление через `/` с пустым числителем или знаменателем возвращает `unicodemath_missing_operand`.
Незакрытые фигурные скобки, квадратные скобки, круглые скобки и матрицы возвращают `unicodemath_unclosed`.
TeX control sequences отклоняются с `unicodemath_unsupported` и требуют явный `--format tex`.
Неизвестные символы возвращают `unicodemath_unknown_character` с байтовым смещением.
Нормализация ASCII-псевдонимов выдаёт предупреждающие диагностики `approx_hint` с `details.loss = "approximated_hint"`.

## Подмножество Typst math

Typst math принимает версию `typst-math/1` как закрытое подмножество Typst math mode, разбираемое напрямую в канонический Math IR без вызова компилятора Typst.
Парсер принимает необязательную одну внешнюю пару `$...$`, где пробелы внутри пары выбирают display-режим, и поддерживает дроби, корни, скрипты, штрихи, разделители, матрицы, векторы, cases, акценты, скобки, оболочки, вложения, stretch, middle-разделители, опции cancel, стили, цвета, cramped-размеры, опции сетки, текстовые прогоны и выровненные уравнения.
Встроенные символы отношений mathtools `≔`, `≕` и `∷` принимаются через общий registry расширений.
Литералы опций используют форму Typst `#` такую как `#true`, `#none`, `#left`, `#("[", "]")`, `#150%`, `#0.5em`, `#45deg`, `#red` и `#ff0000`.
Неподдерживаемые конструкции Typst падают со стабильными кодами `typst_*` вместо молчаливой потери.
Полные таблицы функций, опций, символов и ошибок смотрите в [справочнике по подмножеству Typst math](../typst-math-subset/).

## Матрица потерь

| Формат | Класс потери | Код | Триггер |
|---|---|---|---|
| `tex` | нет | нет | Неподдерживаемые конструкции являются жёсткими ошибками |
| `ast-json` | нет | нет | Неизвестные поля вне extensions являются жёсткими ошибками |
| `mathml` | `approximated_hint` | `approx_hint` | Именованный `linethickness`, корневой `mathvariant` |
| `mathml` | `dropped_attribute` | `dropped_attribute` | `rowalign`, несовпадающие или односторонние `numalign` и `denalign`, объединение ячеек, неиспользованные подсказки `<mo>` |
| `mathml` | `defaulted_style` | `defaulted_style` | Отсутствующий стиль получает детерминированное значение по умолчанию |
| `mathml` | `extension_ignored` | `extension_ignored` | Неизвестное расширение игнорируется по правилам формата |
| `unicodemath` | `approximated_hint` | `approx_hint` | ASCII-псевдонимы `<=`, `>=`, `!=`, `->`, `<-`, `=>` и `*` |
| `typst-math` | нет | нет | Неподдерживаемые конструкции и опции являются жёсткими ошибками |
| `omml` | `dropped_attribute` | `dropped_visual_property` | Непредставленные визуальные свойства Office, атрибуты и подсказки такие как `lin` и `skw` дроби, `grow` n-арного оператора, промежутки матрицы, свойства box и phantom |
| `omml` | `approximated_hint` | `approximated_style` | Комбинации script и style run без точного варианта Math IR |
| `omml` | `dropped_attribute` | `dropped_document_hint` | `m:ctrlPr`, Word `w:rPr`, выравнивание абзаца, объединённые `m:oMath`, разрывы run и подсказки выравнивания |

## Conformance-корпус и корпус ошибок

Общий conformance-корпус живёт в `crates/mathwright-input/tests/conformance.rs`.
Каждый случай связывает входы TeX, AST JSON, MathML, OMML и UnicodeMath, сравнивает нормализованные семантические деревья и проверяет ожидаемые диагностики потерь.
Случаи Typst math проверяются против эталонных случаев TeX в том же корпусе.
Случаи OMML покрывают run, дроби, скрипты, радикалы, разделители, n-арные операторы, функции, матрицы и отношения и проверяют, что чистые входы не дают предупреждений.
Нормализация сплющивает ряды с одним ребёнком и игнорирует spans исходника, metadata документа и карты расширений.
Корпус ошибок проверяет стабильные коды, стадии, байтовые смещения и структурированные пути для каждого frontend-а.
Тесты source map проверяют каждый узел со span для каждого frontend-а.
Property-тесты подают произвольные байты во все frontend-ы и проверяют, что ошибки никогда не паникуют, а разобранные документы всегда валидируются.
Fuzz-цели `fuzz_parse`, `fuzz_parse_tex`, `fuzz_parse_ast_json`, `fuzz_parse_mathml`, `fuzz_parse_unicodemath`, `fuzz_parse_typst_math` и `fuzz_parse_omml` зеркалируют тот же контракт.

## Лимиты

| Лимит | По умолчанию | Где применяется |
|---|---|---|
| `max_input_bytes` | 4096 | Проверка исходного входа до разбора формата |
| `max_recursion_depth` | 64 | Рекурсия TeX-парсера |
| `max_nodes` | 16384 | Число узлов IR после разбора плюс бюджеты элементов, атрибутов и текста OMML |
| `max_depth` | 64 | Глубина дерева IR и вложенности XML, OMML, UnicodeMath или Typst |
| `max_source_map_entries` | 4096 | Размер source map |
| `max_grid_rows` | 128 | Строки сетки |
| `max_grid_columns` | 128 | Столбцы сетки |

Ошибки лимитов возвращают код `resource_limit` с `limit_name`, `limit` и `actual` в `details`.
Хосты выбирают лимиты через именованные профили `default` и `untrusted` или переопределения лимитов на вызов, описанные в [справочнике по ошибкам и лимитам](../errors-and-limits/).
