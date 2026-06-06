import express from "express";
import helmet from "helmet";
import morgan from "morgan";
import path from "path";
import { fileURLToPath } from "url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));

const app = express();

const HOST = process.env.HOST || "0.0.0.0";
const PORT = Number(process.env.PORT || 3000);
const API_BASE_URL = (process.env.API_BASE_URL || "http://127.0.0.1:8080").replace(/\/+$/, "");

app.disable("x-powered-by");
app.use(helmet({ contentSecurityPolicy: false }));
app.use(morgan("tiny"));
app.use(express.json({ limit: "1mb" }));
app.use(express.static(path.join(__dirname, "public")));

function backendUrl(pathname) {
  return `${API_BASE_URL}${pathname}`;
}

async function proxyRequest(req, res, pathname) {
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), 10_000);

  try {
    const headers = {};
    if (req.method !== "GET" && req.method !== "HEAD") {
      headers["content-type"] = "application/json";
    }

    const response = await fetch(backendUrl(pathname), {
      method: req.method,
      headers,
      body: req.method === "GET" || req.method === "HEAD" ? undefined : JSON.stringify(req.body ?? {}),
      signal: controller.signal
    });

    const text = await response.text();
    res.status(response.status);

    const contentType = response.headers.get("content-type") || "";
    if (contentType.includes("application/json")) {
      try {
        return res.json(JSON.parse(text));
      } catch (_) {
        return res.type("application/json").send(text);
      }
    }

    return res.type(contentType || "text/plain").send(text);
  } catch (error) {
    const status = error.name === "AbortError" ? 504 : 502;
    return res.status(status).json({
      error: "proxy_error",
      message: `Failed to reach backend at ${API_BASE_URL}`
    });
  } finally {
    clearTimeout(timeout);
  }
}

app.get("/healthz", (_req, res) => {
  res.json({ status: "ok", frontend: "up", backend_base_url: API_BASE_URL });
});

app.get("/api/tasks", (req, res) => proxyRequest(req, res, "/tasks"));
app.get("/api/tasks/:id", (req, res) => proxyRequest(req, res, `/tasks/${req.params.id}`));
app.post("/api/tasks", (req, res) => proxyRequest(req, res, "/tasks"));
app.patch("/api/tasks/:id", (req, res) => proxyRequest(req, res, `/tasks/${req.params.id}`));
app.delete("/api/tasks/:id", (req, res) => proxyRequest(req, res, `/tasks/${req.params.id}`));

app.get("*", (_req, res) => {
  res.sendFile(path.join(__dirname, "public", "index.html"));
});

app.listen(PORT, HOST, () => {
  console.log(`frontend listening on http://${HOST}:${PORT}`);
  console.log(`proxying API requests to ${API_BASE_URL}`);
});
