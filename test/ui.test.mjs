import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const uiDir = path.resolve(__dirname, "..", "ui");

const { default: api } = await import(pathToFileURL(path.join(uiDir, "api.js")).href);
const { createClient } = await import(pathToFileURL(path.join(uiDir, "client.js")).href);

test("Oniya Browser UI & Inspector API compile and handle blocklist + navigation", async () => {
  const originalFetch = globalThis.fetch;
  globalThis.fetch = (input, init) => api.fetch(new Request(new URL(input, "http://localhost"), init));

  try {
    const client = createClient("http://localhost");
    const health = await client.getHealth();
    assert.equal(health.ephemeral, true);
    assert.equal(health.webgpu, true);

    const added = await client.createBlocklist({ domain: "tracker.example.com" });
    assert.equal(added.domain, "tracker.example.com");

    const list = await client.getBlocklist();
    assert.equal(list.length, 1);

    await client.deleteBlocklistById(added.id);
    assert.equal((await client.getBlocklist()).length, 0);

    const html = fs.readFileSync(path.join(uiDir, "index.html"), "utf8");
    const inspector = fs.readFileSync(path.join(uiDir, "inspector.html"), "utf8");
    assert.ok(html.includes("DM+Sans"));
    assert.ok(html.includes("url-input"));
    assert.ok(inspector.includes("req-table"));
    assert.ok(inspector.includes("Outgoing Requests"));
  } finally {
    globalThis.fetch = originalFetch;
  }
});
