---
title: "Как проверять отрисовку Mathwright?"
description: "Mathwright проверяет вёрстку несколькими независимыми способами."
---

Mathwright проверяет вёрстку несколькими независимыми способами.
Полный набор проверок запускайте один раз перед тем, как считать изменение готовым, а отдельные команды можно запускать во время работы.

## Запустить все локальные проверки

```sh
just check-all
```

Рецепт запускает форматирование, clippy, проверки фасада, тесты рабочего пространства, rustdoc, `cargo deny`, clippy для просмотрщика и дымовую проверку PDF.
Дымовая проверка PDF запускает `qpdf --check` и проверяет, что `pdfinfo` показывает одну страницу, если эти инструменты установлены.

## Запустить основные проверки вручную

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo check --locked -p mathwright --no-default-features
cargo check --locked -p mathwright-agent --no-default-features
cargo test --locked
cargo doc --locked --no-deps
cargo deny check licenses bans sources
cargo clippy --locked -p mathwright-viewer --all-targets -- -D warnings
```

`cargo test --locked` покрывает соответствие фронтендов и лимиты, общие ошибки и потери, лимиты парсера, геометрию вёрстки, [инварианты Scene](../../reference/scene-format/) и сериализацию, эталоны шрифтов, вывод SVG, растровые пиксельные эталоны, структуру PDF и вывод MathML.
Тесты PDF автоматически вызывают `qpdf --check`, если `qpdf` есть в `PATH`.

## Сравнить эталонные снимки

```sh
just golden
just golden-update
cargo run --locked -q -p mathwright-cli -- corpus --parallel
```

`golden` сравнивает снимки Scene JSON и SVG в `tests/corpus/snapshots`. `golden-update` перезаписывает снимки через insta, и их стоит просматривать как обычный diff. `corpus` проверяет, что каждая формула верхнего уровня верстается, а каждый файл в `tests/corpus/errors` падает с ожидаемой ошибкой.

## Просмотреть весь корпус визуально

```sh
just report
```

Откройте `target/mathwright-report.html` в браузере.
Каждая карточка содержит исходник TeX, встроенный предпросмотр SVG и метрики Scene.

## Проверить детерминированные хеши Scene

```sh
cargo run --locked -q -p mathwright-cli -- golden --hash
```

Команда печатает общий SHA-256 по postcard-сериализациям корпуса.
Сборки для native, qemu-aarch64 и WASI должны выводить одно и то же значение в CI.

## Проверить PDF-документы

```sh
cargo run --locked -q -p mathwright-cli -- render \
  '\frac{a+b}{c} = \sqrt{x^2}' \
  --display --size 32 --pdf target/pdf-smoke.pdf
qpdf --check target/pdf-smoke.pdf
pdfinfo target/pdf-smoke.pdf
```

Тесты PDF-бэкенда также проверяют фиксированные размеры страниц, цвета, ресурсы ExtGState с альфа-каналом и заголовки UTF-16BE.

## Собрать WASM-пакет и проверить ограничения

```sh
just web-build
```

`just web-build` собирает оба браузерных профиля и проверяет бюджет 3 МиБ raw и 1,25 МиБ gzip для полного движка и 2,5 МиБ raw и 1 МиБ gzip для slim-движка.
WASM-класс можно проверить дымовым тестом под Node со сборкой под цель Node.js.

```sh
wasm-pack build crates/mathwright-wasm --target nodejs --release --out-dir pkg-node
```

Проверьте `renderSvg`, `renderRgba`, `renderPdf` и `renderMathMl` со шрифтом, загруженным из `fonts/`.

## Проверить собственные урезанные шрифты

```sh
cargo run --locked -q -p mathwright-cli -- verify-font \
  /tmp/mathwrightlm-Subset.otf --corpus tests/corpus \
  --reference fonts/latinmodern-math.otf
```

Команда верстает каждую формулу корпуса кандидатом и эталонным шрифтом и сравнивает байты postcard.

## Запустить цели фаззинга

```sh
cd fuzz
cargo fuzz run fuzz_parse
cargo fuzz run fuzz_layout
cargo fuzz run fuzz_font
cargo fuzz run fuzz_scene
```

Цели фаззинга не должны паниковать и обязаны возвращать структурированные ошибки на некорректный ввод.

## Проверить сайт документации

```sh
just check-docs
```

Рецепт проверяет закоммиченные ассеты формул, собирает сайт на Astro, запускает проверку типов, валидирует внутренние ссылки, якоря и URL публикаций из README, проверяет паритет английских и русских страниц и запускает браузерные сценарии Playwright.
Локально нужны зависимости сайта и Playwright Chromium.

Откройте сайт локально через `just docs` или `cd website && npm run dev`.
`just docs` сначала собирает WASM-пакет, а `npm run dev` требует предварительного `just web-build`.
Обе команды занимают свободный loopback-порт и подготавливают локальный Playground и ассеты формул перед запуском Astro.

## Проверить дымовой тест C ABI

```sh
cargo build --locked -p mathwright-ffi
cc -std=gnu11 -Wall -Wextra -I include ffi-tests/main.c \
  -L target/debug -lmathwright_ffi -Wl,-rpath,"$PWD/target/debug" \
  -lm -ldl -lpthread -o target/ffi-smoke
./target/ffi-smoke fonts/latinmodern-math.otf
```

CI также проверяет, что сгенерированные заголовки совпадают с `include/mathwright.h` и `crates/mathwright-ffi/include/mathwright.h`.

## Проверить настольный просмотрщик

```sh
cargo check --locked -p mathwright-viewer --all-targets
cargo clippy --locked -p mathwright-viewer --all-targets -- -D warnings
```

Для интерактивного запуска просмотрщику нужен сервер отображения.
Используйте `just viewer` в сеансе рабочего стола и экспортируйте SVG, PNG и PDF из просмотрщика.

## Проверить веб-плейграунд

```sh
just playground
```

Откройте напечатанный loopback-URL и переключайтесь между представлениями SVG, Canvas, PNG и MathML.
Проверьте Latin Modern Math и STIX Two Math в селекторе шрифта.
Откройте Examples, чтобы проверить сгруппированные предпросмотры, перетаскивайте и масштабируйте Canvas, меняйте цвет чернил, копируйте MathML и скачивайте PDF из строки действий.
