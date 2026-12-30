---
title: "Справочник по входным форматам"
description: "Mathwright разбирает семь версионированных входных форматов в один канонический MathIrDocument."
---

Mathwright разбирает семь входных форматов в один канонический [`MathIrDocument`](../schemas/).
Каждый frontend реализует трейт `Frontend` из `mathwright-input`.
Трейт живёт в крейте, который зависит только от `mathwright-ir`, `mathwright-contract` и библиотек сериализации.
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
| `asciimath` | `asciimath/1` | Поддерживается | `AsciiMathFrontend` | базовое подмножество MathJax и ASCIIMathML |
| `auto` | явный режим | Явный режим | `parse_auto` | автоматическое определение |

`omml` также принимает псевдонимы `omml-xml` и `ooxml-math`.
`mathml` принимает псевдоним `mml`, `unicodemath` принимает `unicode-math`, `typst-math` принимает `typst`, а `asciimath` принимает `ascii-math` и `ascii_math`.
Выбор формата явный в Rust через `InputFormat`, в CLI через `--format` и в опциях запроса хостов.
Все удобные API и CLI по умолчанию используют `tex`, потому что TeX является эталонным авторским входом.
`auto` используется только при явном выборе.
Явный `format` никогда не запускает автоопределение, а каждый результат разбора сообщает выбранный формат.
Строки формата с суффиксами вроде `tex/2` или `typst-math/3` отклоняются как неизвестный входной формат. AST JSON сообщает о несовпадении версии ошибкой `ast_json_unsupported_version`.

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

`asciimath` доступен только явно и никогда не участвует в `auto`, потому что выражения вроде `(a+b)/c` или `x^2` невозможно отличить от обычного текста без неожиданных ложных срабатываний.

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

## Семантика узлов и представление

Math IR разделяет математический смысл формулы и её отображение. `NodeKind` хранит математическую структуру вроде дробей, сеток, разделителей, зачёркиваний, скриптов, акцентов и текста, а `Presentation` несёт общие подсказки: видимость и толщину линии, display-стиль, промежутки, растяжение и стиль shaping. Стиль, размер и цвет остаются явными узлами, поэтому унаследованный TeX-стиль доходит до вёрстки по порядку.

Каждый смысловой узел с позицией в исходнике несёт `span` и соответствующую запись `source_map`. `SourceIndex` переводит UTF-8 байтовое смещение в 1-based строку и колонку по скалярным значениям Unicode.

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
| Греческие буквы | `α`, `π` | Строчные идентификаторы курсивные, прописные прямые |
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

## Подмножество AsciiMath

AsciiMath принимает версию `asciimath/1` как практическое базовое подмножество MathJax и ASCIIMathML, разбираемое напрямую в канонический Math IR.
Формат доступен только при явном выборе и никогда не выбирается через `auto`, потому что выражения вроде `(a+b)/c` или `x^2` невозможно отличить от обычного текста.
Неизвестные буквенные слова разбиваются на односимвольные курсивные идентификаторы с предупреждением `identifier_split`, повторяя поведение переменных в MathJax вместо выдумывания новых имён.
Подмножество намеренно меньше полного JavaScript-парсера ASCIIMathML, а неподдерживаемые конструкции падают со стабильными кодами `asciimath_*`.

