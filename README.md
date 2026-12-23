# Oniya Browser — Ephemeral WebGPU Chromium (Rust + CEF + Oniya)

A privacy-first, **WebGPU-accelerated** standalone Chromium browser built with **Rust + CEF 158 (`tauri-apps/cef-rs`)** and **Oniya Core v0.7.5**.

## Core Guarantees
- **Zero History:** No browsing history is recorded or written to disk.
- **No Persisted Cookies:** Dedicated temporary CEF `RootCache`/`Cache` directory wiped completely on exit (`persist_session_cookies = 0`).
- **Ephemeral `localStorage`:** Works normally while open, automatically deleted on exit.
- **WebGPU & GPU Accelerated (Toggleable):** Enabled by default (`--enable-unsafe-webgpu`, `--ignore-gpu-blocklist`, `--enable-gpu-rasterization`, `--disable-gpu-sandbox`), toggleable in Settings (applies on restart).
- **Live Outgoing Request Inspector:** Intercepts outgoing requests directly in Rust (`ResourceRequestHandler`) with per-tab filtering, one-click domain blocking, and JSON export.
- **Oniya Core UI:** Frameless window with 2-Row, Single Bar, and collapsible Vertical Tabs layouts, pixel-anchored `⋮` menu, Settings (`OniyaSelect`), and `Ctrl+K` Command Palette (`.on-cmd`).

## Supported Targets (MIT Licensed)
- Windows (`aarch64-pc-windows-msvc`, `x86_64-pc-windows-msvc`)
- macOS (`aarch64-apple-darwin`)
- Linux (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`)

## Local Development
```bash
# Build UI & run UI/API tests
node scripts/build.mjs
node --test test/ui.test.mjs

# Build native desktop binary (requires CMake, Ninja, MSVC/Clang on Windows ARM64)
cargo build --release
```
*(CI/release workflows in `.github/workflows/` build and bundle cross-platform archives automatically.)*
