// The portal's own script. It draws toasts, which the server sends as the `portal-toast` htmx
// event, and turns requests that fail outright into error toasts, since htmx swaps nothing
// for them and the page would otherwise stay silent.
(() => {
  "use strict";

  // How long each kind stays, in milliseconds; errors stay until dismissed.
  const LIFETIME = { info: 5000, success: 5000, warning: 8000 };

  // Each kind has its own icon, so the kinds differ by more than colour.
  const ICONS = {
    info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5.5M12 7.6v.1"/>',
    success: '<circle cx="12" cy="12" r="9"/><path d="M8 12.4l2.7 2.7L16.2 9.5"/>',
    warning: '<path d="M12 3.8L21.2 19.5H2.8Z"/><path d="M12 10v4.3M12 17.1v.1"/>',
    error: '<circle cx="12" cy="12" r="9"/><path d="M9.2 9.2l5.6 5.6M14.8 9.2l-5.6 5.6"/>',
  };

  const region = () => document.getElementById("toasts");

  const reducedMotion = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  function dismiss(toast) {
    if (!toast.isConnected) return;

    if (reducedMotion()) {
      toast.remove();
      return;
    }

    toast.classList.add("leaving");
    toast.addEventListener("animationend", () => toast.remove(), { once: true });
  }

  // Shows a toast of `kind`: "info", "success", "warning" or "error".
  function toast(kind, message) {
    const toasts = region();
    if (!toasts || !message) return;

    if (!(kind in ICONS)) kind = "info";

    const item = document.createElement("div");
    item.className = "toast";
    item.dataset.kind = kind;
    item.setAttribute("role", kind === "error" || kind === "warning" ? "alert" : "status");

    const icon = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    icon.setAttribute("class", "icon");
    icon.setAttribute("viewBox", "0 0 24 24");
    icon.setAttribute("aria-hidden", "true");
    icon.innerHTML = ICONS[kind];

    const text = document.createElement("p");
    text.textContent = message;

    const close = document.createElement("button");
    close.type = "button";
    close.className = "dismiss";
    close.setAttribute("aria-label", "Dismiss");
    close.textContent = "×";
    close.addEventListener("click", () => dismiss(item));

    item.append(icon, text, close);
    toasts.append(item);

    const lifetime = LIFETIME[kind];
    if (!lifetime) return;

    // Hovering or focusing a toast holds it open; leaving starts the clock again.
    let timer = setTimeout(() => dismiss(item), lifetime);

    const hold = () => clearTimeout(timer);
    const release = () => {
      clearTimeout(timer);
      timer = setTimeout(() => dismiss(item), lifetime);
    };

    item.addEventListener("mouseenter", hold);
    item.addEventListener("focusin", hold);
    item.addEventListener("mouseleave", release);
    item.addEventListener("focusout", release);
  }

  document.addEventListener("portal-toast", (event) => {
    const detail = event.detail || {};
    const toasts = Array.isArray(detail.value) ? detail.value : [detail];

    for (const { kind, message } of toasts) toast(kind, message);
  });

  document.addEventListener("htmx:responseError", (event) => {
    const status = event.detail.xhr.status;

    toast("error", `The server hit an error (${status}). Its logs have the details; try again once it's fixed.`);
  });

  document.addEventListener("htmx:sendError", () => {
    toast("error", "Couldn't reach the server. Check that it's running, then try again.");
  });

  window.portal = { toast };
})();

// Every table in the page scrolls sideways in its own box when it is wider than the page,
// including tables htmx swaps in later. A table already in one is left as it is.
(() => {
  "use strict";

  function wrapTables(root) {
    const tables = root.matches?.("table") ? [root] : root.querySelectorAll?.("table") ?? [];

    for (const table of tables) {
      if (!table.closest("main") || table.parentElement.classList.contains("table-scroll")) continue;

      const box = document.createElement("div");
      box.className = "table-scroll";
      table.replaceWith(box);
      box.append(table);
    }
  }

  document.addEventListener("DOMContentLoaded", () => wrapTables(document.body));
  document.addEventListener("htmx:load", (event) => wrapTables(event.target));
})();

// The theme switch in the sidebar: system, light or dark, remembered in the browser. The page's
// head applies the saved theme before it draws; this keeps the switch and the page in step.
(() => {
  "use strict";

  const KEY = "portal-theme";

  function saved() {
    try {
      const theme = localStorage.getItem(KEY);
      return theme === "light" || theme === "dark" ? theme : "system";
    } catch {
      return "system";
    }
  }

  function apply(theme) {
    if (theme === "system") delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = theme;

    for (const input of document.querySelectorAll('input[name="portal-theme"]')) {
      input.checked = input.value === theme;
    }
  }

  // Each page brings its own switch, boosted navigation included; show it and mark the choice.
  function show() {
    for (const fieldset of document.querySelectorAll("fieldset.theme[hidden]")) fieldset.hidden = false;
    apply(saved());
  }

  document.addEventListener("DOMContentLoaded", show);
  document.addEventListener("htmx:load", show);

  document.addEventListener("change", (event) => {
    if (event.target.name !== "portal-theme") return;

    const theme = event.target.value;
    try {
      if (theme === "system") localStorage.removeItem(KEY);
      else localStorage.setItem(KEY, theme);
    } catch {}
    apply(theme);
  });

  // A choice made in another tab applies here too.
  window.addEventListener("storage", (event) => {
    if (event.key === KEY) apply(saved());
  });
})();

// The account menu is a <details>; close it on Escape or a click anywhere outside it.
(() => {
  "use strict";

  const openMenus = () => document.querySelectorAll("details.account[open]");

  document.addEventListener("click", (event) => {
    for (const menu of openMenus()) {
      if (!menu.contains(event.target)) menu.open = false;
    }
  });

  document.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;

    for (const menu of openMenus()) {
      menu.open = false;
      menu.querySelector("summary")?.focus();
    }
  });
})();