| Конструкция | Синтаксис | Math IR |
|---|---|---|
| Идентификаторы и числа | `x`, `ab`, `2.5` | Курсивные односимвольные идентификаторы, разбиение буквенных слов, один узел `Number` на числовой литерал |
| Греческие имена | `alpha`, `pi`, `Gamma`, `Omega` | Строчные идентификаторы курсивные, прописные прямые |
| Операторы и отношения | `+`, `-`, `*`, `**`, `***`, `xx`, `-:`, `+-`, `//`, `\\`, `setminus`, `<=`, `>=`, `!=`, `->`, `=>`, `<=>`, `in`, `sub`, `prop` | `Operator` с нейтральной бинарной ролью или ролью отношения |
| Скобки | `(a+b)`, `[a+b]`, `{a+b}`, `\|x\|`, `\|\|x\|\|`, `(:x:)`, `<<x>>`, `{:(a,b):}` | `Fenced` с видимыми или невидимыми разделителями |
| Дроби | `(a+b)/c`, `{a+b}/c`, `frac(a+b)(c)`, `binom(n)(k)` | `Fraction` с линией или биномиальный коэффициент в скобках без линии |
| Радикалы | `sqrt(x^2+1)`, `root(3)(x)` | `Radical` с необязательной степенью |
| Индексы и штрихи | `x_i^2`, `sum_(i=1)^n`, `f''(x)` | `Scripts` с нижним, верхним индексом или рядом штрихов |
| Большие операторы | `sum`, `prod`, `coprod`, `int`, `iint`, `iiint`, `oint` | `LargeOperator` с настройками пределов по умолчанию |
| Имена функций | `sin`, `cos`, `tan`, `log`, `ln`, `lim`, `max`, `min`, `det`, `gcd`, `mod` | `OperatorName` |
| Пробелы | `quad`, `qquad` | Узлы `Space` размером 1em и 2em |
| Матрицы и векторы | `[[a,b],[c,d]]`, `((a,b),(c,d))`, `((a),(b))`, `[[a,b,\|,c],[d,e,\|,f]]` | `Grid`-матрица с необязательным вертикальным разделением |
| Кусочные случаи | `{(x, x >= 0),(-x, x < 0):}` | `Grid` вида `Cases` |
| Акценты и скобки | `hat(x)`, `bar(x)`, `vec(v)`, `tilde(x)`, `dot(x)`, `ddot(x)`, `ul(x)`, `overarc(x)`, `obrace(a+b)`, `ubrace(c)` | Узлы `Accent` и `Brace` |
| Аннотации | `overset(x)(=)`, `underset(y)(~)`, `stackrel(a)(b)` | Узлы `Over` и `Under` |
| Текст и стили | `text(hello world)`, `"hello"`, `bb "Ab"`, `bbb "R"`, `cc "F"`, `tt "x"`, `fr "g"`, `sf "A"` | Узлы `Text`, `Style` и `Identifier` |
| Цвет и сокращение | `color(red)(x+1)`, `color(#2563eb)(y)`, `cancel(x)` | Узлы `Color` и `Strike` |
| Команды разделителей | `abs(x)`, `norm(x)`, `floor(x)`, `ceil(x)` | `Fenced` с разделителями модуля, нормы, пола или потолка |
| Расширенные отношения | `a coloneqq b`, `a eqqcolon b`, `a dblcolon c`, `≔`, `≕`, `∷` | `Operator` с ролью `Relation` из общего набора mathtools |

Круглые, квадратные и фигурные скобки как операнд дроби, радикала, аннотации, акцента или унарной команды считаются группировкой и удаляются из IR.
Бинарные команды дробей, радикалов, аннотаций и стилей принимают в качестве каждого операнда группу в скобках или единственный следующий primary.
Цепочка вроде `a/b/c` требует явной группировки и падает с `asciimath_ambiguous`.
Неизвестные символы падают с `asciimath_unknown_character`.
Несбалансированные разделители падают с `asciimath_unclosed`.
Отсутствующие операнды падают с `asciimath_missing_operand`.
Повторные индексы падают с `asciimath_duplicate_script`.
Матрицы с пустыми ячейками или несогласованными разделителями падают с `asciimath_invalid_matrix`.
Неподдерживаемые помощники MathJax вроде `id()` и `class()` падают с `asciimath_unsupported`.
Команда цвета принимает базовые именованные цвета CSS и шестнадцатеричные литералы `#RGB`, `#RRGGBB` или `#RRGGBBAA`, иначе падает с `asciimath_invalid_color`.
Неизвестные буквенные слова разбиваются с предупреждением `identifier_split`, у которого `details.loss` равен `approximated_hint`.
Все диагностики AsciiMath несут стадию `input`, формат `asciimath` и байтовые диапазоны исходного входа.
Ошибки лимитов IR или валидации возвращают `resource_limit` с контекстом AsciiMath или `asciimath_ir_invalid`.

## Подмножество Typst math

