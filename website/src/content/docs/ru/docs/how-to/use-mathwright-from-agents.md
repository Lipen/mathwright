---
title: "Использование Mathwright из агентов"
description: "Это руководство показывает детерминированный цикл агента от входной формулы до проверенного результата."
---

Это руководство показывает детерминированный цикл агента от входной формулы до проверенного результата.
Команды `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `export`, `hash` и `verify` возвращают один и тот же JSON-конверт [`agent-response/1`](../../reference/agent-surface/) при передаче `--json`.

## Соберите CLI

```sh
cargo build -p mathwright-cli
alias mathwright="$PWD/target/debug/mathwright"
```

## Проверьте движок

Проверьте точные версии движка и схем перед использованием машинного конвейера.

```sh
mathwright version --json
mathwright capabilities --json
```

`capabilities --json` сообщает публичные версии схем, профили входных форматов, два профиля лимитов и активные лимиты.

## Сначала разбор и проверка

`parse` возвращает канонический Math IR с source map и диагностиками. `validate` проверяет вход без вёрстки и отрисовки.
Обе команды по умолчанию используют `tex`, а `--format` выбирает `ast-json`, `mathml`, `unicodemath`, `typst-math`, `asciimath`, `omml` или явный `auto`.

```sh
mathwright parse '\frac{a+b}{c}' --json
mathwright validate '\frac{a+b}{c}' --json
mathwright parse '\frac{' --json
```

Провал разбора ставит `ok: false` и оставляет stdout процесса валидным JSON.
Диагностика содержит `code`, `stage`, `severity`, `span`, `message`, необязательные `line`, `column`, `format` и `path`, и объект `details` с данными команды или лимита, когда они применимы.
Вход OMML использует один отдельный XML-фрагмент `oMath` или `oMathPara` с `--format omml`.

```sh
mathwright parse \
  '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>' \
  --format omml --json
```

## Инспекция и измерение без отрисовки

Используйте `inspect` для чтения IR, виртуальной модели, отчёта о шрифтах и покрытия.
Используйте `measure` для inline-решений вёрстки и передайте `--size`, чтобы добавить пиксельные значения.

```sh
mathwright inspect '\frac{a+b}{c}' --json --section model,diagnostics --depth 2 --limit 20
mathwright measure '\frac{a+b}{c}' --json --size 24
```

`measure` возвращает `measurements/1` с `baseline`, равным `ascent`, заполненным `ink_bounds` и `layout_fingerprint`.
Необязательный пиксельный payload сообщает явные `units: "px"`.

## Отрисовка детерминированных артефактов

`render` может записать несколько артефактов за один проход вёрстки и сообщить каждый хеш.
Конверт несёт вид артефакта, формат, размер, SHA-256 и версию движка.
Canvas-команды используют `draw-commands/1` с snake_case полями, включая `stroke_width`, а артефакты `canvas-commands` остаются в пикселях.

```sh
mkdir -p target/agent-demo
mathwright render '\frac{a+b}{c}' \
  --display --size 32 --json --svg target/agent-demo/formula.svg \
  --png target/agent-demo/formula.png
