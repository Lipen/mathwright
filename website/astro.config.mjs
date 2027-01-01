import { defineConfig } from "astro/config";
import starlight from "@astrojs/starlight";

const base = process.env.SITE_BASE ?? "/mathwright/";
const site = process.env.SITE_URL ?? "https://lipen.github.io";
const basePath = base.endsWith("/") ? base : `${base}/`;
const socialImage = new URL(`${basePath}og-cover.png`, site).href;
const socialImageAlt = "Mathwright: typeset once and render anywhere";
const structuredData = JSON.stringify({
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  name: "Mathwright",
  description: "Deterministic math layout and interchange runtime in Rust for TeX, Typst math, MathML Core, UnicodeMath, AsciiMath, OMML and AST JSON.",
  url: new URL(basePath, site).href,
  codeRepository: "https://github.com/Lipen/mathwright",
  programmingLanguage: "Rust",
  operatingSystem: "Linux, macOS, Windows, Android, iOS, OpenHarmony, WebAssembly",
  license: "https://opensource.org/license/mit",
  applicationCategory: "DeveloperApplication",
  offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
});

const legacyRedirects = Object.fromEntries(
  [
    ["examples", "docs/examples"],
    ["explanation/architecture", "docs/explanation/architecture"],
    ["explanation/determinism-and-performance", "docs/explanation/determinism-and-performance"],
    ["explanation/math-fonts-and-layout", "docs/explanation/math-fonts-and-layout"],
    ["explanation/platform-adapters", "docs/explanation/platform-adapters"],
    ["explanation/rendering-targets", "docs/explanation/rendering-targets"],
    ["how-to/embed-in-rust", "docs/how-to/embed-in-rust"],
    ["how-to/embed-on-openharmony", "docs/how-to/embed-on-openharmony"],
    ["how-to/embed-via-c-abi", "docs/how-to/embed-via-c-abi"],
    ["how-to/embed-in-cpp", "docs/how-to/embed-in-cpp"],
    ["how-to/export-pdf", "docs/how-to/export-pdf"],
    ["how-to/markdown-and-mdx", "docs/how-to/markdown-and-mdx"],
    ["how-to/publish-crates", "docs/contributing/publish-crates"],
    ["how-to/publish-npm", "docs/contributing/publish-npm"],
    ["how-to/publish-the-site", "docs/contributing/publish-the-site"],
    ["how-to/render-on-the-web", "docs/how-to/render-on-the-web"],
    ["how-to/use-desktop-viewer", "docs/how-to/use-desktop-viewer"],
    ["how-to/use-mathwright-from-agents", "docs/how-to/use-mathwright-from-agents"],
    ["how-to/use-the-cli", "docs/how-to/use-the-cli"],
    ["how-to/verify-font-subsets", "docs/how-to/verify-font-subsets"],
    ["how-to/verify-rendering", "docs/how-to/verify-rendering"],
    ["reference/agent-surface", "docs/reference/agent-surface"],
    ["reference/c-api", "docs/reference/c-api"],
    ["reference/cli", "docs/reference/cli"],
    ["reference/errors-and-limits", "docs/reference/errors-and-limits"],
    ["reference/input-formats", "docs/reference/input-formats"],
    ["reference/just-recipes", "docs/contributing/just-recipes"],
    ["reference/packages", "docs/reference/packages"],
    ["reference/scene-format", "docs/reference/scene-format"],
    ["reference/schemas", "docs/reference/schemas"],
    ["reference/surfaces", "docs/reference/surfaces"],
    ["reference/tex-subset", "docs/reference/tex-subset"],
    ["reference/typst-math-subset", "docs/reference/typst-math-subset"],
    ["tutorials/first-formula", "docs/tutorials/first-formula"],
  ].map(([from, to]) => [`/${from}`, `${base}${to}/`]),
);