Typst math принимает версию `typst-math/1` как закрытое подмножество Typst math mode, разбираемое напрямую в канонический Math IR без вызова компилятора Typst.
Парсер принимает необязательную одну внешнюю пару `$...$`, где пробелы внутри пары выбирают display-режим, и поддерживает дроби, корни, скрипты, штрихи, разделители, матрицы, векторы, cases, акценты, скобки, оболочки, вложения, stretch, middle-разделители, опции cancel, стили, цвета, cramped-размеры, опции сетки, текстовые прогоны и выровненные уравнения.
Встроенные символы отношений mathtools `≔`, `≕` и `∷` принимаются через общий registry расширений.
Литералы опций используют форму Typst `#` такую как `#true`, `#none`, `#left`, `#("[", "]")`, `#150%`, `#0.5em`, `#45deg`, `#red` и `#ff0000`.
Неподдерживаемые конструкции Typst падают со стабильными кодами `typst_*` вместо молчаливой потери.
Полные таблицы функций, опций, символов и ошибок смотрите в [справочнике по подмножеству Typst math](../typst-math-subset/).


## Экспорт в текст

`mathwright-core` экспортирует любой валидный `MathIrDocument` в детерминированный однострочный текст TeX, UnicodeMath или OMML без шрифтов, файлов, сети и вёрстки.
Текстовый экспорт начинается с канонического Math IR.
Хост, который читает формулу со скриншота, скана или фото, использует отдельный слой распознавания и затем передаёт распознанную нотацию через frontend Mathwright.
`to_tex_document(document, &TextExportOptions { display })`, `to_unicode_math_document(document, &TextExportOptions { display })` и `to_omml_document(document, &TextExportOptions { display })` возвращают `TextExport` с `text`, `format` и упорядоченным `losses`, а каждая потеря содержит стабильный `code`, `node_id` исходного узла и сообщение.
Фасад реэкспортирует writer-ы и типы, а CLI предоставляет их как `mathwright export --to tex|unicodemath|omml`, где `--from` это псевдоним `--format`.
`TextExportOptions.display` это подсказка документного режима. OMML оборачивает display-вывод в `m:oMathPara`, а TeX и UnicodeMath не добавляют обёрток и не меняют порядок узлов.
Вывод TeX использует только команды, принимаемые профилем `tex/1` по умолчанию, вывод UnicodeMath использует только синтаксис `unicodemath/1`, а вывод OMML является отдельным однострочным фрагментом `m:oMath` или `m:oMathPara` в пространстве имён OOXML Math с цветами WordprocessingML для run-ов.
Экспорт OMML сохраняет дроби, радикалы, скрипты, n-арные операторы, функции, пределы, матрицы, массивы уравнений, акценты, коробки, рамки, phantom и стили run-ов как нативную математику Office, а приближения и отброшенные подсказки оформляет явными записями потерь.
Вход OMML игнорирует цвета WordprocessingML `w:rPr` как `dropped_document_hint`, поэтому цвет сохраняется в Word, а при повторном разборе через подмножество OMML теряется с этой входной диагностикой.
Любой валидный документ даёт текст, который разбирается обратно целевым frontend-ом, а одинаковый IR с одинаковыми опциями даёт побайтово одинаковый текст и потери.
Крупные выгрузки OMML многословнее TeX, поэтому для их повторного разбора может понадобиться более высокий лимит `max_input_bytes`.

