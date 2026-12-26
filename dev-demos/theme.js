const STORAGE_KEY = "mathwright-dev-theme";

function getStored() {
  try {
    const value = localStorage.getItem(STORAGE_KEY);
    return value === "light" || value === "dark" || value === "system" ? value : "system";
  } catch {
    return "system";
  }
}

function applyPreference(preference) {
  const root = document.documentElement;
  if (preference === "light" || preference === "dark") {
    root.dataset.theme = preference;
  } else {
    delete root.dataset.theme;
  }
}

export function setupThemeSelect(select) {
  if (!select) return;
  const initial = getStored();
  applyPreference(initial);
  select.value = initial;
  select.addEventListener("change", () => {
    const preference = select.value;
    applyPreference(preference);
    try {
      localStorage.setItem(STORAGE_KEY, preference);
    } catch {
      // Storage can be disabled by privacy settings.
    }
  });
}
