import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { renderAPI, renderClient, renderMarkdown, renderOpenAPI } from "../../core/packages/ui/index.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(__dirname, "..");
const srcDir = path.join(root, "src");
const uiDir = path.join(root, "ui");
const assetsDir = path.join(uiDir, "assets");
const coreEmbedDir = path.resolve(root, "..", "core", "embed");

fs.mkdirSync(assetsDir, { recursive: true });

// Bundle Oniya Core assets locally for 0ms load with zero network latency
for (const file of ["oniya.css", "oniya-themes.css", "oniya-icons-line.css", "oniya.js", "oniya-select.js"]) {
  const srcFile = path.join(coreEmbedDir, file);
  if (fs.existsSync(srcFile)) {
    fs.copyFileSync(srcFile, path.join(assetsDir, file));
  }
}

const apiPath = path.join(srcDir, "api.oniya.md");
if (fs.existsSync(apiPath)) {
  const apiSrc = fs.readFileSync(apiPath, "utf8");
  fs.writeFileSync(path.join(uiDir, "api.js"), renderAPI(apiSrc));
  fs.writeFileSync(path.join(uiDir, "client.js"), renderClient(apiSrc));
  fs.writeFileSync(path.join(uiDir, "openapi.json"), renderOpenAPI(apiSrc));
}

const headCommon = `
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <link rel="stylesheet" href="./assets/oniya.css" />
  <link rel="stylesheet" href="./assets/oniya-themes.css" />
  <link rel="stylesheet" href="./assets/oniya-icons-line.css" />
  <style>
    :root {
      --br-strip: #111318;
      --br-bar: #181b22;
      --br-omni: #232730;
      --br-omni-hover: #292e39;
      --br-border: var(--on-border, rgba(255, 255, 255, 0.08));
      --br-border-strong: rgba(255, 255, 255, 0.14);
      --br-fg: var(--on-fg, #f1f5f9);
      --br-muted: var(--on-fg-muted, #94a3b8);
      --br-accent: var(--on-accent, #3b82f6);
      --br-hover: rgba(255, 255, 255, 0.07);
    }
    html[data-accent="none"] { --br-accent: #94a3b8; }
    html[data-accent]:not([data-accent="none"]) body { --br-strip: color-mix(in oklch, #111318 93%, var(--br-accent) 7%); --br-bar: color-mix(in oklch, #181b22 95%, var(--br-accent) 5%); }
    html[data-on-theme="light"][data-accent]:not([data-accent="none"]) body { --br-strip: color-mix(in oklch, #eef0f3 92%, var(--br-accent) 8%); --br-bar: color-mix(in oklch, #ffffff 97%, var(--br-accent) 3%); }
    html[data-on-theme="light"] {
      --br-strip: #eef0f3;
      --br-bar: #ffffff;
      --br-omni: #f1f3f5;
      --br-omni-hover: #e9ecef;
      --br-border: var(--on-border, rgba(15, 23, 42, 0.09));
      --br-border-strong: rgba(15, 23, 42, 0.16);
      --br-fg: var(--on-fg, #0f172a);
      --br-muted: var(--on-fg-muted, #64748b);
      --br-accent: var(--on-accent, #2563eb);
      --br-hover: rgba(15, 23, 42, 0.06);
    }
    html, body { margin: 0; padding: 0; font-family: var(--on-font-sans, system-ui, -apple-system, sans-serif); background: var(--br-bar); color: var(--br-fg); overflow: hidden; }
    .br-icon-btn { -webkit-app-region: no-drag; width: 30px; height: 30px; padding: 0; border: 0; border-radius: var(--on-radius-sm, 6px); background: transparent; color: var(--br-muted); display: inline-flex; align-items: center; justify-content: center; cursor: pointer; flex-shrink: 0; transition: background 120ms ease, color 120ms ease; }
    .br-icon-btn:hover { background: var(--br-hover); color: var(--br-fg); }
    .br-icon-btn.close:hover { background: #e11d48; color: #fff; }
  </style>
  <script>try{var t=localStorage.getItem("on-theme");if(t==="light"||t==="dark")document.documentElement.setAttribute("data-on-theme",t);}catch(e){}</script>
`;

const icon = (name, size = 14) => `<i class="on-icon on-icon-${name}" style="--on-icon-size:${size}px" aria-hidden="true"></i>`;
const ICONS = {
  back: icon("arrow-left", 14),
  fwd: icon("arrow-right", 14),
  reload: icon("refresh", 13),
  lock: icon("lock", 12),
  plus: icon("plus", 14),
  minus: icon("minus", 12),
  square: icon("square", 11),
  x: icon("x", 13),
  moreV: icon("more-v", 14),
  sidebar: icon("sidebar", 14),
  globe: icon("globe", 12),
};

