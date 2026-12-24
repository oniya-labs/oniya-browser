import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const uiDir = path.resolve(__dirname, "..", "ui");
const port = Number(process.env.PORT || 3000);

const { default: api } = await import(pathToFileURL(path.join(uiDir, "api.js")).href);

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".ico": "image/x-icon",
};

let prefs = {
  layout: "standard",
  position: "top",
  dark: true,
  accent: "blue",
  showPill: true,
  searchEngine: "duckduckgo_lite",
  newTabUrl: "https://lite.duckduckgo.com/lite/",
  webgpu: true,
  scale: 1,
};

let tabs = [
  { id: "tab-1", title: "Oniya Core", url: "https://oniya-labs.github.io/core/", active: true },
  { id: "tab-2", title: "DuckDuckGo Lite", url: "https://lite.duckduckgo.com/lite/", active: false },
];

const sseClients = new Set();
const broadcast = (event, data) => {
  const msg = `event: ${event}\ndata: ${JSON.stringify(data)}\n\n`;
  for (const res of sseClients) {
    try { res.write(msg); } catch {}
  }
};

const logRequest = async (urlStr, method = "GET", type = "main_frame") => {
  let domain = "";
  try { domain = new URL(urlStr).hostname; } catch {}
  const item = { id: `req-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`, tabId: tabs.find((t) => t.active)?.id || "tab-1", url: urlStr, domain, method, type, status: 200, blocked: false };
  broadcast("request", item);
  return item;
};

const json = (res, data, status = 200) => {
  res.writeHead(status, { "content-type": "application/json; charset=utf-8" });
  res.end(JSON.stringify(data));
};

const readBody = async (req) => {
  const chunks = [];
  for await (const c of req) chunks.push(c);
  return Buffer.concat(chunks).toString("utf8");
};

