import assert from "node:assert/strict";
import path from "node:path";
import { browser, $ } from "@wdio/globals";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

describe("MCP in der Windows-Anwendung", () => {
  it("liest, prÃ¼ft und Ã¼bernimmt am sichtbaren Helden und erhÃ¤lt offene Formulare", async () => {
    await $(".wizard-form label:first-child input").waitForExist({
      timeout: 30_000,
    });
    await $(".ki-steuerung summary").click();
    await $("button=KI-Steuerung aktivieren").click();
    const field = $(".ki-steuerung textarea");
    await field.waitForExist();
    const config = JSON.parse(await field.getValue()).mcpServers.heldenprogramm;
    const client = new Client({
      name: "windows-mcp-abnahme",
      version: "0.1.0",
    });
    try {
      await client.connect(
        new StdioClientTransport({ ...config, command: process.execPath }),
      );
      const tools = await client.listTools();
      assert.deepEqual(
        tools.tools.map((tool) => tool.name),
        ["held_lesen", "aenderung_pruefen", "aenderung_uebernehmen"],
      );
      const call = async (name, args = {}) => {
        const result = await client.callTool({ name, arguments: args });
        assert.equal(result.isError, false, JSON.stringify(result));
        return result.structuredContent;
      };
      const vorher = await call("held_lesen");
      const pruefe = async (rolle) => {
        const stand = await call("held_lesen");
        return call("aenderung_pruefen", {
          basisrevision: stand.snapshot.sitzungsrevision,
          aenderung: {
            schritt: "konzept",
            rolle,
            geschlecht: "divers",
            notizen: null,
          },
        });
      };
      const pruefung = await pruefe("MCP-Windows-PrÃ¼fheld");
      assert.deepEqual(await call("held_lesen"), vorher);
      assert.notEqual(
        await $(".wizard-form label:first-child input").getValue(),
        "MCP-Windows-PrÃ¼fheld",
      );
      await call("aenderung_uebernehmen", {
        pruefung_id: pruefung.pruefung_id,
      });
      await browser.waitUntil(
        async () =>
          (await $(".wizard-form label:first-child input").getValue()) ===
          "MCP-Windows-PrÃ¼fheld",
      );
      const zweite = await pruefe("Zweiter KI-Stand");
      await $(".wizard-form label:first-child input").setValue(
        "Mein offener Entwurf",
      );
      await call("aenderung_uebernehmen", { pruefung_id: zweite.pruefung_id });
      await $("button=Formular auf aktuellen Stand setzen").waitForExist();
      assert.equal(
        await $(".wizard-form label:first-child input").getValue(),
        "Mein offener Entwurf",
      );
      await browser.saveScreenshot(
        path.join(
          process.env.HELDENPROGRAMM_E2E_TEMP,
          "mcp-formularkonflikt.png",
        ),
      );
      await $("button=Formular auf aktuellen Stand setzen").click();
      assert.equal(
        await $(".wizard-form label:first-child input").getValue(),
        "Zweiter KI-Stand",
      );
      await $("button=KI-Verbindung trennen").click();
      const getrennt = await client.callTool({
        name: "held_lesen",
        arguments: {},
      });
      assert.equal(getrennt.isError, true);
      await browser.saveScreenshot(
        path.join(process.env.HELDENPROGRAMM_E2E_TEMP, "mcp-abschluss.png"),
      );
    } finally {
      await client.close();
    }
  });
});