// 1. Sleek Connected 2-Row Dark Dev Chrome (36px Tab Strip + 42px Toolbar = 78px)
const toolbarHtml = `<!doctype html>
<html lang="en" data-on-theme="dark">
<head>
  ${headCommon}
  <title>Oniya Browser</title>
  <style>
    body { height: 100vh; display: flex; flex-direction: column; user-select: none; }
    .tab-row { flex: 0 0 36px; display: flex; align-items: flex-end; padding: 4px 8px 0 10px; gap: 4px; background: var(--br-strip); box-sizing: border-box; }
    .tabs-scroll { display: flex; align-items: flex-end; gap: 2px; max-width: calc(100% - 148px); overflow-x: auto; scrollbar-width: none; -webkit-app-region: no-drag; }
    .tabs-scroll::-webkit-scrollbar { display: none; }
    .tab-chip { -webkit-app-region: no-drag; height: 30px; max-width: 210px; min-width: 118px; display: inline-flex; align-items: center; gap: 7px; padding: 0 8px 0 11px; border-radius: 8px 8px 0 0; font: inherit; font-size: 12px; color: var(--br-muted); background: transparent; border: 1px solid transparent; border-bottom: 0; cursor: pointer; flex-shrink: 0; transition: background 120ms ease, color 120ms ease; }
    .tab-chip:hover { background: var(--br-hover); color: var(--br-fg); }
    .tab-chip[aria-selected="true"] { background: var(--br-bar); color: var(--br-fg); border-color: var(--br-border); box-shadow: inset 0 2px 0 var(--br-accent); font-weight: 500; position: relative; }
    .tab-chip[aria-selected="true"]::after { content: ""; position: absolute; left: 0; right: 0; bottom: -1px; height: 2px; background: var(--br-bar); }
    html[data-accent="none"] .tab-chip[aria-selected="true"],
    html[data-accent="none"] body.vertical .tab-chip[aria-selected="true"],
    html[data-accent="none"] body.raycast .tab-chip[aria-selected="true"] {
      box-shadow: none !important;
      border-color: var(--br-border) !important;
    }
    html[data-accent="none"] .tab-chip[aria-selected="true"]::after { display: block; }
    html[data-accent="none"] body.raycast .tab-chip[aria-selected="true"]::after,
    html[data-accent="none"] body.vertical .tab-chip[aria-selected="true"]::after { display: none; }
    html[data-accent="none"] .omnibox:focus-within {
      border-color: var(--br-border-strong) !important;
      box-shadow: none !important;
    }
    .tab-label { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: left; }
    .tab-x { -webkit-app-region: no-drag; width: 17px; height: 17px; border-radius: 4px; display: inline-flex; align-items: center; justify-content: center; opacity: 0; flex-shrink: 0; transition: opacity 120ms ease, background 120ms ease; }
    .tab-chip:hover .tab-x { opacity: 0.7; }
    .tab-x:hover { opacity: 1 !important; background: var(--br-hover); }
    .tab-fav { width: 13px; height: 13px; border-radius: 3px; flex-shrink: 0; object-fit: contain; }
    .tab-fav-fb { width: 13px; height: 13px; display: inline-flex; align-items: center; justify-content: center; color: var(--br-muted); flex-shrink: 0; }
    .omni-display { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; cursor: text; }
    .omni-host { color: var(--br-fg); font-weight: 500; }
    .omni-path { color: var(--br-muted); font-weight: 400; }
    .omnibox:focus-within .omni-display { display: none; }
    .omnibox:not(:focus-within) .omnibox-input { position: absolute; opacity: 0; pointer-events: none; width: 0; }
    .drag-spacer { flex: 1; height: 100%; min-width: 24px; -webkit-app-region: drag; }
    .win-controls { -webkit-app-region: no-drag; display: flex; align-items: center; gap: 2px; padding-bottom: 3px; flex-shrink: 0; }
    .nav-row { flex: 1 1 auto; min-height: 0; display: flex; align-items: center; gap: 6px; padding: 0 10px; background: var(--br-bar); border-top: 1px solid var(--br-border); border-bottom: 1px solid var(--br-border); -webkit-app-region: no-drag; box-sizing: border-box; }
    /* Single-bar Zen-inspired compact layout */
    body.raycast { flex-direction: row; align-items: center; height: 100vh; padding: 0 10px; gap: 6px; background: #14161b; border-bottom: 1px solid rgba(255,255,255,0.08); box-sizing: border-box; }
    html[data-on-theme="light"] body.raycast { background: #eff1f4; border-bottom-color: rgba(15,23,42,0.09); }
    body.raycast .tab-row, body.raycast .nav-row { display: contents; }
    body.raycast .nav-row > button, body.raycast .omnibox, body.raycast .tabs-scroll, body.raycast #btn-new-tab, body.raycast .drag-spacer, body.raycast .win-controls { -webkit-app-region: no-drag; }
    body.raycast #btn-back, body.raycast #btn-fwd, body.raycast #btn-reload { background: transparent; border: 0; border-radius: 6px; width: 26px; height: 26px; }
    body.raycast #btn-back { order: 1; }
    body.raycast #btn-fwd { order: 2; }
    body.raycast #btn-reload { order: 3; }
    body.raycast .omnibox { order: 4; flex: 1.5; min-width: 180px; height: 26px; padding: 0 10px; border-radius: 7px; background: #21252e; border: 1px solid rgba(255,255,255,0.08); box-shadow: none; }
    html[data-on-theme="light"] body.raycast .omnibox { background: #ffffff; border-color: rgba(15,23,42,0.08); box-shadow: 0 1px 2px rgba(15,23,42,0.04); }
    body.raycast .omnibox:hover { background: #262b35; }
    html[data-on-theme="light"] body.raycast .omnibox:hover { background: #ffffff; border-color: rgba(15,23,42,0.14); }
    body.raycast .omnibox:focus-within { border-color: var(--br-accent); box-shadow: 0 0 0 2px color-mix(in oklch, var(--br-accent) 22%, transparent); }
    body.raycast .omnibox-input { font-size: 13px; font-weight: 400; }
    body.raycast .tabs-scroll { order: 5; max-width: 44%; align-items: center; gap: 3px; }
    body.raycast .tab-chip { height: 26px; min-width: 56px; max-width: 150px; flex: 0 1 140px; border-radius: 6px; border: 1px solid transparent; padding: 0 6px 0 8px; font-size: 12px; }
    body.raycast .tab-chip[aria-selected="true"] { background: #21252e; border-color: rgba(255,255,255,0.09); }
    html[data-on-theme="light"] body.raycast .tab-chip[aria-selected="true"] { background: #ffffff; border-color: rgba(15,23,42,0.09); box-shadow: 0 1px 2px rgba(15,23,42,0.04); }
    body.raycast .tab-chip[aria-selected="true"]::after { display: none; }
    body.raycast #btn-new-tab { order: 6; margin: 0; width: 26px; height: 26px; }
    body.raycast .drag-spacer { order: 7; -webkit-app-region: drag; min-width: 16px; max-width: 32px; flex: 0 1 24px; }
    body.raycast #menu-btn { order: 8; width: 26px; height: 26px; }
    body.raycast .win-controls { order: 9; padding: 0; border-left: 1px solid var(--br-border); padding-left: 5px; margin-left: 2px; gap: 1px; }
    body.raycast .win-controls .br-icon-btn { width: 26px; height: 26px; }
    body.hide-pill .omnibox-pill { display: none; }
    /* Vertical Sidebar Tabs (Arc / Zen style) — proper horizontal button row! */
    body.vertical { flex-direction: column; height: 100vh; padding: 8px 10px 10px; gap: 8px; background: var(--br-strip); border-right: 1px solid var(--br-border); box-sizing: border-box; }
    body.vertical .tab-row, body.vertical .nav-row { display: flex; flex-wrap: nowrap; padding: 0; border: 0; background: transparent; height: auto; flex: none; }
    body.vertical .tab-row { order: 1; align-items: center; justify-content: flex-end; height: 28px; }
    body.vertical .tab-row .tabs-scroll { display: none; }
    body.vertical .tab-row #btn-new-tab { display: none; }
    body.vertical .tab-row .drag-spacer { flex: 1; height: 100%; }
    body.vertical .win-controls { padding: 0; }
    body.vertical .nav-row { order: 2; flex-wrap: wrap; gap: 6px; width: 100%; }
    body.vertical .omnibox { order: 1; flex: 1 0 100%; width: 100%; height: 32px; box-sizing: border-box; }
    body.vertical #btn-back { order: 2; }
    body.vertical #btn-fwd { order: 3; }
    body.vertical #btn-reload { order: 4; }
    body.vertical #v-spacer { order: 5; display: block !important; flex: 1; }
    body.vertical #v-new-tab { order: 6; display: inline-flex !important; }
    body.vertical #menu-btn { order: 7; }
    body.vertical #v-tabs-host { order: 3; display: flex !important; flex: 1; flex-direction: column; gap: 3px; overflow-y: auto; overflow-x: hidden; padding-top: 8px; border-top: 1px solid var(--br-border); }
    body.vertical .tab-chip { max-width: 100%; width: 100%; height: 32px; border-radius: 7px; border: 1px solid transparent; padding: 0 8px 0 10px; box-sizing: border-box; }
    body.vertical .tab-chip[aria-selected="true"] { background: var(--br-omni); border-color: var(--br-border-strong); box-shadow: inset 3px 0 0 var(--br-accent); }
    body.vertical #v-collapse { display: inline-flex !important; }
    body.vertical .tab-chip[aria-selected="true"]::after { display: none; }
    /* Collapsed Vertical Rail (54px favicon-only) */
    body.vertical.v-collapsed { padding: 8px 6px 10px; align-items: center; }
    body.vertical.v-collapsed .tab-row { justify-content: center; }
    body.vertical.v-collapsed .win-controls, body.vertical.v-collapsed .drag-spacer, body.vertical.v-collapsed .omnibox, body.vertical.v-collapsed #btn-back, body.vertical.v-collapsed #btn-fwd, body.vertical.v-collapsed #btn-reload, body.vertical.v-collapsed #v-spacer { display: none !important; }
    body.vertical.v-collapsed .nav-row { flex-direction: column; align-items: center; gap: 4px; width: 100%; }
    body.vertical.v-collapsed .tab-chip { padding: 0; justify-content: center; min-width: 0; width: 34px; height: 34px; margin: 0 auto; }
    body.vertical.v-collapsed .tab-label, body.vertical.v-collapsed .tab-x { display: none !important; }
    .omnibox { -webkit-app-region: no-drag; flex: 1; min-width: 0; height: 30px; display: flex; align-items: center; gap: 8px; padding: 0 11px; border-radius: 7px; background: var(--br-omni); border: 1px solid var(--br-border); transition: background 120ms ease, border-color 120ms ease, box-shadow 120ms ease; }
    .omnibox:hover { background: var(--br-omni-hover); }
    .omnibox:focus-within { border-color: var(--br-accent); box-shadow: 0 0 0 2px color-mix(in oklch, var(--br-accent) 28%, transparent); background: var(--br-strip); }
    .omnibox-input { flex: 1; min-width: 0; border: 0; outline: 0; background: transparent; color: var(--br-fg); font: inherit; font-size: 13px; }
    .omnibox-input::placeholder { color: var(--br-muted); }
    .omnibox-pill { font-size: 10.5px; font-weight: 500; color: var(--br-accent); padding: 1px 6px; border-radius: 4px; background: color-mix(in oklch, var(--br-accent) 16%, transparent); flex-shrink: 0; letter-spacing: 0.01em; }
    html[data-on-theme="light"] .omnibox-pill { color: #059669; }
  </style>
</head>
<body>
  <div class="tab-row">
    <button id="v-collapse" class="br-icon-btn" style="display:none;width:28px;height:26px" type="button" title="Collapse / Expand Sidebar" aria-label="Toggle Sidebar">${ICONS.sidebar}</button>
    <div id="tabs-list" class="tabs-scroll" role="tablist"></div>
    <button id="btn-new-tab" class="br-icon-btn" style="width:26px;height:26px;margin-bottom:2px" type="button" title="New Tab" aria-label="New Tab">${ICONS.plus}</button>
    <div class="drag-spacer" title="Drag window"></div>
    <div class="win-controls">
      <button id="win-min" class="br-icon-btn" style="width:30px;height:26px" type="button" title="Minimize" aria-label="Minimize">${ICONS.minus}</button>
      <button id="win-max" class="br-icon-btn" style="width:30px;height:26px" type="button" title="Maximize" aria-label="Maximize">${ICONS.square}</button>
      <button id="win-close" class="br-icon-btn close" style="width:30px;height:26px" type="button" title="Close" aria-label="Close">${ICONS.x}</button>
    </div>
  </div>
  <form id="nav-form" class="nav-row">
    <button id="btn-back" class="br-icon-btn" type="button" title="Back" aria-label="Back">${ICONS.back}</button>
    <button id="btn-fwd" class="br-icon-btn" type="button" title="Forward" aria-label="Forward">${ICONS.fwd}</button>
    <button id="btn-reload" class="br-icon-btn" type="button" title="Reload" aria-label="Reload">${ICONS.reload}</button>
    <div class="omnibox" id="omnibox">
      <span style="color:var(--br-muted);display:inline-flex;flex-shrink:0">${ICONS.lock}</span>
      <span id="omni-display" class="omni-display"><span class="omni-host">duckduckgo.com</span></span>
      <input id="url-input" class="omnibox-input" type="text" placeholder="Search or enter website (e.g. google.com)" value="https://duckduckgo.com" autocomplete="off" />
      <span class="omnibox-pill" title="Zero history, no persisted cookies, localStorage wiped on exit">Ephemeral</span>
    </div>
    <span id="v-spacer" style="display:none"></span>
    <button id="v-new-tab" class="br-icon-btn" style="display:none" type="button" title="New Tab" aria-label="New Tab">${ICONS.plus}</button>
    <button id="menu-btn" class="br-icon-btn" type="button" title="Menu" aria-label="Menu">${ICONS.moreV}</button>
  </form>
  <div id="v-tabs-host" style="display:none" role="tablist"></div>

  <script src="./assets/oniya.js" defer></script>
  <script src="./assets/oniya-select.js" defer></script>
  <script type="module">
    const urlInput = document.getElementById("url-input");
    const omniDisplay = document.getElementById("omni-display");
    const omniboxEl = document.getElementById("omnibox");
    const tabsEl = document.getElementById("tabs-list");
    let currentPrefs = { searchEngine: "duckduckgo", newTabUrl: "https://duckduckgo.com" };
    window.__applyPrefs = (p) => {
      if (!p) return;
      currentPrefs = p;
      const isVert = p.layout === "vertical" || p.position === "left" || p.position === "right";
      const isSingle = p.layout === "single" && !isVert;
      document.documentElement.setAttribute("data-on-theme", p.dark === false ? "light" : "dark");
      document.documentElement.setAttribute("data-accent", p.accent || "none");
      document.body.classList.toggle("raycast", isSingle);
      document.body.classList.toggle("vertical", isVert);
      document.body.classList.toggle("hide-pill", !p.showPill);
    };
    fetch("/api/prefs").then((r) => r.json()).then((p) => { window.__applyPrefs(p); }).catch(() => {});
    const searchURL = (q) => {
      const e = encodeURIComponent(q);
      if (currentPrefs.searchEngine === "brave") return "https://search.brave.com/search?q=" + e;
      if (currentPrefs.searchEngine === "google") return "https://www.google.com/search?q=" + e;
      return "https://duckduckgo.com/?q=" + e;
    };
    const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

    function updateOmniDisplay(raw) {
      try {
        const u = new URL(raw);
        const p = (u.pathname === "/" ? "" : u.pathname) + (u.search || "");
        omniDisplay.innerHTML = \`<span class="omni-host">\${esc(u.hostname)}</span><span class="omni-path">\${esc(p)}</span>\`;
      } catch {
        omniDisplay.innerHTML = \`<span class="omni-host">\${esc(raw || "")}</span>\`;
      }
    }
    omniboxEl.addEventListener("click", () => { urlInput.focus(); urlInput.select(); });
    urlInput.addEventListener("blur", () => updateOmniDisplay(urlInput.value));
    updateOmniDisplay(urlInput.value);

    const reportDPI = () => fetch("/api/dpi?scale=" + (window.devicePixelRatio || 1), { method: "POST" }).catch(() => {});
    reportDPI();
    window.addEventListener("resize", reportDPI);
    document.addEventListener("pointerdown", (e) => { if (!e.target.closest("#menu-btn")) fetch("/api/action?cmd=close_menu", { method: "POST" }).catch(() => {}); });

    function renderTabs(tabs) {
      if (!Array.isArray(tabs) || !tabs.length) return;
      const html = tabs.map((t) => {
        let fav = \`<span class="tab-fav-fb">${ICONS.globe}</span>\`;
        try {
          const u = new URL(t.url);
          if (u.protocol.startsWith("http")) {
            fav = \`<img class="tab-fav" src="\${esc(u.origin)}/favicon.ico" alt="" onerror="this.style.display='none';if(this.nextElementSibling)this.nextElementSibling.style.display='inline-flex'" /><span class="tab-fav-fb" style="display:none">${ICONS.globe}</span>\`;
          }
        } catch {}
        return \`
        <button class="tab-chip" data-tab-id="\${esc(t.id)}" role="tab" aria-selected="\${t.active ? "true" : "false"}" type="button">
          \${fav}
          <span class="tab-label" title="\${esc(t.title)}">\${esc(t.title || "New Tab")}</span>
          \${tabs.length > 1 ? \`<span class="tab-x" data-close-tab="\${esc(t.id)}" role="button" aria-label="Close tab">${ICONS.x}</span>\` : ""}
        </button>\`;
      }).join("");
      tabsEl.innerHTML = html;
      const vHost = document.getElementById("v-tabs-host");
      if (vHost) vHost.innerHTML = html;
      const active = tabs.find((t) => t.active);
      if (active && document.activeElement !== urlInput && active.url) {
        urlInput.value = active.url;
        updateOmniDisplay(active.url);
      }
    }

    const onTabClick = (e) => {
      const closeBtn = e.target.closest("[data-close-tab]");
      if (closeBtn) {
        e.stopPropagation();
        fetch("/api/tabs/close", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: closeBtn.dataset.closeTab }) }).catch(() => {});
        return;
      }
      const tab = e.target.closest("[data-tab-id]");
      if (tab) {
        fetch("/api/tabs/switch", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: tab.dataset.tabId }) }).catch(() => {});
      }
    };
    tabsEl.addEventListener("click", onTabClick);
    document.getElementById("v-tabs-host").addEventListener("click", onTabClick);
    document.getElementById("v-new-tab").addEventListener("click", () => {
      fetch("/api/tabs/new", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url: currentPrefs.newTabUrl || "about:blank" }) }).catch(() => {});
    });

    document.getElementById("v-collapse").addEventListener("click", () => fetch("/api/action?cmd=toggle_collapse", { method: "POST" }).catch(() => {}));
    document.getElementById("btn-new-tab").addEventListener("click", () => {
      fetch("/api/tabs/new", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url: currentPrefs.newTabUrl || "about:blank" }) }).catch(() => {});
    });

    document.getElementById("nav-form").addEventListener("submit", async (e) => {
      e.preventDefault();
      let raw = urlInput.value.trim();
      if (!raw) return;
      if (!/^https?:\\/\\//i.test(raw)) {
        raw = !raw.includes(" ") && raw.includes(".") ? "https://" + raw : searchURL(raw);
      }
      urlInput.value = raw;
      urlInput.blur();
      await fetch("/api/navigate", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url: raw }) }).catch(() => {});
    });

    document.getElementById("btn-back").addEventListener("click", () => fetch("/api/action?cmd=back", { method: "POST" }).catch(() => {}));
    document.getElementById("btn-fwd").addEventListener("click", () => fetch("/api/action?cmd=forward", { method: "POST" }).catch(() => {}));
    document.getElementById("btn-reload").addEventListener("click", () => fetch("/api/action?cmd=reload", { method: "POST" }).catch(() => {}));
    document.getElementById("menu-btn").addEventListener("click", (e) => {
      const r = e.currentTarget.getBoundingClientRect();
      fetch(\`/api/menu/toggle?x=\${r.left}&y=\${r.top}&w=\${r.width}&h=\${r.height}\`, { method: "POST" }).catch(() => {});
    });
    document.getElementById("win-min").addEventListener("click", () => fetch("/api/action?cmd=win_min", { method: "POST" }).catch(() => {}));
    document.getElementById("win-max").addEventListener("click", () => fetch("/api/action?cmd=win_max", { method: "POST" }).catch(() => {}));
    document.getElementById("win-close").addEventListener("click", () => fetch("/api/action?cmd=win_close", { method: "POST" }).catch(() => {}));

    if ("EventSource" in window) {
      const es = new EventSource("/api/stream");
      es.addEventListener("tabs", (e) => { try { renderTabs(JSON.parse(e.data)); } catch {} });
    }
    fetch("/api/tabs").then((r) => r.json()).then(renderTabs).catch(() => {});
  </script>
</body>
</html>
`;

