# Oniya Browser — Ephemeral WebGPU Chromium (Rust + CEF + Oniya Core)

A privacy-first, **WebGPU-accelerated** standalone Chromium browser built with **Rust + CEF 158 (`cef-rs`)** and **Oniya Core v0.7.5** (Markdown UI, Markdown API, OKLCH themes/palettes, and zero-dependency local assets).

## Core Guarantees
- **Zero History:** No browsing history is recorded or written to disk.
- **No Persisted Cookies:** Dedicated temporary CEF `RootCache`/`Cache` directory wiped completely on exit (`persist_session_cookies = 0`).
- **Ephemeral `localStorage`:** Works normally while open, automatically deleted on exit.
- **100% Offline Browser Chrome:** All Oniya Core CSS, themes, icons, and JS are bundled locally in `ui/assets/` with zero external font or CDN requests.
- **WebGPU & GPU Accelerated (Toggleable):** Enabled by default (`--enable-unsafe-webgpu`, `--ignore-gpu-blocklist`, `--enable-gpu-rasterization`, `--disable-gpu-sandbox`), toggleable in Settings (applies on restart).
- **Live Outgoing Request Inspector:** Intercepts outgoing requests directly in Rust (`ResourceRequestHandler`) with per-tab filtering, one-click domain blocking, and JSON export.

## Oniya Core Showcase Architecture
- **Markdown UI (`src/*.oniya.md`):** [menu.oniya.md](src/menu.oniya.md), [settings.oniya.md](src/settings.oniya.md), [inspector.oniya.md](src/inspector.oniya.md), and [cmd.oniya.md](src/cmd.oniya.md) compile via `renderMarkdown()` into `ui/*.html`.
- **Markdown API (`src/api.oniya.md`):** Compiles into [ui/api.js](ui/api.js), [ui/client.js](ui/client.js), and [ui/openapi.json](ui/openapi.json), and runs natively in `oniya dev` or `scripts/preview.mjs`.
- **OKLCH Themes & Palettes:** Driven by `oniya-themes.css`, `data-on-theme` (`dark`/`light`), and `data-on-palette` (`blue`, `emerald`, `violet`, `rose`, `amber`).
- **Browser Chrome (`ui/index.html`):** Frameless window with 2-Row, Single Bar, and collapsible Vertical Tabs layouts, pixel-anchored `⋮` menu, and `Ctrl+K` Command Palette.

## Supported Targets (MIT Licensed)
- Windows (`x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`)
- macOS (`aarch64-apple-darwin`)
- Linux (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`)

## Local Development

```bash
# Build Markdown UI + API & run manifest validation + API tests
# (expects sibling ../core checkout of oniya-labs/core)
node scripts/build.mjs
node --test test/ui.test.mjs

# Optional: validate UI classes with the Go Oniya CLI
oniya validate ui

# Fast browser-only UI + API preview (no CEF build required)
node scripts/preview.mjs
```

### Native Binary & Dev Mode (`ONIYA_UI_DIR`)
```bash
# Build native desktop binary (requires CMake, Ninja, and platform CEF deps)
cargo build --release
```

To iterate on UI without rebuilding Rust/CEF, point `ONIYA_UI_DIR` at your local `ui/` directory when launching a portable `oniya-browser-rs` binary:
```powershell
$env:ONIYA_UI_DIR = "C:\path\to\oniya-browser\ui"
.\oniya-browser-rs.exe
```
*(CI/release workflows in `.github/workflows/` build and bundle cross-platform portable archives automatically.)*
