---
title: Outgoing Requests
theme: dark
---

:::between id="m-head"
:::row
:::icon name="shield-check" size="15px"
**Outgoing Requests**
:::badge id="req-count" variant="accent" label="0"
:::badge id="site-badge" label="Current Tab"
:::
:::row
:::button id="scope-btn" variant="ghost" size="sm" label="All Tabs"
:::button id="export-btn" variant="ghost" size="sm" label="Export"
:::button id="clear-btn" variant="ghost" size="sm" label="Clear"
:::button id="close-btn" variant="ghost" size="sm" icon="x" label=""
:::
:::

:::between id="m-toolbar"
:::row id="type-chips"
:::button variant="ghost" size="sm" label="All"
:::button variant="ghost" size="sm" label="Doc"
:::button variant="ghost" size="sm" label="XHR"
:::button variant="ghost" size="sm" label="JS"
:::button variant="ghost" size="sm" label="CSS"
:::button variant="ghost" size="sm" label="Img"
:::button variant="ghost" size="sm" label="Blocked"
:::
:::input id="req-search" name="reqSearch" placeholder="Filter URL or domain..."
:::

:::mount id="m-body"

:::between id="m-foot"
:::mount id="blocklist-chips" placeholder="No blocked domains"
:::row id="block-form"
:::input id="block-input" name="domain" placeholder="Block domain (e.g. doubleclick.net)" required="true"
:::button id="block-submit" variant="danger" size="sm" label="Block"
:::
:::
