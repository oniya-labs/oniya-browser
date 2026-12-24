---
title: Oniya Browser API
version: 0.5.3
rate: 120
---

# Oniya Browser Local Control & Inspector API

:::endpoint method="GET" path="/api/health" response='{"ok":true,"ephemeral":true,"webgpu":true,"version":"0.5.3"}' summary="Browser session health & privacy flags"

:::endpoint method="GET" path="/api/requests" store="requests" summary="List intercepted outgoing requests (supports ?type=script&domain=example.com)"

:::endpoint method="POST" path="/api/requests/clear" response='{"cleared":true}' summary="Clear current request log"

:::endpoint method="GET" path="/api/blocklist" store="blocklist" summary="List blocked domains"

:::endpoint method="POST" path="/api/blocklist" store="blocklist" required="domain" summary="Add a domain to the live blocker"

:::endpoint method="DELETE" path="/api/blocklist/:id" store="blocklist" summary="Remove a domain from the blocklist"

:::endpoint method="POST" path="/api/navigate" required="url" response='{"ok":true}' summary="Navigate active CEF browser viewport to URL"
