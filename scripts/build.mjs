import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { renderAPI, renderClient, renderOpenAPI } from "../../core/packages/ui/index.mjs";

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
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family=DM+Sans:ital,opsz,wght@0,9..40,400..700;1,9..40,400..700&display=swap" rel="stylesheet" />
  <link rel="stylesheet" href="./assets/oniya.css" />
  <link rel="stylesheet" href="./assets/oniya-icons-line.css" />
  <style>
    :root {
      --br-strip: #111318;
      --br-bar: #181b22;
      --br-omni: #232730;
      --br-omni-hover: #292e39;
      --br-border: rgba(255, 255, 255, 0.08);
      --br-border-strong: rgba(255, 255, 255, 0.14);
      --br-fg: #f1f5f9;
      --br-muted: #94a3b8;
      --br-accent: #3b82f6;
      --br-hover: rgba(255, 255, 255, 0.07);
    }
    html[data-accent="none"] { --br-accent: #94a3b8; }
    html[data-accent="zinc"] { --br-accent: #a1a1aa; }
    html[data-accent="emerald"] { --br-accent: #10b981; }
    html[data-accent="violet"] { --br-accent: #8b5cf6; }
    html[data-accent="rose"] { --br-accent: #f43f5e; }
    html[data-accent="amber"] { --br-accent: #f59e0b; }
    html[data-accent]:not([data-accent="none"]) body { --br-strip: color-mix(in oklch, #111318 93%, var(--br-accent) 7%); --br-bar: color-mix(in oklch, #181b22 95%, var(--br-accent) 5%); }
    html[data-on-theme="light"][data-accent]:not([data-accent="none"]) body { --br-strip: color-mix(in oklch, #eef0f3 92%, var(--br-accent) 8%); --br-bar: color-mix(in oklch, #ffffff 97%, var(--br-accent) 3%); }
    html[data-on-theme="light"] {
      --br-strip: #eef0f3;
      --br-bar: #ffffff;
      --br-omni: #f1f3f5;
      --br-omni-hover: #e9ecef;
      --br-border: rgba(15, 23, 42, 0.09);
      --br-border-strong: rgba(15, 23, 42, 0.16);
      --br-fg: #0f172a;
      --br-muted: #64748b;
      --br-accent: #2563eb;
      --br-hover: rgba(15, 23, 42, 0.06);
    }
    html, body { margin: 0; padding: 0; font-family: "DM Sans", var(--on-font, system-ui, sans-serif); background: var(--br-bar); color: var(--br-fg); overflow: hidden; }
    .br-icon-btn { -webkit-app-region: no-drag; width: 30px; height: 30px; padding: 0; border: 0; border-radius: 6px; background: transparent; color: var(--br-muted); display: inline-flex; align-items: center; justify-content: center; cursor: pointer; flex-shrink: 0; transition: background 120ms ease, color 120ms ease; }
    .br-icon-btn:hover { background: var(--br-hover); color: var(--br-fg); }
    .br-icon-btn.close:hover { background: #e11d48; color: #fff; }
  </style>
  <script>try{var t=localStorage.getItem("on-theme");if(t==="light"||t==="dark")document.documentElement.setAttribute("data-on-theme",t);}catch(e){}</script>
`;

const ICONS = {
  back: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M19 12H5"/><path d="m12 19-7-7 7-7"/></svg>`,
  fwd: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>`,
  reload: `<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/></svg>`,
  lock: `<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect width="18" height="11" x="3" y="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>`,
  plus: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14"/><path d="M5 12h14"/></svg>`,
  minus: `<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M5 12h14"/></svg>`,
  square: `<svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round" aria-hidden="true"><rect width="16" height="16" x="4" y="4" rx="2"/></svg>`,
  x: `<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" aria-hidden="true"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>`,
  moreV: `<svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><circle cx="12" cy="5" r="1.75"/><circle cx="12" cy="12" r="1.75"/><circle cx="12" cy="19" r="1.75"/></svg>`,
  sidebar: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/></svg>`,
  globe: `<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M2 12h20"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>`,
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

// 2. Pre-warmed Dark Dev Popup Menu (ui/menu.html)
const menuHtml = `<!doctype html>
<html lang="en" data-on-theme="dark">
<head>
  ${headCommon}
  <title>Menu</title>
  <style>
    body { height: 100vh; padding: 6px; background: var(--br-bar); border: 1px solid var(--br-border-strong); box-sizing: border-box; display: flex; flex-direction: column; gap: 2px; }
    .m-item { width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 8px 10px; border: 0; border-radius: 6px; background: transparent; color: var(--br-fg); font: inherit; font-size: 12.5px; cursor: pointer; text-align: left; }
    .m-item:hover { background: var(--br-hover); }
    .m-left { display: inline-flex; align-items: center; gap: 9px; }
    .m-badge { font-size: 11px; font-weight: 600; padding: 1px 7px; border-radius: 999px; background: color-mix(in oklch, var(--br-accent) 22%, transparent); color: var(--br-accent); }
    .m-sep { height: 1px; background: var(--br-border); margin: 4px 0; }
    .m-meta { padding: 6px 10px; font-size: 11px; color: var(--br-muted); display: flex; align-items: center; gap: 7px; }
  </style>
</head>
<body>
  <button id="m-cmd" class="m-item" type="button">
    <span class="m-left"><i class="on-icon on-icon-search" style="--on-icon-size:14px;color:var(--br-accent)" aria-hidden="true"></i> Command Palette</span>
    <span style="font-size:10.5px;font-weight:600;color:var(--br-muted);padding:1px 6px;border-radius:4px;border:1px solid var(--br-border)">Ctrl+K</span>
  </button>
  <button id="m-requests" class="m-item" type="button">
    <span class="m-left"><i class="on-icon on-icon-shield-check" style="--on-icon-size:14px;color:var(--br-accent)" aria-hidden="true"></i> Outgoing Requests</span>
    <span id="req-count" class="m-badge">0</span>
  </button>
  <button id="m-newtab" class="m-item" type="button">
    <span class="m-left"><i class="on-icon on-icon-plus" style="--on-icon-size:14px" aria-hidden="true"></i> New Ephemeral Tab</span>
  </button>
  <button id="m-settings" class="m-item" type="button">
    <span class="m-left"><i class="on-icon on-icon-settings" style="--on-icon-size:14px" aria-hidden="true"></i> Settings</span>
  </button>
  <div class="m-sep"></div>
  <div class="m-meta">
    <i class="on-icon on-icon-lock" style="--on-icon-size:12px" aria-hidden="true"></i>
    <span>Zero history · Cleared on exit</span>
  </div>

  <script src="./assets/oniya.js" defer></script>
  <script src="./assets/oniya-select.js" defer></script>
  <script type="module">
    const countEl = document.getElementById("req-count");
    let count = 0;
    const refreshCount = () => fetch("/api/requests").then((r) => r.json()).then((arr) => { count = arr.length; countEl.textContent = String(count); }).catch(() => {});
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

// 3. Sleek Dark DevTools-Style Outgoing Requests Modal (ui/inspector.html) — draggable, 1 proper toolbar, wide URL column
const inspectorHtml = `<!doctype html>
<html lang="en" data-on-theme="dark">
<head>
  ${headCommon}
  <title>Outgoing Requests</title>
  <style>
    body { height: 100vh; display: flex; flex-direction: column; background: var(--br-bar); border: 1px solid var(--br-border-strong); border-radius: 12px; overflow: hidden; box-sizing: border-box; }
    .m-head { flex: 0 0 44px; padding: 0 12px 0 14px; background: var(--br-strip); border-bottom: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; gap: 10px; cursor: move; user-select: none; }
    .m-title { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 600; }
    .pill { font-size: 11px; font-weight: 500; padding: 2px 8px; border-radius: 999px; background: var(--br-omni); color: var(--br-muted); border: 1px solid var(--br-border); }
    .pill.accent { background: color-mix(in oklch, var(--br-accent) 18%, transparent); color: var(--br-accent); border-color: color-mix(in oklch, var(--br-accent) 30%, transparent); }
    .m-act { height: 28px; padding: 0 10px; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--br-muted); font: inherit; font-size: 12px; cursor: pointer; display: inline-flex; align-items: center; gap: 5px; }
    .m-act:hover { background: var(--br-hover); color: var(--br-fg); }
    .m-act.danger { background: rgba(225, 29, 72, 0.16); color: #fb7185; border-color: rgba(225, 29, 72, 0.28); }
    .m-act.danger:hover { background: #e11d48; color: #fff; }
    .m-toolbar { flex: 0 0 44px; padding: 0 14px; background: var(--br-bar); border-bottom: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; gap: 10px; }
    .seg { display: inline-flex; align-items: center; gap: 2px; padding: 3px; border-radius: 7px; background: var(--br-strip); border: 1px solid var(--br-border); }
    .seg-btn { height: 24px; padding: 0 9px; border: 0; border-radius: 5px; background: transparent; color: var(--br-muted); font: inherit; font-size: 11.5px; cursor: pointer; }
    .seg-btn:hover { color: var(--br-fg); }
    .seg-btn[data-active="true"] { background: var(--br-omni); color: var(--br-fg); font-weight: 500; }
    .search-box { width: 220px; height: 30px; display: flex; align-items: center; gap: 7px; padding: 0 10px; border-radius: 6px; background: var(--br-strip); border: 1px solid var(--br-border); }
    .search-box:focus-within { border-color: var(--br-accent); }
    .search-box input { flex: 1; min-width: 0; border: 0; outline: 0; background: transparent; color: var(--br-fg); font: inherit; font-size: 12px; }
    .m-body { flex: 1; overflow: auto; }
    table.req-tbl { width: 100%; border-collapse: collapse; font-size: 12px; }
    table.req-tbl thead th { position: sticky; top: 0; z-index: 2; background: var(--br-strip); color: var(--br-muted); font-weight: 500; font-size: 11px; text-transform: uppercase; letter-spacing: 0.04em; text-align: left; padding: 8px 14px; border-bottom: 1px solid var(--br-border); }
    table.req-tbl tbody td { padding: 8px 14px; border-bottom: 1px solid var(--br-border); vertical-align: middle; }
    table.req-tbl tbody tr:hover { background: var(--br-hover); }
    .st { font-size: 11px; font-weight: 600; font-family: ui-monospace, monospace; padding: 2px 6px; border-radius: 4px; background: rgba(16, 185, 129, 0.14); color: #34d399; }
    .st.warn { background: rgba(245, 158, 11, 0.16); color: #fbbf24; }
    .st.err { background: rgba(244, 63, 94, 0.18); color: #fb7185; }
    .mono { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 11.5px; }
    .url-cell { max-width: 340px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .url-dom { font-weight: 600; color: var(--br-fg); }
    .url-path { color: var(--br-muted); }
    .m-foot { flex: 0 0 48px; padding: 0 14px; background: var(--br-strip); border-top: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; gap: 12px; }
    .chips { display: flex; align-items: center; gap: 6px; flex: 1; overflow-x: auto; scrollbar-width: none; }
    .block-input { width: 250px; height: 30px; padding: 0 10px; border-radius: 6px; border: 1px solid var(--br-border); background: var(--br-bar); color: var(--br-fg); font: inherit; font-size: 12px; outline: 0; }
    .block-input:focus { border-color: var(--br-accent); }
  </style>
</head>
<body>
  <div class="m-head">
    <div class="m-title">
      <i class="on-icon on-icon-shield-check" style="--on-icon-size:15px;color:var(--br-accent)" aria-hidden="true"></i>
      <span>Outgoing Requests</span>
      <span id="req-count" class="pill accent">0</span>
      <span id="site-badge" class="pill">Current Tab</span>
    </div>
    <div style="display:flex;align-items:center;gap:4px">
      <button id="scope-btn" class="m-act" type="button">All Tabs</button>
      <button id="export-btn" class="m-act" type="button">Export</button>
      <button id="clear-btn" class="m-act" type="button">Clear</button>
      <button id="close-btn" class="br-icon-btn" type="button" title="Close (Esc)" aria-label="Close"><i class="on-icon on-icon-x" style="--on-icon-size:14px" aria-hidden="true"></i></button>
    </div>
  </div>

  <div class="m-toolbar">
    <div id="type-chips" class="seg" role="group" aria-label="Filter type">
      <button class="seg-btn" data-type="" data-active="true" type="button">All</button>
      <button class="seg-btn" data-type="main_frame" type="button">Doc</button>
      <button class="seg-btn" data-type="xhr" type="button">XHR</button>
      <button class="seg-btn" data-type="script" type="button">JS</button>
      <button class="seg-btn" data-type="stylesheet" type="button">CSS</button>
      <button class="seg-btn" data-type="image" type="button">Img</button>
      <button class="seg-btn" data-type="blocked" type="button">Blocked</button>
    </div>
    <div class="search-box">
      <i class="on-icon on-icon-search" style="--on-icon-size:12px;color:var(--br-muted);flex-shrink:0" aria-hidden="true"></i>
      <input id="req-search" type="text" placeholder="Filter URL or domain..." />
    </div>
  </div>

  <div class="m-body">
    <table class="req-tbl" id="req-table">
      <thead>
        <tr>
          <th scope="col" style="width:82px">Status</th>
          <th scope="col" style="width:66px">Method</th>
          <th scope="col" style="width:86px">Type</th>
          <th scope="col">Request URL</th>
          <th scope="col" style="width:74px;text-align:right">Action</th>
        </tr>
      </thead>
      <tbody id="req-tbody">
        <tr><td colspan="5" style="color:var(--br-muted);padding:24px 14px;text-align:center">No outgoing requests yet for this site.</td></tr>
      </tbody>
    </table>
  </div>

  <div class="m-foot">
    <div id="blocklist-chips" class="chips">
      <span style="font-size:11.5px;color:var(--br-muted)">No blocked domains</span>
    </div>
    <form id="block-form" style="display:flex;align-items:center;gap:6px;flex-shrink:0">
      <input id="block-input" class="block-input" placeholder="Block domain (e.g. doubleclick.net)" required />
      <button class="m-act danger" type="submit">Block</button>
    </form>
  </div>

  <script src="./assets/oniya.js" defer></script>
  <script src="./assets/oniya-select.js" defer></script>
  <script type="module">
    import { createClient } from "./client.js";
    const api = createClient();
    let requests = [];
    let blocklist = [];
    let activeTabId = "";
    let showAllTabs = false;
    let activeType = "";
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
        const path = (u.pathname || "/") + (u.search || "");
        return \`<span class="url-dom">\${esc(u.hostname || dom)}</span><span class="url-path">\${esc(path)}</span>\`;
      } catch {
        return \`<span class="url-dom">\${esc(dom || "")}</span> <span class="url-path">\${esc(raw || "")}</span>\`;
      }
    }

    function updateScope(tabs) {
      const active = (tabs || []).find((t) => t.active);
      if (active) {
        activeTabId = active.id;
        try {
          siteBadge.textContent = showAllTabs ? "All Tabs" : (new URL(active.url).hostname || active.title || "Current Tab");
        } catch {
          siteBadge.textContent = showAllTabs ? "All Tabs" : (active.title || "Current Tab");
        }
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
        const stCls = r.blocked ? "err" : (r.status >= 400 ? "warn" : "");
        return \`
        <tr title="\${esc(r.url)}">
          <td><span class="st \${stCls}">\${r.blocked ? "BLOCKED" : (r.status || "...")}</span></td>
          <td class="mono" style="color:var(--br-muted)">\${esc(r.method || "GET")}</td>
          <td class="mono" style="color:var(--br-muted)">\${esc(r.type || "other")}</td>
          <td class="url-cell mono">\${formatURL(r.url, r.domain)}</td>
          <td style="text-align:right"><button class="m-act" style="height:24px;padding:0 8px;font-size:11.5px" data-block-domain="\${esc(r.domain)}" type="button">Block</button></td>
        </tr>\`;
      }).join("") : '<tr><td colspan="5" style="color:var(--br-muted);padding:24px 14px;text-align:center">No matching outgoing requests.</td></tr>';
    }

    function renderBlocks() {
      chipsEl.innerHTML = blocklist.length ? blocklist.map((b) => \`
        <span class="pill" style="background:rgba(244,63,94,0.16);color:#fb7185;border-color:rgba(244,63,94,0.28)">\${esc(b.domain)} <button type="button" data-unblock="\${esc(b.id)}" style="background:none;border:0;color:inherit;cursor:pointer;padding:0 2px">×</button></span>
      \`).join("") : '<span style="font-size:11.5px;color:var(--br-muted)">No blocked domains</span>';
    }

    let isVisible = true;
    let rafPending = false;
    const scheduleRender = () => {
      if (!isVisible || rafPending) return;
      rafPending = true;
      requestAnimationFrame(() => {
        rafPending = false;
        render();
      });
    };
    window.__setInspectorVisible = (vis) => {
      isVisible = !!vis;
      if (isVisible) {
        Promise.all([
          api.getRequests().catch(() => []),
          api.getBlocklist().catch(() => []),
          fetch("/api/tabs").then((r) => r.json()).catch(() => []),
        ]).then(([r, b, t]) => {
          requests = r; blocklist = b; renderBlocks(); updateScope(t);
        });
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
      es.addEventListener("tabs", (e) => {
        if (!isVisible) return;
        try { updateScope(JSON.parse(e.data)); } catch {}
      });
    }

    document.getElementById("type-chips").addEventListener("click", (e) => {
      const b = e.target.closest("[data-type]");
      if (!b) return;
      activeType = b.dataset.type;
      document.querySelectorAll("#type-chips [data-type]").forEach((x) => { x.dataset.active = String(x === b); });
      render();
    });

    scopeBtn.addEventListener("click", () => {
      showAllTabs = !showAllTabs;
      scopeBtn.textContent = showAllTabs ? "Current Tab" : "All Tabs";
      fetch("/api/tabs").then((r) => r.json()).then(updateScope).catch(render);
    });
    document.getElementById("close-btn").addEventListener("click", () => fetch("/api/action?cmd=close_inspector", { method: "POST" }).catch(() => {}));
    window.addEventListener("keydown", (e) => { if (e.key === "Escape") fetch("/api/action?cmd=close_inspector", { method: "POST" }).catch(() => {}); });
    document.getElementById("clear-btn").addEventListener("click", async () => {
      await fetch("/api/requests/clear", { method: "POST" }).catch(() => {});
      requests = []; render();
    });
    document.getElementById("export-btn").addEventListener("click", () => {
      const a = document.createElement("a");
      a.href = URL.createObjectURL(new Blob([JSON.stringify(requests, null, 2)], { type: "application/json" }));
      a.download = "oniya-outgoing-requests.json";
      a.click();
    });
    document.getElementById("block-form").addEventListener("submit", async (e) => {
      e.preventDefault();
      const dom = document.getElementById("block-input").value.trim();
      if (dom) await api.createBlocklist({ domain: dom });
      document.getElementById("block-input").value = "";
      blocklist = await api.getBlocklist().catch(() => []);
      renderBlocks();
    });
    tbody.addEventListener("click", async (e) => {
      const btn = e.target.closest("[data-block-domain]");
      if (btn) {
        await api.createBlocklist({ domain: btn.dataset.blockDomain });
        blocklist = await api.getBlocklist().catch(() => []);
        renderBlocks();
      }
    });
    chipsEl.addEventListener("click", async (e) => {
      const btn = e.target.closest("[data-unblock]");
      if (btn) {
        await api.deleteBlocklistById(btn.dataset.unblock);
        blocklist = await api.getBlocklist().catch(() => []);
        renderBlocks();
      }
    });
    searchEl.addEventListener("input", render);

    // Drag the modal smoothly by its header
    const head = document.querySelector(".m-head");
    let drag = null, pend = { x: 0, y: 0 }, inflight = false;
    const flush = () => {
      if (inflight || (!pend.x && !pend.y)) return;
      const { x, y } = pend; pend = { x: 0, y: 0 }; inflight = true;
      fetch("/api/modal/move?dx=" + x + "&dy=" + y, { method: "POST" }).catch(() => {}).finally(() => { inflight = false; flush(); });
    };
    head.addEventListener("pointerdown", (e) => { if (e.target.closest("button")) return; drag = { x: e.screenX, y: e.screenY }; head.setPointerCapture(e.pointerId); });
    head.addEventListener("pointermove", (e) => { if (!drag) return; pend.x += e.screenX - drag.x; pend.y += e.screenY - drag.y; drag = { x: e.screenX, y: e.screenY }; flush(); });
    head.addEventListener("pointerup", () => { drag = null; });

    Promise.all([
      api.getRequests().catch(() => []),
      api.getBlocklist().catch(() => []),
      fetch("/api/tabs").then((r) => r.json()).catch(() => []),
    ]).then(([r, b, t]) => {
      requests = r; blocklist = b; renderBlocks(); updateScope(t);
    });
  </script>
</body>
</html>
`;

// 4. Dedicated Rounded Settings Modal (ui/settings.html)
const settingsHtml = `<!doctype html>
<html lang="en" data-on-theme="dark">
<head>
  ${headCommon}
  <title>Settings</title>
  <style>
    body { height: 100vh; display: flex; flex-direction: column; background: var(--br-bar); border: 1px solid var(--br-border-strong); border-radius: 12px; overflow: hidden; box-sizing: border-box; }
    .s-head { flex: 0 0 46px; padding: 0 12px 0 16px; background: var(--br-strip); border-bottom: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; }
    .s-body { flex: 1; overflow-y: auto; padding: 16px; display: flex; flex-direction: column; gap: 16px; }
    .s-group { display: flex; flex-direction: column; gap: 8px; }
    .s-label { font-size: 11px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; color: var(--br-muted); }
    .s-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 12px; border-radius: 8px; background: var(--br-strip); border: 1px solid var(--br-border); }
    .s-row strong { font-size: 13px; font-weight: 500; }
    .s-row span { font-size: 11.5px; color: var(--br-muted); }
    .seg { display: inline-flex; gap: 2px; padding: 3px; border-radius: 7px; background: var(--br-bar); border: 1px solid var(--br-border); }
    .seg button { height: 26px; padding: 0 10px; border: 0; border-radius: 5px; background: transparent; color: var(--br-muted); font: inherit; font-size: 12px; cursor: pointer; }
    .seg button[data-active="true"] { background: color-mix(in oklch, var(--br-accent) 22%, var(--br-omni)); color: var(--br-fg); font-weight: 500; box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--br-accent) 45%, transparent); }
    .swatches { display: inline-flex; gap: 7px; }
    .swatch { width: 22px; height: 22px; border-radius: 999px; border: 2px solid transparent; cursor: pointer; padding: 0; }
    .swatch[data-active="true"] { border-color: var(--br-fg); }
    .s-input { height: 30px; width: 210px; padding: 0 10px; border-radius: 6px; border: 1px solid var(--br-border); background: var(--br-bar); color: var(--br-fg); font: inherit; font-size: 12px; outline: 0; }
    .s-input:focus { border-color: var(--br-accent); }
    .s-select-wrap { position: relative; width: 175px; }
    .s-select-wrap .on-input { min-height: 32px !important; height: 32px !important; padding: 0 26px 0 10px !important; font-size: 12.5px !important; border-radius: 7px !important; background: var(--br-bar) !important; border: 1px solid var(--br-border) !important; color: var(--br-fg) !important; cursor: pointer !important; }
    .s-select-wrap .on-input input { font-size: 12.5px !important; cursor: pointer !important; min-width: 0 !important; }
    .s-select-wrap .on-card { top: auto !important; bottom: calc(100% + 4px) !important; background: var(--br-bar) !important; border: 1px solid var(--br-border-strong) !important; border-radius: 8px !important; box-shadow: 0 -10px 26px rgba(0,0,0,0.35) !important; z-index: 90 !important; }
    .s-select-chev { position: absolute; right: 9px; top: 50%; transform: translateY(-50%); pointer-events: none; color: var(--br-muted); z-index: 2; }
  </style>
</head>
<body>
  <div class="s-head">
    <div style="display:flex;align-items:center;gap:8px;font-size:13.5px;font-weight:600">
      <i class="on-icon on-icon-settings" style="--on-icon-size:15px;color:var(--br-accent)" aria-hidden="true"></i>
      <span>Browser Settings</span>
    </div>
    <button id="s-close" class="br-icon-btn" type="button" title="Close (Esc)" aria-label="Close">${ICONS.x}</button>
  </div>

  <div class="s-body">
    <div class="s-group">
      <div class="s-label">Layout &amp; Position</div>
      <div class="s-row">
        <div><strong>Toolbar Layout</strong></div>
        <div class="seg" id="seg-layout">
          <button type="button" data-val="standard">2-Row</button>
          <button type="button" data-val="single">Single Bar</button>
          <button type="button" data-val="vertical">Vertical Tabs</button>
        </div>
      </div>
      <div class="s-row">
        <div><strong>Bar Position</strong></div>
        <div class="seg" id="seg-position">
          <button type="button" data-val="top">Top</button>
          <button type="button" data-val="bottom">Bottom</button>
          <button type="button" data-val="left">Left</button>
          <button type="button" data-val="right">Right</button>
        </div>
      </div>
    </div>

    <div class="s-group">
      <div class="s-label">Appearance</div>
      <div class="s-row">
        <div><strong>Theme</strong></div>
        <div class="seg" id="seg-theme">
          <button type="button" data-val="dark">Dark</button>
          <button type="button" data-val="light">Light</button>
        </div>
      </div>
      <div class="s-row">
        <div><strong>Accent Color</strong></div>
        <div class="swatches" id="seg-accent">
          <button class="swatch" type="button" data-val="none" style="background:transparent;border:1px solid var(--br-border-strong);position:relative" title="No Accent"></button>
          <button class="swatch" type="button" data-val="blue" style="background:#3b82f6" title="Blue"></button>
          <button class="swatch" type="button" data-val="zinc" style="background:#a1a1aa" title="Zinc"></button>
          <button class="swatch" type="button" data-val="emerald" style="background:#10b981" title="Emerald"></button>
          <button class="swatch" type="button" data-val="violet" style="background:#8b5cf6" title="Violet"></button>
          <button class="swatch" type="button" data-val="rose" style="background:#f43f5e" title="Rose"></button>
          <button class="swatch" type="button" data-val="amber" style="background:#f59e0b" title="Amber"></button>
        </div>
      </div>
      <div class="s-row">
        <div><strong>Show Ephemeral Pill</strong><br /><span>Display badge inside address bar</span></div>
        <input id="chk-pill" class="on-switch" type="checkbox" />
      </div>
    </div>

    <div class="s-group">
      <div class="s-label">Defaults &amp; Privacy</div>
      <div class="s-row">
        <div><strong>Search Engine</strong></div>
        <div class="s-select-wrap">
          <select id="sel-search" data-on-select>
            <option value="duckduckgo">DuckDuckGo</option>
            <option value="brave">Brave Search</option>
            <option value="google">Google</option>
          </select>
          <span class="s-select-chev" aria-hidden="true"><svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg></span>
        </div>
      </div>
      <div class="s-row">
        <div><strong>New Tab URL</strong></div>
        <input id="inp-newtab" class="on-input" style="width:210px;height:32px;font-size:12.5px" placeholder="https://duckduckgo.com" />
      </div>
      <div class="s-row">
        <div><strong>Hardware WebGPU</strong><br /><span>Zero history · Applies on restart</span></div>
        <input id="chk-webgpu" class="on-switch" type="checkbox" />
      </div>
    </div>
  </div>

  <script src="./assets/oniya.js" defer></script>
  <script src="./assets/oniya-select.js" defer></script>
  <script type="module">
    let prefs = {};
    const save = async (patch) => {
      prefs = { ...prefs, ...patch };
      await fetch("/api/prefs", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(prefs) }).catch(() => {});
      syncUI();
    };
    const markSeg = (id, val) => {
      document.querySelectorAll("#" + id + " [data-val]").forEach((b) => { b.dataset.active = String(b.dataset.val === val); });
    };
    const syncUI = () => {
      const isVert = prefs.layout === "vertical";
      document.querySelectorAll("#seg-position [data-val]").forEach((b) => {
        const v = b.dataset.val;
        const ok = isVert ? (v === "left" || v === "right") : (v === "top" || v === "bottom");
        b.style.display = ok ? "" : "none";
      });
      markSeg("seg-layout", prefs.layout);
      markSeg("seg-position", prefs.position);
      markSeg("seg-theme", prefs.dark ? "dark" : "light");
      markSeg("seg-accent", prefs.accent || "none");
      document.getElementById("chk-pill").checked = !!prefs.showPill;
      document.getElementById("chk-webgpu").checked = prefs.webgpu !== false;
      const nextSearch = prefs.searchEngine || "duckduckgo";
      const selEl = document.getElementById("sel-search");
      if (selEl._onSelect && selEl._onSelect.getValue() !== nextSearch) {
        selEl._onSelect.setValue(nextSearch);
      } else if (!selEl._onSelect) {
        selEl.value = nextSearch;
      }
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
    document.getElementById("sel-search").addEventListener("change", (e) => {
      if (e.target.value && e.target.value !== (prefs.searchEngine || "duckduckgo")) {
        save({ searchEngine: e.target.value });
      }
    });
    document.getElementById("inp-newtab").addEventListener("change", (e) => save({ newTabUrl: e.target.value.trim() || "https://duckduckgo.com" }));
    document.getElementById("s-close").addEventListener("click", () => fetch("/api/action?cmd=close_settings", { method: "POST" }).catch(() => {}));
    window.addEventListener("keydown", (e) => { if (e.key === "Escape") fetch("/api/action?cmd=close_settings", { method: "POST" }).catch(() => {}); });
    fetch("/api/prefs").then((r) => r.json()).then((p) => { prefs = p; syncUI(); }).catch(() => {});
  </script>
</body>
</html>
`;

// 5. Oniya Core Command Palette (Ctrl+K) — ui/cmd.html
const cmdHtml = `<!doctype html>
<html lang="en" data-on-theme="dark">
<head>
  ${headCommon}
  <title>Command Palette</title>
  <style>
    html, body { height: 100vh; margin: 0; background: var(--br-bar); color: var(--br-fg); overflow: hidden; }
    .on-cmd { display: flex; flex-direction: column; width: 100%; max-width: none; height: 100vh; border: 1px solid var(--br-border-strong); border-radius: 12px; background: var(--br-bar); box-sizing: border-box; box-shadow: none; }
    .on-cmd-head { flex: 0 0 48px; padding: 0 14px; border-bottom: 1px solid var(--br-border); background: var(--br-strip); }
    .on-cmd-input { padding: 0; height: 100%; font-size: 13.5px; color: var(--br-fg); }
    .on-cmd-input::placeholder { color: var(--br-muted); }
    .on-cmd-list { flex: 1; max-height: none; padding: 6px; gap: 2px; overflow-y: auto; }
    .cmd-group { padding: 6px 10px 4px; font-size: 10.5px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; color: var(--br-muted); }
    .on-cmd-item { width: 100%; padding: 8px 10px; border-radius: 7px; font-size: 12.5px; color: var(--br-fg); gap: 10px; }
    .on-cmd-item[data-active="true"] { background: color-mix(in oklch, var(--br-accent) 18%, var(--br-omni)); }
    .on-cmd-item .cmd-left { display: inline-flex; align-items: center; gap: 9px; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .on-cmd-item .cmd-sub { font-size: 11px; color: var(--br-muted); flex-shrink: 0; }
    .on-cmd-item .cmd-kbd { font-size: 10.5px; padding: 1px 6px; border-radius: 4px; background: var(--br-strip); border: 1px solid var(--br-border); color: var(--br-muted); flex-shrink: 0; }
    .cmd-foot { flex: 0 0 32px; padding: 0 12px; background: var(--br-strip); border-top: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; font-size: 11px; color: var(--br-muted); }
  </style>
</head>
<body>
  <dialog class="on-cmd" open aria-label="Command Palette">
    <div class="on-cmd-head">
      <i class="on-icon on-icon-search" style="--on-icon-size:15px;color:var(--br-accent)" aria-hidden="true"></i>
      <input id="cmd-input" class="on-cmd-input" type="text" placeholder="Type a command, search, URL, or switch tab..." autocomplete="off" spellcheck="false" />
      <span class="cmd-kbd" style="font-size:10px;padding:2px 6px;border-radius:4px;border:1px solid var(--br-border);color:var(--br-muted)">Esc</span>
    </div>
    <div id="cmd-list" class="on-cmd-list" role="listbox"></div>
    <div class="cmd-foot">
      <span>↑↓ Navigate · ↵ Run · Esc Close</span>
      <span>Oniya Core</span>
    </div>
  </dialog>

  <script src="./assets/oniya.js" defer></script>
  <script type="module">
    const input = document.getElementById("cmd-input");
    const listEl = document.getElementById("cmd-list");
    const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

    let tabs = [];
    let prefs = { searchEngine: "duckduckgo", newTabUrl: "https://duckduckgo.com", layout: "single", dark: true };
    let items = [];
    let activeIdx = 0;

    const closeCmd = () => fetch("/api/action?cmd=close_cmd", { method: "POST" }).catch(() => {});
    const searchURL = (q) => {
      const e = prefs.searchEngine || "duckduckgo";
      if (e === "brave") return "https://search.brave.com/search?q=" + encodeURIComponent(q);
      if (e === "google") return "https://www.google.com/search?q=" + encodeURIComponent(q);
      return "https://duckduckgo.com/?q=" + encodeURIComponent(q);
    };
    const isLikelyURL = (s) => /^https?:\\/\\//i.test(s) || (!s.includes(" ") && s.includes(".") && s.length >= 3);

    function buildItems() {
      const q = input.value.trim();
      const ql = q.toLowerCase();
      const out = [];

      if (q) {
        if (isLikelyURL(q)) {
          const target = /^https?:\\/\\//i.test(q) ? q : "https://" + q;
          out.push({
            group: "Navigate",
            icon: "on-icon-globe",
            label: "Open " + target,
            sub: "Current Tab",
            run: async () => {
              await fetch("/api/navigate", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url: target }) });
              closeCmd();
            },
          });
        }
        out.push({
          group: "Navigate",
          icon: "on-icon-search",
          label: 'Search "' + q + '"',
          sub: (prefs.searchEngine || "duckduckgo").toUpperCase(),
          run: async () => {
            await fetch("/api/navigate", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url: searchURL(q) }) });
            closeCmd();
          },
        });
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
      actions.forEach((a) => {
        if (!ql || a.label.toLowerCase().includes(ql) || (a.kbd || "").toLowerCase().includes(ql)) {
          out.push({ group: "Commands", ...a });
        }
      });

      tabs.forEach((t) => {
        let host = "";
        try { host = new URL(t.url).hostname; } catch {}
        if (!ql || (t.title || "").toLowerCase().includes(ql) || (t.url || "").toLowerCase().includes(ql)) {
          out.push({
            group: "Open Tabs",
            icon: "on-icon-globe",
            label: t.title || host || "New Tab",
            sub: t.active ? "Active" : host,
            run: async () => {
              await fetch("/api/tabs/switch", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: t.id }) });
              closeCmd();
            },
          });
        }
      });

      return out;
    }

    function render() {
      items = buildItems();
      if (activeIdx >= items.length) activeIdx = Math.max(0, items.length - 1);
      if (!items.length) {
        listEl.innerHTML = '<div style="padding:20px;text-align:center;font-size:12.5px;color:var(--br-muted)">No matching commands</div>';
        return;
      }
      let lastGroup = "";
      listEl.innerHTML = items.map((it, idx) => {
        let head = "";
        if (it.group !== lastGroup) {
          lastGroup = it.group;
          head = \`<div class="cmd-group">\${esc(it.group)}</div>\`;
        }
        return head + \`
          <button type="button" class="on-cmd-item" data-idx="\${idx}" data-active="\${idx === activeIdx}">
            <span class="cmd-left"><i class="on-icon \${esc(it.icon)}" style="--on-icon-size:14px;color:var(--br-muted)" aria-hidden="true"></i><span>\${esc(it.label)}</span></span>
            \${it.kbd ? \`<span class="cmd-kbd">\${esc(it.kbd)}</span>\` : (it.sub ? \`<span class="cmd-sub">\${esc(it.sub)}</span>\` : "")}
          </button>\`;
      }).join("");
      const activeEl = listEl.querySelector('[data-active="true"]');
      if (activeEl) activeEl.scrollIntoView({ block: "nearest" });
    }

    async function refresh() {
      try {
        const [t, p] = await Promise.all([
          fetch("/api/tabs").then((r) => r.json()).catch(() => []),
          fetch("/api/prefs").then((r) => r.json()).catch(() => prefs),
        ]);
        tabs = t || [];
        prefs = p || prefs;
      } catch {}
      render();
    }

    window.__openCmd = () => {
      input.value = "";
      activeIdx = 0;
      refresh();
      setTimeout(() => input.focus(), 10);
    };

    input.addEventListener("input", () => { activeIdx = 0; render(); });
    listEl.addEventListener("mousemove", (e) => {
      const btn = e.target.closest("[data-idx]");
      if (!btn) return;
      const idx = Number(btn.dataset.idx);
      if (idx !== activeIdx) {
        activeIdx = idx;
        listEl.querySelectorAll(".on-cmd-item").forEach((el, i) => { el.dataset.active = String(i === activeIdx); });
      }
    });
    listEl.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-idx]");
      if (!btn) return;
      const item = items[Number(btn.dataset.idx)];
      if (item && item.run) item.run();
    });
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape" || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k")) {
        e.preventDefault();
        closeCmd();
      } else if (e.key === "ArrowDown") {
        e.preventDefault();
        if (items.length) { activeIdx = (activeIdx + 1) % items.length; render(); }
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        if (items.length) { activeIdx = (activeIdx - 1 + items.length) % items.length; render(); }
      } else if (e.key === "Enter") {
        e.preventDefault();
        const item = items[activeIdx];
        if (item && item.run) item.run();
      }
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
