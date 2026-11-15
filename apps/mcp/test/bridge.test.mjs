import assert from "node:assert/strict";
import { createServer } from "node:net";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { callDesktop } from "../src/connection.mjs";

test("SDK-Client und gebündelter Adapter reichen alle drei Werkzeuge unverändert weiter", async () => {
  const calls = [];
  const server = createServer((socket) => {
    let bytes = "";
    socket.setEncoding("utf8");
    socket.on("data", (chunk) => {
      bytes += chunk;
      if (!bytes.endsWith("\n")) return;
      const request = JSON.parse(bytes);
      assert.equal(request.token, "test-token");
      calls.push(request);
      socket.end(
        `${JSON.stringify(
          request.methode === "werkzeuge"
            ? {
                tools: [
                  "held_lesen",
                  "aenderung_pruefen",
                  "aenderung_uebernehmen",
                ].map((name) => ({
                  name,
                  inputSchema: { type: "object" },
                })),
              }
            : {
                content: [
                  { type: "text", text: "Antwort aus der laufenden Sitzung" },
                ],
                structuredContent: {
                  name: request.name,
                  argumente: request.argumente,
                },
                isError: false,
              },
        )}\n`,
      );
    });
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const client = new Client({ name: "mcp-abnahme", version: "0.1.0" });
  try {
    await client.connect(
      new StdioClientTransport({
        command: process.execPath,
        args: [
          fileURLToPath(
            new URL(
              "../../desktop/src-tauri/mcp-resources/heldenprogramm-mcp.cjs",
              import.meta.url,
            ),
          ),
        ],
        env: {
          HELDENPROGRAMM_MCP_PORT: String(server.address().port),
          HELDENPROGRAMM_MCP_TOKEN: "test-token",
        },
      }),
    );
    const tools = await client.listTools();
    assert.deepEqual(
      tools.tools.map((tool) => tool.name),
      ["held_lesen", "aenderung_pruefen", "aenderung_uebernehmen"],
    );
    for (const tool of tools.tools) {
      const args =
        tool.name === "held_lesen"
          ? {}
          : { pruefwert: "äöü", revision: "18446744073709551615" };
      const result = await client.callTool({
        name: tool.name,
        arguments: args,
      });
      assert.deepEqual(result.structuredContent, {
        name: tool.name,
        argumente: args,
      });
    }
    assert.equal(calls.length, 4);
  } finally {
    await client.close();
    await new Promise((resolve) => server.close(resolve));
  }
});

test("fehlende Verbindung wird verständlich abgewiesen", async () => {
  await assert.rejects(callDesktop({}, {}), /nicht eingerichtet/);
  await assert.rejects(
    callDesktop(
      {},
      { HELDENPROGRAMM_MCP_PORT: "65536", HELDENPROGRAMM_MCP_TOKEN: "x" },
    ),
    /nicht eingerichtet/,
  );
});