const mdPage = (name) => renderMarkdown(fs.readFileSync(path.join(srcDir, `${name}.oniya.md`), "utf8"));
const menuMd = mdPage("menu");
const inspectorMd = mdPage("inspector");
const settingsMd = mdPage("settings");
const cmdMd = mdPage("cmd");

// 2. Markdown UI Popup Menu (ui/menu.html <- src/menu.oniya.md)
const menuHtml = `<!doctype html>
<html lang="en" data-on-theme="dark">
<head>
  ${headCommon}
  <title>Menu</title>
  <style>
    body { height: 100vh; padding: 6px; background: var(--br-bar); border: 1px solid var(--br-border-strong); box-sizing: border-box; display: flex; flex-direction: column; gap: 2px; }
    body > .on-between { flex-wrap: nowrap; padding-right: 8px; border-radius: 6px; }
    body > .on-between:hover, body > .on-btn:hover { background: var(--br-hover); }
    body .on-btn { justify-content: flex-start; width: 100%; font-size: 12.5px; color: var(--br-fg); border-radius: 6px; }
    body > .on-between .on-btn:hover { background: transparent; }
    #m-meta { padding: 6px 10px; font-size: 11px; color: var(--br-muted); align-items: center; }
  </style>
</head>
<body>
${menuMd.html}
  <script src="./assets/oniya.js" defer></script>
  <script type="module">
    const countEl = document.getElementById("req-count");
    const refreshCount = () => fetch("/api/requests").then((r) => r.json()).then((arr) => { countEl.textContent = String(arr.length); }).catch(() => {});
    window.__refreshMenu = refreshCount;
    document.getElementById("m-cmd").addEventListener("click", () => fetch("/api/action?cmd=open_cmd", { method: "POST" }).catch(() => {}));
    document.getElementById("m-requests").addEventListener("click", () => fetch("/api/action?cmd=open_inspector", { method: "POST" }).catch(() => {}));
    document.getElementById("m-newtab").addEventListener("click", async () => {
      await fetch("/api/tabs/new", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({}) }).catch(() => {});
      fetch("/api/action?cmd=close_menu", { method: "POST" }).catch(() => {});
    });
    document.getElementById("m-settings").addEventListener("click", () => fetch("/api/action?cmd=open_settings", { method: "POST" }).catch(() => {}));
    window.addEventListener("keydown", (e) => { if (e.key === "Escape") fetch("/api/action?cmd=close_menu", { method: "POST" }).catch(() => {}); });
    window.addEventListener("blur", () => fetch("/api/action?cmd=close_menu", { method: "POST" }).catch(() => {}));
    refreshCount();
  </script>
</body>
</html>
`;

