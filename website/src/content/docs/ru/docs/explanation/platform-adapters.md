---
title: "Платформенные адаптеры"
description: "Одно ядро движка за тонкими адаптерами: общий контракт каждого хоста Mathwright."
---

Mathwright держит разбор, вёрстку, шрифты и рендеринг в одном ядре. Каждый адаптер оборачивает это ядро и предоставляет те же форматы, значения по умолчанию, лимиты и коды ошибок, даже если API хоста отличается.

Браузер является одним из хостов, а не отдельным движком. Приложения Android, Apple и OpenHarmony линкуют ядро как нативную библиотеку, веб-страницы используют WASM-пакет, а серверы встраивают Rust-фасад, C ABI или CLI.

<div class="mw-native-showcase">
  <article class="mw-native-card">
    <div class="mw-phone">
      <div class="mw-phone__screen">
        <div class="mw-phone__bar"><strong>Mathwright</strong><span>AAR</span></div>
        <span class="mw-phone__kicker">Android · Kotlin</span>
        <img src="/mathwright/assets/examples/fraction-root-v2.svg" alt="Формула, отрисованная нативным Android-хостом" />
        <div class="mw-phone__chips"><span>JNI</span><span>Bitmap</span><span>AssetManager</span></div>
      </div>
      <div class="mw-phone__home"></div>
    </div>
    <h3>Android AAR</h3>
    <p>AAR упаковывает <code>libmathwright_ffi.so</code> для <code>arm64-v8a</code> и <code>x86_64</code> с вспомогательными классами Bitmap и AssetManager.</p>
  </article>
  <article class="mw-native-card">
    <div class="mw-phone">
      <div class="mw-phone__screen">
        <div class="mw-phone__bar"><strong>Mathwright</strong><span>Swift</span></div>
        <span class="mw-phone__kicker">iOS · Swift</span>
        <img src="/mathwright/assets/examples/sum-v2.svg" alt="Формула, отрисованная нативным Apple Swift-хостом" />
        <div class="mw-phone__chips"><span>XCFramework</span><span>CGImage</span><span>Swift 5.9</span></div>
      </div>
      <div class="mw-phone__home"></div>
    </div>
    <h3>Apple Swift Package</h3>
    <p>Swift-обёртка и XCFramework обслуживают слайсы macOS и iOS без WebView и JavaScript-моста.</p>
  </article>
  <article class="mw-native-card">
    <div class="mw-phone">
      <div class="mw-phone__screen">
        <div class="mw-phone__bar"><strong>Mathwright</strong><span>HAR</span></div>
        <span class="mw-phone__kicker">OpenHarmony · ArkTS</span>
        <img src="/mathwright/assets/examples/matrix-v2.svg" alt="Формула, отрисованная нативным OpenHarmony ArkTS-хостом" />
        <div class="mw-phone__chips"><span>N-API</span><span>PixelMap</span><span>ImageSpan</span></div>
      </div>
      <div class="mw-phone__home"></div>
    </div>
    <h3>OpenHarmony HAR</h3>
    <p>ArkTS-модуль N-API поставляет библиотеки <code>arm64-v8a</code> и <code>x86_64</code> с интеграцией PixelMap и ImageSpan.</p>
  </article>
</div>

<div class="mw-native-notes">
  <div class="mw-native-note">
    <h3>Нативный путь приложения</h3>
    <p>Хосты Android, Apple и OpenHarmony линкуют Rust-ядро в приложение, кладут рядом шрифт OpenType MATH и используют платформенные API вроде Bitmap, CGImage, PixelMap и ImageSpan. Они сохраняют те же Math IR, лимиты и числовые коды ошибок, что CLI и браузерный хост.</p>
  </div>
  <div class="mw-native-note">
    <h3>Браузерный вариант</h3>
    <p>Для web-first приложений <code>@mathwright/wasm</code> запускает тот же движок в браузере. Нативное приложение может обойтись без WebView и JavaScript-моста и не терять общие форматы, лимиты и ошибки.</p>
  </div>
</div>

## Матрица хостов

| Хост | Транспорт | Вывод и поверхность | CI |
|---|---|---|---|
| Rust API | Фасадный крейт | SVG, PDF, PNG, RGBA, `draw-commands/1`, MathML, fonts, лимиты, профили и опции запроса | тесты рабочего пространства |
| CLI | Нативный бинарник и WASI | SVG, PDF, PNG, RGBA, `draw-commands/1`, JSON, MathML, профили и преамбула | эталонный корпус, хеш wasmtime, тесты CLI для агентов |
| MCP host | stdio JSON-RPC в `mathwright-mcp` | Общие операции для агентов, профиль `untrusted` по умолчанию и конверты | тесты протокола |
| C ABI | `mathwright-ffi` | SVG, RGBA, `draw-commands/1`, MathML, fonts, лимиты, профили и JSON-операции | C smoke и проверка заголовка |
| C++ | Header-only обёртка над C ABI | RAII-типы и исключения поверх тех же операций | CMake и Meson smoke-проекты |
| WASM в браузере | `@mathwright/wasm` из `mathwright-wasm` | SVG, PDF, RGBA, `draw-commands/1`, MathML, fonts, лимиты и JSON-операции | headless Chrome и ограничение размера |
| Node.js WASM | Цель nodejs у `mathwright-wasm` | SVG, PDF, RGBA, `draw-commands/1`, MathML, fonts, лимиты и JSON-операции | Node smoke |
| Node.js N-API | `@mathwright/core` из `mathwright-node` | SVG, PDF, RGBA, `draw-commands/1`, MathML, fonts, лимиты и JSON-операции | Node smoke и проверки пакета |
| OpenHarmony | N-API и HAR в `mathwright-ohos` | SVG, PNG, RGBA, `draw-commands/1`, MathML, fonts, лимиты, async и data-URI helpers | кросс-сборка, проверка символов и HAR |
| JVM | Java 22+ FFM поверх C ABI | SVG, RGBA, `draw-commands/1`, MathML, fonts, лимиты и JSON-операции | JVM smoke на Linux, macOS и Windows |
| Apple | Swift-пакет поверх C ABI | SVG, RGBA, `draw-commands/1`, MathML, fonts, лимиты и JSON-операции | Swift-тесты и сборки iOS |
| Android | JNI поверх C ABI и AAR | SVG, RGBA, `draw-commands/1`, MathML, fonts, лимиты и JSON-операции | unit-тесты, проверки AAR и эмуляционный smoke |

