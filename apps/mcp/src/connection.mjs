import { createConnection } from "node:net";

const MAX_RESPONSE_BYTES = 32 * 1024 * 1024;

// One request per connection. Mutations are never retried after a lost response.
export function callDesktop(request, env = process.env) {
  const port = Number(env.HELDENPROGRAMM_MCP_PORT);
  const token = env.HELDENPROGRAMM_MCP_TOKEN;
  if (!Number.isInteger(port) || port < 1 || port > 65535 || !token) {
    return Promise.reject(
      new Error("Die lokale KI-Verbindung ist nicht eingerichtet."),
    );
  }
  return new Promise((resolve, reject) => {
    const socket = createConnection({ host: "127.0.0.1", port });
    const chunks = [];
    let size = 0;
    const fail = (error) => {
      socket.destroy();
      reject(error);
    };
    socket.setTimeout(30_000, () =>
      fail(
        new Error(
          "Die Anwendung antwortet nicht. Bitte den Helden erneut lesen.",
        ),
      ),
    );
    socket.on("error", () =>
      fail(
        new Error(
          "Die KI-Verbindung ist getrennt. Bitte im Heldenprogramm neu verbinden.",
        ),
      ),
    );
    socket.on("connect", () =>
      socket.write(`${JSON.stringify({ ...request, token })}\n`),
    );
    socket.on("data", (chunk) => {
      size += chunk.length;
      if (size > MAX_RESPONSE_BYTES) {
        fail(new Error("Die Antwort der Anwendung ist zu groß."));
        return;
      }
      chunks.push(chunk);
    });
    socket.on("end", () => {
      socket.destroy();
      try {
        resolve(JSON.parse(Buffer.concat(chunks).toString("utf8")));
      } catch {
        reject(
          new Error(
            "Die Antwort ist unvollständig. Bitte den Helden erneut lesen.",
          ),
        );
      }
    });
  });
}