| Группа | Коды | Значение |
|---|---|---|
| Представление и структура | `extensions_ignored`, `cramped_ignored`, `scale_ignored`, `variant_approx`, `root_row_wrapped`, `argument_grouped`, `group_flattened` | Расширения, cramped-стиль, произвольный масштаб и названия вариантов не имеют точной записи в TeX. Корневой ряд или аргумент получает дополнительную группировку, если она нужна TeX. |
| Классы и имена операторов | `role_wrapped`, `role_fence_approx`, `role_operator_unsupported`, `operator_name_role_wrapped`, `large_operator_as_operator`, `over_role_wrapped`, `under_role_wrapped` | Нестандартные роли используют команду класса TeX или сообщают об отсутствии класса `\mathop`. Роли-разделители используют `\mathopen`, а отдельные операторы сумм и интегралов получают обёртку класса, потому что команды TeX всегда разбираются как `LargeOperator`. |
| Токены | `identifier_split`, `identifier_as_number`, `identifier_as_symbol`, `identifier_as_text`, `number_split`, `minus_normalized`, `operator_split`, `operator_as_text`, `symbol_as_text` | Многосимвольные и неподдерживаемые токены делятся, нормализуются к глифам TeX или выводятся текстом со стабильным именем. |
| Дроби | `fraction_align_forces_display`, `fraction_align_dropped`, `fraction_thickness_normalized`, `fraction_bar_approx` | Выравнивание, толщина и наличие линии отображаются в `\cfrac` или `\genfrac` с ближайшим совместимым представлением. |
| Скобки и сетки | `fenced_delimiter_size_ignored`, `middle_delimiter_dropped`, `matrix_delimiters_wrapped`, `grid_augment_ignored`, `grid_gap_ignored`, `grid_columns_ignored`, `grid_columns_defaulted`, `grid_columns_padded`, `cases_reverse_ignored`, `alignedat_columns_approx`, `delimiter_as_operator`, `delimiter_horizontal_ignored`, `delimiter_role_ignored`, `delimiter_size_approx` | Размеры разделителей, промежутки, выравнивания столбцов, линии дополнения и обратные `cases` используют ближайшее окружение TeX или явный fallback. |
| Украшения и пробелы | `accent_approx`, `accent_below_approx`, `accent_scale_ignored`, `brace_annotation_as_script`, `strike_geometry_ignored`, `frame_dropped`, `frame_padding_ignored`, `frame_split`, `space_approx`, `space_decomposed`, `stretchy_arrow_approx`, `attach_as_over_under`, `attach_corners_approximated`, `limits_default_approx`, `large_operator_approx`, `text_style_partial` | Оформление, отступы, геометрия зачёркивания, произвольные пробелы, угловые вложения и составные текстовые стили падают в поддерживаемые команды с явными пометками. |

| Группа | Коды | Значение |
|---|---|---|
| Представление и структура | `extensions_ignored`, `cramped_ignored`, `color_ignored`, `presentation_size_ignored`, `presentation_variant_ignored`, `style_ignored`, `size_mode_ignored`, `role_ignored`, `role_override_ignored`, `group_ignored`, `root_row_wrapped` | В UnicodeMath нет синтаксиса цвета, переключения стиля, размера, класса и семантической группировки, поэтому обёртка снимается с записью потери. |
| Токены и текст | `identifier_split`, `identifier_as_name`, `identifier_as_number`, `identifier_as_operator`, `identifier_variant_ignored`, `number_split`, `number_variant_ignored`, `minus_normalized`, `operator_split`, `operator_as_identifier`, `operator_role_ignored`, `operator_variant_ignored`, `symbol_as_name`, `text_flattened`, `text_style_ignored`, `text_symbol_as_name` | Символы и форматирование вне алфавита, цифр и набора операторов UnicodeMath становятся документированными именами или уплощёнными текстовыми токенами. |
| Дроби, радикалы и скрипты | `fraction_bar_ignored`, `fraction_layout_ignored`, `fraction_row_wrapped`, `radical_row_wrapped`, `radical_degree_row`, `script_argument_grouped`, `script_base_grouped`, `limits_ignored` | Дроби UnicodeMath всегда рисуют линию, операнды радикала и аргументы скриптов имеют фиксированную группировку рядами, а размещение пределов выводится парсером. |
| Скобки и сетки | `delimiter_as_name`, `delimiter_as_operator`, `delimiter_size_ignored`, `fenced_body_row`, `fenced_delimiter_approx`, `fenced_delimiter_size_ignored`, `fenced_delimiters_dropped`, `fenced_middle_as_operator`, `grid_augment_ignored`, `grid_cell_row`, `grid_columns_ignored`, `grid_gap_ignored`, `grid_kind_approx`, `grid_reverse_ignored`, `grid_trailing_empty_row` | В подмножестве есть только скобки `()`, `[]` и `||` и матрица в круглых скобках. Остальные разделители, средние черты и виды сеток используют fallback-токены. |
| Операторы и скобки-операторы | `large_operator_as_name`, `large_operator_as_operator`, `limits_default_ignored`, `operator_name_as_identifiers`, `operator_name_role_ignored`, `operator_parens_fenced` | Голые слова-операторы ограничены распознаваемым списком функций и пределов, парные литеральные скобки становятся fenced-группой, а отдельные глифы крупных операторов повторно разбираются как `LargeOperator`. |
| Оформление и нотация | `accent_as_notation`, `accent_scale_ignored`, `attach_as_notation`, `brace_as_notation`, `frame_ignored`, `lap_ignored`, `middle_delimiter_dropped`, `over_as_script`, `phantom_as_notation`, `smash_as_notation`, `space_ignored`, `stretchy_arrow_as_script`, `strike_as_notation`, `under_as_script` | Акценты, вложения, скобки, рамки, phantom и smash получают читаемую нотацию `{имя}{...}`, верхний или нижний индекс либо ближайший поддерживаемый скрипт. |

