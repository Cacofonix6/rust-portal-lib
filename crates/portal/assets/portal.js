// The portal's own script. It draws toasts, which the server sends as the `portal-toast` htmx
// event, and turns requests that fail outright into error toasts, since htmx swaps nothing
// for them and the page would otherwise stay silent.
(() => {
  "use strict";

  const STATUS_LIFETIME = 5000;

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

  // Shows a toast. `kind` is "status" or "error"; errors stay until dismissed.
  function toast(kind, message) {
    const toasts = region();
    if (!toasts || !message) return;

    const item = document.createElement("div");
    item.className = "toast";
    item.dataset.kind = kind === "error" ? "error" : "status";
    item.setAttribute("role", kind === "error" ? "alert" : "status");

    const text = document.createElement("p");
    text.textContent = message;

    const close = document.createElement("button");
    close.type = "button";
    close.className = "dismiss";
    close.setAttribute("aria-label", "Dismiss");
    close.textContent = "×";
    close.addEventListener("click", () => dismiss(item));

    item.append(text, close);
    toasts.append(item);

    if (item.dataset.kind === "status") {
      setTimeout(() => dismiss(item), STATUS_LIFETIME);
    }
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
