(function () {
  "use strict";

  var desktopQuery = "(min-width: 76.25em)";

  function readStored(key) {
    try {
      return window.localStorage.getItem(key);
    } catch (_error) {
      return null;
    }
  }

  function writeStored(key, value) {
    try {
      window.localStorage.setItem(key, value);
    } catch (_error) {
      // Storage may be unavailable in private or embedded contexts.
    }
  }

  function syncFrameTheme() {
    var frame = document.querySelector(".mw-playground-frame");
    if (!frame || !frame.contentWindow) {
      return;
    }
    var dark = document.body.getAttribute("data-md-color-scheme") === "slate";
    frame.contentWindow.postMessage({ type: "mw-theme", scheme: dark ? "dark" : "light" }, "*");
  }

  function init() {
    var body = document.body;
    if (!body) {
      return;
    }
    var playground = Boolean(document.querySelector(".mw-playground-frame"));
    body.classList.toggle("mw-playground-page", playground);

    var frame = document.querySelector(".mw-playground-frame");
    if (frame && frame.dataset.mwThemeBound !== "1") {
      frame.dataset.mwThemeBound = "1";
      frame.addEventListener("load", syncFrameTheme);
    }
    if (!window.__mwThemeObserver) {
      window.__mwThemeObserver = new MutationObserver(syncFrameTheme);
      window.__mwThemeObserver.observe(body, {
        attributes: true,
        attributeFilter: ["data-md-color-scheme"],
      });
    }
    syncFrameTheme();

    var key = playground ? "mw-nav-open:playground" : "mw-nav-open";
    var stored = readStored(key);
    var open = stored === null ? !playground : stored === "1";

    function apply(nextOpen, persist) {
      open = nextOpen;
      body.classList.toggle("mw-nav-open", playground && open);
      body.classList.toggle("mw-nav-collapsed", !playground && !open);
      var button = document.getElementById("mw-nav-toggle");
      if (button) {
        button.setAttribute("aria-expanded", String(open));
      }
      if (persist) {
        writeStored(key, open ? "1" : "0");
      }
    }

    apply(open, false);

    var button = document.getElementById("mw-nav-toggle");
    if (button && button.dataset.mwNavBound !== "1") {
      button.dataset.mwNavBound = "1";
      button.addEventListener("click", function () {
        apply(!open, true);
      });
    }

    // Keep the toggle usable if the viewport crosses the desktop breakpoint.
    if (!window.matchMedia(desktopQuery).matches) {
      var sidebar = document.querySelector(".md-sidebar--primary");
      if (sidebar) {
        sidebar.scrollTop = 0;
      }
    }
  }

  if (window.document$ && typeof window.document$.subscribe === "function") {
    window.document$.subscribe(init);
  } else {
    document.addEventListener("DOMContentLoaded", init);
  }
  init();
})();
