---
title: "JSON-схемы"
description: "Схемы в этом каталоге описывают каждый публичный JSON-контракт, который выдаёт Mathwright."
---

Схемы в этом каталоге описывают каждый публичный JSON-контракт, который выдаёт Mathwright.

| Схема | Версия | Контракт |
|---|---|---|
| [`agent-response-1.json`](/mathwright/docs/reference/schemas/agent-response-1.json) | `agent-response/1` | Общий конверт ответа CLI и MCP |
| [`ast-json-1.json`](/mathwright/docs/reference/schemas/ast-json-1.json) | `ast-json/1` | Строгий программный конверт входа Math IR |
| [`math-ir-1.json`](/mathwright/docs/reference/schemas/math-ir-1.json) | `math-ir/1` | Канонический документ Math IR с presentation hints |
| [`math-model-1.json`](/mathwright/docs/reference/schemas/math-model-1.json) | `math-model/1` | Публичная виртуальная модель, геометрия блоков и Scene bindings |
| [`diagnostic-1.json`](/mathwright/docs/reference/schemas/diagnostic-1.json) | `diagnostic/1` | Диагностика ошибок, предупреждений и потерь с типизированными полями |
| [`capabilities-1.json`](/mathwright/docs/reference/schemas/capabilities-1.json) | `capabilities/1` | Capabilities хоста, лимиты, профили, операции и матрица схем |
| [`measurements-1.json`](/mathwright/docs/reference/schemas/measurements-1.json) | `measurements/1` | Inline-измерения в `em` и пикселях с baseline и ink bounds |
| [`font-metrics-1.json`](/mathwright/docs/reference/schemas/font-metrics-1.json) | `font-metrics/1` | Детальный отчёт метрик и покрытия шрифтов с ролями |
| [`fonts-1.json`](/mathwright/docs/reference/schemas/fonts-1.json) | `fonts/1` | Компактный отчёт интроспекции шрифтов с ролями и текстовой цепочкой fallback |
| [`draw-commands-1.json`](/mathwright/docs/reference/schemas/draw-commands-1.json) | `draw-commands/1` | Векторные draw commands с единицами, режимом paint и точностью |
| [`trace-1.json`](/mathwright/docs/reference/schemas/trace-1.json) | `trace/1` | Trace редактора с блоками сцены, bounds элементов и текстовыми прогонами |

Версии схем независимы от версии пакета.
Суффикс `/N` покрывает форму и смысл полей.
Необязательные поля можно добавлять в пределах `/N`, а удаление, переименование или смена типа или смысла поля требует `/N+1`.
Входные схемы отклоняют неизвестные поля, если схема не разрешает расширение через `extensions`.
Выходные декодеры хостов игнорируют неизвестные необязательные поля, когда это позволяют строгие тестовые декодеры.
Строковые перечисления публичных схем закрыты в пределах `/1`, и новое значение требует `/N+1`.
Данные расширения принадлежат `details` или `extensions`.
Wire-поля используют snake_case, а верхнеуровневые схемы ответов несут `schema_version`.
Внутренний формат Scene и `LAYOUT_VERSION` не являются публичными схемами и видны только в `capabilities.internal`.
