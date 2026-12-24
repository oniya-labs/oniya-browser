import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { validateMarkup } from "../../core/packages/ui/index.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const uiDir = path.resolve(__dirname, "..", "ui");
const manifest = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "core", "embed", "manifest.json"), "utf8"));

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
    assert.ok(html.includes("url-input"));
    assert.ok(inspector.includes("req-table"));
    assert.ok(inspector.includes("Outgoing Requests"));

    for (const file of ["index.html", "menu.html", "inspector.html", "settings.html", "cmd.html"]) {
      const content = fs.readFileSync(path.join(uiDir, file), "utf8");
      assert.ok(!content.includes("fonts.googleapis.com"), `${file} must not leak external font requests`);
      assert.ok(content.includes("./assets/oniya.css"), `${file} must load oniya.css`);
      assert.ok(content.includes("./assets/oniya-themes.css"), `${file} must load oniya-themes.css`);
      assert.ok(content.includes("./assets/oniya-icons-full-duotone.css"), `${file} must load oniya-icons-full-duotone.css`);
      assert.ok(content.includes("./assets/oniya.js"), `${file} must load oniya.js`);
      const check = validateMarkup(content, manifest);
      const nonIconIssues = check.issues.filter((i) => !i.message.includes('"on-icon'));
      assert.deepEqual(nonIconIssues, [], `${file} has unknown Oniya classes: ${JSON.stringify(nonIconIssues)}`);
    }
  } finally {
    globalThis.fetch = originalFetch;
  }
});