const previewHtml = `<!doctype html>
<html lang="en" data-on-theme="dark" data-on-palette="blue">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Oniya Browser — Preview</title>
  <link rel="stylesheet" href="/assets/oniya.css" />
  <link rel="stylesheet" href="/assets/oniya-themes.css" />
  <link rel="stylesheet" href="/assets/oniya-icons-line.css" />
  <style>
    html, body { margin: 0; padding: 0; width: 100vw; height: 100vh; overflow: hidden; background: #0f1116; color: var(--on-fg); font-family: var(--on-font-sans, system-ui, sans-serif); }
    html[data-on-theme="light"] body { background: #f8fafc; }
    #shell { display: flex; flex-direction: column; width: 100%; height: 100%; }
    #chrome-frame { border: 0; width: 100%; height: 78px; flex: 0 0 78px; display: block; }
    #viewport { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 24px; box-sizing: border-box; position: relative; }
    .vp-card { max-width: 620px; width: 100%; padding: 24px; border-radius: 14px; background: var(--on-surface); border: 1px solid var(--on-border); }
    .popup-layer { position: fixed; inset: 0; pointer-events: none; z-index: 50; }
    .popup-frame { position: fixed; border: 0; display: none; pointer-events: auto; border-radius: 12px; box-shadow: 0 18px 50px rgba(0,0,0,0.45); }
    .popup-frame.open { display: block; }
    #menu-frame { width: 256px; height: 224px; top: 82px; right: 12px; border-radius: 10px; }
    #settings-frame { width: 760px; height: 480px; top: 50%; left: 50%; transform: translate(-50%, -50%); }
    #inspector-frame { width: min(920px, calc(100vw - 48px)); height: min(560px, calc(100vh - 96px)); top: 50%; left: 50%; transform: translate(-50%, -50%); }
    #cmd-frame { width: min(620px, calc(100vw - 32px)); height: 420px; top: 18%; left: 50%; transform: translateX(-50%); }
  </style>
</head>
<body>
  <div id="shell">
    <iframe id="chrome-frame" src="/index.html" title="Browser Chrome"></iframe>
    <main id="viewport">
      <div class="vp-card on-stack on-gap-4">
        <div class="on-between">
          <div class="on-row on-gap-2">
            <i class="on-icon on-icon-shield-check" style="--on-icon-size:18px;color:var(--on-accent)" aria-hidden="true"></i>
            <strong style="font-size:16px">Oniya Browser — Core UI Preview</strong>
          </div>
          <span class="on-badge" data-variant="accent">Markdown UI + Core v0.7.5</span>
        </div>
        <p class="on-muted on-text-sm" id="vp-url" style="margin:0">Active tab: https://oniya-labs.github.io/core/</p>
        <div class="on-row on-gap-2 on-wrap">
          <button class="on-btn" data-variant="primary" data-size="sm" id="vp-cmd" type="button"><i class="on-icon on-icon-search" aria-hidden="true"></i> Command Palette (Ctrl+K)</button>
          <button class="on-btn" data-size="sm" id="vp-inspector" type="button"><i class="on-icon on-icon-shield-check" aria-hidden="true"></i> Outgoing Requests</button>
          <button class="on-btn" data-size="sm" id="vp-settings" type="button"><i class="on-icon on-icon-settings" aria-hidden="true"></i> Settings</button>
        </div>
        <p class="on-muted on-text-xs" style="margin:0">Running in browser preview mode. Use the toolbar above, <kbd class="on-kbd">⋮</kbd> menu, or <kbd class="on-kbd">Ctrl+K</kbd> to test every Oniya Core surface.</p>
      </div>
    </main>
  </div>

  <div class="popup-layer">
    <iframe id="menu-frame" class="popup-frame" src="/menu.html" title="Menu"></iframe>
    <iframe id="settings-frame" class="popup-frame" src="/settings.html" title="Settings"></iframe>
    <iframe id="inspector-frame" class="popup-frame" src="/inspector.html" title="Outgoing Requests"></iframe>
    <iframe id="cmd-frame" class="popup-frame" src="/cmd.html" title="Command Palette"></iframe>
  </div>

  <script>
    const shell = document.getElementById("shell");
    const chromeFrame = document.getElementById("chrome-frame");
    const menuFrame = document.getElementById("menu-frame");
    const settingsFrame = document.getElementById("settings-frame");
    const inspectorFrame = document.getElementById("inspector-frame");
    const cmdFrame = document.getElementById("cmd-frame");
    const vpUrl = document.getElementById("vp-url");

    const PALETTES = new Set(["blue", "emerald", "violet", "rose", "amber"]);
    function applyThemeToDoc(doc, p) {
      if (!doc || !doc.documentElement) return;
      doc.documentElement.setAttribute("data-on-theme", p.dark ? "dark" : "light");
      doc.documentElement.setAttribute("data-accent", p.accent || "none");
      if (PALETTES.has(p.accent)) doc.documentElement.setAttribute("data-on-palette", p.accent);
      else doc.documentElement.removeAttribute("data-on-palette");
    }

    function applyPrefs(p) {
      applyThemeToDoc(document, p);
      const isVert = p.layout === "vertical" || p.position === "left" || p.position === "right";
      const isSingle = p.layout === "single" && !isVert;
      if (isVert) {
        shell.style.flexDirection = p.position === "right" ? "row-reverse" : "row";
        chromeFrame.style.width = "240px";
        chromeFrame.style.height = "100%";
        chromeFrame.style.flex = "0 0 240px";
        menuFrame.style.top = "44px";
        menuFrame.style.bottom = "auto";
        menuFrame.style.left = p.position === "right" ? "auto" : "246px";
        menuFrame.style.right = p.position === "right" ? "246px" : "auto";
      } else {
        const h = isSingle ? "38px" : "78px";
        shell.style.flexDirection = p.position === "bottom" ? "column-reverse" : "column";
        chromeFrame.style.width = "100%";
        chromeFrame.style.height = h;
        chromeFrame.style.flex = "0 0 " + h;
        menuFrame.style.top = p.position === "bottom" ? "auto" : (isSingle ? "44px" : "82px");
        menuFrame.style.bottom = p.position === "bottom" ? (isSingle ? "44px" : "82px") : "auto";
        menuFrame.style.left = "auto";
        menuFrame.style.right = "12px";
      }

      const cWin = chromeFrame.contentWindow;
      if (cWin && cWin.document && cWin.document.body) {
        applyThemeToDoc(cWin.document, p);
        cWin.document.body.classList.toggle("raycast", isSingle);
        cWin.document.body.classList.toggle("vertical", isVert);
        cWin.document.body.classList.toggle("hide-pill", !p.showPill);
        cWin.__applyPrefs && cWin.__applyPrefs(p);
      }
      for (const f of [menuFrame, settingsFrame, inspectorFrame, cmdFrame]) {
        if (f.contentWindow && f.contentWindow.document) applyThemeToDoc(f.contentWindow.document, p);
      }
    }

    function togglePopup(frame, open) {
      for (const f of [menuFrame, settingsFrame, inspectorFrame, cmdFrame]) {
        if (f !== frame) f.classList.remove("open");
      }
      frame.classList.toggle("open", open);
      if (open && frame === menuFrame && frame.contentWindow?.__refreshMenu) frame.contentWindow.__refreshMenu();
      if (open && frame === inspectorFrame && frame.contentWindow?.__setInspectorVisible) frame.contentWindow.__setInspectorVisible(true);
      if (open && frame === cmdFrame && frame.contentWindow?.__openCmd) frame.contentWindow.__openCmd();
    }

    const es = new EventSource("/api/stream");
    es.addEventListener("prefs", (e) => { try { applyPrefs(JSON.parse(e.data)); } catch {} });
    es.addEventListener("tabs", (e) => {
      try {
        const list = JSON.parse(e.data);
        const active = list.find((t) => t.active);
        if (active) vpUrl.textContent = "Active tab: " + (active.url || active.title);
      } catch {}
    });
    es.addEventListener("action", (e) => {
      try {
        const { cmd } = JSON.parse(e.data);
        if (cmd === "toggle_menu") {
          const open = !settingsFrame.classList.contains("open");
          togglePopup(settingsFrame, open);
          if (open && settingsFrame.contentWindow?.__refreshSettings) settingsFrame.contentWindow.__refreshSettings();
        }
        if (cmd === "close_menu") togglePopup(menuFrame, false);
        if (cmd === "open_settings") togglePopup(settingsFrame, true);
        if (cmd === "close_settings") togglePopup(settingsFrame, false);
        if (cmd === "open_inspector") togglePopup(inspectorFrame, true);
        if (cmd === "close_inspector") togglePopup(inspectorFrame, false);
        if (cmd === "open_cmd") togglePopup(cmdFrame, true);
        if (cmd === "close_cmd") togglePopup(cmdFrame, false);
      } catch {}
    });

    chromeFrame.addEventListener("load", () => fetch("/api/prefs").then((r) => r.json()).then(applyPrefs).catch(() => {}));
    document.getElementById("vp-cmd").addEventListener("click", (e) => { e.stopPropagation(); togglePopup(cmdFrame, true); });
    document.getElementById("vp-inspector").addEventListener("click", (e) => { e.stopPropagation(); togglePopup(inspectorFrame, true); });
    document.getElementById("vp-settings").addEventListener("click", (e) => { e.stopPropagation(); togglePopup(settingsFrame, true); });
    document.getElementById("viewport").addEventListener("click", () => {
      for (const f of [menuFrame, settingsFrame, inspectorFrame, cmdFrame]) f.classList.remove("open");
    });
    window.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        togglePopup(cmdFrame, !cmdFrame.classList.contains("open"));
      } else if (e.key === "Escape") {
        for (const f of [menuFrame, settingsFrame, inspectorFrame, cmdFrame]) f.classList.remove("open");
      }
    });
    fetch("/api/prefs").then((r) => r.json()).then(applyPrefs).catch(() => {});
  </script>
</body>
</html>`;

