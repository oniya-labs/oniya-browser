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
for (const file of ["oniya.css", "oniya-themes.css", "oniya-icons-full-duotone.css", "oniya.js", "oniya-select.js"]) {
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
  <link rel="stylesheet" href="./assets/oniya-icons-full-duotone.css" />
  <style>
    @font-face { font-family: "DM Sans"; font-style: normal; font-weight: 400; font-display: swap; src: url("./assets/fonts/dm-sans-400.woff2") format("woff2"); }
    @font-face { font-family: "DM Sans"; font-style: normal; font-weight: 500; font-display: swap; src: url("./assets/fonts/dm-sans-500.woff2") format("woff2"); }
    @font-face { font-family: "DM Sans"; font-style: normal; font-weight: 600; font-display: swap; src: url("./assets/fonts/dm-sans-600.woff2") format("woff2"); }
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
      --br-accent-fg: var(--on-accent-fg, #ffffff);
      --br-hover: rgba(255, 255, 255, 0.07);
    }
    html[data-accent="none"] { --br-accent: #64748b; --br-accent-fg: #ffffff; }
    html[data-accent="zinc"] { --br-accent: #52525b; --br-accent-fg: #ffffff; }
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
      --br-accent-fg: var(--on-accent-fg, #ffffff);
      --br-hover: rgba(15, 23, 42, 0.06);
    }
    html[data-on-preset] {
      --br-strip: var(--on-bg);
      --br-bar: var(--on-surface);
      --br-omni: var(--on-surface-muted);
      --br-omni-hover: color-mix(in oklch, var(--on-surface-muted) 88%, var(--on-fg) 12%);
      --br-border: var(--on-border);
      --br-border-strong: color-mix(in oklch, var(--on-border) 80%, var(--on-fg) 20%);
      --br-fg: var(--on-fg);
      --br-muted: var(--on-fg-muted);
      --br-accent: var(--on-accent);
      --br-accent-fg: var(--on-accent-fg);
      --br-hover: color-mix(in oklch, var(--on-fg) 8%, transparent);
    }
    html, body { margin: 0; padding: 0; font-family: "DM Sans", var(--on-font-sans, system-ui, -apple-system, sans-serif); background: var(--br-bar); color: var(--br-fg); overflow: hidden; }
    button, input, select, textarea { font-family: inherit; }
    .br-icon-btn { -webkit-app-region: no-drag; width: 30px; height: 30px; padding: 0; border: 0; border-radius: var(--on-radius-sm, 6px); background: transparent; color: var(--br-muted); display: inline-flex; align-items: center; justify-content: center; cursor: pointer; flex-shrink: 0; transition: background 120ms ease, color 120ms ease; }
    .br-icon-btn:hover { background: var(--br-hover); color: var(--br-fg); }
    .br-icon-btn.close:hover { background: #e11d48; color: #fff; }
  </style>
  <script>try{var t=localStorage.getItem("on-theme");if(t==="light"||t==="dark")document.documentElement.setAttribute("data-on-theme",t);}catch(e){}window.__syncThemeFromPrefs=function(){fetch("/api/prefs").then(function(r){return r.json();}).then(function(p){var d=document.documentElement;d.setAttribute("data-on-theme",p.dark===false?"light":"dark");d.setAttribute("data-accent",p.accent||"none");if(["blue","emerald","violet","rose","amber"].indexOf(p.accent)>=0)d.setAttribute("data-on-palette",p.accent);else d.removeAttribute("data-on-palette");if(p.preset&&p.preset!=="none")d.setAttribute("data-on-preset",p.preset);else d.removeAttribute("data-on-preset");}).catch(function(){});};window.__syncThemeFromPrefs();</script>
`;

const icon = (name, size = 14) => `<i class="on-icon on-icon-${name}" style="--on-icon-size:${size}px" aria-hidden="true"></i>`;
const ICONS = {
  back: icon("arrow-left", 18),
  fwd: icon("arrow-right", 18),
  reload: icon("refresh", 14),
  lock: icon("lock", 14),
  plus: icon("plus", 18),
  minus: icon("minus", 18),
  square: icon("square", 14),
  x: icon("x", 19),
  tabX: icon("x", 15),
  moreV: icon("more-v", 14),
  sidebar: icon("sidebar", 16),
  globe: icon("globe", 14),
};

// 1. Sleek Connected 2-Row Dark Dev Chrome (36px Tab Strip + 42px Toolbar = 78px)
const toolbarHtml = `<!doctype html>
<html lang="en" data-on-theme="light">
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
    .tab-x { -webkit-app-region: no-drag; width: 18px; height: 18px; border-radius: 4px; display: inline-flex; align-items: center; justify-content: center; opacity: 0; flex-shrink: 0; transition: opacity 120ms ease, background 120ms ease; }
    .tab-chip:hover .tab-x { opacity: 0.7; }
    .tab-x:hover { opacity: 1 !important; background: var(--br-hover); }
    .tab-fav { width: 13px; height: 13px; border-radius: 3px; flex-shrink: 0; object-fit: contain; pointer-events: none; -webkit-user-drag: none; }
    .tab-fav-fb { width: 13px; height: 13px; display: inline-flex; align-items: center; justify-content: center; color: var(--br-muted); flex-shrink: 0; pointer-events: none; }
    .tab-spin { width: 13px; height: 13px; border-radius: 999px; border: 1.8px solid color-mix(in oklch, var(--br-accent) 24%, transparent); border-top-color: var(--br-accent); animation: onTabSpin 650ms linear infinite; flex-shrink: 0; box-sizing: border-box; pointer-events: none; }
    @keyframes onTabSpin { to { transform: rotate(360deg); } }
    .omni-display { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; cursor: text; }
    .omni-host { color: var(--br-fg); font-weight: 500; }
    .omni-path { color: var(--br-muted); font-weight: 400; }
    .omnibox:focus-within .omni-display { display: none; }
    .omnibox:not(:focus-within) .omnibox-input { position: absolute; opacity: 0; pointer-events: none; width: 0; }
    .drag-spacer { flex: 1; height: 100%; min-width: 24px; -webkit-app-region: drag; }
    .win-controls { -webkit-app-region: no-drag; display: flex; align-items: center; gap: 2px; padding-bottom: 3px; flex-shrink: 0; }
    .nav-row { flex: 1 1 auto; min-height: 0; display: flex; align-items: center; gap: 6px; padding: 0 10px; background: var(--br-bar); border-top: 1px solid var(--br-border); border-bottom: 1px solid var(--br-border); -webkit-app-region: no-drag; box-sizing: border-box; }
    /* Single-bar Zen-inspired compact layout */
    body.raycast { flex-direction: row; align-items: center; height: 100vh; padding: 0 10px; gap: 6px; background: var(--br-strip); border-bottom: 1px solid var(--br-border); box-sizing: border-box; }
    html[data-on-theme="light"] body.raycast { background: var(--br-strip); border-bottom-color: var(--br-border); }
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
    body.raycast .tab-chip[aria-selected="true"] { background: var(--br-bar); border-color: color-mix(in oklch, var(--br-accent) 45%, var(--br-border)); box-shadow: inset 0 -2px 0 var(--br-accent); }
    html[data-on-theme="light"] body.raycast .tab-chip[aria-selected="true"] { background: var(--br-bar); border-color: color-mix(in oklch, var(--br-accent) 45%, var(--br-border)); box-shadow: inset 0 -2px 0 var(--br-accent), 0 1px 2px rgba(15,23,42,0.04); }
    body.raycast .tab-chip[aria-selected="true"]::after { display: none; }
    body.raycast #btn-new-tab { order: 6; margin: 0; width: 26px; height: 26px; }
    body.raycast .drag-spacer { order: 7; -webkit-app-region: drag; min-width: 28px; max-width: none; flex: 0.35 1 48px; height: 26px; cursor: grab; }
    body.raycast #menu-btn { order: 8; width: 26px; height: 26px; }
    body.raycast .win-controls { order: 9; padding: 0; border-left: 1px solid var(--br-border); padding-left: 5px; margin-left: 2px; gap: 1px; }
    body.raycast .win-controls .br-icon-btn { width: 26px; height: 26px; }
    /* Window Dock layout (Top or Bottom floating dock pill) */
    html[data-layout="dock"] { background: var(--br-strip); padding: 6px 14px; display: flex; align-items: center; justify-content: center; height: 100vh; box-sizing: border-box; -webkit-app-region: drag; }
    html[data-layout="dock"][data-position="bottom"] { border-top: 1px solid var(--br-border); }
    html[data-layout="dock"]:not([data-position="bottom"]) { border-bottom: 1px solid var(--br-border); }
    body.dock { flex-direction: row; align-items: center; width: min(1180px, calc(100% - 20px)); max-width: 100%; height: 40px; padding: 0 10px; gap: 6px; border-radius: 14px; background: var(--br-bar); border: 1px solid var(--br-border-strong); box-shadow: 0 4px 16px rgba(15,23,42,0.10); box-sizing: border-box; -webkit-app-region: no-drag; }
    html[data-on-theme="dark"] body.dock { box-shadow: 0 6px 22px rgba(0,0,0,0.38); }
    body.dock.dock-float { width: 100%; height: 42px; border-radius: 14px; background: color-mix(in oklch, var(--br-bar) 82%, transparent); -webkit-backdrop-filter: blur(16px) saturate(160%); backdrop-filter: blur(16px) saturate(160%); border: 1px solid rgba(15,23,42,0.12); box-shadow: 0 6px 20px rgba(15,23,42,0.14); }
    html[data-on-theme="dark"] body.dock.dock-float { background: color-mix(in oklch, var(--br-bar) 80%, transparent); border-color: rgba(255,255,255,0.14); box-shadow: 0 8px 24px rgba(0,0,0,0.42); }
    html[data-layout="dock"]:has(body.dock-float) { padding: 4px 8px; border: 0 !important; background: transparent; }
    body.dock .tab-row, body.dock .nav-row { display: contents; }
    body.dock .nav-row > button, body.dock .omnibox, body.dock .tabs-scroll, body.dock #btn-new-tab, body.dock .win-controls { -webkit-app-region: no-drag; }
    body.dock .drag-spacer { display: none; }
    body.dock #btn-back, body.dock #btn-fwd, body.dock #btn-reload { width: 28px; height: 28px; border-radius: 8px; }
    body.dock #btn-back { order: 1; }
    body.dock #btn-fwd { order: 2; }
    body.dock #btn-reload { order: 3; }
    body.dock .omnibox { order: 4; flex: 1 1 300px; min-width: 220px; max-width: 360px; height: 28px; padding: 0 10px; border-radius: 9px; cursor: pointer; }
    body.dock .omni-display { cursor: pointer; }
    body.dock .tabs-scroll { order: 5; flex: 1.4 1 auto; max-width: none; min-width: 140px; align-items: center; gap: 4px; padding-left: 8px; margin-left: 2px; border-left: 1px solid var(--br-border); }
    body.dock .tab-chip { height: 28px; min-width: 84px; max-width: 210px; flex: 0 1 175px; border-radius: 8px; border: 1px solid transparent; padding: 0 8px 0 10px; font-size: 12px; position: relative; }
    body.dock .tab-chip[aria-selected="true"] { background: var(--br-omni); border-color: color-mix(in oklch, var(--br-accent) 45%, var(--br-border)); box-shadow: inset 0 -2px 0 var(--br-accent); }
    body.dock .tab-chip[aria-selected="true"]::after { display: none; }
    body.dock #btn-new-tab { order: 6; margin: 0; width: 28px; height: 28px; border-radius: 8px; }
    body.dock #menu-btn { order: 7; width: 28px; height: 28px; border-radius: 8px; }
    body.dock .win-controls { order: 8; padding: 0 0 0 6px; margin-left: 2px; border-left: 1px solid var(--br-border); gap: 1px; }
    body.dock .win-controls .br-icon-btn { width: 28px; height: 28px; border-radius: 8px; }
    #dock-collapse { -webkit-app-region: no-drag; display: none; width: 28px; height: 28px; border-radius: 8px; }
    #dock-pill-drag { -webkit-app-region: no-drag; -webkit-user-drag: none; display: none; align-items: center; gap: 6px; flex: 1; min-width: 0; height: 100%; padding: 0 6px; font-size: 12px; font-weight: 500; color: var(--br-fg); cursor: grab; user-select: none; }
    #dock-pill-drag:active { cursor: grabbing; }
    #dock-pill-fav { width: 14px; height: 14px; border-radius: 3px; flex-shrink: 0; object-fit: contain; display: none; pointer-events: none; -webkit-user-drag: none; }
    #dock-pill-fb { width: 14px; height: 14px; display: inline-flex; align-items: center; justify-content: center; color: var(--br-muted); flex-shrink: 0; pointer-events: none; }
    #dock-pill-label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    #dock-pill-tabs { -webkit-app-region: no-drag; display: none; align-items: center; gap: 4px; height: 24px; padding: 0 8px; border-radius: 999px; border: 1px solid var(--br-border); background: var(--br-omni); color: var(--br-fg); font: inherit; font-size: 11px; font-weight: 600; cursor: pointer; flex-shrink: 0; }
    #dock-pill-tabs:hover { background: var(--br-omni-hover); border-color: var(--br-border-strong); }
    #dock-pill-next { -webkit-app-region: no-drag; display: none; width: 24px; height: 24px; border-radius: 999px; }
    body.dock.dock-float #dock-collapse { display: inline-flex; order: 0; }
    body.dock.dock-float.dock-collapsed { padding: 0 8px; gap: 4px; height: 36px; border-radius: 999px; justify-content: space-between; }
    body.dock.dock-float.dock-collapsed #dock-pill-drag { display: flex; order: 1; }
    body.dock.dock-float.dock-collapsed #dock-pill-tabs { display: inline-flex; order: 2; }
    body.dock.dock-float.dock-collapsed #dock-pill-next { display: inline-flex; order: 3; }
    body.dock.dock-float.dock-collapsed #dock-collapse { order: 4; border-radius: 999px; width: 26px; height: 26px; }
    body.dock.dock-float.dock-collapsed #btn-back,
    body.dock.dock-float.dock-collapsed #btn-fwd,
    body.dock.dock-float.dock-collapsed #btn-reload,
    body.dock.dock-float.dock-collapsed .omnibox,
    body.dock.dock-float.dock-collapsed .tabs-scroll,
    body.dock.dock-float.dock-collapsed #btn-new-tab,
    body.dock.dock-float.dock-collapsed #btn-plugins,
    body.dock.dock-float.dock-collapsed #menu-btn,
    body.dock.dock-float.dock-collapsed .win-controls { display: none !important; }
    body.hide-pill .omnibox-pill { display: none; }
    /* Vertical Sidebar Tabs (Arc / Zen style) — proper horizontal button row! */
    body.vertical { flex-direction: column; height: 100vh; padding: 8px 10px 10px; gap: 8px; background: var(--br-strip); border-right: 1px solid var(--br-border); box-sizing: border-box; }
    body.vertical .tab-row, body.vertical .nav-row { display: flex; flex-wrap: nowrap; padding: 0; border: 0; background: transparent; height: auto; flex: none; }
    body.vertical .tab-row { order: 1; align-items: center; justify-content: flex-end; height: 34px; padding-bottom: 6px; border-bottom: 1px solid var(--br-border); }
    body.vertical .tab-row .tabs-scroll { display: none; }
    body.vertical .tab-row #btn-new-tab { display: none; }
    body.vertical .tab-row .drag-spacer { flex: 1; height: 100%; }
    body.vertical .win-controls { padding: 0; }
    body.vertical .win-controls .br-icon-btn { width: 32px; height: 28px; }
    body.vertical .nav-row { order: 2; flex-wrap: wrap; gap: 6px; width: 100%; }
    body.vertical .omnibox { order: 1; flex: 1 0 100%; width: 100%; height: 34px; box-sizing: border-box; cursor: pointer; }
    body.vertical .omni-display { cursor: pointer; }
    body.vertical .omnibox .on-icon { --on-icon-size: 16px !important; }
    body.vertical .nav-row .br-icon-btn, body.vertical #v-collapse { width: 34px; height: 34px; border-radius: 8px; }
    body.vertical #btn-back .on-icon, body.vertical #btn-fwd .on-icon, body.vertical #v-new-tab .on-icon { --on-icon-size: 21px !important; }
    body.vertical #btn-reload .on-icon, body.vertical #btn-plugins .on-icon, body.vertical #menu-btn .on-icon { --on-icon-size: 16px !important; }
    body.vertical #v-collapse .on-icon { --on-icon-size: 17px !important; }
    body.vertical #btn-back { order: 2; }
    body.vertical #btn-fwd { order: 3; }
    body.vertical #btn-reload { order: 4; }
    body.vertical #v-spacer { order: 5; display: block !important; flex: 1; }
    body.vertical #btn-plugins { order: 6; }
    body.vertical #menu-btn { order: 7; }
    body.vertical #v-tabs-host { order: 3; display: flex !important; flex: 1; flex-direction: column; gap: 3px; overflow-y: auto; overflow-x: hidden; padding-top: 8px; border-top: 1px solid var(--br-border); }
    .v-new-tab-btn { width: 100%; height: 32px; border: 1px solid transparent; border-radius: 7px; background: transparent; color: var(--br-muted); display: flex; align-items: center; gap: 8px; padding: 0 8px 0 10px; font: inherit; font-size: 12px; font-weight: 500; cursor: pointer; flex-shrink: 0; box-sizing: border-box; transition: background 120ms ease, color 120ms ease; }
    .v-new-tab-btn:hover { background: var(--br-hover); color: var(--br-fg); }
    body.vertical.v-collapsed .v-new-tab-btn { width: 34px; height: 34px; padding: 0; justify-content: center; margin: 0 auto; }
    body.vertical.v-collapsed .v-new-tab-btn span { display: none; }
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
    <button id="dock-collapse" class="br-icon-btn" type="button" title="Collapse / Expand Dock" aria-label="Collapse Dock"><i class="on-icon on-icon-minimize" style="--on-icon-size:15px" aria-hidden="true"></i></button>
    <div id="dock-pill-drag" title="Drag floating pill"><i class="on-icon on-icon-grip-v" style="--on-icon-size:15px;color:var(--br-muted);flex-shrink:0" aria-hidden="true"></i><img id="dock-pill-fav" draggable="false" alt="" /><span id="dock-pill-fb">${ICONS.globe}</span><span id="dock-pill-label">Oniya</span></div>
    <button id="dock-pill-tabs" type="button" title="Switch Tab (Ctrl+K)" aria-label="Open Tabs"><i class="on-icon on-icon-layers" style="--on-icon-size:12px;color:var(--br-accent)" aria-hidden="true"></i><span id="dock-pill-count">1</span></button>
    <button id="dock-pill-next" class="br-icon-btn" type="button" title="Next Tab" aria-label="Next Tab"><i class="on-icon on-icon-chevron-right" style="--on-icon-size:14px" aria-hidden="true"></i></button>
    <button id="btn-back" class="br-icon-btn" type="button" title="Back" aria-label="Back">${ICONS.back}</button>
    <button id="btn-fwd" class="br-icon-btn" type="button" title="Forward" aria-label="Forward">${ICONS.fwd}</button>
    <button id="btn-reload" class="br-icon-btn" type="button" title="Reload" aria-label="Reload">${ICONS.reload}</button>
    <div class="omnibox" id="omnibox">
      <button id="btn-cert" class="br-icon-btn" style="width:22px;height:22px;border-radius:6px;color:var(--br-muted)" type="button" title="Connection &amp; Certificate Info" aria-label="Certificate Details">${ICONS.lock}</button>
      <span id="omni-display" class="omni-display"><span class="omni-host">lite.duckduckgo.com</span></span>
      <input id="url-input" class="omnibox-input" type="text" placeholder="Search or enter website (e.g. google.com)" value="https://lite.duckduckgo.com/lite/" autocomplete="off" />
      <span class="omnibox-pill" title="Zero history, no persisted cookies, localStorage wiped on exit">Ephemeral</span>
    </div>
    <span id="v-spacer" style="display:none"></span>
    <button id="btn-plugins" class="br-icon-btn" type="button" title="Plugins &amp; Marketplace" aria-label="Plugins"><i class="on-icon on-icon-store" style="--on-icon-size:16px" aria-hidden="true"></i></button>
    <button id="menu-btn" class="br-icon-btn" type="button" title="Menu" aria-label="Menu">${ICONS.moreV}</button>
  </form>
  <div id="v-tabs-host" style="display:none" role="tablist"></div>

  <script src="./assets/oniya.js" defer></script>
  <script src="./assets/oniya-select.js" defer></script>
  <script src="./assets/oniya-select.js" defer></script>
  <script type="module">
    const urlInput = document.getElementById("url-input");
    const omniDisplay = document.getElementById("omni-display");
    const omniboxEl = document.getElementById("omnibox");
    const tabsEl = document.getElementById("tabs-list");
    let currentPrefs = { searchEngine: "duckduckgo_lite", newTabUrl: "https://lite.duckduckgo.com/lite/", dark: false, layout: "vertical", position: "left" };
    window.__applyPrefs = (p) => {
      if (!p) return;
      currentPrefs = p;
      const isVert = p.layout === "vertical" || p.position === "left" || p.position === "right";
      const isDock = p.layout === "dock" && !isVert;
      const isSingle = p.layout === "single" && !isVert;
      document.documentElement.setAttribute("data-on-theme", p.dark === false ? "light" : "dark");
      document.documentElement.setAttribute("data-accent", p.accent || "none");
      document.documentElement.setAttribute("data-layout", p.layout || "vertical");
      document.documentElement.setAttribute("data-position", p.position || "left");
      document.body.classList.toggle("raycast", isSingle);
      document.body.classList.toggle("dock", isDock);
      document.body.classList.toggle("dock-float", isDock && !!p.dockFloat);
      document.body.classList.toggle("vertical", isVert);
      document.body.classList.toggle("hide-pill", !p.showPill);
      syncDockCollapseIcon();
    };
    fetch("/api/prefs").then((r) => r.json()).then((p) => { window.__applyPrefs(p); }).catch(() => {});
    const searchURL = (q) => {
      const e = encodeURIComponent(q);
      if (currentPrefs.searchEngine === "duckduckgo_lite") return "https://lite.duckduckgo.com/lite/?q=" + e;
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
    const certBtn = document.getElementById("btn-cert");
    if (certBtn) certBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      fetch("/api/action?cmd=open_cert", { method: "POST" }).catch(() => {});
    });
    omniboxEl.addEventListener("click", (e) => {
      if (document.body.classList.contains("vertical") || document.body.classList.contains("dock")) {
        e.preventDefault();
        fetch("/api/action?cmd=open_cmd_url", { method: "POST" }).catch(() => {});
        return;
      }
      urlInput.focus();
      urlInput.select();
    });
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
        if (t.loading) {
          fav = \`<span class="tab-spin" aria-label="Loading"></span>\`;
        } else {
          try {
            const u = new URL(t.url);
            if (u.protocol.startsWith("http")) {
              fav = \`<img class="tab-fav" draggable="false" src="\${esc(u.origin)}/favicon.ico" alt="" onerror="this.style.display='none';if(this.nextElementSibling)this.nextElementSibling.style.display='inline-flex'" /><span class="tab-fav-fb" style="display:none">${ICONS.globe}</span>\`;
            }
          } catch {}
        }
        return \`
        <button class="tab-chip" data-tab-id="\${esc(t.id)}" role="tab" aria-selected="\${t.active ? "true" : "false"}" type="button">
          \${fav}
          <span class="tab-label" title="\${esc(t.title)}">\${esc(t.title || "New Tab")}</span>
          \${tabs.length > 1 ? \`<span class="tab-x" data-close-tab="\${esc(t.id)}" role="button" aria-label="Close tab">${ICONS.tabX}</span>\` : ""}
        </button>\`;
      }).join("");
      tabsEl.innerHTML = html;
      const vHost = document.getElementById("v-tabs-host");
      if (vHost) vHost.innerHTML = html + \`<button class="v-new-tab-btn" type="button" data-new-tab="1" title="New Tab" aria-label="New Tab"><i class="on-icon on-icon-plus" style="--on-icon-size:16px;flex-shrink:0" aria-hidden="true"></i><span>New Tab</span></button>\`;
      const active = tabs.find((t) => t.active);
      window.__latestTabs = tabs;
      const pc = document.getElementById("dock-pill-count");
      if (pc) pc.textContent = String(tabs.length);
      if (active && document.activeElement !== urlInput && active.url) {
        urlInput.value = active.url;
        updateOmniDisplay(active.url);
        const pl = document.getElementById("dock-pill-label");
        if (pl) { try { pl.textContent = new URL(active.url).hostname || "Oniya"; } catch { pl.textContent = active.title || "Oniya"; } }
        const pf = document.getElementById("dock-pill-fav");
        const pfb = document.getElementById("dock-pill-fb");
        if (pf && pfb) {
          try {
            const u = new URL(active.url);
            if (u.protocol.startsWith("http")) {
              pf.onerror = () => { pf.style.display = "none"; pfb.style.display = "inline-flex"; };
              pf.onload = () => { pf.style.display = "block"; pfb.style.display = "none"; };
              pf.src = u.origin + "/favicon.ico";
            } else {
              pf.style.display = "none"; pfb.style.display = "inline-flex";
            }
          } catch {
            pf.style.display = "none"; pfb.style.display = "inline-flex";
          }
        }
      }
    }

    const onTabClick = (e) => {
      const closeBtn = e.target.closest("[data-close-tab]");
      if (closeBtn) {
        e.stopPropagation();
        fetch("/api/tabs/close", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: closeBtn.dataset.closeTab }) }).catch(() => {});
        return;
      }
      if (e.target.closest("[data-new-tab]")) {
        fetch("/api/tabs/new", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url: currentPrefs.newTabUrl || "about:blank" }) }).catch(() => {});
        return;
      }
      const tab = e.target.closest("[data-tab-id]");
      if (tab) {
        fetch("/api/tabs/switch", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: tab.dataset.tabId }) }).catch(() => {});
      }
    };
    tabsEl.addEventListener("click", onTabClick);
    document.getElementById("v-tabs-host").addEventListener("click", onTabClick);
    const onTabDblClick = (e) => {
      if (e.target.closest("[data-close-tab]")) return;
      fetch("/api/action?cmd=open_cmd_url", { method: "POST" }).catch(() => {});
    };
    tabsEl.addEventListener("dblclick", onTabDblClick);
    document.getElementById("v-tabs-host").addEventListener("dblclick", onTabDblClick);

    document.getElementById("v-collapse").addEventListener("click", () => fetch("/api/action?cmd=toggle_collapse", { method: "POST" }).catch(() => {}));
    const syncDockCollapseIcon = () => {
      const btn = document.getElementById("dock-collapse");
      if (!btn) return;
      const ic = btn.querySelector(".on-icon");
      if (ic) ic.className = "on-icon " + (document.body.classList.contains("dock-collapsed") ? "on-icon-maximize" : "on-icon-minimize");
      fetch("/api/tabs").then((r) => r.json()).then(renderTabs).catch(() => {});
    };
    const dockColBtn = document.getElementById("dock-collapse");
    if (dockColBtn) dockColBtn.addEventListener("click", () => fetch("/api/action?cmd=toggle_dock_collapse", { method: "POST" }).catch(() => {}));
    const pillDrag = document.getElementById("dock-pill-drag");
    if (pillDrag) {
      let dDrag = null, dPend = { x: 0, y: 0 }, dBusy = false;
      const dFlush = () => {
        if (dBusy || (!dPend.x && !dPend.y)) return;
        const { x, y } = dPend; dPend = { x: 0, y: 0 }; dBusy = true;
        fetch("/api/dock/move?dx=" + x + "&dy=" + y, { method: "POST" }).catch(() => {}).finally(() => { dBusy = false; dFlush(); });
      };
      pillDrag.addEventListener("pointerdown", (e) => { e.stopPropagation(); dDrag = { x: e.screenX, y: e.screenY }; pillDrag.setPointerCapture(e.pointerId); });
      pillDrag.addEventListener("pointermove", (e) => { if (!dDrag) return; e.stopPropagation(); dPend.x += e.screenX - dDrag.x; dPend.y += e.screenY - dDrag.y; dDrag = { x: e.screenX, y: e.screenY }; dFlush(); });
      pillDrag.addEventListener("pointerup", (e) => { e.stopPropagation(); dDrag = null; });
      pillDrag.addEventListener("dblclick", (e) => { e.stopPropagation(); fetch("/api/action?cmd=open_cmd_url", { method: "POST" }).catch(() => {}); });
    }
    const pillTabsBtn = document.getElementById("dock-pill-tabs");
    if (pillTabsBtn) pillTabsBtn.addEventListener("click", () => fetch("/api/action?cmd=open_cmd_tabs", { method: "POST" }).catch(() => {}));
    const pillNextBtn = document.getElementById("dock-pill-next");
    if (pillNextBtn) pillNextBtn.addEventListener("click", async () => {
      const list = await fetch("/api/tabs").then((r) => r.json()).catch(() => window.__latestTabs || []);
      if (Array.isArray(list) && list.length) renderTabs(list);
      if (!Array.isArray(list) || list.length < 2) return;
      const idx = list.findIndex((t) => t.active);
      const next = list[(idx + 1) % list.length];
      if (next) fetch("/api/tabs/switch", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: next.id }) }).catch(() => {});
    });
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
    document.getElementById("btn-plugins").addEventListener("click", () => fetch("/api/action?cmd=open_plugins", { method: "POST" }).catch(() => {}));
    document.getElementById("menu-btn").addEventListener("click", (e) => {
      const r = e.currentTarget.getBoundingClientRect();
      fetch(\`/api/menu/toggle?x=\${r.left}&y=\${r.top}&w=\${r.width}&h=\${r.height}\`, { method: "POST" }).catch(() => {});
    });
    document.getElementById("win-min").addEventListener("click", () => fetch("/api/action?cmd=win_min", { method: "POST" }).catch(() => {}));
    document.getElementById("win-max").addEventListener("click", () => fetch("/api/action?cmd=win_max", { method: "POST" }).catch(() => {}));
    document.getElementById("win-close").addEventListener("click", () => fetch("/api/action?cmd=win_close", { method: "POST" }).catch(() => {}));

    // Smooth window drag across 2-Row, Single Bar, and Vertical layouts (works on WSLg/X11/macOS/Windows)
    let wDrag = null, wPend = { x: 0, y: 0 }, wBusy = false;
    const flushWinMove = () => {
      if (wBusy || (!wPend.x && !wPend.y)) return;
      const { x, y } = wPend; wPend = { x: 0, y: 0 }; wBusy = true;
      fetch("/api/window/move?dx=" + x + "&dy=" + y, { method: "POST" }).catch(() => {}).finally(() => { wBusy = false; flushWinMove(); });
    };
    const isInteractive = (el) => el && el.closest("button, input, a, .tab-chip, .omnibox, .win-controls, #dock-pill-drag");
    document.body.addEventListener("pointerdown", (e) => {
      if (e.button !== 0 || isInteractive(e.target) || document.body.classList.contains("dock-collapsed")) return;
      wDrag = { x: e.screenX, y: e.screenY };
      document.body.setPointerCapture(e.pointerId);
    });
    document.body.addEventListener("pointermove", (e) => {
      if (!wDrag) return;
      wPend.x += e.screenX - wDrag.x;
      wPend.y += e.screenY - wDrag.y;
      wDrag = { x: e.screenX, y: e.screenY };
      flushWinMove();
    });
    document.body.addEventListener("pointerup", () => { wDrag = null; });
    document.body.addEventListener("dblclick", (e) => {
      if (isInteractive(e.target)) return;
      fetch("/api/action?cmd=win_max", { method: "POST" }).catch(() => {});
    });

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
    #m-meta { flex-wrap: nowrap; white-space: nowrap; padding: 6px 10px; font-size: 11px; color: var(--br-muted); align-items: center; gap: 7px; }
    #m-meta p { margin: 0; font-size: 11px; line-height: 1.2; white-space: nowrap; }
  </style>
</head>
<body>
${menuMd.html}
  <script src="./assets/oniya.js" defer></script>
  <script src="./assets/oniya-select.js" defer></script>
  <script type="module">
    const countEl = document.getElementById("req-count");
    const refreshCount = () => { window.__syncThemeFromPrefs && window.__syncThemeFromPrefs(); fetch("/api/requests").then((r) => r.json()).then((arr) => { countEl.textContent = String(arr.length); }).catch(() => {}); };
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
    body { height: 100vh; display: flex; flex-direction: row; background: var(--br-bar); border: 1px solid var(--br-border-strong); overflow: hidden; box-sizing: border-box; }
    .i-side { flex: 0 0 192px; background: var(--br-strip); border-right: 1px solid var(--br-border); display: flex; flex-direction: column; padding: 14px 10px; gap: 6px; box-sizing: border-box; }
    .i-brand { display: flex; align-items: center; gap: 9px; padding: 4px 8px 10px; cursor: move; user-select: none; }
    .i-brand-badge { width: 28px; height: 28px; border-radius: 7px; overflow: hidden; display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
    .i-brand-badge img { width: 28px; height: 28px; object-fit: contain; display: block; }
    .i-brand strong { font-size: 13.5px; font-weight: 600; color: var(--br-fg); line-height: 1.1; }
    .i-brand span { font-size: 11px; color: var(--br-muted); display: block; }
    #type-chips { display: flex; flex-direction: column; gap: 2px; }
    .i-nav-btn { width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 7px 10px; border: 0; border-radius: 8px; background: transparent; color: var(--br-muted); font: inherit; font-size: 12.5px; font-weight: 500; cursor: pointer; text-align: left; outline: none; transition: background 120ms ease, color 120ms ease; }
    .i-nav-btn:hover { background: var(--br-hover); color: var(--br-fg); }
    .i-nav-btn[data-active="true"] { background: var(--br-accent); color: var(--br-accent-fg); font-weight: 600; }
    .i-nav-btn[data-active="true"] .on-badge { background: rgba(255,255,255,0.22); color: #fff; border-color: transparent; }
    .i-nav-left { display: inline-flex; align-items: center; gap: 8px; }
    .i-actions { display: flex; flex-direction: column; gap: 2px; margin-top: 8px; padding-top: 10px; border-top: 1px solid var(--br-border); flex: 1; }
    .i-act-label { padding: 0 10px 4px; font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.06em; color: var(--br-muted); }
    .i-side-foot { padding: 8px 10px 2px; font-size: 10.5px; color: var(--br-muted); display: flex; align-items: center; gap: 6px; border-top: 1px solid var(--br-border); }
    .i-main { flex: 1; min-width: 0; display: flex; flex-direction: column; background: var(--br-bar); }
    #m-head { flex: 0 0 70px; padding: 12px 18px 12px 22px; background: transparent; border-bottom: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; gap: 12px; cursor: move; user-select: none; box-sizing: border-box; }
    .i-head-title { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
    .i-head-top { display: flex; align-items: center; gap: 8px; }
    .i-head-top strong { font-size: 16px; font-weight: 600; letter-spacing: -0.01em; line-height: 1.2; white-space: nowrap; }
    .i-head-sub { font-size: 12px; color: var(--br-muted); line-height: 1.3; }
    .i-head-right { display: flex; align-items: center; gap: 8px; }
    #req-search { width: 220px; height: 32px; min-height: 32px; font-size: 12px; border-radius: 8px; background: var(--br-strip); border: 1px solid var(--br-border); }
    #m-body { flex: 1; overflow: auto; scrollbar-width: thin; padding: 12px 16px; background: var(--br-bar); }
    #m-body .on-table-wrap { border: 1px solid var(--br-border); border-radius: 10px; background: var(--br-strip); overflow: hidden; }
    #m-body .on-table { font-size: 12px; width: 100%; table-layout: fixed; }
    #m-body .on-table td { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    #m-body .on-table thead th { position: sticky; top: 0; z-index: 2; background: var(--br-strip); color: var(--br-muted); font-size: 10.5px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; padding: 9px 14px; border-bottom: 1px solid var(--br-border); }
    #m-body .on-table tbody td { padding: 8px 14px; border-bottom: 1px solid var(--br-border); vertical-align: middle; background: var(--br-bar); }
    #m-body .on-table tbody tr:last-child td { border-bottom: 0; }
    #m-body .on-table tbody tr:hover td { background: var(--br-hover); }
    .mono { font-family: var(--on-font-mono, ui-monospace, SFMono-Regular, Menlo, monospace); font-size: 11.5px; }
    .url-cell { max-width: 340px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .url-dom { font-weight: 600; color: var(--br-fg); }
    .url-path { color: var(--br-muted); }
    #m-foot { flex: 0 0 52px; padding: 0 16px; background: var(--br-strip); border-top: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; gap: 10px; }
    #blocklist-chips { display: flex; flex-direction: row; align-items: center; gap: 6px; flex: 1; overflow-x: auto; scrollbar-width: none; }
    #block-form { display: flex; flex-direction: row; align-items: center; gap: 6px; flex-shrink: 0; }
    #block-input { width: 230px; height: 32px; min-height: 32px; font-size: 12px; border-radius: 8px; background: var(--br-bar); border: 1px solid var(--br-border); }
    #block-submit { height: 32px; border-radius: 8px; padding: 0 12px; }
    #md-src-hidden { display: none; }
  </style>
</head>
<body>
  <aside class="i-side">
    <div class="i-brand" id="i-drag-brand">
      <span class="i-brand-badge"><img src="./assets/oniya-logo.png" alt="Oniya" /></span>
      <div><strong>Oniya</strong><span>Inspector</span></div>
    </div>
    <nav id="type-chips" role="tablist" aria-label="Filter type">
      <button class="i-nav-btn" data-type="" data-active="true" type="button"><span class="i-nav-left">${icon("globe", 15)} All Requests</span><span id="req-count" class="on-badge" data-variant="accent">0</span></button>
      <button class="i-nav-btn" data-type="main_frame" type="button"><span class="i-nav-left">${icon("file-text", 15)} Documents</span></button>
      <button class="i-nav-btn" data-type="xhr" type="button"><span class="i-nav-left">${icon("activity", 15)} XHR / Fetch</span></button>
      <button class="i-nav-btn" data-type="script" type="button"><span class="i-nav-left">${icon("code", 15)} Scripts</span></button>
      <button class="i-nav-btn" data-type="stylesheet" type="button"><span class="i-nav-left">${icon("columns", 15)} Stylesheets</span></button>
      <button class="i-nav-btn" data-type="image" type="button"><span class="i-nav-left">${icon("eye", 15)} Images</span></button>
      <button class="i-nav-btn" data-type="blocked" type="button"><span class="i-nav-left">${icon("shield-check", 15)} Blocked</span></button>
    </nav>
    <div class="i-actions">
      <div class="i-act-label">Actions</div>
      <button id="scope-btn" class="i-nav-btn" type="button"><span class="i-nav-left">${icon("columns", 15)} All Tabs</span></button>
      <button id="export-btn" class="i-nav-btn" type="button"><span class="i-nav-left">${icon("download", 15)} Export JSON</span></button>
      <button id="clear-btn" class="i-nav-btn" type="button"><span class="i-nav-left">${icon("x", 15)} Clear Log</span></button>
    </div>
    <div class="i-side-foot"><i class="on-icon on-icon-lock" style="--on-icon-size:11px" aria-hidden="true"></i><span>Live Rust filter</span></div>
  </aside>
  <main class="i-main">
    <div id="m-head">
      <div class="i-head-title">
        <div class="i-head-top"><strong>Outgoing Requests</strong><span id="site-badge" class="on-badge">Current Tab</span></div>
        <span class="i-head-sub">Real-time network requests intercepted before leaving CEF.</span>
      </div>
      <div class="i-head-right">
        <input id="req-search" class="on-input" type="text" placeholder="Filter URL or domain..." />
        <button id="close-btn" class="br-icon-btn close" style="width:34px;height:34px;border-radius:8px" type="button" title="Close (Esc)" aria-label="Close">${icon("x", 20)}</button>
      </div>
    </div>
    <div id="m-body"></div>
    <div id="m-foot">
      <div id="blocklist-chips"><span style="font-size:11.5px;color:var(--br-muted)">No blocked domains</span></div>
      <div id="block-form">
        <input id="block-input" class="on-input" placeholder="Block domain (e.g. doubleclick.net)" />
        <button id="block-submit" class="on-btn" data-variant="danger" data-size="sm" type="button">Block</button>
      </div>
    </div>
  </main>
  <div id="md-src-hidden" aria-hidden="true">${inspectorMd.html.replace(/id="/g, 'data-md-id="')}</div>
  <script src="./assets/oniya.js" defer></script>
  <script src="./assets/oniya-select.js" defer></script>
  <script type="module">
    import { createClient } from "./client.js";
    const api = createClient();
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
    body { height: 100vh; display: flex; flex-direction: row; background: var(--br-bar); border: 1px solid var(--br-border-strong); overflow: hidden; box-sizing: border-box; }
    .s-side { flex: 0 0 192px; background: var(--br-strip); border-right: 1px solid var(--br-border); display: flex; flex-direction: column; padding: 14px 10px; gap: 6px; box-sizing: border-box; }
    .s-brand { display: flex; align-items: center; gap: 9px; padding: 4px 8px 10px; cursor: move; user-select: none; }
    .s-brand-badge { width: 28px; height: 28px; border-radius: 7px; overflow: hidden; display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
    .s-brand-badge img { width: 28px; height: 28px; object-fit: contain; display: block; }
    .s-brand strong { font-size: 13.5px; font-weight: 600; color: var(--br-fg); line-height: 1.1; }
    .s-brand span { font-size: 11px; color: var(--br-muted); display: block; }
    .s-nav { display: flex; flex-direction: column; gap: 3px; }
    .s-nav-btn { width: 100%; display: flex; align-items: center; gap: 9px; padding: 8px 10px; border: 0; border-radius: 8px; background: transparent; color: var(--br-muted); font: inherit; font-size: 12.5px; font-weight: 500; cursor: pointer; text-align: left; outline: none; transition: background 120ms ease, color 120ms ease; }
    .s-nav-btn:hover { background: var(--br-hover); color: var(--br-fg); }
    .s-nav-btn[aria-selected="true"] { background: var(--br-accent); color: var(--br-accent-fg); font-weight: 600; }
    .s-actions { display: flex; flex-direction: column; gap: 2px; margin-top: 8px; padding-top: 10px; border-top: 1px solid var(--br-border); flex: 1; }
    .s-act-label { padding: 0 10px 4px; font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.06em; color: var(--br-muted); }
    .s-act-btn { width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 7px 10px; border: 0; border-radius: 7px; background: transparent; color: var(--br-fg); font: inherit; font-size: 12px; cursor: pointer; text-align: left; }
    .s-act-btn:hover { background: var(--br-hover); }
    .s-act-left { display: inline-flex; align-items: center; gap: 8px; min-width: 0; }
    .s-side-foot { padding: 8px 10px 2px; font-size: 10.5px; color: var(--br-muted); display: flex; align-items: center; gap: 6px; border-top: 1px solid var(--br-border); }
    .s-main { flex: 1; min-width: 0; display: flex; flex-direction: column; background: var(--br-bar); }
    #s-head { flex: 0 0 70px; padding: 12px 18px 12px 22px; background: transparent; border-bottom: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; gap: 12px; cursor: move; user-select: none; box-sizing: border-box; }
    .s-head-title { display: flex; flex-direction: column; gap: 4px; }
    .s-head-title strong { font-size: 16px; font-weight: 600; letter-spacing: -0.01em; line-height: 1.2; }
    .s-head-title span { font-size: 12px; color: var(--br-muted); line-height: 1.3; }
    #s-body { flex: 1; min-height: 0; overflow-y: auto; overflow-x: hidden; scrollbar-width: thin; padding: 14px 18px 18px; }
    .bento { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
    .b-card { padding: 14px 16px; border-radius: 12px; background: var(--br-strip); border: 1px solid var(--br-border); display: flex; flex-direction: column; gap: 10px; box-sizing: border-box; }
    .b-card.span-2 { grid-column: 1 / -1; }
    .b-head strong { font-size: 13px; font-weight: 600; display: block; color: var(--br-fg); }
    .b-head span { font-size: 11.5px; color: var(--br-muted); display: block; margin-top: 1px; }
    .theme-cards { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
    .theme-tile { border: 1.5px solid var(--br-border); border-radius: 9px; padding: 8px; background: var(--br-bar); cursor: pointer; display: flex; flex-direction: column; gap: 6px; align-items: center; font: inherit; font-size: 11.5px; font-weight: 500; color: var(--br-muted); outline: none; transition: border-color 120ms ease, color 120ms ease; }
    .theme-tile[data-active="true"] { border-color: var(--br-accent); color: var(--br-fg); font-weight: 600; box-shadow: 0 0 0 2px color-mix(in oklch, var(--br-accent) 20%, transparent); }
    .theme-mini { width: 100%; height: 34px; border-radius: 5px; border: 1px solid rgba(128,128,128,0.2); display: flex; flex-direction: column; overflow: hidden; }
    .theme-mini.light { background: #ffffff; }
    .theme-mini.light i { display: block; height: 9px; background: #eef0f3; border-bottom: 1px solid #e2e8f0; }
    .theme-mini.dark { background: #181b22; }
    .theme-mini.dark i { display: block; height: 9px; background: #111318; border-bottom: 1px solid rgba(255,255,255,0.08); }
    #seg-layout, #seg-position, #seg-scrollbar, #seg-scale { display: inline-flex; background: var(--br-bar); border: 1px solid var(--br-border); border-radius: 999px; padding: 3px; gap: 2px; flex-wrap: nowrap; white-space: nowrap; align-self: flex-start; max-width: 100%; box-sizing: border-box; }
    #seg-scale { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); width: 100%; }
    #seg-layout .on-btn, #seg-position .on-btn, #seg-scrollbar .on-btn { height: 26px; padding: 0 11px; border-radius: 999px; font-size: 12px; color: var(--br-muted); outline: none; border: 0; }
    #seg-scale .on-btn { height: 26px; padding: 0 4px; min-width: 0; width: 100%; justify-content: center; border-radius: 999px; font-size: 11px; color: var(--br-muted); outline: none; border: 0; }
    .on-btn[data-active="true"] { background: var(--br-accent) !important; color: var(--br-accent-fg) !important; font-weight: 600; box-shadow: none !important; }
    #seg-accent { display: inline-flex; flex-direction: row; gap: 8px; align-items: center; }
    .swatch { width: 24px; height: 24px; border-radius: 999px; border: 2px solid transparent; cursor: pointer; padding: 0; transition: transform 120ms ease; }
    .swatch:hover { transform: scale(1.1); }
    .swatch[data-active="true"] { border-color: var(--br-fg); box-shadow: 0 0 0 2px var(--br-strip); }
    .pref-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 4px 0; }
    .pref-row strong { font-size: 12.5px; font-weight: 500; display: block; }
    .pref-row span { font-size: 11px; color: var(--br-muted); display: block; }
    .on-field { margin: 0; }
    #sel-search { width: 100%; height: 34px; font-size: 12.5px; border-radius: 8px; background-color: var(--br-bar); border: 1px solid var(--br-border); color: var(--br-fg); padding: 0 28px 0 10px; }
    #inp-newtab { width: 100%; height: 34px; font-size: 12.5px; border-radius: 8px; background: var(--br-bar); border: 1px solid var(--br-border); color: var(--br-fg); }
    .mp-top-bar { display: flex; align-items: center; gap: 8px; margin-bottom: 9px; }
    .mp-search-wrap { position: relative; flex: 1; min-width: 0; display: flex; align-items: center; }
    .mp-search-wrap > i { position: absolute; left: 10px; color: var(--br-muted); pointer-events: none; }
    #mp-search { width: 100%; height: 32px; padding: 0 28px 0 30px; font-size: 12px; border-radius: 8px; background: var(--br-bar); border: 1px solid var(--br-border); color: var(--br-fg); box-sizing: border-box; }
    #mp-search:focus { border-color: var(--br-accent); outline: none; }
    #mp-clear-q { position: absolute; right: 6px; width: 20px; height: 20px; border: 0; border-radius: 5px; background: transparent; color: var(--br-muted); cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
    #mp-clear-q[hidden] { display: none; }
    #mp-clear-q:hover { background: var(--br-hover); color: var(--br-fg); }
    .s-select-wrap { position: relative; width: 100%; }
    .s-select-wrap .on-input { min-height: 32px !important; height: 32px !important; padding: 0 26px 0 10px !important; font-size: 12px !important; border-radius: 8px !important; background: var(--br-bar) !important; border: 1px solid var(--br-border) !important; color: var(--br-fg) !important; cursor: pointer !important; box-sizing: border-box !important; }
    .s-select-wrap .on-input input { font-size: 12px !important; cursor: pointer !important; min-width: 0 !important; }
    .s-select-wrap .on-card { background: var(--br-bar) !important; border: 1px solid var(--br-border-strong) !important; border-radius: 9px !important; box-shadow: 0 10px 26px rgba(0,0,0,0.35) !important; z-index: 90 !important; }
    .s-select-chev { position: absolute; right: 9px; top: 50%; transform: translateY(-50%); pointer-events: none; color: var(--br-muted); z-index: 2; }
    .mp-sort-wrap { position: relative; width: 136px; flex-shrink: 0; }
    .mp-sort-wrap .on-input { min-height: 32px !important; height: 32px !important; padding: 0 24px 0 9px !important; font-size: 11.5px !important; border-radius: 8px !important; background: var(--br-bar) !important; border: 1px solid var(--br-border) !important; color: var(--br-fg) !important; cursor: pointer !important; box-sizing: border-box !important; }
    .mp-sort-wrap .on-input input { font-size: 11.5px !important; cursor: pointer !important; min-width: 0 !important; }
    .mp-sort-wrap .on-card { background: var(--br-bar) !important; border: 1px solid var(--br-border-strong) !important; border-radius: 9px !important; box-shadow: 0 10px 26px rgba(0,0,0,0.35) !important; z-index: 90 !important; }
    .mp-view { display: inline-flex; padding: 2px; border-radius: 8px; background: var(--br-bar); border: 1px solid var(--br-border); gap: 2px; flex-shrink: 0; }
    .mp-view button { width: 26px; height: 26px; border: 0; border-radius: 6px; background: transparent; color: var(--br-muted); cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
    .mp-view button[data-active="true"] { background: var(--br-accent); color: var(--br-accent-fg); }
    .mp-bar { display: flex; flex-wrap: wrap; gap: 5px; margin-bottom: 10px; align-items: center; }
    .mp-pill { border: 1px solid var(--br-border); background: var(--br-bar); color: var(--br-muted); border-radius: 999px; padding: 3px 10px; font: inherit; font-size: 11px; font-weight: 500; cursor: pointer; display: inline-flex; align-items: center; gap: 4px; }
    .mp-pill[data-active="true"] { background: var(--br-accent); color: var(--br-accent-fg); border-color: transparent; font-weight: 600; }
    .mp-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
    .mp-grid.list { grid-template-columns: 1fr; gap: 6px; }
    .mp-card { background: var(--br-strip); border: 1px solid var(--br-border); border-radius: 10px; padding: 10px 12px; display: flex; flex-direction: column; gap: 6px; transition: border-color 120ms ease; }
    .mp-card:hover { border-color: var(--br-border-strong); }
    .mp-grid.list .mp-card { flex-direction: row; align-items: center; justify-content: space-between; gap: 10px; padding: 8px 11px; }
    .mp-grid.list .mp-main { flex: 1; min-width: 0; display: flex; align-items: center; gap: 10px; }
    .mp-grid.list .mp-desc { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 220px; }
    .mp-grid.list .mp-act { margin-top: 0; padding-top: 0; flex-shrink: 0; }
    .mp-top { display: flex; align-items: flex-start; justify-content: space-between; gap: 8px; }
    .mp-id { display: flex; align-items: center; gap: 8px; min-width: 0; }
    .mp-ico { width: 28px; height: 28px; border-radius: 7px; background: color-mix(in oklch, var(--br-accent) 14%, var(--br-bar)); color: var(--br-accent); display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
    .mp-id > div { min-width: 0; }
    .mp-id > div > strong { font-size: 12.5px; font-weight: 600; display: block; line-height: 1.2; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .mp-id > div > span { font-size: 10.5px; color: var(--br-muted); display: block; }
    .mp-desc { font-size: 11px; color: var(--br-muted); line-height: 1.35; margin: 0; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
    .mp-cfg { display: flex; gap: 6px; align-items: center; }
    .mp-cfg .on-input { height: 26px; font-size: 11px; padding: 0 8px; flex: 1; min-width: 0; }
    .mp-act { display: flex; align-items: center; justify-content: space-between; gap: 6px; margin-top: auto; padding-top: 2px; }
    .mp-act .on-btn { height: 26px; min-height: 26px; padding: 0 10px; font-size: 11.5px; border-radius: 7px; line-height: 1; }
    .mp-inst[data-variant="ghost"] { padding-left: 4px; padding-right: 6px; }
    #md-src-hidden { display: none; }
  </style>
</head>
<body>
  <aside class="s-side">
    <div class="s-brand" id="s-drag-brand">
      <span class="s-brand-badge"><img src="./assets/oniya-logo.png" alt="Oniya" /></span>
      <div><strong>Oniya</strong><span>Browser Settings</span></div>
    </div>
    <nav class="s-nav" id="s-nav" role="tablist">
      <button class="s-nav-btn" type="button" role="tab" aria-selected="true" data-tab="appearance"><i class="on-icon on-icon-sun" style="--on-icon-size:16px" aria-hidden="true"></i> Appearance</button>
      <button class="s-nav-btn" type="button" role="tab" aria-selected="false" data-tab="layout"><i class="on-icon on-icon-columns" style="--on-icon-size:16px" aria-hidden="true"></i> Layout</button>
      <button class="s-nav-btn" type="button" role="tab" aria-selected="false" data-tab="privacy"><i class="on-icon on-icon-shield-check" style="--on-icon-size:16px" aria-hidden="true"></i> Privacy &amp; Search</button>
      <button class="s-nav-btn" type="button" role="tab" aria-selected="false" data-tab="plugins"><i class="on-icon on-icon-store" style="--on-icon-size:16px" aria-hidden="true"></i> Marketplace</button>
    </nav>
    <div class="s-actions">
      <div class="s-act-label">Tools</div>
      <button id="act-cmd" class="s-act-btn" type="button"><span class="s-act-left"><i class="on-icon on-icon-search" style="--on-icon-size:15px;color:var(--br-accent)" aria-hidden="true"></i> Command</span><kbd class="on-kbd">Ctrl+K</kbd></button>
      <button id="act-req" class="s-act-btn" type="button"><span class="s-act-left"><i class="on-icon on-icon-shield-check" style="--on-icon-size:15px;color:var(--br-accent)" aria-hidden="true"></i> Requests</span><span id="req-count" class="on-badge" data-variant="accent">0</span></button>
      <button id="act-newtab" class="s-act-btn" type="button"><span class="s-act-left"><i class="on-icon on-icon-plus" style="--on-icon-size:15px" aria-hidden="true"></i> New Tab</span></button>
    </div>
    <div class="s-side-foot"><i class="on-icon on-icon-lock" style="--on-icon-size:11px" aria-hidden="true"></i><span>Ephemeral session</span></div>
  </aside>
  <main class="s-main">
    <div id="s-head">
      <div class="s-head-title"><strong id="s-page-title">Appearance</strong><span id="s-page-sub">Make Oniya Browser feel like yours.</span></div>
      <button id="s-close" class="br-icon-btn close" style="width:34px;height:34px;border-radius:8px" type="button" title="Close (Esc)" aria-label="Close">${icon("x", 20)}</button>
    </div>
    <div id="s-body">
      <div class="bento" data-panel="appearance">
        <div class="b-card">
          <div class="b-head"><strong>Theme</strong><span>Pick your vibe or Oniya preset.</span></div>
          <div class="theme-cards" id="seg-theme">
            <button class="theme-tile" type="button" data-val="light"><span class="theme-mini light"><i></i></span><span>Light</span></button>
            <button class="theme-tile" type="button" data-val="dark"><span class="theme-mini dark"><i></i></span><span>Dark</span></button>
          </div>
          <div class="pref-row" style="gap:10px;margin-top:4px"><div style="min-width:0;flex:1"><strong>Oniya Theme</strong></div><div class="s-select-wrap" style="width:128px;flex-shrink:0"><select id="sel-preset" data-on-select><option value="none">Default</option><option value="classic">Classic</option><option value="ocean">Ocean</option><option value="nordic">Nordic</option><option value="obsidian">Obsidian</option><option value="matcha">Matcha</option><option value="glass">Glass</option><option value="minimal">Minimal</option><option value="espresso">Espresso</option><option value="cyberpunk">Cyberpunk</option><option value="terminal">Terminal</option><option value="blueprint">Blueprint</option><option value="platinum">Platinum</option><option value="newspaper">Newspaper</option><option value="brutal">Brutal</option><option value="arcade">Arcade</option><option value="comic">Comic</option><option value="pastel">Pastel</option><option value="swiss">Swiss</option></select><span class="s-select-chev" aria-hidden="true"><svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg></span></div></div>
        </div>
        <div class="b-card">
          <div class="b-head"><strong>Accent Color</strong><span>Tints chrome and highlights.</span></div>
          <div id="seg-accent"></div>
        </div>
        <div class="b-card">
          <div class="b-head"><strong>Scale</strong><span>Zoom UI and webpages together.</span></div>
          <div id="seg-scale" class="on-row">
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="1">100%</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="1.25">125%</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="1.5">150%</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="1.75">175%</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="2">200%</button>
          </div>
        </div>
        <div class="b-card">
          <div class="b-head"><strong>Preferences</strong><span>Fine-tune browser behavior.</span></div>
          <div class="pref-row" style="gap:10px"><div style="min-width:0;flex:1"><strong>Match Webpage Theme</strong><span>Apply Dark/Light mode to sites</span></div><input id="chk-web-theme" class="on-switch" type="checkbox" /></div>
          <div class="pref-row" style="gap:10px"><div style="min-width:0;flex:1"><strong>Force Font</strong></div><div class="s-select-wrap" style="width:132px;flex-shrink:0"><select id="sel-force-font" data-on-select><option value="none">Site Default</option><option value="dm-sans">DM Sans</option><option value="inter">Inter</option><option value="jakarta">Plus Jakarta</option><option value="space-grotesk">Space Grotesk</option><option value="jetbrains-mono">JetBrains Mono</option><option value="playfair">Playfair Display</option><option value="system">System UI</option><option value="serif">Serif</option><option value="mono">Monospace</option><option value="custom">Google Font...</option></select><span class="s-select-chev" aria-hidden="true"><svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg></span></div></div>
          <div id="row-custom-font" hidden style="padding:2px 0 4px"><input id="inp-custom-font" class="on-input" type="text" style="height:30px;font-size:12px" placeholder="Google Font name (e.g. Poppins, Lora)" /></div>
          <div class="pref-row" style="gap:10px"><div style="min-width:0;flex:1"><strong>Show Ephemeral Pill</strong><span>Badge inside address bar</span></div><input id="chk-pill" class="on-switch" type="checkbox" /></div>
        </div>
      </div>

      <div class="bento" data-panel="layout" hidden>
        <div class="b-card span-2">
          <div class="b-head"><strong>Toolbar Layout</strong><span>Choose how tabs and navigation are arranged.</span></div>
          <div id="seg-layout" class="on-row">
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="standard">2-Row</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="single">Single Bar</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="vertical">Vertical Tabs</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="dock">Dock</button>
          </div>
        </div>
        <div class="b-card span-2" id="card-position">
          <div class="b-head"><strong>Bar Position</strong><span>Dock the toolbar to your preferred edge.</span></div>
          <div id="seg-position" class="on-row">
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="top">Top</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="bottom">Bottom</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="left">Left</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="right">Right</button>
          </div>
        </div>
        <div class="b-card span-2" id="card-dock-float" hidden>
          <div class="pref-row"><div><strong>Floating Dock</strong><span>Float the dock at the top over the webpage</span></div><input id="chk-dock-float" class="on-switch" type="checkbox" /></div>
        </div>
        <div class="b-card span-2">
          <div class="b-head"><strong>Scrollbar Position</strong><span>Choose which edge shows the page scrollbar.</span></div>
          <div id="seg-scrollbar" class="on-row">
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="right">Right</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="left">Left</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="none">None</button>
          </div>
        </div>
        <div class="b-card span-2">
          <div class="b-head"><strong>Webpage Corners</strong><span>Round the inner edges next to the toolbar.</span></div>
          <div id="seg-corners" class="on-row">
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="0">None</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="10">Subtle</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="18">Rounded</button>
            <button class="on-btn" data-variant="ghost" data-size="sm" type="button" data-val="26">Pill</button>
          </div>
        </div>
      </div>

      <div class="bento" data-panel="privacy" hidden>
        <div class="b-card">
          <div class="b-head"><strong>Search Engine</strong><span>Default address bar &amp; Ctrl+K search.</span></div>
          <div class="s-select-wrap">
            <select id="sel-search" data-on-select>
              <option value="duckduckgo_lite">DuckDuckGo Lite</option>
              <option value="duckduckgo">DuckDuckGo</option>
              <option value="brave">Brave Search</option>
              <option value="google">Google</option>
            </select>
            <span class="s-select-chev" aria-hidden="true"><svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg></span>
          </div>
        </div>
        <div class="b-card">
          <div class="b-head"><strong>New Tab URL</strong><span>Opened when clicking + or Ctrl+T.</span></div>
          <input id="inp-newtab" class="on-input" placeholder="https://lite.duckduckgo.com/lite/" />
        </div>
        <div class="b-card span-2">
          <div class="pref-row"><div><strong>Hardware WebGPU</strong><span>Zero history · Applies on restart</span></div><input id="chk-webgpu" class="on-switch" type="checkbox" /></div>
        </div>
      </div>

      <div data-panel="plugins" hidden>
        <div class="mp-top-bar">
          <div class="mp-search-wrap">
            <i class="on-icon on-icon-search" style="--on-icon-size:13px" aria-hidden="true"></i>
            <input id="mp-search" class="on-input" type="text" placeholder="Search plugins by name, category, or feature..." autocomplete="off" />
            <button id="mp-clear-q" type="button" hidden title="Clear search" aria-label="Clear search"><i class="on-icon on-icon-x" style="--on-icon-size:12px" aria-hidden="true"></i></button>
          </div>
          <div class="mp-sort-wrap">
            <select id="mp-sort" data-on-select aria-label="Sort plugins">
              <option value="featured">Featured</option>
              <option value="installed">Installed First</option>
              <option value="name">Name (A–Z)</option>
            </select>
            <span class="s-select-chev" aria-hidden="true"><svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg></span>
          </div>
          <div class="mp-view" id="mp-view" role="group" aria-label="View mode">
            <button type="button" data-view="grid" data-active="true" title="Grid view" aria-label="Grid view"><i class="on-icon on-icon-grid" style="--on-icon-size:13px" aria-hidden="true"></i></button>
            <button type="button" data-view="list" title="Compact list view" aria-label="List view"><i class="on-icon on-icon-list" style="--on-icon-size:13px" aria-hidden="true"></i></button>
          </div>
        </div>
        <div class="mp-bar" id="mp-cats"></div>
        <div id="mp-grid" class="mp-grid"></div>
        <div id="mp-toast" style="margin-top:10px;font-size:11.5px;color:var(--br-muted)"></div>
      </div>
    </div>
  </main>
  <div id="md-src-hidden" aria-hidden="true">${settingsMd.html.replace(/id="/g, 'data-md-id="')}</div>
  <script src="./assets/oniya.js" defer></script>
  <script src="./assets/oniya-select.js" defer></script>
  <script type="module">
    const META = {
      appearance: ["Appearance", "Make Oniya Browser feel like yours."],
      layout: ["Layout", "Customize toolbar and tab placement."],
      privacy: ["Privacy & Search", "Zero history, ephemeral storage & search defaults."],
      plugins: ["Marketplace", "Pure Oniya UI + Rust plugins (zero Chrome extensions)."],
    };
    const switchTab = (tab) => {
      const btn = document.querySelector(\`#s-nav [data-tab="\${tab}"]\`);
      if (!btn) return;
      document.querySelectorAll("#s-nav [data-tab]").forEach((b) => b.setAttribute("aria-selected", String(b === btn)));
      document.querySelectorAll("#s-body [data-panel]").forEach((p) => { p.hidden = p.dataset.panel !== tab; });
      document.getElementById("s-page-title").textContent = META[tab][0];
      document.getElementById("s-page-sub").textContent = META[tab][1];
    };
    document.getElementById("s-nav").addEventListener("click", (e) => {
      const btn = e.target.closest("[data-tab]");
      if (btn) switchTab(btn.dataset.tab);
    });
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
      const effScroll = (!prefs.scrollbar || prefs.scrollbar === "auto") ? (prefs.layout === "vertical" && prefs.position === "right" ? "left" : "right") : prefs.scrollbar;
      markSeg("seg-scrollbar", effScroll);
      markSeg("seg-corners", String(prefs.cornerRadius ?? 18));
      markSeg("seg-theme", prefs.dark ? "dark" : "light");
      markSeg("seg-scale", String(prefs.scale || 1));
      markSeg("seg-accent", prefs.accent || "none");
      document.getElementById("chk-pill").checked = !!prefs.showPill;
      document.getElementById("chk-web-theme").checked = !!prefs.webTheme;
      document.getElementById("chk-webgpu").checked = prefs.webgpu !== false;
      document.getElementById("chk-dock-float").checked = !!prefs.dockFloat;
      document.getElementById("card-dock-float").hidden = prefs.layout !== "dock";
      document.getElementById("card-position").hidden = prefs.layout === "dock" && !!prefs.dockFloat;
      const setSel = (id, v) => {
        const el = document.getElementById(id);
        if (!el) return;
        if (el._onSelect) { if (el._onSelect.getValue() !== v) el._onSelect.setValue(v); }
        else el.value = v;
      };
      setSel("sel-preset", prefs.preset || "none");
      const ff = prefs.forceFont || "none";
      const isCustomFf = ff.startsWith("custom:");
      setSel("sel-force-font", isCustomFf ? "custom" : ff);
      document.getElementById("row-custom-font").hidden = !isCustomFf;
      document.getElementById("inp-custom-font").value = isCustomFf ? ff.slice(7) : "";
      setSel("sel-search", prefs.searchEngine || "duckduckgo_lite");
      document.getElementById("inp-newtab").value = prefs.newTabUrl || "https://lite.duckduckgo.com/lite/";
    };
    document.getElementById("seg-layout").addEventListener("click", (e) => {
      const b = e.target.closest("[data-val]");
      if (!b) return;
      const wasVertRight = prefs.layout === "vertical" && prefs.position === "right";
      const layout = b.dataset.val;
      const patch = { layout };
      if (layout === "vertical" && prefs.position !== "left" && prefs.position !== "right") patch.position = "left";
      if (layout === "dock") {
        if (prefs.dockFloat) patch.position = "top";
        else if (prefs.position !== "top" && prefs.position !== "bottom") patch.position = "bottom";
      }
      if (layout !== "vertical" && layout !== "dock" && (prefs.position === "left" || prefs.position === "right")) patch.position = "top";
      const nextPos = patch.position || prefs.position;
      const isVertRight = layout === "vertical" && nextPos === "right";
      if (prefs.scrollbar !== "none") {
        if (!wasVertRight && isVertRight) patch.scrollbar = "left";
        else if (wasVertRight && !isVertRight) patch.scrollbar = "right";
      }
      save(patch);
    });
    document.getElementById("seg-position").addEventListener("click", (e) => {
      const b = e.target.closest("[data-val]");
      if (!b) return;
      const wasVertRight = prefs.layout === "vertical" && prefs.position === "right";
      const position = b.dataset.val;
      const patch = { position };
      const isVertRight = prefs.layout === "vertical" && position === "right";
      if (prefs.scrollbar !== "none") {
        if (!wasVertRight && isVertRight) patch.scrollbar = "left";
        else if (wasVertRight && !isVertRight) patch.scrollbar = "right";
      }
      save(patch);
    });
    document.getElementById("seg-scrollbar").addEventListener("click", (e) => { const b = e.target.closest("[data-val]"); if (b) save({ scrollbar: b.dataset.val }); });
    document.getElementById("seg-corners").addEventListener("click", (e) => { const b = e.target.closest("[data-val]"); if (b) save({ cornerRadius: Number(b.dataset.val) }); });
    document.getElementById("seg-theme").addEventListener("click", (e) => { const b = e.target.closest("[data-val]"); if (b) save({ dark: b.dataset.val === "dark" }); });
    document.getElementById("seg-scale").addEventListener("click", (e) => { const b = e.target.closest("[data-val]"); if (b) save({ scale: Number(b.dataset.val) || 1 }); });
    document.getElementById("seg-accent").addEventListener("click", (e) => { const b = e.target.closest("[data-val]"); if (b) save({ accent: b.dataset.val }); });
    document.getElementById("chk-pill").addEventListener("change", (e) => save({ showPill: e.target.checked }));
    document.getElementById("chk-web-theme").addEventListener("change", (e) => save({ webTheme: e.target.checked }));
    document.getElementById("chk-webgpu").addEventListener("change", (e) => save({ webgpu: e.target.checked }));
    document.getElementById("chk-dock-float").addEventListener("change", (e) => save(e.target.checked ? { dockFloat: true, position: "top" } : { dockFloat: false }));
    document.getElementById("sel-preset").addEventListener("change", (e) => save({ preset: e.target.value || "none" }));
    document.getElementById("sel-force-font").addEventListener("change", (e) => {
      const v = e.target.value || "none";
      if (v === "custom") {
        document.getElementById("row-custom-font").hidden = false;
        const inp = document.getElementById("inp-custom-font");
        inp.focus();
        if (inp.value.trim()) save({ forceFont: "custom:" + inp.value.trim() });
      } else {
        document.getElementById("row-custom-font").hidden = true;
        save({ forceFont: v });
      }
    });
    document.getElementById("inp-custom-font").addEventListener("change", (e) => {
      const name = e.target.value.trim();
      if (name) save({ forceFont: "custom:" + name });
    });
    document.getElementById("sel-search").addEventListener("change", (e) => { if (e.target.value) save({ searchEngine: e.target.value }); });
    document.getElementById("inp-newtab").addEventListener("change", (e) => save({ newTabUrl: e.target.value.trim() || "https://lite.duckduckgo.com/lite/" }));
    document.getElementById("s-close").addEventListener("click", () => fetch("/api/action?cmd=close_settings", { method: "POST" }).catch(() => {}));
    document.getElementById("act-cmd").addEventListener("click", () => fetch("/api/action?cmd=open_cmd", { method: "POST" }).catch(() => {}));
    document.getElementById("act-req").addEventListener("click", () => fetch("/api/action?cmd=open_inspector", { method: "POST" }).catch(() => {}));
    document.getElementById("act-newtab").addEventListener("click", async () => {
      await fetch("/api/tabs/new", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({}) }).catch(() => {});
      fetch("/api/action?cmd=close_settings", { method: "POST" }).catch(() => {});
    });
    let plugins = [], mpCat = "All", mpQuery = "", mpSort = "featured", mpView = "grid";
    const escMp = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
    const renderMpCats = () => {
      const cats = ["All", "Installed", ...Array.from(new Set(plugins.map((p) => p.category).filter(Boolean)))];
      if (!cats.includes(mpCat)) mpCat = "All";
      const countFor = (cat) => cat === "All" ? plugins.length : cat === "Installed" ? plugins.filter((p) => p.installed).length : plugins.filter((p) => p.category === cat).length;
      document.getElementById("mp-cats").innerHTML = cats.map((c) => \`<button class="mp-pill" type="button" data-cat="\${escMp(c)}" data-active="\${String(c === mpCat)}">\${escMp(c)} <span style="opacity:.7">(\${countFor(c)})</span></button>\`).join("");
    };
    const renderPlugins = () => {
      renderMpCats();
      const q = mpQuery.trim().toLowerCase();
      let list = plugins.filter((p) => {
        if (mpCat === "Installed" && !p.installed) return false;
        if (mpCat !== "All" && mpCat !== "Installed" && p.category !== mpCat) return false;
        if (!q) return true;
        return [p.name, p.description, p.category, p.id].some((f) => String(f || "").toLowerCase().includes(q));
      });
      if (mpSort === "installed") {
        list = [...list].sort((a, b) => Number(!!b.installed) - Number(!!a.installed) || a.name.localeCompare(b.name));
      } else if (mpSort === "name") {
        list = [...list].sort((a, b) => a.name.localeCompare(b.name));
      }
      const grid = document.getElementById("mp-grid");
      grid.classList.toggle("list", mpView === "list");
      if (!list.length) {
        grid.innerHTML = '<div style="grid-column:1/-1;padding:28px 16px;text-align:center;color:var(--br-muted);font-size:12.5px">No matching plugins found. <button id="mp-reset-filter" class="on-btn" data-variant="ghost" data-size="sm" type="button">Reset filters</button></div>';
        return;
      }
      grid.innerHTML = list.map((p) => {
        const hasCfg = p.id === "dns_doh" || p.id === "vpn_proxy";
        const canRun = p.installed && p.enabled && !hasCfg;
        const runLabel = p.id === "screenshot" ? "Capture" : p.id === "player_mini" ? "Pop Video" : "Open";
        if (mpView === "list") {
          return \`<div class="mp-card" data-pid="\${escMp(p.id)}">
            <div class="mp-main">
              <span class="mp-ico"><i class="on-icon \${escMp(p.icon)}" style="--on-icon-size:15px" aria-hidden="true"></i></span>
              <div style="min-width:0;flex:1">
                <div style="display:flex;align-items:center;gap:6px"><strong style="font-size:12.5px">\${escMp(p.name)}</strong><span style="font-size:10.5px;color:var(--br-muted)">\${escMp(p.category)} · v\${escMp(p.version)}</span></div>
                <p class="mp-desc" style="max-width:none">\${escMp(p.description)}</p>
                \${hasCfg && p.installed ? \`<div class="mp-cfg" style="margin-top:5px"><input class="on-input mp-val" type="text" value="\${escMp(p.value)}" placeholder="\${p.id === "dns_doh" ? "DoH URL" : "socks5://127.0.0.1:1080"}" /><button class="on-btn mp-save" data-variant="ghost" data-size="sm" type="button">Save</button></div>\` : ""}
              </div>
            </div>
            <div class="mp-act">
              \${p.installed ? \`<input class="on-switch mp-enable" type="checkbox" \${p.enabled ? "checked" : ""} title="Enable/Disable" />\` : ""}
              <button class="on-btn mp-inst" data-variant="\${p.installed ? "ghost" : "primary"}" data-size="sm" type="button">\${p.installed ? "Uninstall" : "Install"}</button>
              \${canRun ? \`<button class="on-btn mp-run" data-variant="primary" data-size="sm" type="button">\${runLabel}</button>\` : ""}
            </div>
          </div>\`;
        }
        return \`<div class="mp-card" data-pid="\${escMp(p.id)}">
          <div class="mp-top">
            <div class="mp-id"><span class="mp-ico"><i class="on-icon \${escMp(p.icon)}" style="--on-icon-size:15px" aria-hidden="true"></i></span><div><strong>\${escMp(p.name)}</strong><span>\${escMp(p.category)} · v\${escMp(p.version)}</span></div></div>
            \${p.installed ? \`<input class="on-switch mp-enable" type="checkbox" \${p.enabled ? "checked" : ""} title="Enable/Disable" />\` : ""}
          </div>
          <p class="mp-desc">\${escMp(p.description)}</p>
          \${hasCfg && p.installed ? \`<div class="mp-cfg"><input class="on-input mp-val" type="text" value="\${escMp(p.value)}" placeholder="\${p.id === "dns_doh" ? "DoH URL" : "socks5://127.0.0.1:1080"}" /><button class="on-btn mp-save" data-variant="ghost" data-size="sm" type="button">Save</button></div>\` : ""}
          <div class="mp-act">
            <button class="on-btn mp-inst" data-variant="\${p.installed ? "ghost" : "primary"}" data-size="sm" type="button">\${p.installed ? "Uninstall" : "Install"}</button>
            \${canRun ? \`<button class="on-btn mp-run" data-variant="primary" data-size="sm" type="button">\${runLabel}</button>\` : (hasCfg && p.installed && p.enabled ? '<span style="font-size:10.5px;color:var(--br-muted)">Applies on restart</span>' : "")}
          </div>
        </div>\`;
      }).join("");
    };
    const loadPlugins = () => fetch("/api/plugins").then((r) => r.json()).then((arr) => { plugins = arr || []; renderPlugins(); }).catch(() => {});
    document.getElementById("mp-search").addEventListener("input", (e) => {
      mpQuery = e.target.value || "";
      document.getElementById("mp-clear-q").hidden = !mpQuery;
      renderPlugins();
    });
    document.getElementById("mp-clear-q").addEventListener("click", () => {
      mpQuery = "";
      const inp = document.getElementById("mp-search");
      inp.value = "";
      document.getElementById("mp-clear-q").hidden = true;
      inp.focus();
      renderPlugins();
    });
    document.getElementById("mp-sort").addEventListener("change", (e) => { mpSort = e.target.value || "featured"; renderPlugins(); });
    document.getElementById("mp-view").addEventListener("click", (e) => {
      const b = e.target.closest("[data-view]");
      if (!b) return;
      mpView = b.dataset.view;
      document.querySelectorAll("#mp-view [data-view]").forEach((el) => { el.dataset.active = String(el === b); });
      renderPlugins();
    });
    document.getElementById("mp-cats").addEventListener("click", (e) => {
      const b = e.target.closest("[data-cat]");
      if (!b) return;
      mpCat = b.dataset.cat;
      renderPlugins();
    });
    document.getElementById("mp-grid").addEventListener("click", (e) => {
      if (e.target.closest("#mp-reset-filter")) {
        mpCat = "All"; mpQuery = "";
        document.getElementById("mp-search").value = "";
        document.getElementById("mp-clear-q").hidden = true;
        renderPlugins();
      }
    });
    const togglePlugin = async (payload) => {
      plugins = await fetch("/api/plugins/toggle", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(payload) }).then((r) => r.json()).catch(() => plugins);
      renderPlugins();
    };
    document.getElementById("mp-grid").addEventListener("click", async (e) => {
      const card = e.target.closest("[data-pid]");
      if (!card) return;
      const id = card.dataset.pid;
      const p = plugins.find((x) => x.id === id);
      if (!p) return;
      if (e.target.closest(".mp-inst")) {
        const nextInst = !p.installed;
        await togglePlugin({ id, installed: nextInst, enabled: nextInst });
      } else if (e.target.closest(".mp-save")) {
        const val = card.querySelector(".mp-val")?.value?.trim() || "";
        await togglePlugin({ id, value: val });
        document.getElementById("mp-toast").textContent = p.name + " configuration saved (applies on restart).";
      } else if (e.target.closest(".mp-run")) {
        await fetch("/api/plugins/run", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id }) }).catch(() => {});
        if (id === "screenshot") {
          document.getElementById("mp-toast").textContent = "Capturing active tab...";
          setTimeout(async () => {
            const s = await fetch("/api/screenshot/last").then((r) => r.json()).catch(() => ({}));
            document.getElementById("mp-toast").textContent = s.path ? ("Saved screenshot: " + s.path) : "Screenshot triggered.";
          }, 450);
        }
      }
    });
    document.getElementById("mp-grid").addEventListener("change", async (e) => {
      if (!e.target.classList.contains("mp-enable")) return;
      const id = e.target.closest("[data-pid]")?.dataset.pid;
      if (id) await togglePlugin({ id, enabled: e.target.checked });
    });
    window.__refreshSettings = (tab) => {
      window.__syncThemeFromPrefs && window.__syncThemeFromPrefs();
      const targetTab = tab || new URLSearchParams(location.search).get("tab");
      if (targetTab) switchTab(targetTab);
      fetch("/api/requests").then((r) => r.json()).then((arr) => { document.getElementById("req-count").textContent = String(arr.length); }).catch(() => {});
      fetch("/api/prefs").then((r) => r.json()).then((p) => { prefs = p; syncUI(); }).catch(() => {});
      loadPlugins();
    };
    window.__refreshSettings();
    window.addEventListener("keydown", (e) => { if (e.key === "Escape") fetch("/api/action?cmd=close_settings", { method: "POST" }).catch(() => {}); });
    const sHead = document.getElementById("s-head");
    let sDrag = null, sPend = { x: 0, y: 0 }, sBusy = false;
    const sFlush = () => {
      if (sBusy || (!sPend.x && !sPend.y)) return;
      const { x, y } = sPend; sPend = { x: 0, y: 0 }; sBusy = true;
      fetch("/api/modal/move?dx=" + x + "&dy=" + y, { method: "POST" }).catch(() => {}).finally(() => { sBusy = false; sFlush(); });
    };
    sHead.addEventListener("pointerdown", (e) => { if (e.target.closest("button")) return; sDrag = { x: e.screenX, y: e.screenY }; sHead.setPointerCapture(e.pointerId); });
    sHead.addEventListener("pointermove", (e) => { if (!sDrag) return; sPend.x += e.screenX - sDrag.x; sPend.y += e.screenY - sDrag.y; sDrag = { x: e.screenX, y: e.screenY }; sFlush(); });
    sHead.addEventListener("pointerup", () => { sDrag = null; });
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
    body { display: flex; flex-direction: column; width: 100%; height: 100vh; border: 1px solid var(--br-border-strong); background: var(--br-bar); box-sizing: border-box; overflow: hidden; }
    #cmd-head { flex: 0 0 48px; padding: 0 14px; border-bottom: 1px solid var(--br-border); background: #14171d; flex-wrap: nowrap; }
    html[data-on-theme="light"] #cmd-head { background: #f8fafc; }
    #cmd-head .on-field { flex: 1; margin: 0; }
    #cmd-head .on-input { border: 0; background: transparent; box-shadow: none !important; outline: none !important; padding: 4px 8px; border-radius: 6px; font-size: 13.5px; color: var(--br-fg); }
    #cmd-head .on-input:focus { border: 0 !important; box-shadow: none !important; outline: none !important; }
    #cmd-head .on-input::selection { background: color-mix(in oklch, var(--br-accent) 20%, transparent); color: var(--br-fg); }
    #cmd-list { flex: 1; max-height: none; padding: 6px; gap: 2px; overflow-y: auto; }
    .cmd-group { padding: 6px 10px 4px; font-size: 10.5px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; color: var(--br-muted); }
    .on-cmd-item { width: 100%; padding: 8px 10px; border-radius: 7px; font-size: 12.5px; color: var(--br-fg); gap: 10px; }
    .on-cmd-item[data-active="true"] { background: color-mix(in oklch, var(--br-accent) 18%, var(--br-omni)); }
    .on-cmd-item .cmd-left { display: inline-flex; align-items: center; gap: 9px; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .on-cmd-item .cmd-sub { font-size: 11px; color: var(--br-muted); flex-shrink: 0; }
    .on-cmd-item .on-kbd { flex-shrink: 0; }
    #cmd-foot { flex: 0 0 28px; padding: 0 12px; background: var(--br-strip); border-top: 1px solid var(--br-border); font-size: 11px; color: var(--br-muted); flex-wrap: nowrap; }
    #cmd-foot p { margin: 0; font-size: 11px; font-weight: 500; line-height: 1; }
  </style>
</head>
<body>
${cmdMd.html}
  <script src="./assets/oniya.js" defer></script>
  <script src="./assets/oniya-select.js" defer></script>
  <script type="module">
    const input = document.getElementById("cmd-input");
    const listEl = document.getElementById("cmd-list");
    listEl.classList.add("on-cmd-list");
    listEl.setAttribute("role", "listbox");
    const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
    let tabs = [], plugins = [], prefs = { searchEngine: "duckduckgo", newTabUrl: "https://duckduckgo.com", layout: "single", dark: true }, items = [], activeIdx = -1, tabsFirst = false;
    const closeCmd = () => fetch("/api/action?cmd=close_cmd", { method: "POST" }).catch(() => {});
    const searchURL = (q) => {
      const e = prefs.searchEngine || "duckduckgo";
      if (e === "duckduckgo_lite") return "https://lite.duckduckgo.com/lite/?q=" + encodeURIComponent(q);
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
        { icon: "on-icon-sliders", label: "Browser Settings", kbd: "Prefs", run: () => fetch("/api/action?cmd=open_settings", { method: "POST" }) },
        { icon: prefs.dark ? "on-icon-sun" : "on-icon-moon", label: prefs.dark ? "Switch to Light Theme" : "Switch to Dark Theme", kbd: "Theme", run: async () => { await fetch("/api/action?cmd=toggle_theme", { method: "POST" }); closeCmd(); } },
        { icon: "on-icon-layout", label: "Layout: 2-Row Toolbar", kbd: "UI", run: async () => { await fetch("/api/prefs", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ ...prefs, layout: "standard", position: "top" }) }); closeCmd(); } },
        { icon: "on-icon-layout", label: "Layout: Single Bar", kbd: "UI", run: async () => { await fetch("/api/prefs", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ ...prefs, layout: "single", position: "top" }) }); closeCmd(); } },
        { icon: "on-icon-layout", label: "Layout: Vertical Tabs", kbd: "UI", run: async () => { await fetch("/api/prefs", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ ...prefs, layout: "vertical", position: "left" }) }); closeCmd(); } },
        { icon: "on-icon-layout", label: "Layout: Dock (Bottom)", kbd: "UI", run: async () => { await fetch("/api/prefs", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ ...prefs, layout: "dock", position: "bottom" }) }); closeCmd(); } },
        { icon: "on-icon-refresh", label: "Reload Active Tab", kbd: "Page", run: async () => { await fetch("/api/action?cmd=reload", { method: "POST" }); closeCmd(); } },
        { icon: "on-icon-arrow-left", label: "Go Back", kbd: "Page", run: async () => { await fetch("/api/action?cmd=back", { method: "POST" }); closeCmd(); } },
        { icon: "on-icon-arrow-right", label: "Go Forward", kbd: "Page", run: async () => { await fetch("/api/action?cmd=forward", { method: "POST" }); closeCmd(); } },
      ];
      const pushTabs = () => {
        tabs.forEach((t) => {
          let host = ""; try { host = new URL(t.url).hostname; } catch {}
          if (!ql || (t.title || "").toLowerCase().includes(ql) || (t.url || "").toLowerCase().includes(ql)) {
            out.push({ group: "Open Tabs", icon: "on-icon-globe", label: t.title || host || "New Tab", sub: t.active ? "Active" : host, run: async () => { await fetch("/api/tabs/switch", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: t.id }) }); closeCmd(); } });
          }
        });
      };
      if (tabsFirst) pushTabs();
      plugins.filter((p) => p.installed && p.enabled && !["dns_doh", "vpn_proxy"].includes(p.id)).forEach((p) => {
        if (!ql || p.name.toLowerCase().includes(ql) || p.category.toLowerCase().includes(ql)) {
          out.push({ group: "Plugins", icon: p.icon, label: p.name, kbd: p.category, run: async () => { await fetch("/api/plugins/run", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: p.id }) }); if (p.id === "screenshot" || p.id === "player_mini") closeCmd(); } });
        }
      });
      actions.forEach((a) => { if (!ql || a.label.toLowerCase().includes(ql) || (a.kbd || "").toLowerCase().includes(ql)) out.push({ group: "Commands", ...a }); });
      if (!tabsFirst) pushTabs();
      return out;
    }
    function render() {
      items = buildItems();
      if (activeIdx >= items.length) activeIdx = Math.max(-1, items.length - 1);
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
    async function refresh(checkPrefill = false) {
      try {
        const reqs = [fetch("/api/tabs").then((r) => r.json()).catch(() => []), fetch("/api/prefs").then((r) => r.json()).catch(() => prefs), fetch("/api/plugins").then((r) => r.json()).catch(() => [])];
        if (checkPrefill) reqs.push(fetch("/api/cmd-prefill").then((r) => r.json()).catch(() => ({ url: null })));
        const [t, p, pl, pre] = await Promise.all(reqs);
        tabs = t || []; prefs = p || prefs; plugins = pl || [];
        if (checkPrefill && pre && pre.url && !input.value) {
          if (pre.url === "__TABS__") tabsFirst = true;
          else input.value = pre.url;
        }
      } catch {}
      render();
      setTimeout(() => { input.focus(); if (input.value) input.select(); }, 20);
    }
    window.__openCmd = (initialUrl) => {
      tabsFirst = initialUrl === "__TABS__";
      input.value = tabsFirst ? "" : (initialUrl || "");
      activeIdx = -1;
      refresh(false);
      setTimeout(() => { input.focus(); if (input.value) input.select(); }, 20);
    };
    input.addEventListener("input", () => { activeIdx = input.value.trim() ? 0 : -1; render(); });
    listEl.addEventListener("mousemove", (e) => {
      const btn = e.target.closest("[data-idx]");
      if (!btn) return;
      const idx = Number(btn.dataset.idx);
      if (idx !== activeIdx) { activeIdx = idx; listEl.querySelectorAll(".on-cmd-item").forEach((el, i) => { el.dataset.active = String(i === activeIdx); }); }
    });
    listEl.addEventListener("click", (e) => { const btn = e.target.closest("[data-idx]"); if (!btn) return; const item = items[Number(btn.dataset.idx)]; if (item && item.run) item.run(); });
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape" || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k")) { e.preventDefault(); closeCmd(); }
      else if (e.key === "ArrowDown") { e.preventDefault(); if (items.length) { activeIdx = activeIdx < 0 ? 0 : (activeIdx + 1) % items.length; render(); } }
      else if (e.key === "ArrowUp") { e.preventDefault(); if (items.length) { activeIdx = activeIdx <= 0 ? items.length - 1 : activeIdx - 1; render(); } }
      else if (e.key === "Enter") { e.preventDefault(); const item = activeIdx >= 0 ? items[activeIdx] : items[0]; if (item && item.run) item.run(); }
    });
    refresh(true);
  </script>
</body>
</html>
`;

const certHtml = `<!doctype html>
<html lang="en" data-on-theme="light">
<head>
  ${headCommon}
  <title>Connection Security</title>
  <style>
    body { display: flex; flex-direction: column; width: 100%; height: 100vh; border: 1px solid var(--br-border-strong); background: var(--br-bar); box-sizing: border-box; overflow: hidden; }
    #c-head { flex: 0 0 62px; padding: 10px 14px 10px 18px; background: var(--br-strip); border-bottom: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; gap: 10px; cursor: move; user-select: none; box-sizing: border-box; }
    .c-title { display: flex; align-items: center; gap: 10px; min-width: 0; }
    .c-title-text { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
    .c-title-text strong { font-size: 15px; font-weight: 600; line-height: 1.2; }
    .c-title-text span { font-size: 11.5px; color: var(--br-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    #c-body { flex: 1; padding: 14px 16px 16px; display: flex; flex-direction: column; gap: 10px; overflow-y: auto; }
    .c-card { background: var(--br-strip); border: 1px solid var(--br-border); border-radius: 10px; padding: 10px 12px; display: flex; flex-direction: column; gap: 8px; }
    .c-row { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; font-size: 12px; }
    .c-k { color: var(--br-muted); flex-shrink: 0; }
    .c-v { color: var(--br-fg); font-weight: 500; text-align: right; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .c-badge { display: inline-flex; align-items: center; gap: 6px; padding: 4px 10px; border-radius: 999px; font-size: 11.5px; font-weight: 600; align-self: flex-start; background: color-mix(in oklch, #10b981 16%, transparent); color: #059669; }
    .c-badge.warn { background: color-mix(in oklch, #f59e0b 16%, transparent); color: #d97706; }
    html[data-on-theme="dark"] .c-badge { color: #34d399; }
    html[data-on-theme="dark"] .c-badge.warn { color: #fbbf24; }
  </style>
</head>
<body>
  <div id="c-head">
    <div class="c-title">
      <i id="c-icon" class="on-icon on-icon-shield-check" style="--on-icon-size:22px;color:#059669;flex-shrink:0" aria-hidden="true"></i>
      <div class="c-title-text"><strong id="c-status">Connection is secure</strong><span id="c-host">duckduckgo.com</span></div>
    </div>
    <button id="c-close" class="br-icon-btn close" style="width:32px;height:32px;border-radius:8px" type="button" title="Close (Esc)" aria-label="Close">${icon("x", 18)}</button>
  </div>
  <div id="c-body">
    <span id="c-badge" class="c-badge">TLS Verified</span>
    <div class="c-card">
      <div class="c-row"><span class="c-k">Issued To</span><span class="c-v" id="c-sub">—</span></div>
      <div class="c-row"><span class="c-k">Issued By</span><span class="c-v" id="c-iss">—</span></div>
      <div class="c-row"><span class="c-k">Protocol</span><span class="c-v" id="c-proto">—</span></div>
      <div class="c-row"><span class="c-k">Valid From</span><span class="c-v" id="c-from">—</span></div>
      <div class="c-row"><span class="c-k">Valid Until</span><span class="c-v" id="c-until">—</span></div>
    </div>
    <div class="c-card">
      <div class="c-row"><span class="c-k">Session Privacy</span><span class="c-v">Ephemeral (zero cookies &amp; history)</span></div>
    </div>
  </div>
  <script type="module">
    const esc = (s) => String(s || "—");
    window.__refreshCert = async () => {
      window.__syncThemeFromPrefs && window.__syncThemeFromPrefs();
      const d = await fetch("/api/cert").then((r) => r.json()).catch(() => ({}));
      const sec = !!d.secure;
      document.getElementById("c-host").textContent = esc(d.host || d.url);
      document.getElementById("c-status").textContent = sec ? "Connection is secure" : "Connection is not secure";
      const badge = document.getElementById("c-badge");
      badge.textContent = sec ? (d.status || "Valid Certificate") : (d.status || "Unverified / HTTP");
      badge.classList.toggle("warn", !sec);
      const ic = document.getElementById("c-icon");
      ic.className = "on-icon " + (sec ? "on-icon-shield-check" : "on-icon-lock");
      ic.style.color = sec ? "#059669" : "#d97706";
      document.getElementById("c-sub").textContent = esc(d.subject);
      document.getElementById("c-iss").textContent = esc(d.issuer);
      document.getElementById("c-proto").textContent = esc(d.protocol);
      document.getElementById("c-from").textContent = esc(d.valid_from);
      document.getElementById("c-until").textContent = esc(d.valid_until);
    };
    window.__refreshCert();
    document.getElementById("c-close").addEventListener("click", () => fetch("/api/action?cmd=close_cert", { method: "POST" }).catch(() => {}));
    window.addEventListener("keydown", (e) => { if (e.key === "Escape") fetch("/api/action?cmd=close_cert", { method: "POST" }).catch(() => {}); });
    const cHead = document.getElementById("c-head");
    let cDrag = null, cPend = { x: 0, y: 0 }, cBusy = false;
    const cFlush = () => {
      if (cBusy || (!cPend.x && !cPend.y)) return;
      const { x, y } = cPend; cPend = { x: 0, y: 0 }; cBusy = true;
      fetch("/api/modal/move?dx=" + x + "&dy=" + y, { method: "POST" }).catch(() => {}).finally(() => { cBusy = false; cFlush(); });
    };
    cHead.addEventListener("pointerdown", (e) => { if (e.target.closest("button")) return; cDrag = { x: e.screenX, y: e.screenY }; cHead.setPointerCapture(e.pointerId); });
    cHead.addEventListener("pointermove", (e) => { if (!cDrag) return; cPend.x += e.screenX - cDrag.x; cPend.y += e.screenY - cDrag.y; cDrag = { x: e.screenX, y: e.screenY }; cFlush(); });
    cHead.addEventListener("pointerup", () => { cDrag = null; });
  </script>
</body>
</html>
`;

const cookiesHtml = `<!doctype html>
<html lang="en" data-on-theme="light">
<head>
  ${headCommon}
  <title>Cookies Inspector</title>
  <style>
    body { display: flex; flex-direction: column; width: 100%; height: 100vh; border: 1px solid var(--br-border-strong); background: var(--br-bar); box-sizing: border-box; overflow: hidden; }
    #ck-head { flex: 0 0 58px; padding: 10px 14px 10px 18px; background: var(--br-strip); border-bottom: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; gap: 10px; cursor: move; user-select: none; box-sizing: border-box; }
    .ck-title { display: flex; align-items: center; gap: 10px; min-width: 0; }
    .ck-title strong { font-size: 15px; font-weight: 600; display: block; line-height: 1.2; }
    .ck-title span { font-size: 11.5px; color: var(--br-muted); display: block; }
    .ck-acts { display: flex; align-items: center; gap: 6px; }
    #ck-list { flex: 1; overflow-y: auto; padding: 10px 14px; display: flex; flex-direction: column; gap: 6px; }
    .ck-row { background: var(--br-strip); border: 1px solid var(--br-border); border-radius: 9px; padding: 8px 11px; display: flex; align-items: center; justify-content: space-between; gap: 10px; font-size: 12px; }
    .ck-main { min-width: 0; flex: 1; }
    .ck-main strong { font-size: 12.5px; font-weight: 600; display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .ck-main span { font-size: 11px; color: var(--br-muted); display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .ck-tags { display: flex; gap: 4px; flex-shrink: 0; }
  </style>
</head>
<body>
  <div id="ck-head">
    <div class="ck-title">
      <i class="on-icon on-icon-shield-check" style="--on-icon-size:20px;color:var(--br-accent)" aria-hidden="true"></i>
      <div><strong>Cookies Inspector</strong><span id="ck-sub">0 cookies in session</span></div>
    </div>
    <div class="ck-acts">
      <button id="ck-ref" class="on-btn" data-variant="ghost" data-size="sm" type="button">Refresh</button>
      <button id="ck-clr" class="on-btn" data-variant="ghost" data-size="sm" type="button">Clear All</button>
      <button id="ck-close" class="br-icon-btn close" style="width:32px;height:32px;border-radius:8px" type="button" title="Close (Esc)" aria-label="Close">${icon("x", 18)}</button>
    </div>
  </div>
  <div id="ck-list"></div>
  <script type="module">
    const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
    const render = (arr) => {
      document.getElementById("ck-sub").textContent = arr.length + " cookies in session";
      const el = document.getElementById("ck-list");
      if (!arr.length) { el.innerHTML = '<div style="padding:28px;text-align:center;color:var(--br-muted);font-size:12.5px">No cookies stored in this session.</div>'; return; }
      el.innerHTML = arr.map((c) => \`<div class="ck-row"><div class="ck-main"><strong>\${esc(c.name)}</strong><span>\${esc(c.domain)}\${esc(c.path)}</span></div><div class="ck-tags">\${c.secure ? '<span class="on-badge" data-variant="accent">Secure</span>' : ""}\${c.httponly ? '<span class="on-badge">HttpOnly</span>' : ""}</div></div>\`).join("");
    };
    window.__refreshCookies = async () => {
      window.__syncThemeFromPrefs && window.__syncThemeFromPrefs();
      await fetch("/api/plugins/run", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: "cookies_refresh" }) }).catch(() => {});
      setTimeout(async () => {
        const arr = await fetch("/api/cookies").then((r) => r.json()).catch(() => []);
        render(arr || []);
      }, 250);
    };
    document.getElementById("ck-ref").addEventListener("click", () => window.__refreshCookies());
    document.getElementById("ck-clr").addEventListener("click", async () => {
      await fetch("/api/cookies/clear", { method: "POST" }).catch(() => {});
      render([]);
    });
    document.getElementById("ck-close").addEventListener("click", () => fetch("/api/action?cmd=close_modal", { method: "POST" }).catch(() => {}));
    window.addEventListener("keydown", (e) => { if (e.key === "Escape") fetch("/api/action?cmd=close_modal", { method: "POST" }).catch(() => {}); });
    window.__refreshCookies();
  </script>
</body>
</html>
`;

const historyHtml = `<!doctype html>
<html lang="en" data-on-theme="light">
<head>
  ${headCommon}
  <title>Session History</title>
  <style>
    body { display: flex; flex-direction: column; width: 100%; height: 100vh; border: 1px solid var(--br-border-strong); background: var(--br-bar); box-sizing: border-box; overflow: hidden; }
    #hs-head { flex: 0 0 58px; padding: 10px 14px 10px 18px; background: var(--br-strip); border-bottom: 1px solid var(--br-border); display: flex; align-items: center; justify-content: space-between; gap: 10px; cursor: move; user-select: none; box-sizing: border-box; }
    .hs-title { display: flex; align-items: center; gap: 10px; min-width: 0; }
    .hs-title strong { font-size: 15px; font-weight: 600; display: block; line-height: 1.2; }
    .hs-title span { font-size: 11.5px; color: var(--br-muted); display: block; }
    .hs-acts { display: flex; align-items: center; gap: 6px; }
    #hs-list { flex: 1; overflow-y: auto; padding: 10px 14px; display: flex; flex-direction: column; gap: 6px; }
    .hs-row { width: 100%; text-align: left; background: var(--br-strip); border: 1px solid var(--br-border); border-radius: 9px; padding: 8px 11px; display: flex; align-items: center; justify-content: space-between; gap: 10px; font: inherit; color: var(--br-fg); cursor: pointer; }
    .hs-row:hover { background: var(--br-hover); }
    .hs-main { min-width: 0; flex: 1; }
    .hs-main strong { font-size: 12.5px; font-weight: 600; display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .hs-main span { font-size: 11px; color: var(--br-muted); display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  </style>
</head>
<body>
  <div id="hs-head">
    <div class="hs-title">
      <i class="on-icon on-icon-clock" style="--on-icon-size:20px;color:var(--br-accent)" aria-hidden="true"></i>
      <div><strong>Session History</strong><span id="hs-sub">0 visited pages</span></div>
    </div>
    <div class="hs-acts">
      <button id="hs-clr" class="on-btn" data-variant="ghost" data-size="sm" type="button">Clear</button>
      <button id="hs-close" class="br-icon-btn close" style="width:32px;height:32px;border-radius:8px" type="button" title="Close (Esc)" aria-label="Close">${icon("x", 18)}</button>
    </div>
  </div>
  <div id="hs-list"></div>
  <script type="module">
    const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
    const render = (arr) => {
      document.getElementById("hs-sub").textContent = arr.length + " visited pages";
      const el = document.getElementById("hs-list");
      if (!arr.length) { el.innerHTML = '<div style="padding:28px;text-align:center;color:var(--br-muted);font-size:12.5px">No visited pages recorded yet.</div>'; return; }
      el.innerHTML = arr.map((h) => \`<button class="hs-row" type="button" data-url="\${esc(h.url)}"><div class="hs-main"><strong>\${esc(h.title || h.url)}</strong><span>\${esc(h.url)}</span></div><span style="font-size:11px;color:var(--br-muted);flex-shrink:0">\${new Date(h.ts * 1000).toLocaleTimeString()}</span></button>\`).join("");
    };
    window.__refreshHistory = async () => {
      window.__syncThemeFromPrefs && window.__syncThemeFromPrefs();
      const arr = await fetch("/api/history").then((r) => r.json()).catch(() => []);
      render(arr || []);
    };
    document.getElementById("hs-list").addEventListener("click", async (e) => {
      const btn = e.target.closest("[data-url]");
      if (!btn) return;
      await fetch("/api/navigate", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url: btn.dataset.url }) }).catch(() => {});
      fetch("/api/action?cmd=close_modal", { method: "POST" }).catch(() => {});
    });
    document.getElementById("hs-clr").addEventListener("click", async () => {
      await fetch("/api/history/clear", { method: "POST" }).catch(() => {});
      render([]);
    });
    document.getElementById("hs-close").addEventListener("click", () => fetch("/api/action?cmd=close_modal", { method: "POST" }).catch(() => {}));
    window.addEventListener("keydown", (e) => { if (e.key === "Escape") fetch("/api/action?cmd=close_modal", { method: "POST" }).catch(() => {}); });
    window.__refreshHistory();
  </script>
</body>
</html>
`;

const pluginsHtml = `<!doctype html>
<html lang="en" data-on-theme="light">
<head>
  ${headCommon}
  <title>Plugins</title>
  <style>
    body { display: flex; flex-direction: column; width: 100%; height: 100vh; border: 1px solid var(--br-border-strong); background: var(--br-bar); box-sizing: border-box; overflow: hidden; }
    #pl-head { flex: 0 0 48px; padding: 0 14px; border-bottom: 1px solid var(--br-border); background: var(--br-strip); display: flex; align-items: center; gap: 10px; flex-wrap: nowrap; }
    #pl-input { flex: 1; border: 0; background: transparent; box-shadow: none !important; outline: none !important; padding: 4px 6px; font: inherit; font-size: 13.5px; color: var(--br-fg); }
    #pl-list { flex: 1; max-height: none; padding: 6px; gap: 2px; overflow-y: auto; display: flex; flex-direction: column; }
    .cmd-group { padding: 6px 10px 4px; font-size: 10.5px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; color: var(--br-muted); }
    .on-cmd-item { width: 100%; padding: 8px 10px; border-radius: 7px; font-size: 12.5px; color: var(--br-fg); gap: 10px; border: 0; background: transparent; display: flex; align-items: center; justify-content: space-between; cursor: pointer; text-align: left; font-family: inherit; }
    .on-cmd-item[data-active="true"] { background: color-mix(in oklch, var(--br-accent) 18%, var(--br-omni)); }
    .on-cmd-item .cmd-left { display: inline-flex; align-items: center; gap: 9px; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .on-cmd-item .cmd-sub { font-size: 11px; color: var(--br-muted); margin-left: 6px; }
    .on-cmd-item .on-kbd { flex-shrink: 0; }
    #pl-foot { flex: 0 0 28px; padding: 0 12px; background: var(--br-strip); border-top: 1px solid var(--br-border); font-size: 11px; color: var(--br-muted); display: flex; align-items: center; justify-content: space-between; flex-wrap: nowrap; }
  </style>
</head>
<body>
  <div id="pl-head">
    <i class="on-icon on-icon-store" style="--on-icon-size:16px;color:var(--br-accent);flex-shrink:0" aria-hidden="true"></i>
    <input id="pl-input" type="text" placeholder="Run plugin or open Marketplace..." autocomplete="off" />
    <button id="pl-close" class="br-icon-btn close" style="width:28px;height:28px;border-radius:7px;flex-shrink:0" type="button" title="Close (Esc)" aria-label="Close">${icon("x", 16)}</button>
  </div>
  <div id="pl-list" class="on-cmd-list" role="listbox"></div>
  <div id="pl-foot">
    <span>↑↓ Navigate · Enter Run · Esc Close</span>
    <span>Pure Oniya + Rust</span>
  </div>
  <script type="module">
    const input = document.getElementById("pl-input");
    const listEl = document.getElementById("pl-list");
    const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
    let allPlugins = [], items = [], activeIdx = -1;
    const closePl = () => fetch("/api/action?cmd=close_modal", { method: "POST" }).catch(() => {});
    function buildItems() {
      const ql = input.value.trim().toLowerCase(), out = [];
      const active = allPlugins.filter((p) => p.installed && p.enabled && !["dns_doh", "vpn_proxy"].includes(p.id));
      active.forEach((p) => {
        if (!ql || p.name.toLowerCase().includes(ql) || p.category.toLowerCase().includes(ql)) {
          out.push({
            group: "Enabled Plugins",
            icon: p.icon,
            label: p.name,
            sub: p.description,
            kbd: p.category,
            run: async () => {
              await fetch("/api/plugins/run", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: p.id }) }).catch(() => {});
              if (p.id === "player_mini") closePl();
            },
          });
        }
      });
      if (!ql || "marketplace".includes(ql) || "plugins".includes(ql) || "install".includes(ql)) {
        out.push({
          group: "Marketplace",
          icon: "on-icon-store",
          label: "Browse Plugin Marketplace",
          sub: "Install or configure Screenshot, Cookies, History, DoH, VPN",
          kbd: "Settings",
          run: () => fetch("/api/action?cmd=open_marketplace", { method: "POST" }).catch(() => {}),
        });
      }
      return out;
    }
    function render() {
      items = buildItems();
      if (activeIdx >= items.length) activeIdx = Math.max(-1, items.length - 1);
      if (!items.length) { listEl.innerHTML = '<div style="padding:20px;text-align:center;font-size:12.5px;color:var(--br-muted)">No matching plugins</div>'; return; }
      let lastGroup = "";
      listEl.innerHTML = items.map((it, idx) => {
        let head = "";
        if (it.group !== lastGroup) { lastGroup = it.group; head = \`<div class="cmd-group">\${esc(it.group)}</div>\`; }
        return head + \`<button type="button" class="on-cmd-item" data-idx="\${idx}" data-active="\${idx === activeIdx}"><span class="cmd-left"><i class="on-icon \${esc(it.icon)}" style="--on-icon-size:15px;color:var(--br-muted)" aria-hidden="true"></i><span>\${esc(it.label)}</span><span class="cmd-sub">\${esc(it.sub)}</span></span><kbd class="on-kbd">\${esc(it.kbd)}</kbd></button>\`;
      }).join("");
    }
    window.__refreshPlugins = async () => {
      window.__syncThemeFromPrefs && window.__syncThemeFromPrefs();
      allPlugins = await fetch("/api/plugins").then((r) => r.json()).catch(() => []);
      input.value = "";
      activeIdx = -1;
      render();
      setTimeout(() => input.focus(), 20);
    };
    input.addEventListener("input", () => { activeIdx = input.value.trim() ? 0 : -1; render(); });
    listEl.addEventListener("mousemove", (e) => {
      const btn = e.target.closest("[data-idx]");
      if (!btn) return;
      const idx = Number(btn.dataset.idx);
      if (idx !== activeIdx) { activeIdx = idx; listEl.querySelectorAll(".on-cmd-item").forEach((el, i) => { el.dataset.active = String(i === activeIdx); }); }
    });
    listEl.addEventListener("click", (e) => { const btn = e.target.closest("[data-idx]"); if (!btn) return; const it = items[Number(btn.dataset.idx)]; if (it && it.run) it.run(); });
    document.getElementById("pl-close").addEventListener("click", closePl);
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape") { e.preventDefault(); closePl(); }
      else if (e.key === "ArrowDown") { e.preventDefault(); if (items.length) { activeIdx = activeIdx < 0 ? 0 : (activeIdx + 1) % items.length; render(); } }
      else if (e.key === "ArrowUp") { e.preventDefault(); if (items.length) { activeIdx = activeIdx <= 0 ? items.length - 1 : activeIdx - 1; render(); } }
      else if (e.key === "Enter") { e.preventDefault(); const it = activeIdx >= 0 ? items[activeIdx] : items[0]; if (it && it.run) it.run(); }
    });
    window.__refreshPlugins();
  </script>
</body>
</html>
`;

const screenshotHtml = `<!doctype html>
<html lang="en" data-on-theme="light">
<head>
  ${headCommon}
  <title>Screenshot</title>
  <style>
    body { display: flex; flex-direction: column; width: 100%; height: 100vh; border: 1px solid var(--br-border-strong); background: var(--br-bar); box-sizing: border-box; overflow: hidden; }
    #sh-bar { flex: 0 0 48px; padding: 0 10px 0 12px; background: var(--br-strip); border-bottom: 1px solid var(--br-border); display: flex; align-items: center; gap: 6px; cursor: move; user-select: none; box-sizing: border-box; flex-wrap: nowrap; overflow: hidden; }
    #sh-bar .on-btn { white-space: nowrap; flex-shrink: 0; }
    .sh-sep { width: 1px; height: 18px; background: var(--br-border); margin: 0 1px; flex-shrink: 0; }
    #sh-body { flex: 1; padding: 10px 12px; display: flex; flex-direction: column; justify-content: center; gap: 8px; overflow: hidden; box-sizing: border-box; }
    .sh-cfg { display: flex; flex-direction: column; gap: 7px; background: var(--br-strip); border: 1px solid var(--br-border); border-radius: 10px; padding: 8px 10px; }
    .sh-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 12px; }
    .sh-prev { display: flex; align-items: center; gap: 10px; background: var(--br-strip); border: 1px solid var(--br-border); border-radius: 10px; padding: 8px 10px; cursor: pointer; user-select: none; transition: border-color 120ms ease, background 120ms ease; }
    .sh-prev:hover { border-color: var(--br-border-strong); background: var(--br-omni); }
    .sh-prev img { width: 76px; height: 48px; object-fit: cover; border-radius: 6px; border: 1px solid var(--br-border); background: #000; flex-shrink: 0; }
    .sh-info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
    .sh-info strong { font-size: 12px; font-weight: 600; color: var(--br-fg); }
    .sh-info span { font-size: 11px; color: var(--br-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .sh-actions { display: inline-flex; align-items: center; gap: 5px; flex-shrink: 0; }
    .sh-ctx { position: fixed; z-index: 99; min-width: 158px; padding: 4px; border-radius: 9px; background: var(--br-bar); border: 1px solid var(--br-border-strong); box-shadow: 0 12px 28px rgba(0,0,0,.42); display: flex; flex-direction: column; gap: 2px; }
    .sh-ctx[hidden] { display: none; }
    .sh-ctx button { border: 0; background: transparent; color: var(--br-fg); font: inherit; font-size: 12px; padding: 6px 9px; border-radius: 6px; cursor: pointer; display: flex; align-items: center; gap: 8px; text-align: left; }
    .sh-ctx button:hover:not(:disabled) { background: var(--br-hover); }
    .sh-ctx button:disabled { opacity: 0.45; cursor: not-allowed; }
  </style>
</head>
<body>
  <div id="sh-bar">
    <i class="on-icon on-icon-camera" style="--on-icon-size:16px;color:var(--br-accent);flex-shrink:0" aria-hidden="true"></i>
    <button id="sh-area" class="on-btn" data-variant="primary" data-size="sm" type="button"><i class="on-icon on-icon-square" style="--on-icon-size:13px" aria-hidden="true"></i> Area</button>
    <button id="sh-view" class="on-btn" data-variant="ghost" data-size="sm" type="button"><i class="on-icon on-icon-eye" style="--on-icon-size:13px" aria-hidden="true"></i> Visible</button>
    <button id="sh-full" class="on-btn" data-variant="ghost" data-size="sm" type="button"><i class="on-icon on-icon-maximize" style="--on-icon-size:13px" aria-hidden="true"></i> Full Page</button>
    <span style="flex:1;min-width:4px"></span>
    <span class="sh-sep"></span>
    <button id="sh-gear" class="br-icon-btn" style="width:28px;height:28px;border-radius:7px;flex-shrink:0" type="button" title="Screenshot Settings" aria-label="Settings"><i class="on-icon on-icon-sliders" style="--on-icon-size:15px" aria-hidden="true"></i></button>
    <button id="sh-close" class="br-icon-btn close" style="width:28px;height:28px;border-radius:7px;flex-shrink:0" type="button" title="Close (Esc)" aria-label="Close">${icon("x", 16)}</button>
  </div>
  <div id="sh-body">
    <div id="sh-cfg" class="sh-cfg" hidden>
      <div class="sh-row"><span><strong>Auto-save captures</strong></span><input id="sh-auto" class="on-switch" type="checkbox" checked /></div>
      <div class="sh-row"><span><strong>Auto-copy to clipboard</strong></span><input id="sh-autocopy" class="on-switch" type="checkbox" /></div>
      <div class="sh-row"><input id="sh-dir" class="on-input" style="height:28px;font-size:11.5px;flex:1;min-width:0" placeholder="Save folder (default: ~/Pictures/Oniya)" /><button id="sh-save-cfg" class="on-btn" data-variant="primary" data-size="sm" type="button">Apply</button></div>
    </div>
    <div id="sh-status" style="font-size:12px;color:var(--br-muted);text-align:center">Select Area, Visible, or Full Page to capture.</div>
    <div id="sh-prev" class="sh-prev" hidden title="Double-click to open · Right-click for options">
      <img id="sh-img" alt="Preview" />
      <div class="sh-info"><strong id="sh-state">Captured</strong><span id="sh-path">Ready</span></div>
      <div class="sh-actions">
        <button id="sh-copy-btn" class="on-btn" data-variant="ghost" data-size="sm" type="button" title="Copy image to clipboard"><i class="on-icon on-icon-copy" style="--on-icon-size:13px" aria-hidden="true"></i> <span>Copy</span></button>
        <button id="sh-save-btn" class="on-btn" data-variant="primary" data-size="sm" type="button" hidden>Save</button>
      </div>
    </div>
    <div id="sh-ctx" class="sh-ctx" hidden role="menu">
      <button id="ctx-open-file" type="button" role="menuitem"><i class="on-icon on-icon-eye" style="--on-icon-size:13px" aria-hidden="true"></i> Open File</button>
      <button id="ctx-open-folder" type="button" role="menuitem"><i class="on-icon on-icon-folder" style="--on-icon-size:13px" aria-hidden="true"></i> Open Folder</button>
      <button id="ctx-copy" type="button" role="menuitem"><i class="on-icon on-icon-copy" style="--on-icon-size:13px" aria-hidden="true"></i> Copy Image</button>
    </div>
  </div>
  <script type="module">
    let cfg = { autoSave: true, autoCopy: false, saveDir: "" };
    const statusEl = document.getElementById("sh-status");
    const prevEl = document.getElementById("sh-prev");
    const cfgEl = document.getElementById("sh-cfg");
    const loadCfg = async () => {
      const all = await fetch("/api/plugins").then((r) => r.json()).catch(() => []);
      const pl = (all || []).find((p) => p.id === "screenshot");
      if (pl && pl.value) { try { cfg = { ...cfg, ...JSON.parse(pl.value) }; } catch {} }
      document.getElementById("sh-auto").checked = cfg.autoSave !== false;
      document.getElementById("sh-autocopy").checked = !!cfg.autoCopy;
      document.getElementById("sh-dir").value = cfg.saveDir || "";
    };
    const cropAndUpload = (url, crop) => new Promise((resolve) => {
      const img = new Image();
      img.onload = () => {
        const sx = Math.max(0, Math.round(crop[0] * img.naturalWidth));
        const sy = Math.max(0, Math.round(crop[1] * img.naturalHeight));
        const sw = Math.max(1, Math.min(img.naturalWidth - sx, Math.round(crop[2] * img.naturalWidth)));
        const sh = Math.max(1, Math.min(img.naturalHeight - sy, Math.round(crop[3] * img.naturalHeight)));
        const cv = document.createElement("canvas");
        cv.width = sw; cv.height = sh;
        cv.getContext("2d").drawImage(img, sx, sy, sw, sh, 0, 0, sw, sh);
        cv.toBlob(async (blob) => {
          if (!blob) { resolve({}); return; }
          const out = await fetch("/api/screenshot/cropped", { method: "POST", body: blob }).then((r) => r.json()).catch(() => ({}));
          resolve(out || {});
        }, "image/png");
      };
      img.onerror = () => resolve({});
      img.src = url;
    });
    let hasSavedFile = false;
    const ctxEl = document.getElementById("sh-ctx");
    const hideCtx = () => { ctxEl.hidden = true; };
    const openShot = (mode) => fetch("/api/screenshot/open?mode=" + encodeURIComponent(mode), { method: "POST" }).catch(() => {});
    const copyShot = async () => {
      const lbl = document.querySelector("#sh-copy-btn span");
      const setCopied = (ok) => {
        if (!lbl) return;
        lbl.textContent = ok ? "Copied!" : "Failed";
        setTimeout(() => { lbl.textContent = "Copy"; }, 1400);
      };
      try {
        if (navigator.clipboard && window.ClipboardItem) {
          const blob = await fetch("/api/screenshot/preview.png?t=" + Date.now()).then((r) => r.blob());
          await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
          setCopied(true);
          return;
        }
      } catch {}
      const res = await fetch("/api/screenshot/copy", { method: "POST" }).then((r) => r.json()).catch(() => ({}));
      setCopied(!!res.ok);
    };
    let pollTmr = 0;
    let awaitingCapture = false;
    const showPreview = (finalRes) => {
      const tok = window.__ONIYA_TOKEN ? "&token=" + encodeURIComponent(window.__ONIYA_TOKEN) : "";
      statusEl.hidden = true;
      prevEl.hidden = false;
      document.getElementById("sh-img").src = "/api/screenshot/preview.png?t=" + Date.now() + tok;
      if (finalRes.path) {
        hasSavedFile = true;
        document.getElementById("sh-state").textContent = "Saved to folder";
        document.getElementById("sh-path").textContent = finalRes.path;
        document.getElementById("sh-save-btn").hidden = true;
      } else {
        hasSavedFile = false;
        document.getElementById("sh-state").textContent = "Preview ready";
        document.getElementById("sh-path").textContent = cfg.saveDir || "~/Pictures/Oniya";
        document.getElementById("sh-save-btn").hidden = false;
      }
    };
    const checkResult = async () => {
      const res = await fetch("/api/screenshot/last").then((r) => r.json()).catch(() => ({}));
      if (res.error) {
        clearTimeout(pollTmr); pollTmr = 0; awaitingCapture = false;
        statusEl.textContent = "Capture failed: " + res.error;
        return true;
      }
      if (res.hasPreview) {
        clearTimeout(pollTmr); pollTmr = 0; awaitingCapture = false;
        const tok = window.__ONIYA_TOKEN ? "&token=" + encodeURIComponent(window.__ONIYA_TOKEN) : "";
        const rawUrl = "/api/screenshot/preview.png?t=" + Date.now() + tok;
        let finalRes = res;
        if (Array.isArray(res.crop) && res.crop.length === 4) {
          finalRes = await cropAndUpload(rawUrl, res.crop);
        }
        showPreview(finalRes);
        if (cfg.autoCopy) copyShot();
        return true;
      }
      return false;
    };
    const pollResult = () => {
      clearTimeout(pollTmr);
      awaitingCapture = true;
      cfgEl.hidden = true;
      prevEl.hidden = true;
      statusEl.hidden = false;
      statusEl.textContent = "Capturing...";
      let tries = 0;
      const step = async () => {
        if (!awaitingCapture) return;
        tries++;
        if (await checkResult()) return;
        if (tries < 30) pollTmr = setTimeout(step, 200);
        else { pollTmr = 0; awaitingCapture = false; statusEl.textContent = "Capture timed out — try again."; }
      };
      pollTmr = setTimeout(step, 180);
    };
    if ("EventSource" in window) {
      const es = new EventSource("/api/stream");
      es.addEventListener("screenshot", () => { if (awaitingCapture) checkResult(); });
    }
    window.__refreshShot = async (fromRegion = false) => {
      window.__syncThemeFromPrefs && window.__syncThemeFromPrefs();
      await loadCfg();
      if (fromRegion) {
        pollResult();
      } else {
        const res = await fetch("/api/screenshot/last").then((r) => r.json()).catch(() => ({}));
        if (res && res.hasPreview && !res.crop && cfgEl.hidden) {
          showPreview(res);
        }
      }
    };
    const runCap = async (mode) => {
      await fetch("/api/screenshot/capture", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ mode }) }).catch(() => {});
      if (mode !== "select") pollResult();
    };
    document.getElementById("sh-area").addEventListener("click", () => runCap("select"));
    document.getElementById("sh-view").addEventListener("click", () => runCap("viewport"));
    document.getElementById("sh-full").addEventListener("click", () => runCap("full"));
    document.getElementById("sh-gear").addEventListener("click", () => {
      const show = cfgEl.hidden;
      cfgEl.hidden = !show;
      if (show) {
        statusEl.hidden = true;
        prevEl.hidden = true;
      } else {
        if (!pollTmr && statusEl.textContent === "Capturing...") {
          statusEl.textContent = "Select Area, Visible, or Full Page to capture.";
        }
        statusEl.hidden = false;
      }
    });
    document.getElementById("sh-save-cfg").addEventListener("click", async () => {
      cfg = {
        autoSave: document.getElementById("sh-auto").checked,
        autoCopy: document.getElementById("sh-autocopy").checked,
        saveDir: document.getElementById("sh-dir").value.trim(),
      };
      await fetch("/api/plugins/toggle", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ id: "screenshot", value: JSON.stringify(cfg) }) }).catch(() => {});
      cfgEl.hidden = true;
      statusEl.hidden = false;
      statusEl.textContent = "Settings saved.";
    });
    document.getElementById("sh-save-btn").addEventListener("click", async () => {
      const res = await fetch("/api/screenshot/save", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ saveDir: cfg.saveDir }) }).then((r) => r.json()).catch(() => ({}));
      if (res.path) {
        hasSavedFile = true;
        document.getElementById("sh-state").textContent = "Saved to folder";
        document.getElementById("sh-path").textContent = res.path;
        document.getElementById("sh-save-btn").hidden = true;
      }
    });
    document.getElementById("sh-copy-btn").addEventListener("click", (e) => { e.stopPropagation(); copyShot(); });
    prevEl.addEventListener("dblclick", (e) => {
      if (e.target.closest("button")) return;
      if (hasSavedFile) openShot("file");
      else openShot("folder");
    });
    prevEl.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      document.getElementById("ctx-open-file").disabled = !hasSavedFile;
      ctxEl.hidden = false;
      const mw = ctxEl.offsetWidth || 160;
      const mh = ctxEl.offsetHeight || 100;
      const left = Math.max(6, Math.min(e.clientX, window.innerWidth - mw - 6));
      const top = Math.max(6, Math.min(e.clientY, window.innerHeight - mh - 6));
      ctxEl.style.left = left + "px";
      ctxEl.style.top = top + "px";
    });
    document.getElementById("ctx-open-file").addEventListener("click", () => { hideCtx(); openShot("file"); });
    document.getElementById("ctx-open-folder").addEventListener("click", () => { hideCtx(); openShot("folder"); });
    document.getElementById("ctx-copy").addEventListener("click", () => { hideCtx(); copyShot(); });
    window.addEventListener("pointerdown", (e) => { if (!ctxEl.hidden && !e.target.closest("#sh-ctx")) hideCtx(); });
    document.getElementById("sh-close").addEventListener("click", () => fetch("/api/action?cmd=close_modal", { method: "POST" }).catch(() => {}));
    window.addEventListener("keydown", (e) => { if (e.key === "Escape") { if (!ctxEl.hidden) hideCtx(); else fetch("/api/action?cmd=close_modal", { method: "POST" }).catch(() => {}); } });
    const shBar = document.getElementById("sh-bar");
    let shDrag = null, shPend = { x: 0, y: 0 }, shBusy = false;
    const shFlush = () => {
      if (shBusy || (!shPend.x && !shPend.y)) return;
      const { x, y } = shPend; shPend = { x: 0, y: 0 }; shBusy = true;
      fetch("/api/modal/move?dx=" + x + "&dy=" + y, { method: "POST" }).catch(() => {}).finally(() => { shBusy = false; shFlush(); });
    };
    shBar.addEventListener("pointerdown", (e) => { if (e.target.closest("button")) return; shDrag = { x: e.screenX, y: e.screenY }; shBar.setPointerCapture(e.pointerId); });
    shBar.addEventListener("pointermove", (e) => { if (!shDrag) return; shPend.x += e.screenX - shDrag.x; shPend.y += e.screenY - shDrag.y; shDrag = { x: e.screenX, y: e.screenY }; shFlush(); });
    shBar.addEventListener("pointerup", () => { shDrag = null; });
    window.__refreshShot();
  </script>
</body>
</html>
`;

fs.writeFileSync(path.join(uiDir, "index.html"), toolbarHtml);
fs.writeFileSync(path.join(uiDir, "cert.html"), certHtml);
fs.writeFileSync(path.join(uiDir, "plugins.html"), pluginsHtml);
fs.writeFileSync(path.join(uiDir, "screenshot.html"), screenshotHtml);
fs.writeFileSync(path.join(uiDir, "cookies.html"), cookiesHtml);
fs.writeFileSync(path.join(uiDir, "history.html"), historyHtml);
fs.writeFileSync(path.join(uiDir, "menu.html"), menuHtml);
fs.writeFileSync(path.join(uiDir, "inspector.html"), inspectorHtml);
fs.writeFileSync(path.join(uiDir, "settings.html"), settingsHtml);
fs.writeFileSync(path.join(uiDir, "cmd.html"), cmdHtml);
console.log("Built Oniya Browser Dark Dev Chrome UI + Settings + Command Palette into ui/");
