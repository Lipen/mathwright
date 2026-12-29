---
title: "Как опубликовать сайт документации?"
description: "Собрать сайт документации Astro локально и опубликовать статический результат на GitHub Pages."
---

Сайт документации находится в `website/` и собирается на Astro и Starlight. `website/scripts/stage-local.mjs` подготавливает Playground, шрифты и ассеты формул в `website/public/` перед разработкой и сборкой. `npm run build` записывает статический сайт, поисковый индекс Pagefind и карту сайта в `website/dist/`.

Задача `docs` в `.github/workflows/ci.yml` собирает и проверяет сайт, затем загружает `website/dist/` как артефакт `mathwright-docs`.
Задача `deploy` скачивает этот артефакт и публикует его официальными действиями GitHub Pages.

## Разовая настройка репозитория

Откройте настройки репозитория и перейдите к разделу `Pages`.
Установите источник `GitHub Actions`.
Workflow использует окружение `github-pages` и встроенный `GITHUB_TOKEN` с разрешениями `pages: write` и `id-token: write`.

## URL сайта и базовый путь

`website/astro.config.mjs` читает `SITE_BASE` со значением по умолчанию `/mathwright/` и `SITE_URL` со значением по умолчанию `https://lipen.github.io`.
Собранный сайт использует этот базовый путь для страниц, ассетов Playground и сгенерированных ссылок.
Обновите значения по умолчанию, если репозиторий переедет или получит собственный домен.
Там же настроены редиректы со старых маршрутов `/how-to`, `/reference`, `/explanation`, `/tutorials` и `/examples` на их новые адреса в `/docs/`.
Подготовка локальных ассетов также сохраняет копии JSON-схем по путям `/docs/reference/schemas/` и `/reference/schemas/` для старых потребителей.

## Собрать и проверить локально

```sh
cd website
npm ci
npm run dev
```

`npm run dev` запускает подготовку `predev`, привязывается к `127.0.0.1`, выбирает свободный loopback-порт и печатает URL для открытия.
Для стабильного адреса подготовьте локальные ассеты и запустите Astro напрямую: `npm run stage && npx astro dev --host 127.0.0.1 --port 8765`.

```sh
cd website
npm run check
npm run build
npm run preview
```

`npm run check` проверяет исходники Astro и TypeScript.
`npm run build` подготавливает локальные ассеты, собирает все английские и русские маршруты в `website/dist/` и генерирует поисковый индекс Pagefind.
`npm run preview` локально обслуживает продакшен-сборку.
Из корня репозитория `just docs` собирает WASM и запускает dev-сервер, а `just docs-preview` собирает сайт и обслуживает `website/dist/` на свободном loopback-порту.
Остановить фоновый preview-сервер можно командой `cd website && npx astro preview stop`.

## Шаги задач docs и deploy

Задача `docs` ждёт лёгкую сборку `wasm-pkg` и затем:

1. Клонирует репозиторий и устанавливает Node.js 24.
2. Скачивает артефакт `wasm-pkg`, созданный задачей `wasm-pkg`, в `crates/mathwright-wasm/pkg`.
3. Устанавливает зависимости сайта и Playwright Chromium.
4. Проставляет `SITE_URL` и `SITE_BASE` из `GITHUB_REPOSITORY`.
5. Запускает `npm run check`, `npm run build`, проверки README, схем, llms, ссылок, двуязычного паритета и браузерные проверки.
6. Загружает `website/dist/` как артефакт `mathwright-docs`.

Задача `deploy` ждёт быстрые задачи `lint`, `test`, `golden` и `docs`, скачивает `mathwright-docs`, загружает его через `actions/upload-pages-artifact` и разворачивает через `actions/deploy-pages` в окружении `github-pages`.

CI на push и pull request остаётся быстрым: форматирование, clippy, Linux-тесты, golden-проверки, лёгкий WASM-пакет, проверка документации и развёртывание на `master`.
Кросс-платформенные тесты, C ABI smoke, JVM, Apple, Android-сборка, PDF, viewer, OpenHarmony, Node, полный WASM smoke, быстрый mutation, fuzz smoke, Miri и Kani вынесены в `.github/workflows/nightly.yml`, который запускается по расписанию и вручную.
Еженедельная и ручная smoke-проверка на Android-эмуляторе вынесена в `.github/workflows/android-emulator.yml`, а ручной полный mutation-аудит в `.github/workflows/mutation-full.yml`.
Rust-задачи используют общий `.github/actions/rust-cache`: `Swatinem/rust-cache@v2` с `cache-on-failure: true`, сохранением кэша только с `master` и sccache для нативных задач, чтобы PR переиспользовали кэш `master` и не переполняли общий лимит кэша репозитория.

Группа параллелизма `pages` выстраивает развёртывания в очередь, а группа параллелизма уровня workflow отменяет устаревшие запуски на той же ветке.

## Проверка ссылок

```sh
python3 tools/check_site_links.py website/dist
python3 tools/check_i18n.py
```

Проверка ссылок читает `SITE_BASE` или `website/astro.config.mjs`, обходит все HTML-страницы, разрешает относительные и корневые ссылки, проверяет якоря и URL публикаций из README и пропускает внешние схемы.
Двуязычная проверка сверяет, что у каждой английской страницы документации есть русская пара с заполненными `title` и `description`.
`just check-docs` запускает браузерные проверки Playwright и покрывает десктоп и мобильные раскладки, тему, язык, шапку и локализацию Playground, редиректы и старые URL схем. Установите Chromium один раз командой `npx playwright install chromium` в каталоге `website/`.

## Ручное развёртывание

Нажмите кнопку `Run workflow` на странице GitHub Actions с веткой `master`, чтобы запустить CI и развёртывание по требованию.
Тот же запуск доступен из GitHub CLI.

```sh
gh workflow run ci.yml --ref master
gh run list --workflow ci.yml --limit 5
gh run watch <run-id> --exit-status
```

`just ci` запускает CI на `master` и отслеживает новый запуск.

## Устранение неполадок

- Ошибка развёртывания `Pages` означает, что источник Pages в репозитории не установлен в `GitHub Actions`.
- Пропущенная задача `deploy` при ручном запуске означает, что выбранная ветка не `master`.
- Сломанные ссылки на проектном сайте обычно означают, что базовый путь в `astro.config.mjs` не совпадает с путём репозитория.
- Отсутствующая страница Playground означает, что `website/public/playground/` не был подготовлен перед сборкой.
- Отсутствие поиска в режиме разработки ожидаемо: Pagefind индексирует статический вывод во время `npm run build`.
