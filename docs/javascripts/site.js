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

  var topDimDelay = 1700;
  var topHideDelay = 3600;
  var topState = { button: null, dimTimer: 0, hideTimer: 0 };
  var lastScrollY = 0;

  function clearTopTimers() {
    if (topState.dimTimer) {
      window.clearTimeout(topState.dimTimer);
      topState.dimTimer = 0;
    }
    if (topState.hideTimer) {
      window.clearTimeout(topState.hideTimer);
      topState.hideTimer = 0;
    }
  }

  function showTop(button, dimDelay, hideDelay) {
    clearTopTimers();
    topState.button = button;
    button.classList.remove("mw-top-dim", "mw-top-gone");
    topState.dimTimer = window.setTimeout(function () {
      topState.dimTimer = 0;
      if (topState.button === button && !button.hidden) {
        button.classList.add("mw-top-dim");
      }
    }, dimDelay == null ? topDimDelay : dimDelay);
    topState.hideTimer = window.setTimeout(function () {
      topState.hideTimer = 0;
      if (topState.button === button) {
        button.classList.remove("mw-top-dim");
        button.classList.add("mw-top-gone");
      }
    }, hideDelay == null ? topHideDelay : hideDelay);
  }

  function pauseTop(button) {
    clearTopTimers();
    button.classList.remove("mw-top-dim", "mw-top-gone");
  }

  function resumeTop(button) {
    if (topState.button !== button || button.hidden) {
      return;
    }
    showTop(button, 900, 2600);
  }

  function resetTop(button) {
    clearTopTimers();
    if (topState.button === button) {
      topState.button = null;
    }
    button.classList.remove("mw-top-dim", "mw-top-gone");
  }

  function bindTopButton() {
    var button = document.querySelector('.md-top[data-md-component="top"]');
    if (!button) {
      return;
    }
    if (topState.button && topState.button !== button) {
      if (topState.button.__mwTopObserver) {
        topState.button.__mwTopObserver.disconnect();
      }
      clearTopTimers();
      topState.button = null;
    }
    if (button.dataset.mwTopBound !== "1") {
      button.dataset.mwTopBound = "1";
      button.addEventListener("pointerenter", function () {
        if (topState.button === button) {
          pauseTop(button);
        }
      });
      button.addEventListener("pointerleave", function () {
        resumeTop(button);
      });
      button.addEventListener("focus", function () {
        if (topState.button === button) {
          pauseTop(button);
        }
      });
      button.addEventListener("blur", function () {
        resumeTop(button);
      });
      button.__mwTopObserver = new MutationObserver(function () {
        if (button.hidden) {
          resetTop(button);
        } else if (topState.button !== button) {
          showTop(button, topDimDelay, topHideDelay);
        }
      });
      button.__mwTopObserver.observe(button, {
        attributes: true,
        attributeFilter: ["hidden"],
      });
    }
    if (!button.hidden && topState.button !== button) {
      topState.button = button;
      showTop(button, topDimDelay, topHideDelay);
    }
  }

  function handleTopScroll() {
    var button = document.querySelector('.md-top[data-md-component="top"]');
    if (!button) {
      return;
    }
    var y = window.scrollY || window.pageYOffset || 0;
    var goingUp = y < lastScrollY - 2;
    lastScrollY = y;
    if (y < 220) {
      if (topState.button === button) {
        resetTop(button);
      }
      return;
    }
    if (!goingUp || button.hidden) {
      return;
    }
    showTop(button, topDimDelay, topHideDelay);
  }

  if (!window.__mwTopScrollBound) {
    window.__mwTopScrollBound = true;
    lastScrollY = window.scrollY || 0;
    window.addEventListener("scroll", handleTopScroll, { passive: true });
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

    bindTopButton();
  }

  if (window.document$ && typeof window.document$.subscribe === "function") {
    window.document$.subscribe(init);
  } else {
    document.addEventListener("DOMContentLoaded", init);
  }
  init();
})();
