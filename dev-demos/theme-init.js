(() => {
  try {
    const stored = localStorage.getItem("mathwright-dev-theme");
    if (stored === "light" || stored === "dark") {
      document.documentElement.dataset.theme = stored;
    }
  } catch {
    // Storage can be disabled by privacy settings.
  }
})();
