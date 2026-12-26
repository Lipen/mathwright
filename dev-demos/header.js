import { setupThemeSelect } from "./theme.js";

const HEADER_HTML = `
  <a class="dd-brand" aria-label="Mathwright dev demos home">
    <svg class="dd-brand__mark" viewBox="0 0 32 32" fill="none" aria-hidden="true">
      <rect x="1" y="1" width="30" height="30" rx="8" fill="var(--dd-accent)"></rect>
      <path d="M8.8 22.8V10.4L16 17.1L23.2 10.4V22.8" fill="none" stroke="var(--dd-accent-ink)" stroke-width="2.7" stroke-linecap="square" stroke-linejoin="miter"></path>
    </svg>
    <span class="dd-brand__name">Mathwright <span>dev demos</span></span>
  </a>
  <label class="dd-theme">
    <span>Theme</span>
    <select class="dd-theme__select" id="theme-select" aria-label="Color theme">
      <option value="system">System</option>
      <option value="light">Light</option>
      <option value="dark">Dark</option>
    </select>
  </label>
`;

export function setupDevHeader() {
  const host = document.querySelector("[data-dev-header]");
  if (!host) return;
  const home = host.dataset.home === "../" ? "../" : "./";
  host.className = "dd-topbar";
  host.innerHTML = HEADER_HTML;
  host.querySelector(".dd-brand").setAttribute("href", home);
  setupThemeSelect(host.querySelector("#theme-select"));
}