Экспорт OMML использует следующие коды потерь.

| Группа | Коды | Значение |
|---|---|---|
| Структура и подсказки | `extensions_ignored`, `cramped_ignored`, `display_hint_ignored`, `script_level_ignored`, `size_hint_ignored`, `stretch_hint_ignored`, `limits_hint_ignored`, `bar_hint_ignored`, `align_hint_ignored`, `thickness_hint_ignored`, `delimiter_size_ignored`, `delimiter_horizontal_ignored`, `text_style_ignored`, `size_mode_ignored`, `group_flattened`, `role_ignored`, `role_override_ignored` | Расширения, презентационные подсказки узлов, переключения размера, семантические группы и явные переопределения ролей не имеют точной записи OMML и уплощаются или отмечаются. |
| Токены и стили | `identifier_split`, `identifier_approx`, `number_approx`, `operator_split`, `operator_approx`, `operator_role_ignored`, `operator_name_approx`, `large_operator_approx`, `limits_default_ignored`, `limits_mode_approx`, `variant_approx`, `color_alpha_ignored`, `literal_as_text`, `invalid_char_replaced`, `empty_text_ignored`, `space_approx` | Неподдерживаемые глифы переходят в сохранённые normal-text run-ы, многосимвольные обычные идентификаторы дробятся на run-ы, альфа цвета отбрасывается до RGB, Calligraphic приближается Script, а явные пробелы становятся пробелами normal text. |
| Дроби, радикалы и скрипты | `empty_degree_approx`, `empty_scripts_ignored`, `limits_forced_approx`, `limits_suppressed_ignored` | Пустые степени и пустые скрипты схлопываются, а принудительные или подавленные пределы на базах без нативного представления OMML или n-арного оператора используют боковые скрипты. |
| Скобки и сетки | `fenced_delimiter_size_approx`, `middle_delimiter_approx`, `middle_delimiter_as_operator`, `delimiter_as_operator`, `delimiter_role_ignored`, `grid_kind_approx`, `grid_augment_ignored`, `grid_gap_ignored`, `grid_columns_ignored`, `grid_reverse_ignored`, `grid_empty_approx` | Масштабирование разделителей и средние разделители используют ближайшее поведение `m:d`, отдельные разделители становятся run-ами, а array, cases, aligned и сетки с дополнением приближают свои виды TeX матрицами или массивами уравнений OMML. |
| Оформление и аннотации | `accent_approx`, `accent_scale_ignored`, `brace_annotation_approx`, `frame_style_ignored`, `strike_ignored`, `strike_geometry_ignored`, `smash_ignored`, `lap_ignored`, `stretchy_arrow_approx`, `attach_approx`, `over_as_limit`, `under_as_limit` | Нижние, масштабированные, растянутые и аннотированные украшения используют ближайший акцент, скобку, рамку, предел или pre/post script обёртку. Фон и отступы рамки и отключённая рамка отмечаются, а диагональное зачёркивание, smash и lap нулевой ширины уплощаются до тел. |