## Контракт возможностей

Каждый хост предоставляет `capabilities` и возвращает версионированный JSON-документ со схемой [`capabilities/1`](../../reference/schemas/). Документ содержит идентификатор хоста, версию движка, публичные версии схем, входные форматы с версиями `<format>/1` и профилями, доступные выходы, активные лимиты, профили `default` и `untrusted`, модель потоков и флаг детерминизма.

Поле `schemas` перечисляет только публичные контракты. Внутренние версии Scene и вёрстки остаются внутренними. Платформенные помощники вроде async-рендеринга в OpenHarmony или преобразования Bitmap в Android остаются локальными для хоста и не меняют этот документ.

## Общие правила

- **Форматы и значения по умолчанию:** Удобные API используют `tex` по умолчанию, а `auto` выбирается только явно. Результаты сообщают выбранный формат.
- **Диагностика и смещения:** Ошибки и предупреждения используют общие поля `code`, `stage`, `severity`, `message`, `span`, `line`, `column`, `format`, `path` и `details`. Смещения на проводе и в C ABI байтовые в UTF-8. JavaScript и OpenHarmony отдают локальный UTF-16 `span` и UTF-8 `byte_span`, а JVM, Android и Swift отдают локальные диапазоны и `byteSpan`.
- **Предупреждения и шрифты:** Предупреждения возвращаются вместе с результатом операции. У шрифтов явные роли `math` и `text`. `\text{}` использует упорядоченную цепочку текстовых шрифтов с запасным вариантом для каждого кластера HarfRust, а математические глифы остаются строгими. `fonts/1` описывает роли, метрики, покрытие и позиции в цепочке.
- **Владение и потоки:** Движок владеет байтами зарегистрированных шрифтов и возвращает принадлежащие вызывающему буферы или типизированные массивы. Один хост сериализует вызовы внутри, а независимые движки работают параллельно. Паники никогда не пересекают границы C ABI, N-API и JNI.
- **Ошибки и лимиты:** Все хосты используют одни числовые коды ошибок, поля лимитов и профили, причём ноль это буквальный лимит. Переопределения запроса проверяются на каждый вызов и не меняют состояние движка.
- **Преамбула:** Каждый хост предоставляет `setPreamble` на уровне движка и опции преамбулы на уровне запроса. Преамбулы влияют только на TeX-вход, а преамбула запроса не очищает кэш.

## Статические плагины

Расширения подключаются во время компиляции через узкие Rust-трейты.

- **Плагин фронтенда:** реализует `NamedFrontend` из `mathwright-input` и регистрируется через `Engine::register_frontend`. Пользовательские идентификаторы форматов появляются в `capabilities().inputs`, а имена встроенных форматов остаются зарезервированными.
- **Плагин бэкенда:** реализует `RenderBackend` из `mathwright-render` и вызывается через `render_scene` с Scene, набором шрифтов и опциями рендеринга.
- **Провайдер шрифтов:** `MathFontProvider` предоставляет метрики, покрытие и контуры для собственных источников шрифтов.
- **Привязка хоста:** оборачивает фасад или C ABI и сообщает реальные выходы, лимиты, профили и схемы в `capabilities/1`.

Статические плагины представляют собой доверенный код. Они должны быть детерминированными, соблюдать `InputLimits` и предоставлять записи карты исходников для каждого узла с диапазоном.

## Руководства по хостам

- **Нативные приложения:** [Android](../../how-to/embed-on-android/), [Apple](../../how-to/embed-on-apple/), [OpenHarmony](../../how-to/embed-on-openharmony/).
- **Сервисы и десктоп:** [Rust](../../how-to/embed-in-rust/), [C ABI](../../how-to/embed-via-c-abi/), [C++](../../how-to/embed-in-cpp/), [JVM](../../how-to/embed-in-jvm/), [Настольный просмотрщик](../../how-to/use-desktop-viewer/).
- **Веб и Node.js:** [Рендеринг в вебе](../../how-to/render-on-the-web/).
- **Абзацы:** [Собирать формулы в абзацы](../../how-to/compose-formulas-in-paragraphs/).

## Проверка

Общий корпус проверяет эквивалентность фронтендов, детерминизм Scene, эталонные рендеры и smoke-тесты хостов. Чтобы добавить хост, нужны проходящая сборка, smoke-проверка версии, вёрстки, inspect, лимитов и рендеринга, описанные возможности и строки в матрице хостов и CI.