mathwright hash '\frac{a+b}{c}' --display --size 32 --artifact svg --json
```

Используйте `--pdf`, `--rgba` и `--commands` для векторного PDF, прямых байтов RGBA и JSON `draw-commands/1`.
Опциональный флаг `--mathml` пишет MathML Core для доступности.
SVG использует `currentColor`, если `--color` не задаёт явный разрешённый цвет.

## Экспорт редактируемого текста и уравнений Office

Используйте `export`, чтобы превратить разобранный вход в детерминированный текст TeX, UnicodeMath или OMML для редактирования, сравнений, подсказок моделям и уравнений Word или Office.
`--from` это псевдоним `--format`, а обёртка `--json` возвращает `text`, `format` и `losses`.

```sh
mathwright export '\frac{a+b}{c}' --to tex --json
mathwright export '(x+y)' --to unicodemath --json
mathwright export '\frac{a+b}{c}' --to omml --display --json
```

Экспорт TeX покрывает подмножество `tex/1` по умолчанию, экспорт UnicodeMath сообщает каждое приближение в `losses` с `code`, `node_id` и `message`, а экспорт OMML выдаёт отдельный однострочный XML-фрагмент Office Math с `m:oMathPara` для display-вывода.
Вывод OMML также передаёт цвета run-ов Word через `w:rPr` и перечисляет каждую приближённую конструкцию в `losses`.

## Получение текста речи

Используйте `speech`, чтобы построить нейтральный план `speech/1` и базовый английский текст для screen reader, доступных превью и речевых адаптеров.

```sh
mathwright speech '\frac{a+b}{c}' --json
```

Результат в обёртке содержит `text` и провалидированный документ `speech/1`.
Встроенный English-рендерер это базовый reference и fallback; локализованное воспроизведение или адаптация под screen reader остаются на стороне хоста или внешнего speech engine.

## Проверьте результат

`verify` проверяет один файл или весь корпус на валидную вёрстку, ожидаемые ошибки и детерминированный вывод.

```sh
mathwright verify --file tests/corpus/002_fraction_sqrt.tex --json
mathwright verify --corpus --json
```

При несовпадении команда завершается с кодом `1` и возвращает `ok: false` с диагностиками.

## Лимиты и преамбулы

Используйте `--profile untrusted` для входа из моделей и внешних документов, затем ужесточайте отдельные лимиты по необходимости.
Профиль применяется первым, и отдельные флаги не могут его ослабить.
TeX-макросы, действующие в пределах одного запроса, передаются через `--preamble <FILE>` для `parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify`.

```sh
mathwright parse 'x+y+z' --json --profile untrusted --max-input-bytes 4
```

Отклонённый вызов возвращает `resource_limit` с `details.limit_name`, `details.limit` и `details.actual`.
Провал компиляции преамбулы возвращает код выхода 1 с `details.source = "preamble"` и `path` верхнего уровня для файловых преамбул.
Для недоверенного входа сначала запустите `validate` с выбранным профилем и преамбулой, затем отрисовывайте или раскладывайте с той же политикой.

## Подключите MCP-клиент

MCP-хост `mathwright-mcp` поставляется из репозитория Mathwright, а не через crates.io.
Из клона соберите бинарник или установите его в каталог bin Cargo.

```sh
cargo build --release -p mathwright-mcp
cargo install --path crates/mathwright-mcp --locked
```

Установите напрямую с GitHub без клонирования.

```sh
cargo install --git https://github.com/Lipen/mathwright --tag v0.13.0 --locked mathwright-mcp
```

Сборка из клона создаёт `target/release/mathwright-mcp` внутри репозитория, например `/home/you/src/mathwright/target/release/mathwright-mcp`.
Cargo устанавливает бинарник в свой каталог bin: `/home/you/.cargo/bin/mathwright-mcp` в Linux, `/Users/you/.cargo/bin/mathwright-mcp` в macOS и `C:\Users\you\.cargo\bin\mathwright-mcp.exe` в Windows.
Некоторые MCP-клиенты не раскрывают `~`, поэтому указывайте абсолютный путь.

Используйте эту конфигурацию сервера в MCP-клиенте, заменив оба примера путей на свои абсолютные пути.

```json
{
  "mcpServers": {
    "mathwright": {
      "command": "/home/you/.cargo/bin/mathwright-mcp",
      "env": {
        "MATHWRIGHT_MCP_ROOT": "/home/you/formulas"
      }
    }
  }
}
```

Значения `command` для каждой платформы приведены ниже, в Windows с экранированием для JSON.

| Платформа | `command` |
|---|---|
| Linux | `/home/you/.cargo/bin/mathwright-mcp` |
| macOS | `/Users/you/.cargo/bin/mathwright-mcp` |
| Windows | `C:\\Users\\you\\.cargo\\bin\\mathwright-mcp.exe` |

- `command` задаёт абсолютный путь к исполняемому файлу `mathwright-mcp`. `mathwright-cli` это отдельный бинарник.
- `MATHWRIGHT_MCP_ROOT` задаёт настроенный корень ограничения, внутри которого разрешаются пути к формулам, преамбулам, шрифтам, артефактам и результатам. Укажите выделенный каталог проекта вроде `/home/you/formulas`. Когда переменная не задана, используется рабочая директория процесса, которая в MCP-клиентах часто непредсказуема.
- `args` для установленного бинарника не нужны, потому что он уже говорит JSON-RPC по stdio.
- Для запуска из checkout через Cargo укажите `"command": "cargo"` и `"args": ["run", "--release", "--quiet", "--manifest-path", "/home/you/src/mathwright/Cargo.toml", "-p", "mathwright-mcp"]` в той же записи.

Хост предоставляет `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify`.
Результаты инструментов содержат тот же конверт и диагностики, что и CLI.
Инструменты формул по умолчанию используют `tex` и профиль лимитов `untrusted`.
Аргумент `profile` выбирает `default` или `untrusted`, а `limits` принимает частичный объект, который на один вызов переопределяет выбранный профиль.
`inspect` принимает `sections`, `depth`, `limit` и `offset`.
Файловые аргументы разрешаются только внутри `MATHWRIGHT_MCP_ROOT`, или внутри текущей рабочей директории, когда эта переменная не задана. Пути вне этого корня отклоняются.
Инструменты формул принимают `preamble` инлайн-текстом или `preamble_file` внутри разрешённого корня, и инлайн `preamble` побеждает при наличии обоих.
Inspect, measure, render, hash и verify принимают `wrapWidth` в `em` и `wrapAlign` (`center` или `left`, по умолчанию `center`), чтобы включить перенос корневой display-строки при `display`; `wrapAlign` требует `wrapWidth`.
Некорректная преамбула возвращает конверт ошибки с `details.source = "preamble"` без остановки MCP-сервера, а CLI загружает те же ограниченные макросы через `--preamble <FILE>` и сообщает ошибки компиляции с кодом выхода 1.

## Проверьте документированные примеры

Запустите основные примеры агента локально перед коммитом изменений документации.

```sh
just check-agent-examples
```

CI запускает ту же проверку в задании golden.

Все поля смотрите в [справочнике по поверхности агентов](../../reference/agent-surface/), а коды диагностик и значения профилей в разделе [ошибки и лимиты](../../reference/errors-and-limits/).
