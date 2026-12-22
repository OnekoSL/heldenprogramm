import { Server } from "@modelcontextprotocol/sdk/server/index.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import {
  CallToolRequestSchema,
  ListToolsRequestSchema,
} from "@modelcontextprotocol/sdk/types.js";
import { callDesktop } from "./connection.mjs";

const server = new Server(
  { name: "heldenprogramm", version: "0.2.0-beta.2" },
  {
    capabilities: { tools: {} },
    instructions:
      "Bearbeite den im Heldenprogramm geöffneten Helden. Lies zuerst held_lesen, prüfe Änderungen mit aenderung_pruefen und übernimm ausschließlich die erhaltene pruefung_id mit aenderung_uebernehmen. Eine Prüfung verändert den Helden nicht. Übernehmen speichert keine Datei. Erfinde keine Katalog-IDs, Würfelwerte oder Spielleiterentscheidungen. Prüfergebnisse können unvollständige oder fachlich ungültige Entwürfe beschreiben; status=bereit bedeutet eine ausgeführte Aktion, keine Regelfreigabe.",
  },
);

server.setRequestHandler(ListToolsRequestSchema, async () => {
  const response = await callDesktop({ methode: "werkzeuge" });
  if (response.isError)
    throw new Error(response.structuredContent.fehler.meldung);
  return response;
});
server.setRequestHandler(CallToolRequestSchema, async ({ params }) => {
  try {
    return await callDesktop({
      methode: "aufruf",
      name: params.name,
      argumente: params.arguments ?? {},
    });
  } catch (error) {
    return { content: [{ type: "text", text: error.message }], isError: true };
  }
});

server.connect(new StdioServerTransport()).catch((error) => {
  process.stderr.write(`${error.message}\n`);
  process.exitCode = 1;
});
process.stdin.on("end", () => void server.close());
