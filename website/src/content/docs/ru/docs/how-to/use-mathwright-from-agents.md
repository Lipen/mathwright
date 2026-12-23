---
title: "Использование Mathwright из агентов"
description: "Руководство описывает детерминированный цикл агента от входной формулы до проверенного результата."
---

Это руководство показывает детерминированный цикл работы агента от входной формулы до проверенного результата.
С флагом `--json` каждая команда возвращает один и тот же JSON-конверт [`agent-response/1`](../../reference/agent-surface/).

## Соберите CLI

```sh
cargo build -p mathwright-cli
alias mathwright="$PWD/target/debug/mathwright"
```

## Проверьте движок

Перед запуском машинного конвейера уточните точные версии движка и схем.

```sh
mathwright version --json
mathwright capabilities --json
```

## Сначала разберите и проверьте вход

`parse` возвращает канонический Math IR с картой исходника и диагностикой. `validate` проверяет вход без вёрстки и рендеринга.

```sh
mathwright parse '\frac{a+b}{c}' --json
mathwright validate '\frac{a+b}{c}' --json
mathwright parse '\frac{' --json
```

Неудачный разбор выставляет `ok: false` и всё равно оставляет в stdout процесса JSON.
Диагностика содержит поля `code`, `stage`, `span` и `message`.
Вход OMML использует один отдельный XML-фрагмент `oMath` или `oMathPara` с `--format omml`.

```sh
mathwright parse '<m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>' --format omml --json
```

## Инспекция и измерения без рендеринга

`inspect` показывает IR, виртуальную модель, метрики шрифта и покрытие. `measure` помогает принимать решения о встроенной вёрстке, а `--size` добавляет значения в пикселях.

```sh
mathwright inspect '\frac{a+b}{c}' --json --section model,diagnostics --depth 2 --limit 20
mathwright measure '\frac{a+b}{c}' --json --size 24
```

## Отрисовывайте детерминированные артефакты

`render` записывает несколько артефактов за один проход вёрстки и сообщает хеш каждого.
Конверт содержит вид артефакта, формат, размер, SHA-256 и версию движка.

```sh
mkdir -p target/agent-demo
mathwright render '\frac{a+b}{c}' --display --size 32 --json --svg target/agent-demo/formula.svg --png target/agent-demo/formula.png
mathwright hash '\frac{a+b}{c}' --display --size 32 --artifact svg --json
```

Флаги `--pdf`, `--rgba` и `--commands` дают векторный PDF, сырые байты straight RGBA и команды отрисовки для Canvas.
Необязательный флаг `--mathml` записывает MathML Core для доступности.

## Проверьте результат

`verify` проверяет один файл или весь корпус на корректность вёрстки, ожидаемые ошибки и детерминированность вывода.

```sh
mathwright verify --file tests/corpus/002_fraction_sqrt.tex --json
mathwright verify --corpus --json
```

При расхождении команда завершается с кодом `1` и возвращает `ok: false` с диагностикой.

## Ужесточайте лимиты

Передавайте флаг лимита, когда агент обрабатывает недоверенный вход.
Флаги могут только ужесточать значения по умолчанию из `capabilities`.

```sh
mathwright parse 'x+y+z' --json --max-input-bytes 4
```

Отклонённый вызов возвращает `resource_limit`, а в подробностях диагностики указывает `limit_name`, `limit` и `actual`.

## Подключите MCP-клиент

Соберите и запустите тонкий хост со stdio.

```sh
cargo build -p mathwright-mcp
```

Укажите этот конфиг сервера в MCP-клиенте.

```json
{
  "mcpServers": {
    "mathwright": {
      "command": "/absolute/path/to/mathwright-mcp",
      "env": {
        "MATHWRIGHT_MCP_ROOT": "/absolute/path/to/workdir"
      }
    }
  }
}
```

Хост предоставляет `version`, `capabilities`, `parse`, `validate`, `inspect`, `measure`, `render`, `hash` и `verify`.
Результаты вызовов инструментов содержат тот же конверт и диагностику, что и CLI.
Файловые аргументы разрешаются только внутри `MATHWRIGHT_MCP_ROOT` или текущего рабочего каталога.
Формульные инструменты принимают inline-текст `preamble` или `preamble_file` внутри разрешённого root, и inline `preamble` важнее при наличии обоих полей.
Некорректная преамбула возвращает error-envelope с `details.source = "preamble"` и не останавливает MCP-сервер, а CLI загружает те же ограниченные макросы через `--preamble <FILE>` и сообщает об ошибке компиляции с кодом выхода 1.

## Проверяйте документированные примеры

Перед коммитом изменений в документации прогоняйте те же примеры локально.

```sh
just check-agent-examples
```

CI выполняет эту же проверку в задании golden.

Все поля описаны в [справочнике интерфейса для агентов](../../reference/agent-surface/), а коды диагностики в разделе [ошибки и лимиты](../../reference/errors-and-limits/).
