/*
 * Oniya Table — Zero-dependency Best-in-Class Smart DataGrid for <table data-on-table>.
 * Features: custom colors/backgrounds/themes, striped/bordered/hover/sticky-header, density switcher,
 * global + field-specific search, toggleable per-column filters, SVG sort indicators,
 * column visibility toggle, inline editing, pagination + page-size selector, row selection, CSV/JSON/Print.
 */
(() => {
  const escCsv = (v) => {
    const s = String(v ?? "").replace(/\r?\n/g, " ").trim();
    return /[",]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  };

  const downloadFile = (name, content, type) => {
    const blob = new Blob([content], { type });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  };

  const SVG_SORT_NONE = `<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" style="opacity:0.45;flex-shrink:0"><path d="M5 6l3-3 3 3"/><path d="M5 10l3 3 3-3"/></svg>`;
  const SVG_SORT_ASC = `<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="flex-shrink:0"><path d="M4.5 9.5L8 6l3.5 3.5"/></svg>`;
  const SVG_SORT_DESC = `<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="flex-shrink:0"><path d="M4.5 6.5L8 10l3.5-3.5"/></svg>`;
  const SVG_FILTER = `<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M2 3h12l-4.5 5.2v4.3l-3 1.5V8.2L2 3z"/></svg>`;
  const SVG_SEARCH = `<svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><circle cx="7" cy="7" r="4.5"/><path d="M10.5 10.5L14 14"/></svg>`;

  const ensureStyles = () => {
    if (document.getElementById("on-table-pro-style")) return;
    const style = document.createElement("style");
    style.id = "on-table-pro-style";
    style.textContent = `
      .on-tbl-host {
        background: var(--on-tbl-bg, transparent);
        color: var(--on-tbl-fg, inherit);
        border-radius: var(--on-tbl-radius, var(--on-radius-md));
      }
      .on-tbl-host .on-table-wrap {
        background: transparent;
        border-color: var(--on-tbl-border, var(--on-border));
      }
      .on-tbl-host .on-table {
        color: var(--on-tbl-fg, inherit);
        background: transparent;
      }
      .on-tbl-host .on-table th,
      .on-tbl-host .on-table td {
        padding: var(--on-tbl-pad, 0.65rem 0.85rem);
        border-color: var(--on-tbl-border, var(--on-border));
        color: inherit;
      }
      .on-tbl-host .on-table thead th {
        background: var(--on-tbl-head-bg, var(--on-surface-muted));
        color: var(--on-tbl-head-fg, var(--on-fg));
      }
      .on-tbl-host .on-table tbody tr { background: transparent; color: var(--on-tbl-fg, inherit); }
      .on-tbl-host[data-sticky="true"] .on-table-wrap { overflow-y: auto; max-height: var(--on-tbl-max-h, 24rem); }
      .on-tbl-host[data-sticky="true"] .on-table thead th { position: sticky; top: 0; z-index: 2; }
      .on-tbl-host[data-striped="true"] .on-table tbody tr:nth-child(even) { background: var(--on-tbl-stripe, color-mix(in oklch, var(--on-tbl-fg, var(--on-fg)) 5%, transparent)); }
      .on-tbl-host[data-hover="true"] .on-table tbody tr:hover { background: var(--on-tbl-hover, color-mix(in oklch, var(--on-tbl-accent, var(--on-accent)) 10%, transparent)); }
      .on-tbl-host[data-bordered="true"] .on-table th,
      .on-tbl-host[data-bordered="true"] .on-table td { border: 1px solid var(--on-tbl-border, var(--on-border)); }
      .on-tbl-host .on-table tbody tr[data-selected="true"] { background: color-mix(in oklch, var(--on-tbl-accent, var(--on-accent)) 16%, transparent); }
      .on-tbl-host[data-density="compact"] { --on-tbl-pad: 0.35rem 0.65rem; }
      .on-tbl-host[data-density="normal"]  { --on-tbl-pad: 0.65rem 0.85rem; }
      .on-tbl-host[data-density="relaxed"] { --on-tbl-pad: 0.95rem 1.1rem; }
      .on-tbl-host .on-tbl-ctrl,
      .on-tbl-host .on-btn[data-size="sm"],
      .on-tbl-host .on-select,
      .on-tbl-host .on-tbl-search-box {
        height: 2rem; min-height: 2rem; box-sizing: border-box;
        padding-top: 0; padding-bottom: 0;
        font-size: 0.8rem; line-height: 1;
      }
      .on-tbl-host .on-select { padding: 0 1.85rem 0 0.65rem; }
      .on-tbl-host .on-btn[data-size="sm"] { display: inline-flex; align-items: center; gap: 0.35rem; }
      .on-tbl-th-inner { display: inline-flex; align-items: center; justify-content: space-between; gap: 0.4rem; width: 100%; }
      .on-tbl-search-box {
        display: inline-flex; align-items: center; gap: 0.4rem;
        border: 1px solid var(--on-tbl-border, var(--on-border));
        border-radius: var(--on-radius-sm);
        background: color-mix(in oklch, var(--on-tbl-fg, var(--on-fg)) 5%, var(--on-surface));
        padding: 0 0.55rem;
      }
      .on-tbl-search-box input {
        border: 0; outline: none; background: transparent; color: var(--on-fg);
        font: inherit; font-size: 0.8rem; min-width: 9rem; width: 11rem; height: 100%;
      }
      .on-tbl-filter-group {
        display: flex; align-items: center; width: 100%; min-width: 6.5rem;
        border: 1px solid color-mix(in oklch, var(--on-tbl-head-fg, var(--on-fg)) 20%, transparent);
        border-radius: var(--on-radius-sm);
        background: color-mix(in oklch, var(--on-tbl-head-fg, var(--on-fg)) 6%, var(--on-surface));
        overflow: hidden; height: 1.85rem;
      }
      .on-tbl-filter-group:focus-within { border-color: var(--on-tbl-accent, var(--on-accent)); }
      .on-tbl-op {
        border: 0; border-right: 1px solid color-mix(in oklch, var(--on-tbl-head-fg, var(--on-fg)) 15%, transparent);
        background: transparent; color: var(--on-fg-muted);
        font: inherit; font-size: 0.72rem; font-weight: 600; padding: 0 0.25rem; height: 100%; cursor: pointer; outline: none;
      }
      .on-tbl-col-filter {
        flex: 1; min-width: 3rem; border: 0; padding: 0 0.45rem; font: inherit; font-size: 0.75rem; font-weight: 400;
        background: transparent; color: var(--on-fg); outline: none; height: 100%;
      }
      .on-tbl-col-filter::placeholder { color: var(--on-fg-muted); opacity: 0.75; }
      .on-tbl-pager { color: var(--on-tbl-fg, var(--on-fg-muted)); opacity: 0.85; font-size: 0.78rem; }
      .on-tbl-sel-badge {
        display: inline-flex; align-items: center; padding: 0.2rem 0.55rem;
        border-radius: 9999px; font-size: 0.75rem; font-weight: 500;
        border: 1px solid var(--on-tbl-border, var(--on-border));
        color: var(--on-tbl-fg, var(--on-fg-muted));
        background: color-mix(in oklch, var(--on-tbl-fg, var(--on-fg)) 6%, transparent);
        white-space: nowrap;
      }
      .on-tbl-sel-badge[data-active="true"] {
        background: var(--on-tbl-accent, var(--on-accent));
        color: #fff; border-color: transparent;
      }
      .on-tbl-editing { padding: 0.25rem 0.45rem !important; }
      .on-tbl-bulk-bar {
        display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;
        padding: 0.45rem 0.75rem; border-radius: var(--on-radius-sm);
        border: 1px solid color-mix(in oklch, var(--on-tbl-accent, var(--on-accent)) 35%, transparent);
        background: color-mix(in oklch, var(--on-tbl-accent, var(--on-accent)) 10%, transparent);
      }
      .on-tbl-cell-input {
        width: 100%; min-width: 4rem; box-sizing: border-box;
        padding: 0.3rem 0.45rem; font: inherit; font-size: inherit;
        color: var(--on-fg); background: var(--on-surface);
        border: 2px solid var(--on-tbl-accent, var(--on-accent));
        border-radius: var(--on-radius-sm); outline: none;
      }
      .on-tbl-editable td:not([data-on-sel-col]) { cursor: cell; }
      .on-tbl-editable td:not([data-on-sel-col]):hover { box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--on-tbl-accent, var(--on-accent)) 35%, transparent); }
      @keyframes onTblSaved { from { background: color-mix(in oklch, var(--on-success) 24%, transparent); } to { background: transparent; } }
      .on-tbl-saved { animation: onTblSaved 0.65s ease-out; }
    `;
    document.head.appendChild(style);
  };

  const applyTheme = (table) => {
    const host = table?.closest(".on-tbl-host");
    if (!host) return;
    const map = [
      ["data-bg", "--on-tbl-bg"],
      ["data-color", "--on-tbl-fg"],
      ["data-accent", "--on-tbl-accent"],
      ["data-header-bg", "--on-tbl-head-bg"],
      ["data-header-color", "--on-tbl-head-fg"],
      ["data-stripe-bg", "--on-tbl-stripe"],
      ["data-hover-bg", "--on-tbl-hover"],
      ["data-border-color", "--on-tbl-border"],
      ["data-radius", "--on-tbl-radius"],
      ["data-max-height", "--on-tbl-max-h"]
    ];
    map.forEach(([attr, cssVar]) => {
      const val = table.getAttribute(attr);
      if (val) host.style.setProperty(cssVar, val);
      else host.style.removeProperty(cssVar);
    });
    const hasBg = Boolean(table.getAttribute("data-bg"));
    host.style.padding = hasBg ? "0.9rem" : "";
    if (!table.getAttribute("data-border-color") && hasBg) {
      host.style.setProperty("--on-tbl-border", "color-mix(in oklch, var(--on-tbl-fg, var(--on-fg)) 15%, transparent)");
    }
    host.setAttribute("data-striped", table.getAttribute("data-striped") === "true" ? "true" : "false");
    host.setAttribute("data-hover", table.getAttribute("data-hover") !== "false" ? "true" : "false");
    host.setAttribute("data-bordered", table.getAttribute("data-bordered") === "true" ? "true" : "false");
    host.setAttribute("data-sticky", table.getAttribute("data-sticky-header") === "true" ? "true" : "false");
    host.setAttribute("data-density", table.getAttribute("data-density") || (table.getAttribute("data-compact") === "true" ? "compact" : "normal"));
  };

  const tableToRows = (table) => {
    const headers = Array.from(table.querySelectorAll("thead tr:first-child th"))
      .filter((th) => !th.hasAttribute("data-on-sel-col"))
      .map((th) => th.getAttribute("data-label") || th.textContent.trim());
    const rows = Array.from(table.querySelectorAll("tbody tr")).map((tr) => {
      const cells = Array.from(tr.children).filter((td) => !td.hasAttribute("data-on-sel-col"));
      return cells.map((td) => td.textContent.trim());
    });
    return { headers, rows };
  };

  const exportCSV = (table, filename = "table-export.csv") => {
    const { headers, rows } = tableToRows(table);
    const lines = [headers.map(escCsv).join(","), ...rows.map((r) => r.map(escCsv).join(","))];
    downloadFile(filename, lines.join("\n"), "text/csv;charset=utf-8");
    window.Oniya?.toast("Exported CSV", { variant: "success" });
  };

  const exportJSON = (table, filename = "table-export.json") => {
    const { headers, rows } = tableToRows(table);
    const data = rows.map((r) => Object.fromEntries(headers.map((h, i) => [h || `col_${i + 1}`, r[i] ?? ""])));
    downloadFile(filename, JSON.stringify(data, null, 2), "application/json");
    window.Oniya?.toast("Exported JSON", { variant: "success" });
  };

  const printTable = (table) => {
    const win = window.open("", "_blank", "width=900,height=700");
    if (!win) { window.print(); return; }
    win.document.write(`<!doctype html><html><head><title>Print Table</title><style>body{font-family:system-ui,sans-serif;padding:24px}table{width:100%;border-collapse:collapse;font-size:13px}th,td{border:1px solid #d4d4d8;padding:8px 10px;text-align:left}th{background:#f4f4f5}</style></head><body>${table.outerHTML}</body></html>`);
    win.document.close();
    win.focus();
    win.print();
  };

  const initTable = (table) => {
    if (!table || table.dataset.onTableReady) return;
    table.dataset.onTableReady = "1";
    ensureStyles();

    const tbody = table.tBodies[0];
    if (!tbody) return;
    const allRows = Array.from(tbody.rows);
    const hasSearch = table.getAttribute("data-search") !== "false";
    const hasSort = table.getAttribute("data-sort") !== "false";
    const hasExport = table.getAttribute("data-export") === "true";
    const hasSelect = table.getAttribute("data-select") === "true";
    const hasColToggle = table.getAttribute("data-col-toggle") === "true";
    const hasDensityToggle = table.getAttribute("data-density-toggle") === "true";
    const hasColFilters = table.getAttribute("data-col-filters") === "true";
    const isEditable = table.getAttribute("data-editable") === "true";
    let pageSize = Math.max(0, parseInt(table.getAttribute("data-page-size") || "0", 10) || 0);
    const pageSizes = (table.getAttribute("data-page-sizes") || "").split(",").map((n) => parseInt(n.trim(), 10)).filter((n) => n > 0);

    let query = "";
    let filterField = "all";
    const colFilters = {}; // { colIdx: { op: "~", val: "" } }
    const colInputs = [];
    const hiddenCols = new Set();
    let sortCol = -1;
    let sortDir = 1;
    let page = 1;

    const parseNum = (s) => {
      const m = String(s || "").replace(/,/g, "").match(/-?\d+(?:\.\d+)?/);
      return m ? parseFloat(m[0]) : NaN;
    };

    const matchCell = (cellText, op, rawVal) => {
      let val = String(rawVal || "").trim();
      if (!val && op !== "empty") return true;
      const text = String(cellText || "").trim();
      const low = text.toLowerCase();

      // Shorthand parsing inside value (e.g. >20, <=50, !=Down, 10..50)
      if (op === "~") {
        const rangeM = val.match(/^(-?\d+(?:\.\d+)?)\s*\.\.\s*(-?\d+(?:\.\d+)?)$/);
        if (rangeM) {
          const n = parseNum(text);
          return !Number.isNaN(n) && n >= parseFloat(rangeM[1]) && n <= parseFloat(rangeM[2]);
        }
        const cmpM = val.match(/^(>=|<=|!=|>|<|=)\s*(.+)$/);
        if (cmpM) {
          op = { ">=": "gte", "<=": "lte", "!=": "neq", ">": "gt", "<": "lt", "=": "eq" }[cmpM[1]];
          val = cmpM[2].trim();
        }
      }

      const vLow = val.toLowerCase();
      if (op === "empty") return text === "";
      if (op === "eq") return low === vLow;
      if (op === "neq") return low !== vLow;
      if (op === "range") {
        const m = val.match(/^(-?\d+(?:\.\d+)?)\s*(?:\.\.|-|,)\s*(-?\d+(?:\.\d+)?)$/);
        const n = parseNum(text);
        return m ? (!Number.isNaN(n) && n >= parseFloat(m[1]) && n <= parseFloat(m[2])) : true;
      }
      if (op === "gt" || op === "gte" || op === "lt" || op === "lte") {
        const n = parseNum(text), target = parseNum(val);
        if (Number.isNaN(n) || Number.isNaN(target)) return false;
        if (op === "gt") return n > target;
        if (op === "gte") return n >= target;
        if (op === "lt") return n < target;
        return n <= target;
      }
      return low.includes(vLow);
    };

    if (hasSelect) {
      const headTr = table.tHead?.rows[0];
      if (headTr) {
        const th = document.createElement("th");
        th.setAttribute("scope", "col");
        th.setAttribute("data-on-sel-col", "1");
        th.style.width = "2.25rem";
        const allCb = document.createElement("input");
        allCb.type = "checkbox";
        allCb.setAttribute("aria-label", "Select all rows");
        allCb.addEventListener("change", () => {
          allRows.forEach((tr) => {
            if (tr.style.display !== "none") {
              const cb = tr.querySelector('input[data-on-row-cb="1"]');
              if (cb) {
                cb.checked = allCb.checked;
                tr.setAttribute("data-selected", allCb.checked ? "true" : "false");
              }
            }
          });
          updateSelBadge();
        });
        th.appendChild(allCb);
        headTr.insertBefore(th, headTr.firstChild);
      }
      allRows.forEach((tr) => {
        const td = document.createElement("td");
        td.setAttribute("data-on-sel-col", "1");
        const cb = document.createElement("input");
        cb.type = "checkbox";
        cb.setAttribute("data-on-row-cb", "1");
        cb.setAttribute("aria-label", "Select row");
        cb.addEventListener("change", () => {
          tr.setAttribute("data-selected", cb.checked ? "true" : "false");
          updateSelBadge();
        });
        td.appendChild(cb);
        tr.insertBefore(td, tr.firstChild);
      });
    }

    const wrap = table.closest(".on-table-wrap") || table;
    const host = document.createElement("div");
    host.className = "on-tbl-host on-stack on-gap-3";
    wrap.parentNode.insertBefore(host, wrap);

    const toolbar = document.createElement("div");
    toolbar.className = "on-between on-wrap on-gap-2";
    const leftBar = document.createElement("div");
    leftBar.className = "on-row on-wrap on-gap-2";
    leftBar.style.alignItems = "center";
    const rightBar = document.createElement("div");
    rightBar.className = "on-row on-wrap on-gap-2";
    rightBar.style.alignItems = "center";

    const ths = Array.from(table.querySelectorAll("thead tr:first-child th"));

    if (hasSearch) {
      const fieldSel = document.createElement("select");
      fieldSel.className = "on-select";
      fieldSel.setAttribute("aria-label", "Filter field");
      fieldSel.style.width = "auto";
      fieldSel.style.height = "2rem";
      fieldSel.style.fontSize = "0.78rem";
      const allOpt = document.createElement("option");
      allOpt.value = "all"; allOpt.textContent = "All fields";
      fieldSel.appendChild(allOpt);
      ths.forEach((th, idx) => {
        if (th.hasAttribute("data-on-sel-col")) return;
        const o = document.createElement("option");
        o.value = String(idx);
        o.textContent = th.getAttribute("data-label") || th.textContent.trim();
        fieldSel.appendChild(o);
      });
      fieldSel.addEventListener("change", () => { filterField = fieldSel.value; page = 1; render(); });

      const sBox = document.createElement("label");
      sBox.className = "on-tbl-search-box";
      sBox.innerHTML = SVG_SEARCH;
      const inp = document.createElement("input");
      inp.type = "search";
      inp.placeholder = table.getAttribute("data-search-placeholder") || "Filter rows...";
      inp.addEventListener("input", () => {
        query = inp.value.trim().toLowerCase();
        page = 1;
        updateFilterState();
        render();
      });
      sBox.appendChild(inp);
      leftBar.append(fieldSel, sBox);
    }

    let selBadge = null;
    let bulkBar = null;
    let bulkCountEl = null;
    if (hasSelect) {
      selBadge = document.createElement("span");
      selBadge.className = "on-tbl-sel-badge";
      selBadge.textContent = "0 selected";
      leftBar.appendChild(selBadge);
    }

    let fRow = null;
    let fBtn = null;
    let clearBtn = null;
    const updateFilterState = () => {
      const activeCnt = Object.values(colFilters).filter((f) => f && (f.val || f.op === "empty")).length;
      if (fBtn) {
        fBtn.querySelector("span").textContent = activeCnt > 0 ? `Filters (${activeCnt})` : "Filters";
        fBtn.setAttribute("data-variant", activeCnt > 0 || (fRow && !fRow.hidden) ? "primary" : "");
      }
      if (clearBtn) clearBtn.hidden = !(query || activeCnt > 0);
    };

    if (hasColFilters && table.tHead) {
      fRow = document.createElement("tr");
      fRow.hidden = table.getAttribute("data-col-filters-open") !== "true";
      const uid = Math.random().toString(36).slice(2, 7);
      ths.forEach((th, idx) => {
        const cell = document.createElement("th");
        if (th.hasAttribute("data-on-sel-col")) { fRow.appendChild(cell); return; }
        const label = th.getAttribute("data-label") || th.textContent.trim();
        const uniqueVals = Array.from(new Set(allRows.map((tr) => (tr.children[idx]?.textContent || "").trim()).filter(Boolean))).slice(0, 30);

        const grp = document.createElement("div");
        grp.className = "on-tbl-filter-group";

        const opSel = document.createElement("select");
        opSel.className = "on-tbl-op";
        opSel.setAttribute("aria-label", `${label} operator`);
        [["~", "~"], ["eq", "="], ["neq", "≠"], ["gt", ">"], ["gte", "≥"], ["lt", "<"], ["lte", "≤"], ["range", ".."], ["empty", "∅"]].forEach(([v, t]) => {
          const o = document.createElement("option");
          o.value = v; o.textContent = t;
          opSel.appendChild(o);
        });

        const inp = document.createElement("input");
        inp.type = "search";
        inp.className = "on-tbl-col-filter";
        inp.placeholder = `${label}...`;
        const dlId = `on-dl-${uid}-${idx}`;
        inp.setAttribute("list", dlId);
        const dl = document.createElement("datalist");
        dl.id = dlId;
        uniqueVals.forEach((uv) => {
          const opt = document.createElement("option");
          opt.value = uv;
          dl.appendChild(opt);
        });

        const onChg = () => {
          colFilters[idx] = { op: opSel.value, val: inp.value.trim() };
          page = 1;
          updateFilterState();
          render();
        };
        opSel.addEventListener("change", onChg);
        inp.addEventListener("input", onChg);
        colInputs.push({ opSel, inp, idx });

        grp.append(opSel, inp, dl);
        cell.appendChild(grp);
        fRow.appendChild(cell);
      });
      table.tHead.appendChild(fRow);

      fBtn = document.createElement("button");
      fBtn.type = "button";
      fBtn.className = "on-btn";
      fBtn.setAttribute("data-size", "sm");
      fBtn.innerHTML = `${SVG_FILTER} <span>Filters</span>`;
      fBtn.addEventListener("click", () => {
        fRow.hidden = !fRow.hidden;
        updateFilterState();
      });

      clearBtn = document.createElement("button");
      clearBtn.type = "button";
      clearBtn.className = "on-btn";
      clearBtn.setAttribute("data-size", "sm");
      clearBtn.textContent = "Clear";
      clearBtn.hidden = true;
      clearBtn.addEventListener("click", () => {
        query = "";
        const gInp = leftBar.querySelector('input[type="search"]');
        if (gInp) gInp.value = "";
        colInputs.forEach(({ opSel, inp, idx }) => {
          opSel.value = "~";
          inp.value = "";
          delete colFilters[idx];
        });
        page = 1;
        updateFilterState();
        render();
      });

      rightBar.append(clearBtn, fBtn);
    }

    if (hasColToggle) {
      const det = document.createElement("details");
      det.className = "on-menu";
      const sum = document.createElement("summary");
      sum.className = "on-btn";
      sum.setAttribute("data-size", "sm");
      sum.textContent = "Columns";
      const panel = document.createElement("div");
      panel.className = "on-menu-panel";
      panel.style.padding = "0.45rem 0.65rem";
      ths.forEach((th, idx) => {
        if (th.hasAttribute("data-on-sel-col")) return;
        const lbl = document.createElement("label");
        lbl.className = "on-row on-gap-2 on-text-xs";
        lbl.style.padding = "0.25rem 0";
        lbl.style.cursor = "pointer";
        const cb = document.createElement("input");
        cb.type = "checkbox";
        cb.checked = true;
        cb.addEventListener("change", () => {
          if (cb.checked) hiddenCols.delete(idx);
          else hiddenCols.add(idx);
          applyColVisibility();
        });
        const span = document.createElement("span");
        span.textContent = th.getAttribute("data-label") || th.textContent.trim();
        lbl.append(cb, span);
        panel.appendChild(lbl);
      });
      det.append(sum, panel);
      rightBar.appendChild(det);
    }

    if (hasDensityToggle) {
      const sel = document.createElement("select");
      sel.className = "on-select";
      sel.setAttribute("aria-label", "Row density");
      sel.style.width = "auto";
      sel.style.height = "2rem";
      sel.style.fontSize = "0.78rem";
      [["normal", "Normal"], ["compact", "Compact"], ["relaxed", "Relaxed"]].forEach(([v, t]) => {
        const o = document.createElement("option");
        o.value = v; o.textContent = t;
        if ((table.getAttribute("data-density") || "normal") === v) o.selected = true;
        sel.appendChild(o);
      });
      sel.addEventListener("change", () => {
        table.setAttribute("data-density", sel.value);
        applyTheme(table);
      });
      rightBar.appendChild(sel);
    }

    if (hasExport) {
      const mkBtn = (label, fn) => {
        const b = document.createElement("button");
        b.type = "button"; b.className = "on-btn"; b.setAttribute("data-size", "sm");
        b.textContent = label;
        b.addEventListener("click", fn);
        return b;
      };
      rightBar.append(
        mkBtn("CSV", () => exportCSV(table)),
        mkBtn("JSON", () => exportJSON(table)),
        mkBtn("Print", () => printTable(table))
      );
    }

    if (leftBar.children.length || rightBar.children.length) {
      toolbar.append(leftBar, rightBar);
      host.appendChild(toolbar);
    }
    if (hasSelect) {
      bulkBar = document.createElement("div");
      bulkBar.className = "on-tbl-bulk-bar";
      bulkBar.hidden = true;
      bulkCountEl = document.createElement("strong");
      bulkCountEl.className = "on-text-xs";
      const bulkBtns = document.createElement("div");
      bulkBtns.className = "on-row on-wrap on-gap-1";

      const getSelectedRows = () => allRows.filter((tr) => tr.querySelector('input[data-on-row-cb="1"]')?.checked);
      const clearSelection = () => {
        allRows.forEach((tr) => {
          const cb = tr.querySelector('input[data-on-row-cb="1"]');
          if (cb) cb.checked = false;
          tr.setAttribute("data-selected", "false");
        });
        const allCb = table.querySelector('thead input[type="checkbox"]');
        if (allCb) allCb.checked = false;
        updateSelBadge();
      };

      const customBulk = (table.getAttribute("data-bulk-actions") || "").split(",").map((s) => s.trim()).filter(Boolean);
      const actions = customBulk.length ? customBulk : ["Export CSV", "Copy", "Delete"];
      actions.forEach((act) => {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "on-btn";
        b.setAttribute("data-size", "sm");
        if (/delete|remove/i.test(act)) b.setAttribute("data-variant", "danger");
        b.textContent = act;
        b.addEventListener("click", () => {
          const sel = getSelectedRows();
          const data = sel.map((tr) => Array.from(tr.children).filter((c) => !c.hasAttribute("data-on-sel-col")).map((c) => c.textContent.trim()));
          const low = act.toLowerCase();
          if (low === "export csv" || low === "export selected") {
            const { headers } = tableToRows(table);
            const lines = [headers.map(escCsv).join(","), ...data.map((r) => r.map(escCsv).join(","))];
            downloadFile("selected-rows.csv", lines.join("\n"), "text/csv;charset=utf-8");
            window.Oniya?.toast(`Exported ${sel.length} selected row(s)`, { variant: "success" });
          } else if (low === "copy") {
            navigator.clipboard?.writeText(data.map((r) => r.join("\t")).join("\n"));
            window.Oniya?.toast(`Copied ${sel.length} row(s)`, { variant: "success" });
          } else if (low === "delete" || low === "remove") {
            sel.forEach((tr) => {
              const idx = allRows.indexOf(tr);
              if (idx >= 0) allRows.splice(idx, 1);
              tr.remove();
            });
            clearSelection();
            render();
            window.Oniya?.toast(`Removed ${sel.length} row(s)`, { variant: "success" });
          }
          table.dispatchEvent(new CustomEvent("on:table:bulk", { detail: { action: low, label: act, rows: data, elements: sel, clear: clearSelection } }));
        });
        bulkBtns.appendChild(b);
      });

      const clrSelBtn = document.createElement("button");
      clrSelBtn.type = "button"; clrSelBtn.className = "on-btn"; clrSelBtn.setAttribute("data-size", "sm");
      clrSelBtn.textContent = "Deselect";
      clrSelBtn.addEventListener("click", clearSelection);
      bulkBtns.appendChild(clrSelBtn);

      bulkBar.append(bulkCountEl, bulkBtns);
      host.appendChild(bulkBar);
    }
    host.appendChild(wrap);

    if (isEditable) {
      table.classList.add("on-tbl-editable");
      const startEdit = (td) => {
        if (!td || td.hasAttribute("data-on-sel-col") || td.querySelector("input,button,select")) return;
        const badge = td.querySelector(".on-badge");
        const prev = (badge ? badge.textContent : td.textContent).trim();
        const prevHtml = td.innerHTML;
        const inp = document.createElement("input");
        inp.type = "text";
        inp.className = "on-tbl-cell-input";
        inp.value = prev;
        td.classList.add("on-tbl-editing");
        td.innerHTML = "";
        td.appendChild(inp);
        inp.focus();
        inp.select();

        let finished = false;
        const commit = (save, moveDir = 0) => {
          if (finished) return;
          finished = true;
          td.classList.remove("on-tbl-editing");
          const nextVal = inp.value.trim();
          if (!save) {
            td.innerHTML = prevHtml;
            return;
          }
          if (badge) {
            badge.textContent = nextVal || prev;
            const low = badge.textContent.toLowerCase();
            if (/healthy|active|ok|paid|done|success/.test(low)) badge.setAttribute("data-variant", "success");
            else if (/down|fail|error|danger|critical/.test(low)) badge.setAttribute("data-variant", "danger");
            else if (/degraded|warn|pending|hold/.test(low)) badge.setAttribute("data-variant", "accent");
            td.innerHTML = "";
            td.appendChild(badge);
          } else {
            td.textContent = nextVal;
          }
          if (nextVal !== prev) {
            td.classList.remove("on-tbl-saved");
            void td.offsetWidth;
            td.classList.add("on-tbl-saved");
            table.dispatchEvent(new CustomEvent("on:table:edit", { detail: { td, value: nextVal, prev } }));
          }
          if (moveDir === 1) {
            const nextTd = td.nextElementSibling;
            if (nextTd && nextTd.style.display !== "none") startEdit(nextTd);
          } else if (moveDir === -1) {
            const prevTd = td.previousElementSibling;
            if (prevTd && !prevTd.hasAttribute("data-on-sel-col") && prevTd.style.display !== "none") startEdit(prevTd);
          } else if (moveDir === 2) {
            const ci = Array.from(td.parentElement.children).indexOf(td);
            let nextTr = td.parentElement.nextElementSibling;
            while (nextTr && nextTr.style.display === "none") nextTr = nextTr.nextElementSibling;
            if (nextTr?.children[ci]) startEdit(nextTr.children[ci]);
          }
        };

        inp.addEventListener("blur", () => commit(true, 0));
        inp.addEventListener("keydown", (ev) => {
          if (ev.key === "Enter") { ev.preventDefault(); commit(true, 2); }
          else if (ev.key === "Tab") { ev.preventDefault(); commit(true, ev.shiftKey ? -1 : 1); }
          else if (ev.key === "Escape") { ev.preventDefault(); commit(false, 0); }
        });
      };

      tbody.addEventListener("dblclick", (e) => startEdit(e.target?.closest("td")));
    }

    let pager = null, infoEl = null, prevBtn = null, nextBtn = null;
    if (pageSize > 0 || pageSizes.length) {
      if (!pageSize && pageSizes.length) pageSize = pageSizes[0];
      pager = document.createElement("div");
      pager.className = "on-between on-wrap on-gap-2 on-tbl-pager";
      infoEl = document.createElement("span");
      const btns = document.createElement("div");
      btns.className = "on-row on-gap-1";
      if (pageSizes.length) {
        const pSel = document.createElement("select");
        pSel.className = "on-select";
        pSel.setAttribute("aria-label", "Rows per page");
        pSel.style.width = "auto";
        pSel.style.height = "2rem";
        pSel.style.fontSize = "0.75rem";
        pageSizes.forEach((n) => {
          const o = document.createElement("option");
          o.value = String(n); o.textContent = `${n} / page`;
          if (n === pageSize) o.selected = true;
          pSel.appendChild(o);
        });
        pSel.addEventListener("change", () => { pageSize = parseInt(pSel.value, 10) || 5; page = 1; render(); });
        btns.appendChild(pSel);
      }
      prevBtn = document.createElement("button");
      prevBtn.type = "button"; prevBtn.className = "on-btn"; prevBtn.setAttribute("data-size", "sm"); prevBtn.textContent = "Prev";
      prevBtn.addEventListener("click", () => { if (page > 1) { page--; render(); } });
      nextBtn = document.createElement("button");
      nextBtn.type = "button"; nextBtn.className = "on-btn"; nextBtn.setAttribute("data-size", "sm"); nextBtn.textContent = "Next";
      nextBtn.addEventListener("click", () => { page++; render(); });
      btns.append(prevBtn, nextBtn);
      pager.append(infoEl, btns);
      host.appendChild(pager);
    }

    function updateSelBadge() {
      if (!selBadge) return;
      const count = allRows.filter((tr) => tr.querySelector('input[data-on-row-cb="1"]')?.checked).length;
      selBadge.textContent = `${count} selected`;
      selBadge.setAttribute("data-active", count > 0 ? "true" : "false");
      if (bulkBar && bulkCountEl) {
        bulkBar.hidden = count === 0;
        bulkCountEl.textContent = `${count} row${count === 1 ? "" : "s"} selected`;
      }
    }

    function applyColVisibility() {
      Array.from(table.rows).forEach((tr) => {
        Array.from(tr.children).forEach((cell, idx) => {
          cell.style.display = hiddenCols.has(idx) ? "none" : "";
        });
      });
    }

    if (hasSort) {
      ths.forEach((th, idx) => {
        if (th.hasAttribute("data-on-sel-col") || th.getAttribute("data-sort") === "false") return;
        th.style.cursor = "pointer";
        th.style.userSelect = "none";
        const label = th.getAttribute("data-label") || th.textContent.trim();
        th.setAttribute("data-label", label);
        th.innerHTML = `<span class="on-tbl-th-inner"><span>${label}</span><span class="on-tbl-sort-icon" style="display:inline-flex">${SVG_SORT_NONE}</span></span>`;
        th.addEventListener("click", () => {
          if (sortCol === idx) sortDir *= -1;
          else { sortCol = idx; sortDir = 1; }
          ths.forEach((h2, j) => {
            const ic = h2.querySelector(".on-tbl-sort-icon");
            if (ic) ic.innerHTML = j === sortCol ? (sortDir === 1 ? SVG_SORT_ASC : SVG_SORT_DESC) : SVG_SORT_NONE;
          });
          page = 1;
          render();
        });
      });
    }

    function render() {
      const matched = allRows.filter((tr) => {
        if (query) {
          if (filterField === "all") {
            if (!tr.textContent.toLowerCase().includes(query)) return false;
          } else {
            const ci = parseInt(filterField, 10);
            if (!(tr.children[ci]?.textContent || "").toLowerCase().includes(query)) return false;
          }
        }
        for (const [ci, f] of Object.entries(colFilters)) {
          if (f && (f.val || f.op === "empty")) {
            if (!matchCell(tr.children[ci]?.textContent || "", f.op, f.val)) return false;
          }
        }
        return true;
      });
      if (sortCol >= 0) {
        matched.sort((a, b) => {
          const av = (a.children[sortCol]?.textContent || "").trim();
          const bv = (b.children[sortCol]?.textContent || "").trim();
          const an = parseFloat(av.replace(/[^0-9.-]/g, ""));
          const bn = parseFloat(bv.replace(/[^0-9.-]/g, ""));
          if (!Number.isNaN(an) && !Number.isNaN(bn) && /^[\s$€£+-]?[\d,.]+%?$/.test(av) && /^[\s$€£+-]?[\d,.]+%?$/.test(bv)) {
            return (an - bn) * sortDir;
          }
          return av.localeCompare(bv, undefined, { numeric: true, sensitivity: "base" }) * sortDir;
        });
      }
      matched.forEach((tr) => tbody.appendChild(tr));
      const total = matched.length;
      const pages = pageSize > 0 ? Math.max(1, Math.ceil(total / pageSize)) : 1;
      if (page > pages) page = pages;
      const start = pageSize > 0 ? (page - 1) * pageSize : 0;
      const end = pageSize > 0 ? start + pageSize : total;

      allRows.forEach((tr) => { tr.style.display = "none"; });
      matched.slice(start, end).forEach((tr) => { tr.style.display = ""; });

      if (pager && infoEl) {
        infoEl.textContent = total === 0 ? "No matching rows" : `Showing ${start + 1}–${Math.min(end, total)} of ${total} · Page ${page}/${pages}`;
        prevBtn.disabled = page <= 1;
        nextBtn.disabled = page >= pages;
      }
    }

    applyTheme(table);
    render();
  };

  const refresh = (root = document) => root.querySelectorAll("table[data-on-table]").forEach(initTable);
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", () => refresh());
  else refresh();

  window.OniyaTable = { init: initTable, refresh, applyTheme, exportCSV, exportJSON, print: printTable };
})();