// 3. Markdown UI Outgoing Requests Modal (ui/inspector.html <- src/inspector.oniya.md)
const inspectorHtml = `<!doctype html>
<html lang="en" data-on-theme="dark">
<head>
  ${headCommon}
  <title>Outgoing Requests</title>
  <style>
    body { height: 100vh; display: flex; flex-direction: column; background: var(--br-bar); border: 1px solid var(--br-border-strong); border-radius: 12px; overflow: hidden; box-sizing: border-box; }
    #m-head { flex: 0 0 44px; padding: 0 12px 0 14px; background: var(--br-strip); border-bottom: 1px solid var(--br-border); cursor: move; user-select: none; flex-wrap: nowrap; }
    #m-toolbar { flex: 0 0 44px; padding: 0 14px; background: var(--br-bar); border-bottom: 1px solid var(--br-border); flex-wrap: nowrap; }
    #type-chips { background: var(--br-strip); border: 1px solid var(--br-border); border-radius: 7px; padding: 2px; gap: 2px; }
    #type-chips .on-btn[data-active="true"] { background: var(--br-omni); color: var(--br-fg); }
    #m-toolbar .on-field { margin: 0; width: 220px; }
    #m-toolbar .on-input { height: 30px; min-height: 30px; font-size: 12px; }
    #m-body { flex: 1; overflow: auto; }
    #m-body .on-table-wrap { border: 0; border-radius: 0; }
    #m-body .on-table { font-size: 12px; }
    #m-body .on-table thead th { position: sticky; top: 0; z-index: 2; background: var(--br-strip); color: var(--br-muted); font-size: 11px; text-transform: uppercase; letter-spacing: 0.04em; padding: 8px 14px; border-bottom: 1px solid var(--br-border); }
    #m-body .on-table tbody td { padding: 8px 14px; border-bottom: 1px solid var(--br-border); vertical-align: middle; }
    #m-body .on-table tbody tr:hover { background: var(--br-hover); }
    .mono { font-family: var(--on-font-mono, ui-monospace, SFMono-Regular, Menlo, monospace); font-size: 11.5px; }
    .url-cell { max-width: 340px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .url-dom { font-weight: 600; color: var(--br-fg); }
    .url-path { color: var(--br-muted); }
    #m-foot { flex: 0 0 48px; padding: 0 14px; background: var(--br-strip); border-top: 1px solid var(--br-border); flex-wrap: nowrap; }
    #blocklist-chips { display: flex; flex-direction: row; align-items: center; gap: 6px; flex: 1; overflow-x: auto; scrollbar-width: none; }
    #block-form { display: flex; flex-direction: row; align-items: center; gap: 6px; flex-shrink: 0; }
    #block-form .on-field { margin: 0; width: 240px; }
    #block-form .on-input { height: 30px; min-height: 30px; font-size: 12px; }
  </style>
</head>
<body>
${inspectorMd.html}
  <script src="./assets/oniya.js" defer></script>
  <script type="module">
    import { createClient } from "./client.js";
    const api = createClient();
    const TYPE_MAP = { All: "", Doc: "main_frame", XHR: "xhr", JS: "script", CSS: "stylesheet", Img: "image", Blocked: "blocked" };
    document.querySelectorAll("#type-chips button").forEach((b) => {
      b.dataset.type = TYPE_MAP[b.textContent.trim()] ?? "";
      if (b.dataset.type === "") b.dataset.active = "true";
    });
    document.getElementById("m-body").innerHTML = \`
      <div class="on-table-wrap">
        <table class="on-table" id="req-table">
          <thead><tr><th scope="col" style="width:88px">Status</th><th scope="col" style="width:66px">Method</th><th scope="col" style="width:86px">Type</th><th scope="col">Request URL</th><th scope="col" style="width:74px;text-align:right">Action</th></tr></thead>
          <tbody id="req-tbody"><tr><td colspan="5" style="color:var(--br-muted);padding:24px 14px;text-align:center">No outgoing requests yet for this site.</td></tr></tbody>
        </table>
      </div>\`;
    let requests = [], blocklist = [], activeTabId = "", showAllTabs = false, activeType = "";
    const tbody = document.getElementById("req-tbody");
    const countEl = document.getElementById("req-count");
    const siteBadge = document.getElementById("site-badge");
    const scopeBtn = document.getElementById("scope-btn");
    const searchEl = document.getElementById("req-search");
    const chipsEl = document.getElementById("blocklist-chips");
    const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

    function formatURL(raw, dom) {
      try {
        const u = new URL(raw);
        return \`<span class="url-dom">\${esc(u.hostname || dom)}</span><span class="url-path">\${esc((u.pathname || "/") + (u.search || ""))}</span>\`;
      } catch {
        return \`<span class="url-dom">\${esc(dom || "")}</span> <span class="url-path">\${esc(raw || "")}</span>\`;
      }
    }
    function updateScope(tabs) {
      const active = (tabs || []).find((t) => t.active);
      if (active) {
        activeTabId = active.id;
        try { siteBadge.textContent = showAllTabs ? "All Tabs" : (new URL(active.url).hostname || active.title || "Current Tab"); }
        catch { siteBadge.textContent = showAllTabs ? "All Tabs" : (active.title || "Current Tab"); }
      }
      render();
    }
    function render() {
      const q = searchEl.value.trim().toLowerCase();
      const rows = requests.filter((r) => {
        if (!showAllTabs && activeTabId && r.tabId && r.tabId !== activeTabId) return false;
        if (activeType === "blocked" && !r.blocked) return false;
        if (activeType && activeType !== "blocked" && r.type !== activeType) return false;
        if (q && !(r.url || "").toLowerCase().includes(q) && !(r.domain || "").toLowerCase().includes(q)) return false;
        return true;
      });
      countEl.textContent = String(rows.length);
      tbody.innerHTML = rows.length ? rows.slice(0, 200).map((r) => {
        const stVar = r.blocked ? "danger" : (r.status >= 400 ? "warning" : "success");
        return \`<tr title="\${esc(r.url)}"><td><span class="on-badge mono" data-variant="\${stVar}">\${r.blocked ? "BLOCKED" : (r.status || "...")}</span></td><td class="mono" style="color:var(--br-muted)">\${esc(r.method || "GET")}</td><td class="mono" style="color:var(--br-muted)">\${esc(r.type || "other")}</td><td class="url-cell mono">\${formatURL(r.url, r.domain)}</td><td style="text-align:right"><button class="on-btn" data-variant="ghost" data-size="sm" data-block-domain="\${esc(r.domain)}" type="button">Block</button></td></tr>\`;
      }).join("") : '<tr><td colspan="5" style="color:var(--br-muted);padding:24px 14px;text-align:center">No matching outgoing requests.</td></tr>';
    }
    function renderBlocks() {
      chipsEl.innerHTML = blocklist.length ? blocklist.map((b) => \`<span class="on-badge" data-variant="danger">\${esc(b.domain)} <button type="button" data-unblock="\${esc(b.id)}" style="background:none;border:0;color:inherit;cursor:pointer;padding:0 2px">×</button></span>\`).join("") : '<span style="font-size:11.5px;color:var(--br-muted)">No blocked domains</span>';
    }
    let isVisible = true, rafPending = false;
    const scheduleRender = () => {
      if (!isVisible || rafPending) return;
      rafPending = true;
      requestAnimationFrame(() => { rafPending = false; render(); });
    };
    window.__setInspectorVisible = (vis) => {
      isVisible = !!vis;
      if (isVisible) {
        Promise.all([api.getRequests().catch(() => []), api.getBlocklist().catch(() => []), fetch("/api/tabs").then((r) => r.json()).catch(() => [])])
          .then(([r, b, t]) => { requests = r; blocklist = b; renderBlocks(); updateScope(t); });
      }
    };
    if ("EventSource" in window) {
      const es = new EventSource("/api/stream");
      es.addEventListener("request", (e) => {
        try {
          const item = JSON.parse(e.data);
          const idx = requests.findIndex((x) => x.id === item.id);
          if (idx >= 0) requests[idx] = item; else requests.unshift(item);
          if (requests.length > 500) requests.length = 500;
          scheduleRender();
        } catch {}
      });
      es.addEventListener("tabs", (e) => { if (isVisible) try { updateScope(JSON.parse(e.data)); } catch {} });
    }
    document.getElementById("type-chips").addEventListener("click", (e) => {
      const b = e.target.closest("[data-type]");
      if (!b) return;
      activeType = b.dataset.type;
      document.querySelectorAll("#type-chips [data-type]").forEach((x) => { x.dataset.active = String(x === b); });
      render();
    });
    scopeBtn.addEventListener("click", () => { showAllTabs = !showAllTabs; scopeBtn.textContent = showAllTabs ? "Current Tab" : "All Tabs"; fetch("/api/tabs").then((r) => r.json()).then(updateScope).catch(render); });
    document.getElementById("close-btn").addEventListener("click", () => fetch("/api/action?cmd=close_inspector", { method: "POST" }).catch(() => {}));
    window.addEventListener("keydown", (e) => { if (e.key === "Escape") fetch("/api/action?cmd=close_inspector", { method: "POST" }).catch(() => {}); });
    document.getElementById("clear-btn").addEventListener("click", async () => { await fetch("/api/requests/clear", { method: "POST" }).catch(() => {}); requests = []; render(); });
    document.getElementById("export-btn").addEventListener("click", () => {
      const a = document.createElement("a");
      a.href = URL.createObjectURL(new Blob([JSON.stringify(requests, null, 2)], { type: "application/json" }));
      a.download = "oniya-outgoing-requests.json";
      a.click();
    });
    const submitBlock = async () => {
      const dom = document.getElementById("block-input").value.trim();
      if (!dom) return;
      await api.createBlocklist({ domain: dom });
      document.getElementById("block-input").value = "";
      blocklist = await api.getBlocklist().catch(() => []);
      renderBlocks();
    };
    document.getElementById("block-submit").addEventListener("click", submitBlock);
    document.getElementById("block-input").addEventListener("keydown", (e) => {
      if (e.key === "Enter") { e.preventDefault(); submitBlock(); }
    });
    tbody.addEventListener("click", async (e) => {
      const btn = e.target.closest("[data-block-domain]");
      if (btn) { await api.createBlocklist({ domain: btn.dataset.blockDomain }); blocklist = await api.getBlocklist().catch(() => []); renderBlocks(); }
    });
    chipsEl.addEventListener("click", async (e) => {
      const btn = e.target.closest("[data-unblock]");
      if (btn) { await api.deleteBlocklistById(btn.dataset.unblock); blocklist = await api.getBlocklist().catch(() => []); renderBlocks(); }
    });
    searchEl.addEventListener("input", render);
    const head = document.getElementById("m-head");
    let drag = null, pend = { x: 0, y: 0 }, inflight = false;
    const flush = () => {
      if (inflight || (!pend.x && !pend.y)) return;
      const { x, y } = pend; pend = { x: 0, y: 0 }; inflight = true;
      fetch("/api/modal/move?dx=" + x + "&dy=" + y, { method: "POST" }).catch(() => {}).finally(() => { inflight = false; flush(); });
    };
    head.addEventListener("pointerdown", (e) => { if (e.target.closest("button")) return; drag = { x: e.screenX, y: e.screenY }; head.setPointerCapture(e.pointerId); });
    head.addEventListener("pointermove", (e) => { if (!drag) return; pend.x += e.screenX - drag.x; pend.y += e.screenY - drag.y; drag = { x: e.screenX, y: e.screenY }; flush(); });
    head.addEventListener("pointerup", () => { drag = null; });
    Promise.all([api.getRequests().catch(() => []), api.getBlocklist().catch(() => []), fetch("/api/tabs").then((r) => r.json()).catch(() => [])])
      .then(([r, b, t]) => { requests = r; blocklist = b; renderBlocks(); updateScope(t); });
  </script>
</body>
</html>
`;