export default defineConfig({
  site,
  base,
  redirects: legacyRedirects,
  devToolbar: { enabled: false },
  integrations: [
    starlight({
      title: "Mathwright",
      description:
        "Deterministic math layout and interchange runtime in Rust for TeX, Typst math, MathML, UnicodeMath, AsciiMath, OMML and AST JSON with OpenType MATH layout, SVG, PDF, PNG, Canvas and accessible MathML.",
      expressiveCode: {
        shiki: {
          langAlias: { meson: "python" },
        },
      },
      head: [
        { tag: "meta", attrs: { property: "og:image", content: socialImage } },
        { tag: "meta", attrs: { property: "og:image:type", content: "image/png" } },
        { tag: "meta", attrs: { property: "og:image:width", content: "1200" } },
        { tag: "meta", attrs: { property: "og:image:height", content: "630" } },
        { tag: "meta", attrs: { property: "og:image:alt", content: socialImageAlt } },
        { tag: "meta", attrs: { name: "twitter:image", content: socialImage } },
        { tag: "meta", attrs: { name: "theme-color", content: "#f4f2ec", media: "(prefers-color-scheme: light)" } },
        { tag: "meta", attrs: { name: "theme-color", content: "#080705", media: "(prefers-color-scheme: dark)" } },
        { tag: "meta", attrs: { name: "twitter:image:alt", content: socialImageAlt } },
        { tag: "script", attrs: { type: "application/ld+json" }, content: structuredData },
      ],
      logo: {
        light: "./src/assets/logo-light.svg",
        dark: "./src/assets/logo-dark.svg",
        alt: "Mathwright",
      },
      favicon: "/favicon.svg",
      defaultLocale: "root",
      locales: {
        root: { label: "English", lang: "en" },
        ru: { label: "Русский", lang: "ru" },
      },
      components: {
        Header: "./src/components/docs/Header.astro",
        Sidebar: "./src/components/docs/Sidebar.astro",
        PageTitle: "./src/components/docs/PageTitle.astro",
        ThemeSelect: "./src/components/docs/ThemeSelect.astro",
        LanguageSelect: "./src/components/docs/LanguageSelect.astro",
        SocialIcons: "./src/components/docs/SocialIcons.astro",
        Pagination: "./src/components/docs/Pagination.astro",
      },
      sidebar: [
        {
          label: "Start here",
          translations: { ru: "Начало" },
          items: [
            {
              label: "Documentation",
              translations: { ru: "Документация" },
              slug: "docs",
            },
            {
              label: "First formula",
              translations: { ru: "Первая формула" },
              slug: "docs/tutorials/first-formula",
            },
            {
              label: "Code examples",
              translations: { ru: "Примеры кода" },
              slug: "docs/examples",
            },
            {
              label: "Playground",
              translations: { ru: "Playground" },
              slug: "docs/playground",
            },
          ],
        },
        {
          label: "How-to",
          translations: { ru: "Руководства" },
          collapsed: true,
          items: [
            {
              label: "Use the CLI",
              translations: { ru: "Использовать CLI" },
              slug: "docs/how-to/use-the-cli",
            },
            {
              label: "Use from agents",
              translations: { ru: "Использовать из агентов" },
              slug: "docs/how-to/use-mathwright-from-agents",
            },
            {
              label: "Embed in Rust",
              translations: { ru: "Встроить в Rust" },
              slug: "docs/how-to/embed-in-rust",
            },
            {
              label: "Embed via C ABI",
              translations: { ru: "Встроить через C ABI" },
              slug: "docs/how-to/embed-via-c-abi",
            },
            {
              label: "Embed in C++",
              translations: { ru: "Встроить в C++" },
              slug: "docs/how-to/embed-in-cpp",
            },
            {
              label: "Embed in JVM",
              translations: { ru: "Встроить в JVM" },
              slug: "docs/how-to/embed-in-jvm",
            },
            {
              label: "Embed on Apple",
              translations: { ru: "Встроить на Apple" },
              slug: "docs/how-to/embed-on-apple",
            },
            {
              label: "Embed on Android",
              translations: { ru: "Встроить в Android" },
              slug: "docs/how-to/embed-on-android",
            },
            {
              label: "Render on the web",
              translations: { ru: "Работа в браузере" },
              slug: "docs/how-to/render-on-the-web",
            },
            {
              label: "Use the web component",
              translations: { ru: "Использовать веб-компонент" },
              slug: "docs/how-to/use-web-component",
            },
            {
              label: "MathML for accessibility and learning platforms",
              translations: { ru: "MathML для доступности и учебных платформ" },
              slug: "docs/how-to/use-mathml-for-accessibility-and-learning-platforms",
            },
            {
              label: "Markdown and MDX",
              translations: { ru: "Markdown и MDX" },
              slug: "docs/how-to/markdown-and-mdx",
            },
            {
              label: "Compose formulas in paragraphs",
              translations: { ru: "Формулы в абзацах" },
              slug: "docs/how-to/compose-formulas-in-paragraphs",
            },
            {
              label: "Breakable inline formula fragments",
              translations: { ru: "Разбиваемые inline-фрагменты" },
              slug: "docs/how-to/inline-formula-fragments",
            },
            {
              label: "Embed on OpenHarmony",
              translations: { ru: "Встроить в OpenHarmony" },
              slug: "docs/how-to/embed-on-openharmony",
            },
            {
              label: "Export PDF",
              translations: { ru: "Экспорт в PDF" },
              slug: "docs/how-to/export-pdf",
            },
            {
              label: "Desktop viewer",
              translations: { ru: "Настольный просмотрщик" },
              slug: "docs/how-to/use-desktop-viewer",
            },
            {
              label: "Verify font subsets",
              translations: { ru: "Проверка подмножеств шрифта" },
              slug: "docs/how-to/verify-font-subsets",
            },
            {
              label: "Verify rendering",
              translations: { ru: "Проверка рендеринга" },
              slug: "docs/how-to/verify-rendering",
            },
          ],
        },
        {
          label: "Reference",
          translations: { ru: "Справочник" },
          collapsed: true,
          items: [
            {
              label: "Choose a package",
              translations: { ru: "Выбор пакета" },
              slug: "docs/reference/packages",
            },
            {
              label: "Input formats",
              translations: { ru: "Входные форматы" },
              slug: "docs/reference/input-formats",
            },
            {
              label: "TeX",
              translations: { ru: "TeX" },
              slug: "docs/reference/tex-subset",
            },
            {
              label: "Typst math subset",
              translations: { ru: "Подмножество Typst math" },
              slug: "docs/reference/typst-math-subset",
            },
            {
              label: "CLI",
              translations: { ru: "CLI" },
              slug: "docs/reference/cli",
            },
            {
              label: "Agent surface",
              translations: { ru: "Интерфейс для агентов" },
              slug: "docs/reference/agent-surface",
            },
            {
              label: "Scene format",
              translations: { ru: "Формат Scene" },
              slug: "docs/reference/scene-format",
            },
            {
              label: "Errors and limits",
              translations: { ru: "Ошибки и лимиты" },
              slug: "docs/reference/errors-and-limits",
            },
            {
              label: "API and adapters",
              translations: { ru: "API и адаптеры" },
              slug: "docs/reference/surfaces",
            },
            {
              label: "C API",
              translations: { ru: "C API" },
              slug: "docs/reference/c-api",
            },
            {
              label: "JSON schemas",
              translations: { ru: "JSON-схемы" },
              slug: "docs/reference/schemas",
            },
          ],
        },
        {
          label: "Explanation",
          translations: { ru: "Устройство" },
          collapsed: true,
          items: [
            {
              label: "Architecture",
              translations: { ru: "Архитектура" },
              slug: "docs/explanation/architecture",
            },
            {
              label: "Extensions",
              translations: { ru: "Расширения" },
              slug: "docs/explanation/extensions",
            },
            {
              label: "How it compares",
              translations: { ru: "Сравнение с другими" },
              slug: "docs/explanation/comparison",
            },
            {
              label: "Math fonts and layout",
              translations: { ru: "Шрифты и вёрстка" },
              slug: "docs/explanation/math-fonts-and-layout",
            },
            {
              label: "Rendering targets",
              translations: { ru: "Цели рендеринга" },
              slug: "docs/explanation/rendering-targets",
            },
            {
              label: "Platform adapters",
              translations: { ru: "Платформенные адаптеры" },
              slug: "docs/explanation/platform-adapters",
            },
            {
              label: "Determinism and performance",
              translations: { ru: "Детерминизм и производительность" },
              slug: "docs/explanation/determinism-and-performance",
            },
          ],
        },
        {
          label: "Contributing",
          translations: { ru: "Сопровождение" },
          collapsed: true,
          items: [
            {
              label: "Publish crates",
              translations: { ru: "Публикация крейтов" },
              slug: "docs/contributing/publish-crates",
            },
            {
              label: "Publish npm",
              translations: { ru: "Публикация npm-пакетов" },
              slug: "docs/contributing/publish-npm",
            },
            {
              label: "Publish the site",
              translations: { ru: "Публикация сайта" },
              slug: "docs/contributing/publish-the-site",
            },
            {
              label: "Just recipes",
              translations: { ru: "Рецепты Just" },
              slug: "docs/contributing/just-recipes",
            },
          ],
        },
      ],
      customCss: ["./src/styles/global.css"],
      credits: false,
    }),
  ],
});
