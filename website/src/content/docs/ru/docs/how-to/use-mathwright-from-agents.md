---
title: "Использование Mathwright из агентов"
description: "Это руководство показывает детерминированный цикл агента от входной формулы до проверенного результата."
---

Это руководство показывает детерминированный цикл агента от входной формулы до проверенного результата.
Каждая команда возвращает один и тот же JSON-конверт [`agent-response/1`](../../reference/agent-surface/) при передаче `--json`.

## Соберите CLI

```sh
cargo build -p mathwright-cli
alias mathwright="$PWD/target/debug/mathwright"
```

## Проверьте движок

Проинспектируйте точные версии движка и схем перед использованием машинного конвейера.

```sh
mathwright version --json
mathwright capabilities --json
```

`capabilities --json` сообщает публичные версии схем, профили входных форматов, два профиля лимитов и активные лимиты.

## Сначала разбор и проверка

`parse` возвращает канонический Math IR с source map и диагностиками. `validate` проверяет вход без вёрстки и отрисовки.
Обе команды по умолчанию используют `tex`, а `--format` выбирает `ast-json`, `mathml`, `unicodemath`, `typst-math`, `omml` или явный `auto`.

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

## Проверьте результат

`verify` проверяет один файл или весь корпус на валидную вёрстку, ожидаемые ошибки и детерминированный вывод.

```sh
mathwright verify --file tests/corpus/002_fraction_sqrt.tex --json
mathwright verify --corpus --json
```

Несовпадение выходит с кодом `1` и возвращает `ok: false` с диагностиками.

## Лимиты и преамбулы

Используйте `--profile untrusted` для входа из моделей и внешних документов, затем ужесточайте отдельные лимиты по необходимости.
Профиль применяется первым, и отдельные флаги не могут его ослабить.
Request-scoped TeX-макросы входят через `--preamble <FILE>` для `parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify`.

```sh
mathwright parse 'x+y+z' --json --profile untrusted --max-input-bytes 4
```

Отклонённый вызов возвращает `resource_limit` с `details.limit_name`, `details.limit` и `details.actual`.
Провал компиляции преамбулы возвращает код выхода 1 с `details.source = "preamble"` и `path` верхнего уровня для файловых преамбул.
Для недоверенного входа сначала запустите `validate` с выбранным профилем и преамбулой, затем отрисовывайте или раскладывайте с той же политикой.

## Подключите MCP-клиент

Соберите тонкий stdio-хост и получите абсолютный путь к его бинарнику.

```sh
cargo build --release -p mathwright-mcp
realpath target/release/mathwright-mcp
```

`realpath` печатает точный путь для поля `command`, например `/home/you/src/mathwright/target/release/mathwright-mcp`.
Бинарник, установленный через `cargo install --path crates/mathwright-mcp`, лежит в каталоге bin Cargo, например `/home/you/.cargo/bin/mathwright-mcp`.
В Windows бинарник находится в `target\release\mathwright-mcp.exe`, абсолютный путь печатает `(Resolve-Path target\release\mathwright-mcp.exe).Path`, а в JSON-строках обратные слэши нужно удвоить или заменить на прямые.

Используйте эту конфигурацию сервера в MCP-клиенте, заменив оба примера путей на свои абсолютные пути.

```json
{
  "mcpServers": {
    "mathwright": {
      "command": "/home/you/src/mathwright/target/release/mathwright-mcp",
      "env": {
        "MATHWRIGHT_MCP_ROOT": "/home/you/projects/formulas"
      }
    }
  }
}
```

- `command` указывает на сам исполняемый файл `mathwright-mcp`. `mathwright-cli` это отдельный бинарник.
- `MATHWRIGHT_MCP_ROOT` задаёт каталог, где разрешены пути к формулам и результатам. Укажите каталог проекта агента, иначе используется рабочая директория процесса.
- `args` для собранного бинарника не нужны, потому что он уже говорит JSON-RPC по stdio.
- Для запуска из checkout через Cargo укажите `"command": "cargo"` и `"args": ["run", "--release", "--quiet", "--manifest-path", "/home/you/src/mathwright/Cargo.toml", "-p", "mathwright-mcp"]` в той же записи.

Хост выставляет `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify`.
Результаты инструментов содержат тот же конверт и диагностики, что и CLI.
Инструменты формул по умолчанию используют `tex` и профиль лимитов `untrusted`.
Аргумент `profile` выбирает `default` или `untrusted`, а `limits` принимает частичный объект, примешиваемый поверх профиля на один вызов.
`inspect` принимает `sections`, `depth`, `limit` и `offset`.
Файловые аргументы разрешаются только внутри `MATHWRIGHT_MCP_ROOT` или текущей рабочей директории.
Инструменты формул принимают `preamble` инлайн-текстом или `preamble_file` внутри разрешённого корня, и инлайн `preamble` побеждает при наличии обоих.
Некорректная преамбула возвращает конверт ошибки с `details.source = "preamble"` без остановки MCP-сервера, а CLI загружает те же ограниченные макросы через `--preamble <FILE>` и сообщает ошибки компиляции с кодом выхода 1.

## Проверьте документированные примеры

Запустите те же примеры локально перед коммитом изменений документации.

```sh
just check-agent-examples
```

CI запускает ту же проверку в golden-job.

Смотрите [справочник по поверхности агентов](../../reference/agent-surface/) для всех полей и [ошибки и лимиты](../../reference/errors-and-limits/) для кодов диагностик и значений профилей.