const server = http.createServer(async (req, res) => {
  const url = new URL(req.url || "/", `http://localhost:${port}`);
  const { pathname } = url;

  if (pathname === "/" || pathname === "/ui" || pathname === "/ui/") {
    res.writeHead(200, { "content-type": "text/html; charset=utf-8" });
    res.end(previewHtml);
    return;
  }

  if (pathname === "/api/stream") {
    res.writeHead(200, {
      "content-type": "text/event-stream; charset=utf-8",
      "cache-control": "no-cache",
      connection: "keep-alive",
    });
    sseClients.add(res);
    res.write(`event: tabs\ndata: ${JSON.stringify(tabs)}\n\n`);
    const timer = setInterval(() => res.write(": keepalive\n\n"), 15000);
    req.on("close", () => { clearInterval(timer); sseClients.delete(res); });
    return;
  }

  if (pathname === "/api/prefs") {
    if (req.method === "GET") return json(res, prefs);
    if (req.method === "POST") {
      try { prefs = { ...prefs, ...JSON.parse((await readBody(req)) || "{}") }; } catch {}
      broadcast("prefs", prefs);
      return json(res, prefs);
    }
  }

  if (pathname === "/api/tabs") return json(res, tabs);
  if (pathname === "/api/tabs/new" && req.method === "POST") {
    let body = {};
    try { body = JSON.parse((await readBody(req)) || "{}"); } catch {}
    const id = `tab-${Date.now()}`;
    tabs.forEach((t) => { t.active = false; });
    const targetUrl = body.url || prefs.newTabUrl;
    tabs.push({ id, title: "New Tab", url: targetUrl, active: true });
    broadcast("tabs", tabs);
    await logRequest(targetUrl, "GET", "main_frame");
    return json(res, { id, tabs });
  }
  if (pathname === "/api/tabs/switch" && req.method === "POST") {
    try {
      const { id } = JSON.parse((await readBody(req)) || "{}");
      tabs.forEach((t) => { t.active = t.id === id; });
      broadcast("tabs", tabs);
    } catch {}
    return json(res, tabs);
  }
  if (pathname === "/api/tabs/close" && req.method === "POST") {
    try {
      const { id } = JSON.parse((await readBody(req)) || "{}");
      if (tabs.length > 1) tabs = tabs.filter((t) => t.id !== id);
      if (!tabs.some((t) => t.active) && tabs[0]) tabs[0].active = true;
      broadcast("tabs", tabs);
    } catch {}
    return json(res, tabs);
  }

  if (pathname === "/api/navigate" && req.method === "POST") {
    try {
      const { url: targetUrl } = JSON.parse((await readBody(req)) || "{}");
      const active = tabs.find((t) => t.active);
      if (active && targetUrl) {
        active.url = targetUrl;
        try { active.title = new URL(targetUrl).hostname; } catch { active.title = targetUrl; }
        broadcast("tabs", tabs);
        await logRequest(targetUrl, "GET", "main_frame");
      }
    } catch {}
    return json(res, { ok: true });
  }

  if (pathname === "/api/menu/toggle") {
    broadcast("action", { cmd: "toggle_menu" });
    return json(res, { ok: true });
  }

  if (pathname === "/api/action") {
    const cmd = url.searchParams.get("cmd") || "";
    if (cmd === "toggle_theme") {
      prefs.dark = !prefs.dark;
      broadcast("prefs", prefs);
    } else if (cmd) {
      broadcast("action", { cmd });
    }
    return json(res, { ok: true });
  }

  if (pathname === "/api/modal/move" || pathname === "/api/dpi") {
    return json(res, { ok: true });
  }

  if (pathname.startsWith("/api/")) {
    const body = req.method === "GET" || req.method === "HEAD" ? undefined : await readBody(req);
    const webReq = new Request(url, { method: req.method, headers: req.headers, body });
    const webRes = await api.fetch(webReq);
    const headers = Object.fromEntries(webRes.headers.entries());
    res.writeHead(webRes.status, headers);
    res.end(Buffer.from(await webRes.arrayBuffer()));
    return;
  }

  const rel = pathname.replace(/^\/+/, "").replace(/^ui\//, "");
  const filePath = path.resolve(uiDir, rel);
  if (!filePath.startsWith(uiDir) || !fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
    res.writeHead(404, { "content-type": "text/plain; charset=utf-8" });
    res.end("Not Found");
    return;
  }
  const ext = path.extname(filePath).toLowerCase();
  res.writeHead(200, { "content-type": MIME[ext] || "application/octet-stream" });
  fs.createReadStream(filePath).pipe(res);
});

server.listen(port, "127.0.0.1", () => {
  console.log(`Oniya Browser interactive preview running at http://127.0.0.1:${port}/`);
});
