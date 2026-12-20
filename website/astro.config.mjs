import { defineConfig } from "astro/config";
import starlight from "@astrojs/starlight";

const base = process.env.SITE_BASE ?? "/mathwright/";
const site = process.env.SITE_URL ?? "https://lipen.github.io";
const isDev = process.env.NODE_ENV !== "production";
const labHead = isDev
  ? [
      {
        tag: "script",
        content:
          "try{const a=localStorage.getItem('mw-accent');const f=localStorage.getItem('mw-font');const c=localStorage.getItem('mw-accent-custom');if(a)document.documentElement.dataset.accent=a;if(f)document.documentElement.dataset.font=f;if(a==='custom'&&c)document.documentElement.style.setProperty('--accent-custom',c);}catch{}",
      },
    ]
  : [];

export default defineConfig({
  site,
  base,
  devToolbar: { enabled: false },
  integrations: [
    starlight({
      title: "Mathwright",
      description:
        "Deterministic TeX and Typst math rendering in Rust with OpenType MATH layout, SVG, PDF, PNG, Canvas and accessible MathML.",
      logo: {
        src: "./src/assets/logo.svg",
        alt: "Mathwright",
      },
      favicon: "/favicon.svg",
      head: labHead,
      defaultLocale: "root",
      locales: {
        root: { label: "English", lang: "en" },
        ru: { label: "Русский", lang: "ru" },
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
              label: "Input formats",
              translations: { ru: "Входные форматы" },
              slug: "docs/reference/input-formats",
            },
          ],
        },
      ],
      social: [
        {
          icon: "github",
          label: "GitHub",
          href: "https://github.com/Lipen/mathwright",
        },
      ],
      customCss: ["./src/styles/global.css"],
      credits: false,
    }),
  ],
});