// 4. Markdown UI Settings Modal (ui/settings.html <- src/settings.oniya.md)
const settingsHtml = `<!doctype html>
<html lang="en" data-on-theme="dark">
<head>
  ${headCommon}
  <title>Settings</title>
  <style>
    body { height: 100vh; display: flex; flex-direction: column; background: var(--br-bar); border: 1px solid var(--br-border-strong); border-radius: 12px; overflow: hidden; box-sizing: border-box; gap: 12px; padding-bottom: 14px; }
    #s-head { flex: 0 0 46px; padding: 0 12px 0 16px; background: var(--br-strip); border-bottom: 1px solid var(--br-border); flex-wrap: nowrap; }
    .on-card { margin: 0 14px; padding: 12px 14px; background: var(--br-strip); border-color: var(--br-border); box-shadow: none; }
    .on-card .on-card-title { font-size: 11px; text-transform: uppercase; letter-spacing: 0.05em; color: var(--br-muted); margin-bottom: 4px; }
    .on-card .on-between { flex-wrap: nowrap; }
    #seg-layout, #seg-position, #seg-theme { background: var(--br-bar); border: 1px solid var(--br-border); border-radius: 7px; padding: 2px; gap: 2px; }
    .on-btn[data-active="true"] { background: color-mix(in oklch, var(--br-accent) 22%, var(--br-omni)); color: var(--br-fg); box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--br-accent) 45%, transparent); }
    #seg-accent { display: inline-flex; flex-direction: row; gap: 7px; }
    .swatch { width: 22px; height: 22px; border-radius: 999px; border: 2px solid transparent; cursor: pointer; padding: 0; }
    .swatch[data-active="true"] { border-color: var(--br-fg); }
    .on-field { margin: 0; }
    #sel-search { width: 175px; height: 32px; font-size: 12.5px; }
    #inp-newtab { width: 210px; height: 32px; font-size: 12.5px; }
  </style>
</head>
<body>
${settingsMd.html}
  <script src="./assets/oniya.js" defer></script>
  <script type="module">
    const VALS = { "2-Row": "standard", "Single Bar": "single", "Vertical Tabs": "vertical", Top: "top", Bottom: "bottom", Left: "left", Right: "right", Dark: "dark", Light: "light" };
    document.querySelectorAll("#seg-layout button, #seg-position button, #seg-theme button").forEach((b) => { b.dataset.val = VALS[b.textContent.trim()] || ""; });
    const ACCENTS = [["none","No Accent","transparent","1px solid var(--br-border-strong)"],["blue","Blue","#3b82f6",""],["zinc","Zinc","#a1a1aa",""],["emerald","Emerald","#10b981",""],["violet","Violet","#8b5cf6",""],["rose","Rose","#f43f5e",""],["amber","Amber","#f59e0b",""]];
    document.getElementById("seg-accent").innerHTML = ACCENTS.map(([v, t, bg, bd]) => \`<button class="swatch" type="button" data-val="\${v}" style="background:\${bg};\${bd ? "border:" + bd : ""}" title="\${t}"></button>\`).join("");
    let prefs = {};
    const save = async (patch) => {
      prefs = { ...prefs, ...patch };
      await fetch("/api/prefs", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(prefs) }).catch(() => {});
      syncUI();
    };
    const markSeg = (id, val) => { document.querySelectorAll("#" + id + " [data-val]").forEach((b) => { b.dataset.active = String(b.dataset.val === val); }); };
    const syncUI = () => {
      const isVert = prefs.layout === "vertical";
      document.querySelectorAll("#seg-position [data-val]").forEach((b) => {
        const v = b.dataset.val;
        b.style.display = (isVert ? (v === "left" || v === "right") : (v === "top" || v === "bottom")) ? "" : "none";
      });
      markSeg("seg-layout", prefs.layout);
      markSeg("seg-position", prefs.position);
      markSeg("seg-theme", prefs.dark ? "dark" : "light");
      markSeg("seg-accent", prefs.accent || "none");
      document.getElementById("chk-pill").checked = !!prefs.showPill;
      document.getElementById("chk-webgpu").checked = prefs.webgpu !== false;
      document.getElementById("sel-search").value = prefs.searchEngine || "duckduckgo";
      document.getElementById("inp-newtab").value = prefs.newTabUrl || "https://duckduckgo.com";
    };
    document.getElementById("seg-layout").addEventListener("click", (e) => {
      const b = e.target.closest("[data-val]");
      if (!b) return;
      const layout = b.dataset.val;
      const patch = { layout };
      if (layout === "vertical" && prefs.position !== "left" && prefs.position !== "right") patch.position = "left";
      if (layout !== "vertical" && (prefs.position === "left" || prefs.position === "right")) patch.position = "top";
      save(patch);
    });
    document.getElementById("seg-position").addEventListener("click", (e) => { const b = e.target.closest("[data-val]"); if (b) save({ position: b.dataset.val }); });
    document.getElementById("seg-theme").addEventListener("click", (e) => { const b = e.target.closest("[data-val]"); if (b) save({ dark: b.dataset.val === "dark" }); });
    document.getElementById("seg-accent").addEventListener("click", (e) => { const b = e.target.closest("[data-val]"); if (b) save({ accent: b.dataset.val }); });
    document.getElementById("chk-pill").addEventListener("change", (e) => save({ showPill: e.target.checked }));
    document.getElementById("chk-webgpu").addEventListener("change", (e) => save({ webgpu: e.target.checked }));
    document.getElementById("sel-search").addEventListener("change", (e) => { if (e.target.value) save({ searchEngine: e.target.value }); });
    document.getElementById("inp-newtab").addEventListener("change", (e) => save({ newTabUrl: e.target.value.trim() || "https://duckduckgo.com" }));
    document.getElementById("s-close").addEventListener("click", () => fetch("/api/action?cmd=close_settings", { method: "POST" }).catch(() => {}));
    window.addEventListener("keydown", (e) => { if (e.key === "Escape") fetch("/api/action?cmd=close_settings", { method: "POST" }).catch(() => {}); });
    fetch("/api/prefs").then((r) => r.json()).then((p) => { prefs = p; syncUI(); }).catch(() => {});
  </script>
</body>
</html>
`;

