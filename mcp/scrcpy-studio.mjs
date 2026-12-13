#!/usr/bin/env node
/*
 * Scrcpy Studio - stdio MCP bridge.
 *
 * Exposes the running Scrcpy Studio GUI as an MCP server. All tools are implemented by the app
 * itself (see src/api.rs); this script only forwards JSON-RPC lines between stdio and the app's
 * authenticated loopback endpoint /mcp.
 *
 * Usage (MCP client config):
 *   command: node
 *   args: ["C:\\Users\\<you>\\AppData\\Roaming\\ScrcpyStudio\\mcp\\scrcpy-studio.mjs"]
 *
 * Requires Node.js 14+ (no npm packages).
 */
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import http from "node:http";
import readline from "node:readline";

const apiFile =
  process.env.SCRCPY_STUDIO_API_FILE ||
  path.join(
    process.env.APPDATA || path.join(os.homedir(), "AppData", "Roaming"),
    "ScrcpyStudio",
    "api.json"
  );

function loadApi() {
  try {
    const raw = fs.readFileSync(apiFile, "utf8");
    const api = JSON.parse(raw);
    if (!api) return null;
    if (api.enabled === false) return { disabled: true };
    if (!api.port || !api.token) return null;
    return api;
  } catch {
    return null;
  }
}

function post(api, body) {
  return new Promise((resolve, reject) => {
    const data = Buffer.from(body, "utf8");
    const req = http.request(
      {
        host: "127.0.0.1",
        port: api.port,
        path: "/mcp",
        method: "POST",
        timeout: 60000,
        headers: {
          "content-type": "application/json",
          "content-length": data.length,
          authorization: `Bearer ${api.token}`,
        },
      },
      (res) => {
        const chunks = [];
        res.on("data", (c) => chunks.push(c));
        res.on("end", () =>
          resolve({ status: res.statusCode, body: Buffer.concat(chunks).toString("utf8") })
        );
      }
    );
    req.on("timeout", () => req.destroy(new Error("request timed out")));
    req.on("error", reject);
    req.write(data);
    req.end();
  });
}

function emit(obj) {
  process.stdout.write(JSON.stringify(obj) + "\n");
}

function errorFor(msg, text) {
  if (msg && msg.id !== undefined && msg.id !== null) {
    emit({ jsonrpc: "2.0", id: msg.id, error: { code: -32000, message: text } });
  }
}

const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });

for await (const line of rl) {
  const text = line.trim();
  if (!text) continue;

  let msg;
  try {
    msg = JSON.parse(text);
  } catch {
    emit({ jsonrpc: "2.0", id: null, error: { code: -32700, message: "parse error" } });
    continue;
  }
  if (!msg || typeof msg !== "object") continue;

  // Notifications never get a response; the app does not need them.
  if (typeof msg.method === "string" && msg.method.startsWith("notifications/")) continue;

  const api = loadApi();
  if (!api) {
    errorFor(
      msg,
      `Scrcpy Studio is not running (could not read ${apiFile}). Launch ScrcpyStudio.exe and try again.`
    );
    continue;
  }
  if (api.disabled) {
    errorFor(
      msg,
      "MCP is disabled in Scrcpy Studio. Enable it in Settings → MCP."
    );
    continue;
  }

  try {
    const res = await post(api, JSON.stringify(msg));
    const body = (res.body || "").trim();
    if (body) {
      process.stdout.write(body + "\n");
    } else {
      errorFor(msg, `Scrcpy Studio returned an empty response (HTTP ${res.status}).`);
    }
  } catch (e) {
    // One retry covers the moment the app has just started its listener.
    try {
      await new Promise((r) => setTimeout(r, 250));
      const res = await post(api, JSON.stringify(msg));
      const body = (res.body || "").trim();
      if (body) {
        process.stdout.write(body + "\n");
      } else {
        errorFor(msg, `Scrcpy Studio returned an empty response (HTTP ${res.status}).`);
      }
    } catch (e2) {
      errorFor(msg, `Cannot reach Scrcpy Studio on 127.0.0.1:${api.port}: ${e2.message}`);
    }
  }
}
