<div align="center">

# Oniya Browser

**Ephemeral, WebGPU-accelerated Chromium browser built with Rust + CEF 158 and Oniya Core.**

[![Release](https://img.shields.io/github/v/release/oniya-labs/oniya-browser?color=2563eb)](https://github.com/oniya-labs/oniya-browser/releases)
[![CI](https://github.com/oniya-labs/oniya-browser/actions/workflows/ci.yml/badge.svg)](https://github.com/oniya-labs/oniya-browser/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

<br /><br />
<img src="docs/screenshot.png" alt="Oniya Browser with Vertical Tabs" width="100%" />

</div>

---

## Core Guarantees
- **Zero History:** No browsing history is recorded or written to disk.
- **No Persisted Cookies:** Dedicated temporary CEF `RootCache`/`Cache` directory wiped automatically on exit (`persist_session_cookies = 0`).
- **Ephemeral `localStorage`:** Works normally during your session and is deleted on exit.
- **100% Offline Browser Chrome:** Oniya Core CSS, OKLCH themes, Duotone icons, `DM Sans` fonts, and JS are bundled locally in `ui/assets/` (`rust-embed`) with zero external chrome network requests.
- **WebGPU & GPU Accelerated:** Enabled by default (`--enable-unsafe-webgpu`, `--ignore-gpu-blocklist`, `--enable-gpu-rasterization`, `--disable-gpu-sandbox`) and toggleable in Settings. **Requires a hardware GPU and driver** — on WSLg or headless/VM environments where `/dev/dri` is absent, Oniya automatically falls back to software rendering (`--disable-gpu`, where WebGPU is unavailable).

## Features
- **4 Chrome Layouts:**
  - **Vertical Tabs** *(default)* — collapsible sidebar (`Left` / `Right`) with popup URL/Command Palette input.
  - **Dock & Floating Dock** — centered macOS/Windows-style dock (`Top` / `Bottom`), or **Floating Dock** over the webpage with top whitespace, glassy backdrop, and a **collapsible, draggable mini-pill** showing favicon, tab count, and quick next-tab switcher.
  - **Single Bar** & **2-Row** — compact or classic top/bottom toolbars.
- **Appearance & Typography:**
  - **Light** *(default)* & **Dark** themes with **Match Webpage Theme** toggle and 5 OKLCH accent palettes (`Blue`, `Emerald`, `Violet`, `Rose`, `Amber`).
  - **Unified Scale (`100%`–`200%`):** Zooms browser chrome and webpages together.
  - **Force Webpage Font:** Pick curated **Google Fonts** (`DM Sans`, `Inter`, `Plus Jakarta Sans`, `Space Grotesk`, `JetBrains Mono`, `Playfair Display`), system stacks, or any custom Google Font name.
- **Command Palette (`Ctrl+K` / Double-Click Tab Bar):** Search, navigate, switch tabs, or run commands from a floating palette (with URL prefill from the address bar or Open Tabs first from the mini-pill).
- **Live Outgoing Request Inspector:** Intercepts outgoing requests in Rust (`ResourceRequestHandler`) with per-tab filtering, one-click domain blocking, and JSON export.
- **Connection & Certificate Details:** Click the address bar padlock to inspect live TLS version (`TLS 1.3` / `1.2` / `QUIC`), certificate status, subject, issuer, and validity dates.
- **Default Search:** DuckDuckGo Lite (`https://lite.duckduckgo.com/lite/`), switchable in Settings.

## Oniya Core Showcase Architecture
- **Markdown UI (`src/*.oniya.md`):** [settings.oniya.md](src/settings.oniya.md), [inspector.oniya.md](src/inspector.oniya.md), [cmd.oniya.md](src/cmd.oniya.md), and [menu.oniya.md](src/menu.oniya.md) compile via `renderMarkdown()` into `ui/*.html`.
- **Markdown API (`src/api.oniya.md`):** Compiles into [ui/api.js](ui/api.js), [ui/client.js](ui/client.js), and [ui/openapi.json](ui/openapi.json), validated by `test/ui.test.mjs`.
- **OKLCH Themes & Duotone Icons:** Powered by `oniya-themes.css` and `oniya-icons-full-duotone.css`.

## Quick Install (Linux / macOS / WSL)

```bash
curl -fsSL https://raw.githubusercontent.com/oniya-labs/oniya-browser/main/install.sh | bash
```

Portable archives for Windows (`x64`, `arm64`), Linux (`x64`, `arm64`), and macOS (`arm64`) are also published on the [Releases](https://github.com/oniya-labs/oniya-browser/releases) page.

## Local Development

```bash
# Build Markdown UI + API & run manifest validation + API tests
# (expects sibling ../core checkout of oniya-labs/core)
node scripts/build.mjs
node --test test/ui.test.mjs

# Fast browser-only UI + API preview (no CEF build required)
node scripts/preview.mjs

# Build native desktop binary (requires CMake, Ninja, and platform CEF deps)
cargo build --release
```

## License

[MIT](LICENSE)