## Матрица потерь

| Формат | Класс потери | Код | Триггер |
|---|---|---|---|
| `tex` | нет | нет | Неподдерживаемые конструкции являются жёсткими ошибками |
| `ast-json` | нет | нет | Неизвестные поля вне extensions являются жёсткими ошибками |
| `mathml` | `approximated_hint` | `approx_hint` | Именованный `linethickness`, корневой `mathvariant` |
| `mathml` | `dropped_attribute` | `dropped_attribute` | `rowalign`, несовпадающие или односторонние `numalign` и `denalign`, объединение ячеек, неиспользованные подсказки `<mo>` |
| `unicodemath` | `approximated_hint` | `approx_hint` | ASCII-псевдонимы `<=`, `>=`, `!=`, `->`, `<-`, `=>` и `*` |
| `asciimath` | `approximated_hint` | `identifier_split` | Неизвестные буквенные слова разбиваются на односимвольные курсивные идентификаторы |
| `typst-math` | нет | нет | Неподдерживаемые конструкции и опции являются жёсткими ошибками |
| `omml` | `dropped_attribute` | `dropped_visual_property` | Непредставленные визуальные свойства Office, атрибуты и подсказки такие как `lin` и `skw` дроби, `grow` n-арного оператора, промежутки матрицы, свойства box и phantom |
| `omml` | `approximated_hint` | `approximated_style` | Комбинации script и style run без точного варианта Math IR |
| `omml` | `dropped_attribute` | `dropped_document_hint` | `m:ctrlPr`, Word `w:rPr`, выравнивание абзаца, объединённые `m:oMath`, разрывы run и подсказки выравнивания |

## Conformance-корпус и корпус ошибок

Общий conformance-корпус живёт в `crates/mathwright-input/tests/conformance.rs`.
Каждый случай связывает входы TeX, AST JSON, MathML, OMML и UnicodeMath, сравнивает нормализованные семантические деревья и проверяет ожидаемые диагностики потерь.
Случаи AsciiMath проверяются по тем же эталонным формулам TeX и через матрицу frontend-ов ядра.
Случаи Typst math проверяются против эталонных случаев TeX в том же корпусе.
Случаи OMML покрывают run, дроби, скрипты, радикалы, разделители, n-арные операторы, функции, матрицы и отношения и проверяют, что чистые входы не дают предупреждений.
Нормализация сплющивает ряды с одним ребёнком и игнорирует spans исходника, metadata документа и карты расширений.
Корпус ошибок проверяет стабильные коды, стадии, байтовые смещения и структурированные пути для каждого frontend-а.
Тесты source map проверяют каждый узел со span для каждого frontend-а.
Property-тесты подают произвольные байты во все frontend-ы и проверяют, что ошибки никогда не паникуют, а разобранные документы всегда валидируются.
Fuzz-цели `fuzz_parse`, `fuzz_parse_tex`, `fuzz_parse_ast_json`, `fuzz_parse_mathml`, `fuzz_parse_unicodemath`, `fuzz_parse_typst_math`, `fuzz_parse_asciimath` и `fuzz_parse_omml` зеркалируют тот же контракт.

## Лимиты

| Лимит | По умолчанию | Где применяется |
|---|---|---|
| `max_input_bytes` | 4096 | Проверка исходного входа до разбора формата |
| `max_recursion_depth` | 64 | Рекурсия TeX-парсера |
| `max_nodes` | 16384 | Число узлов IR после разбора плюс бюджеты элементов, атрибутов и текста OMML |
| `max_depth` | 64 | Глубина дерева IR и вложенности XML, OMML, UnicodeMath, AsciiMath или Typst |
| `max_source_map_entries` | 4096 | Размер source map |
| `max_grid_rows` | 128 | Строки сетки |
| `max_grid_columns` | 128 | Столбцы сетки |

Ошибки лимитов возвращают код `resource_limit` с `limit_name`, `limit` и `actual` в `details`.
Хосты выбирают лимиты через именованные профили `default` и `untrusted` или переопределения лимитов на вызов, описанные в [справочнике по ошибкам и лимитам](../errors-and-limits/).