// 5. Oniya Core Command Palette (Ctrl+K) — ui/cmd.html
// 5. Markdown UI Command Palette (ui/cmd.html <- src/cmd.oniya.md)
const cmdHtml = `<!doctype html>
<html lang="en" data-on-theme="dark">
<head>
  ${headCommon}
  <title>Command Palette</title>
  <style>
    body { display: flex; flex-direction: column; width: 100%; height: 100vh; border: 1px solid var(--br-border-strong); border-radius: 12px; background: var(--br-bar); box-sizing: border-box; overflow: hidden; }
    #cmd-head { flex: 0 0 48px; padding: 0 14px; border-bottom: 1px solid var(--br-border); background: var(--br-strip); flex-wrap: nowrap; }
    #cmd-head .on-field { flex: 1; margin: 0; }
    #cmd-head .on-input { border: 0; background: transparent; box-shadow: none; padding: 0; font-size: 13.5px; color: var(--br-fg); }
    #cmd-list { flex: 1; max-height: none; padding: 6px; gap: 2px; overflow-y: auto; }
    .cmd-group { padding: 6px 10px 4px; font-size: 10.5px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; color: var(--br-muted); }
    .on-cmd-item { width: 100%; padding: 8px 10px; border-radius: 7px; font-size: 12.5px; color: var(--br-fg); gap: 10px; }
    .on-cmd-item[data-active="true"] { background: color-mix(in oklch, var(--br-accent) 18%, var(--br-omni)); }
    .on-cmd-item .cmd-left { display: inline-flex; align-items: center; gap: 9px; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .on-cmd-item .cmd-sub { font-size: 11px; color: var(--br-muted); flex-shrink: 0; }
    .on-cmd-item .on-kbd { flex-shrink: 0; }
    #cmd-foot { flex: 0 0 32px; padding: 0 12px; background: var(--br-strip); border-top: 1px solid var(--br-border); font-size: 11px; color: var(--br-muted); flex-wrap: nowrap; }
  </style>
</head>
<body>
${cmdMd.html}
  <script src="./assets/oniya.js" defer></script>
  <script type="module">
    const input = document.getElementById("cmd-input");
    const listEl = document.getElementById("cmd-list");
    listEl.classList.add("on-cmd-list");
    listEl.setAttribute("role", "listbox");
    const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
    let tabs = [], prefs = { searchEngine: "duckduckgo", newTabUrl: "https://duckduckgo.com", layout: "single", dark: true }, items = [], activeIdx = 0;
    const closeCmd = () => fetch("/api/action?cmd=close_cmd", { method: "POST" }).catch(() => {});
    const searchURL = (q) => {
      const e = prefs.searchEngine || "duckduckgo";
      if (e === "brave") return "https://search.brave.com/search?q=" + encodeURIComponent(q);
      if (e === "google") return "https://www.google.com/search?q=" + encodeURIComponent(q);
      return "https://duckduckgo.com/?q=" + encodeURIComponent(q);
    };
    const isLikelyURL = (s) => /^https?:\\/\\//i.test(s) || (!s.includes(" ") && s.includes(".") && s.length >= 3);
    function buildItems() {
      const q = input.value.trim(), ql = q.toLowerCase(), out = [];
      if (q) {
        if (isLikelyURL(q)) {
          const target = /^https?:\\/\\//i.test(q) ? q : "https://" + q;
          out.push({ group: "Navigate", icon: "on-icon-globe", label: "Open " + target, sub: "Current Tab", run: async () => { await fetch("/api/navigate", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url: target }) }); closeCmd(); } });
        }
        out.push({ group: "Navigate", icon: "on-icon-search", label: 'Search "' + q + '"', sub: (prefs.searchEngine || "duckduckgo").toUpperCase(), run: async () => { await fetch("/api/navigate", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url: searchURL(q) }) }); closeCmd(); } });
      }
      const actions = [
        { icon: "on-icon-plus", label: "New Ephemeral Tab", kbd: "Tab", run: async () => { await fetch("/api/tabs/new", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url: prefs.newTabUrl || "https://duckduckgo.com" }) }); closeCmd(); } },
        { icon: "on-icon-shield-check", label: "Outgoing Requests", kbd: "Net", run: () => fetch("/api/action?cmd=open_inspector", { method: "POST" }) },
        { icon: "on-icon-settings", label: "Browser Settings", kbd: "Prefs", run: () => fetch("/api/action?cmd=open_settings", { method: "POST" }) },
        { icon: "on-icon-sun", label: prefs.dark ? "Switch to Light Theme" : "Switch to Dark Theme", kbd: "Theme", run: async () => { await fetch("/api/action?cmd=toggle_theme", { method: "POST" }); closeCmd(); } },
        { icon: "on-icon-layout", label: "Layout: 2-Row Toolbar", kbd: "UI", run: async () => { await fetch("/api/prefs", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ ...prefs, layout: "standard", position: "top" }) }); closeCmd(); } },
        { icon: "on-icon-layout", label: "Layout: Single Bar", kbd: "UI", run: async () => { await fetch("/api/prefs", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ ...prefs, layout: "single", position: "top" }) }); closeCmd(); } },
        { icon: "on-icon-layout", label: "Layout: Vertical Tabs", kbd: "UI", run: async () => { await fetch("/api/prefs", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ ...prefs, layout: "vertical", position: "left" }) }); closeCmd(); } },
        { icon: "on-icon-refresh", label: "Reload Active Tab", kbd: "Page", run: async () => { await fetch("/api/action?cmd=reload", { method: "POST" }); closeCmd(); } },
        { icon: "on-icon-arrow-left", label: "Go Back", kbd: "Page", run: async () => { await fetch("/api/action?cmd=back", { method: "POST" }); closeCmd(); } },
        { icon: "on-icon-arrow-right", label: "Go Forward", kbd: "Page", run: async () => { await fetch("/api/action?cmd=forward", { method: "POST" }); closeCmd(); } },
      ];
      actions.forEach((a) => { if (!ql || a.label.toLowerCase().includes(ql) || (a.kbd || "").toLowerCase().includes(ql)) out.push({ group: "Commands", ...a }); });
      tabs.forEach((t) => {
        let host = ""; try { host = new URL(t.url).hostname; } catch {}
        if (!ql || (t.title || "").toLowerCase().includes(ql) || (t.url || "").toLowerCase().includes(ql)) {
          out.push({ group: "Open Tabs", icon: "on-icon-globe", label: t.title || host || "New Tab", sub: t.active ? "Active" : host, run: async () => { await fetch("/api/tabs/switch", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: t.id }) }); closeCmd(); } });
        }
      });
      return out;
    }
    function render() {
      items = buildItems();
      if (activeIdx >= items.length) activeIdx = Math.max(0, items.length - 1);
      if (!items.length) { listEl.innerHTML = '<div style="padding:20px;text-align:center;font-size:12.5px;color:var(--br-muted)">No matching commands</div>'; return; }
      let lastGroup = "";
      listEl.innerHTML = items.map((it, idx) => {
        let head = "";
        if (it.group !== lastGroup) { lastGroup = it.group; head = \`<div class="cmd-group">\${esc(it.group)}</div>\`; }
        return head + \`<button type="button" class="on-cmd-item" data-idx="\${idx}" data-active="\${idx === activeIdx}"><span class="cmd-left"><i class="on-icon \${esc(it.icon)}" style="--on-icon-size:14px;color:var(--br-muted)" aria-hidden="true"></i><span>\${esc(it.label)}</span></span>\${it.kbd ? \`<kbd class="on-kbd">\${esc(it.kbd)}</kbd>\` : (it.sub ? \`<span class="cmd-sub">\${esc(it.sub)}</span>\` : "")}</button>\`;
      }).join("");
      const activeEl = listEl.querySelector('[data-active="true"]');
      if (activeEl) activeEl.scrollIntoView({ block: "nearest" });
    }
    async function refresh() {
      try {
        const [t, p] = await Promise.all([fetch("/api/tabs").then((r) => r.json()).catch(() => []), fetch("/api/prefs").then((r) => r.json()).catch(() => prefs)]);
        tabs = t || []; prefs = p || prefs;
      } catch {}
      render();
    }
    window.__openCmd = () => { input.value = ""; activeIdx = 0; refresh(); setTimeout(() => input.focus(), 10); };
    input.addEventListener("input", () => { activeIdx = 0; render(); });
    listEl.addEventListener("mousemove", (e) => {
      const btn = e.target.closest("[data-idx]");
      if (!btn) return;
      const idx = Number(btn.dataset.idx);
      if (idx !== activeIdx) { activeIdx = idx; listEl.querySelectorAll(".on-cmd-item").forEach((el, i) => { el.dataset.active = String(i === activeIdx); }); }
    });
    listEl.addEventListener("click", (e) => { const btn = e.target.closest("[data-idx]"); if (!btn) return; const item = items[Number(btn.dataset.idx)]; if (item && item.run) item.run(); });
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape" || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k")) { e.preventDefault(); closeCmd(); }
      else if (e.key === "ArrowDown") { e.preventDefault(); if (items.length) { activeIdx = (activeIdx + 1) % items.length; render(); } }
      else if (e.key === "ArrowUp") { e.preventDefault(); if (items.length) { activeIdx = (activeIdx - 1 + items.length) % items.length; render(); } }
      else if (e.key === "Enter") { e.preventDefault(); const item = items[activeIdx]; if (item && item.run) item.run(); }
    });
    refresh();
  </script>
</body>
</html>
`;

fs.writeFileSync(path.join(uiDir, "index.html"), toolbarHtml);
fs.writeFileSync(path.join(uiDir, "menu.html"), menuHtml);
fs.writeFileSync(path.join(uiDir, "inspector.html"), inspectorHtml);
fs.writeFileSync(path.join(uiDir, "settings.html"), settingsHtml);
fs.writeFileSync(path.join(uiDir, "cmd.html"), cmdHtml);
console.log("Built Oniya Browser Dark Dev Chrome UI + Settings + Command Palette into ui/");
