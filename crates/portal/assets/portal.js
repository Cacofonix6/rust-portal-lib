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

// Charts: each <figure class="chart" data-src="…"> is drawn with uPlot from the JSON its
// handler returns (portal::Chart). Colours come from the theme's tokens, so a chart is redrawn
// when the theme changes. Drag to zoom; double-click or Reset zoom goes back.
(() => {
  "use strict";

  // Without uPlot (the portal didn't call Portal::charts), each chart says so.
  if (typeof uPlot === "undefined") {
    const explain = (root) => {
      const figures = root.matches?.("figure.chart[data-src]") ? [root] : root.querySelectorAll?.("figure.chart[data-src]") ?? [];
      for (const figure of figures) {
        if (figure.querySelector(".chart-error")) continue;
        const message = document.createElement("p");
        message.className = "chart-error";
        message.textContent = "Charts aren't turned on for this portal. Add .charts() to its Portal.";
        figure.append(message);
      }
    };
    document.addEventListener("DOMContentLoaded", () => explain(document.body));
    document.addEventListener("htmx:load", (event) => explain(event.target));
    return;
  }

  // Each figure's chart: its uPlot, its data, and its refresh timer.
  const charts = new Map();

  const token = (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim();

  function colours() {
    return {
      series: Array.from({ length: 8 }, (_, i) => token(`--portal-series-${i + 1}`)),
      ink: token("--portal-ink"),
      muted: token("--portal-muted"),
      rule: token("--portal-rule"),
      surface: token("--portal-surface"),
    };
  }

  // A series past the eighth has no colour of its own; it is drawn in the muted ink rather
  // than repeating one, so no two series ever look alike.
  const seriesColour = (c, i) => c.series[i] || c.muted;

  // #rrggbb with an alpha, for area fills.
  const withAlpha = (hex, alpha) =>
    /^#[0-9a-f]{6}$/i.test(hex) ? hex + Math.round(alpha * 255).toString(16).padStart(2, "0") : hex;

  const number = new Intl.NumberFormat(undefined, { maximumFractionDigits: 1 });
  const compact = new Intl.NumberFormat(undefined, { notation: "compact", maximumFractionDigits: 1 });

  function bytes(value) {
    const units = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let i = 0;
    while (Math.abs(value) >= 1024 && i < units.length - 1) {
      value /= 1024;
      i += 1;
    }
    return `${Math.abs(value) >= 100 || i === 0 ? Math.round(value) : number.format(value)} ${units[i]}`;
  }

  // How the chart writes its values: on the y axis, and in the read-out and table.
  // Tick steps for bytes: round numbers of KiB, MiB, GiB and so on, not of decimal bytes.
  const BYTE_STEPS = [1, 1024, 1024 ** 2, 1024 ** 3, 1024 ** 4, 1024 ** 5].flatMap((unit) =>
    [1, 2, 5, 10, 20, 50, 100, 200, 500].map((n) => n * unit),
  );

  function formats(data) {
    if (data.bytes) return { tick: bytes, value: bytes, steps: BYTE_STEPS };

    const unit = data.unit || "";
    const join = unit === "" || unit === "%" ? "" : " ";
    return {
      tick: (v) => (Math.abs(v) >= 10000 ? compact.format(v) : number.format(v)) + join + unit,
      value: (v) => number.format(v) + join + unit,
    };
  }

  const when = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });

  function options(figure, data, width, height) {
    const c = colours();
    const format = formats(data);
    const font = `12px ${token("--portal-text") || "sans-serif"}`;

    const axis = {
      stroke: c.muted,
      font,
      grid: { stroke: c.rule, width: 1 },
      ticks: { show: false },
      border: { show: true, stroke: c.rule, width: 1 },
    };

    return {
      width,
      height,
      padding: [8, 24, 0, 0],
      legend: { show: false },
      cursor: {
        y: false,
        drag: { x: true, y: false, setScale: true },
        points: {
          size: 9,
          width: 2,
          stroke: () => c.surface,
          fill: (u, i) => seriesColour(c, i - 1),
        },
      },
      scales: {
        // Bars are centred on their times, so pad the ends by half a step to show them whole.
        x: {
          time: true,
          range: (u, min, max) => {
            const xs = data.x;
            if (!data.series.some((s) => s.kind === "bars") || xs.length < 2) return [min, max];
            const half = (xs[1] - xs[0]) / 2;
            return [min - half, max + half];
          },
        },
        y: {
          range: (u, low, high) => {
            if (low == null || high == null) return [data.min ?? 0, data.max ?? 1];
            const [min, max] = uPlot.rangeNum(Math.min(low, 0), high, 0.1, true);
            return [data.min ?? (low >= 0 ? 0 : min), data.max ?? max];
          },
        },
      },
      axes: [
        { ...axis, space: 70 },
        {
          ...axis,
          size: 64,
          values: (u, ticks) => ticks.map(format.tick),
          ...(format.steps && { incrs: format.steps }),
        },
      ],
      series: [
        {},
        ...data.series.map((s, i) => {
          const colour = seriesColour(c, i);
          const series = { label: s.label, stroke: colour, width: 2, points: { show: false } };

          if (s.kind === "area") series.fill = withAlpha(colour, 0.12);
          if (s.kind === "bars") {
            series.fill = colour;
            series.width = 0;
            series.paths = uPlot.paths.bars({ size: [0.7, 24], radius: 0.2, gap: 2 });
          }
          return series;
        }),
      ],
      hooks: {
        setCursor: [(u) => readout(figure, u)],
        setScale: [(u, key) => key === "x" && zoomed(figure, u)],
      },
    };
  }

  const columns = (data) => [data.x, ...data.series.map((s) => s.values)];

  // The read-out under the pointer: the time, then every series' value, value first.
  function readout(figure, u) {
    const state = charts.get(figure);
    if (!state) return;

    const tip = state.tip;
    const i = u.cursor.idx;
    if (i == null || u.cursor.left < 0) {
      tip.hidden = true;
      return;
    }

    const c = colours();
    const format = formats(state.data);
    const time = document.createElement("time");
    time.textContent = when.format(new Date(state.data.x[i] * 1000));

    const rows = state.data.series.map((s, n) => {
      const row = document.createElement("div");
      const key = document.createElement("span");
      key.className = s.kind === "line" ? "chart-key" : "chart-key block";
      key.style.setProperty("--key", seriesColour(c, n));
      const value = document.createElement("strong");
      const v = s.values[i];
      value.textContent = v == null ? "–" : format.value(v);
      const label = document.createElement("span");
      label.textContent = s.label;
      row.append(key, value, label);
      return row;
    });

    tip.replaceChildren(time, ...rows);
    tip.hidden = false;

    // Beside the pointer, on whichever side has room.
    const plot = u.over.getBoundingClientRect();
    const box = state.plot.getBoundingClientRect();
    const x = plot.left - box.left + u.cursor.left;
    const flip = x + tip.offsetWidth + 16 > box.width;
    tip.style.left = `${flip ? x - tip.offsetWidth - 12 : x + 12}px`;
  }

  // Shows Reset zoom while the chart is zoomed in.
  function zoomed(figure, u) {
    const state = charts.get(figure);
    if (!state) return;

    const xs = state.data.x;
    const scale = u.scales.x;
    state.zoomed = xs.length > 1 && (scale.min > xs[0] + 0.5 || scale.max < xs[xs.length - 1] - 0.5);
    state.reset.hidden = !state.zoomed;
  }

  function legend(figure, data) {
    figure.querySelector(".chart-legend")?.remove();
    if (data.series.length < 2) return;

    const c = colours();
    const list = document.createElement("ul");
    list.className = "chart-legend";
    data.series.forEach((s, i) => {
      const item = document.createElement("li");
      const key = document.createElement("span");
      key.className = s.kind === "line" ? "chart-key" : "chart-key block";
      key.style.setProperty("--key", seriesColour(c, i));
      const label = document.createElement("span");
      label.textContent = s.label;
      item.append(key, label);
      list.append(item);
    });
    figure.querySelector(".chart-plot").after(list);
  }

  // The chart's values as a table, built when it is opened.
  function table(figure) {
    const details = document.createElement("details");
    details.className = "chart-data";
    const summary = document.createElement("summary");
    summary.textContent = "Data";
    details.append(summary);

    details.addEventListener("toggle", () => {
      const state = charts.get(figure);
      details.querySelector(".table-scroll")?.remove();
      if (!details.open || !state) return;

      const format = formats(state.data);
      const t = document.createElement("table");
      const head = t.createTHead().insertRow();
      ["Time", ...state.data.series.map((s) => s.label)].forEach((name, i) => {
        const th = document.createElement("th");
        th.textContent = name;
        if (i > 0) th.className = "num";
        head.append(th);
      });

      const body = t.createTBody();
      state.data.x.forEach((x, i) => {
        const row = body.insertRow();
        row.insertCell().textContent = when.format(new Date(x * 1000));
        for (const s of state.data.series) {
          const cell = row.insertCell();
          cell.className = "num";
          cell.textContent = s.values[i] == null ? "–" : format.value(s.values[i]);
        }
      });

      const box = document.createElement("div");
      box.className = "table-scroll";
      box.append(t);
      details.append(box);
    });

    return details;
  }

  function draw(figure) {
    const state = charts.get(figure);
    state.uplot?.destroy();
    state.uplot = new uPlot(
      options(figure, state.data, state.plot.clientWidth, state.plot.clientHeight),
      columns(state.data),
      state.plot,
    );
    state.plot.append(state.tip);
    legend(figure, state.data);
    zoomed(figure, state.uplot);
  }

  async function load(figure) {
    const state = charts.get(figure);
    figure.classList.add("loading");

    try {
      const response = await fetch(figure.dataset.src, { headers: { Accept: "application/json" } });
      if (!response.ok) throw new Error(`The server answered ${response.status}.`);
      const data = await response.json();
      if (!figure.isConnected) return;

      figure.querySelector(".chart-error")?.remove();
      state.data = data;

      // A refresh keeps the zoom the reader chose.
      if (state.uplot && state.zoomed) state.uplot.setData(columns(data), false);
      else draw(figure);
    } catch (error) {
      if (!figure.isConnected) return;
      let message = figure.querySelector(".chart-error");
      if (!message) {
        message = document.createElement("p");
        message.className = "chart-error";
        message.setAttribute("role", "alert");
        state.plot.before(message);
      }
      message.textContent = `Couldn't load this chart's data. ${error.message}`;
    } finally {
      figure.classList.remove("loading");
    }
  }

  function start(figure) {
    if (charts.has(figure)) return;

    const plot = document.createElement("div");
    plot.className = "chart-plot";
    const tip = document.createElement("div");
    tip.className = "chart-tip";
    tip.hidden = true;

    const reset = document.createElement("button");
    reset.type = "button";
    reset.className = "chart-reset secondary outline";
    reset.textContent = "Reset zoom";
    reset.hidden = true;
    reset.addEventListener("click", () => {
      // Setting the data again fits the axes to all of it.
      const state = charts.get(figure);
      state.uplot.setData(columns(state.data));
    });

    figure.append(plot, table(figure), reset);

    const state = { plot, tip, reset, data: null, uplot: null, zoomed: false, timer: null };
    charts.set(figure, state);

    state.resize = new ResizeObserver(() => {
      if (state.uplot) state.uplot.setSize({ width: plot.clientWidth, height: plot.clientHeight });
    });
    state.resize.observe(plot);

    load(figure);

    const every = Number(figure.dataset.refresh);
    if (every > 0) state.timer = setInterval(() => (figure.isConnected ? load(figure) : stop(figure)), every * 1000);
  }

  function stop(figure) {
    const state = charts.get(figure);
    if (!state) return;
    clearInterval(state.timer);
    state.resize.disconnect();
    state.uplot?.destroy();
    charts.delete(figure);
  }

  function scan(root) {
    for (const figure of charts.keys()) if (!figure.isConnected) stop(figure);
    const figures = root.matches?.("figure.chart[data-src]") ? [root] : root.querySelectorAll?.("figure.chart[data-src]") ?? [];
    for (const figure of figures) start(figure);
  }

  document.addEventListener("DOMContentLoaded", () => scan(document.body));
  document.addEventListener("htmx:load", (event) => scan(event.target));

  // A theme change recolours every chart: the colours are read from the tokens when drawn.
  const redraw = () => {
    for (const [figure, state] of charts) if (state.data) draw(figure);
  };
  new MutationObserver(redraw).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", redraw);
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
