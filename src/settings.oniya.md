---
title: Settings
theme: dark
---

:::between id="s-head"
:::row
:::icon name="settings" size="15px"
**Browser Settings**
:::
:::button id="s-close" variant="ghost" size="sm" icon="x" label=""
:::

:::card id="s-layout-card" title="Layout & Position"
:::between
**Toolbar Layout**
:::row id="seg-layout"
:::button variant="ghost" size="sm" label="2-Row"
:::button variant="ghost" size="sm" label="Single Bar"
:::button variant="ghost" size="sm" label="Vertical Tabs"
:::
:::
:::between
**Bar Position**
:::row id="seg-position"
:::button variant="ghost" size="sm" label="Top"
:::button variant="ghost" size="sm" label="Bottom"
:::button variant="ghost" size="sm" label="Left"
:::button variant="ghost" size="sm" label="Right"
:::
:::
:::

:::card id="s-appearance-card" title="Appearance"
:::between
**Theme**
:::row id="seg-theme"
:::button variant="ghost" size="sm" label="Dark"
:::button variant="ghost" size="sm" label="Light"
:::
:::
:::between
**Accent Color**
:::mount id="seg-accent"
:::
:::switch id="chk-pill" name="showPill" label="Show Ephemeral Pill (Display badge inside address bar)"
:::

:::card id="s-privacy-card" title="Defaults & Privacy"
:::between
**Search Engine**
:::select id="sel-search" name="searchEngine" options="duckduckgo:DuckDuckGo,brave:Brave Search,google:Google"
:::
:::between
**New Tab URL**
:::input id="inp-newtab" name="newTabUrl" placeholder="https://duckduckgo.com"
:::
:::switch id="chk-webgpu" name="webgpu" label="Hardware WebGPU (Zero history · Applies on restart)"
:::
