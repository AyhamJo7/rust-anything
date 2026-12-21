// Stateless, read-only Streamable HTTP. Both transports use this same allowlist.
const versions = ["2025-11-25", "2025-06-18", "2025-03-26"];
const json = (body, status = 200) =>
  Response.json(body, {
    status,
    headers: {
      "cache-control": "no-store",
      "access-control-allow-origin": "*",
    },
  });
const text = (body, type) =>
  new Response(body, {
    headers: {
      "content-type": type + "; charset=utf-8",
      "access-control-allow-origin": "*",
    },
  });
const object = (x) => !!x && typeof x === "object" && !Array.isArray(x);

export function prefersMarkdown(accept = "") {
  let md = 0,
    html = 0;
  for (const item of accept.toLowerCase().split(",")) {
    const [mime, ...params] = item.trim().split(/\s*;\s*/);
    const q = Number(params.find((v) => v.startsWith("q="))?.slice(2) ?? 1);
    if (q > 1 || q < 0 || !Number.isFinite(q)) continue;
    if (mime === "text/markdown") md = q;
    if (mime === "text/html") html = q;
  }
  return md > html;
}

async function parse(request) {
  const reader = request.body?.getReader();
  if (!reader) throw Error();
  const decoder = new TextDecoder();
  let size = 0,
    body = "";
  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.length;
    if (size > 16384) {
      void reader.cancel();
      throw new RangeError();
    }
    body += decoder.decode(value, { stream: true });
  }
  return JSON.parse(body + decoder.decode());
}

async function rpc(req, site, assets) {
  if (req.method !== "POST")
    return new Response(null, { status: 405, headers: { Allow: "POST" } });
  const origin = req.headers.get("Origin");
  if (origin && origin !== site.origin && origin !== new URL(req.url).origin)
    return json({ error: "Origin refused" }, 403);
  if (!/^application\/json(?:;|$)/i.test(req.headers.get("content-type") || ""))
    return json({ error: "Expected JSON" }, 415);
  const version = req.headers.get("mcp-protocol-version");
  if (version && !versions.includes(version))
    return json({ error: "Unsupported version" }, 400);
  let id = null;
  const result = (value) => json({ jsonrpc: "2.0", id, result: value });
  const error = (code, message, status = 200) =>
    json({ jsonrpc: "2.0", id, error: { code, message } }, status);
  let msg;
  try {
    msg = await parse(req);
  } catch (e) {
    return error(
      -32700,
      "Invalid JSON or body too large",
      e instanceof RangeError ? 413 : 400,
    );
  }
  if (!object(msg) || msg.jsonrpc !== "2.0" || typeof msg.method !== "string")
    return error(-32600, "Invalid request", 400);
  if (msg.id === undefined) return new Response(null, { status: 202 });
  if (!["number", "string"].includes(typeof msg.id))
    return error(-32600, "Invalid ID", 400);
  id = msg.id;
  const p = msg.params ?? {};
  if (!object(p)) return error(-32602, "Invalid parameters");
  switch (msg.method) {
    case "initialize":
      return result({
        protocolVersion: versions.includes(p.protocolVersion)
          ? p.protocolVersion
          : versions[0],
        serverInfo: site.serverInfo,
        capabilities: { tools: { listChanged: false } },
      });
    case "ping":
      return result({});
    case "tools/list":
      return result({ tools: site.tools });
    case "tools/call":
      break;
    default:
      return error(-32601, "Unknown method");
  }
  const tool = site.tools.find((t) => t.name === p.name);
  if (!tool) return error(-32602, "Unknown tool");
  const args = p.arguments === undefined ? {} : p.arguments;
  const { properties, required } = tool.inputSchema;
  if (
    !object(args) ||
    required.some((k) => !(k in args)) ||
    Object.entries(args).some(([k, v]) => {
      if (!Object.hasOwn(properties, k)) return true;
      const rule = properties[k];
      return rule.type === "boolean"
        ? typeof v !== "boolean"
        : typeof v !== "string" ||
            !v.trim() ||
            v.length > 160 ||
            (rule.enum && !rule.enum.includes(v));
    })
  )
    return error(-32602, "Check arguments against tools/list");
  const start = Date.now();
  let outcome = "error";
  try {
    const data = await site.call(tool.name, args, assets);
    const value = { source: site.origin, updated: site.updated, ...data };
    outcome = data.results?.length === 0 ? "empty" : "ok";
    return result({
      structuredContent: value,
      content: [{ type: "text", text: JSON.stringify(value) }],
    });
  } catch {
    return result({
      isError: true,
      content: [
        { type: "text", text: "Published data unavailable. Retry later." },
      ],
    });
  } finally {
    console.log(
      JSON.stringify({
        event: "public_tool",
        tool: tool.name,
        outcome,
        ms: Date.now() - start,
      }),
    );
  }
}

const security = {
  "strict-transport-security": "max-age=31536000",
  "x-content-type-options": "nosniff",
  "x-frame-options": "SAMEORIGIN",
  "content-security-policy":
    "frame-ancestors 'self'; base-uri 'self'; object-src 'none'",
  "referrer-policy": "strict-origin-when-cross-origin",
};
const secure = (res) => {
  const out = new Response(res.body, res);
  for (const [name, value] of Object.entries(security))
    out.headers.set(name, value);
  return out;
};

export function createAgent(site) {
  const { origin, paths, tools } = site;
  const links =
    "<" +
    origin +
    '/.well-known/api-catalog>; rel="api-catalog", <' +
    origin +
    '/.well-known/ai-catalog.json>; rel="ai-catalog", <' +
    origin +
    '/.well-known/mcp/server-card.json>; rel="service-desc"; type="application/mcp-server-card+json", <' +
    origin +
    '/llms.txt>; rel="service-doc", <' +
    origin +
    '/.well-known/agent-skills/index.json>; rel="describedby"' +
    (site.a2a
      ? ", <" +
        origin +
        '/.well-known/agent-card.json>; rel="service-desc"; type="application/a2a-agent-card+json"'
      : "");
  const alternates = new Map(
    Object.entries(paths).map(([path, alt]) => [alt, path]),
  );
  async function handle(req, env, next) {
    const url = new URL(req.url),
      path = url.pathname;
    const assets = async (key) => {
      const res = await env.ASSETS.fetch(new URL(key, url.origin));
      if (!res.ok) throw Error("Missing asset");
      return res;
    };
    if (
      path === "/api/agent-index.json" &&
      ["HEAD", "GET"].includes(req.method)
    )
      return assets("/agent-data.json");
    if (path === "/mcp") return rpc(req, site, assets);
    if (env.AGENT && site.a2a?.paths.includes(path)) {
      try {
        return await env.AGENT.fetch(req);
      } catch {
        return json({ error: "temporarily_unavailable" }, 503);
      }
    }
    if (!["GET", "HEAD"].includes(req.method)) return next();
    const head = (res) =>
      req.method === "HEAD" ? new Response(null, res) : res;
    if (Object.hasOwn(site.files, path)) {
      const [type, body] = site.files[path];
      return head(text(body, type));
    }
    const endpoint = origin + "/.well-known/search?q={query}";
    const instructions =
      "Use keywords to find public pages. Results are Markdown with source links.";
    if (path === "/.well-known/search") {
      const query = url.searchParams.get("q")?.trim();
      if (!query || query.length > 160)
        return json({ error: "Provide q with 1 to 160 characters" }, 400);
      const search = tools.find((t) => t.name.startsWith("search_"));
      const { results } = await site.call(search.name, { query }, assets);
      const lines = results.map(
        (r) =>
          "- [" +
          (r.title || r.name) +
          "](" +
          (r.url || r.link || r.eventLink) +
          ")" +
          (r.description ? " — " + r.description : ""),
      );
      console.log(
        JSON.stringify({ event: "public_search", count: lines.length }),
      );
      return head(
        text(
          "# Search results\n\n" + (lines.join("\n") || "No matching pages."),
          "text/markdown",
        ),
      );
    }
    const canonical = alternates.get(path) ?? path;
    if (!Object.hasOwn(paths, canonical)) return next();
    const alt = paths[canonical];
    const md = path === alt || prefersMarkdown(req.headers.get("accept") || "");
    let res;
    if (md) {
      const header =
        '---\nagent:\n  instructions: "' +
        instructions +
        '"\n  endpoint: "' +
        endpoint +
        '"\n  method: GET\n---\n\n';
      res = text(
        header + (await site.markdown(canonical, assets, next)),
        "text/markdown",
      );
      console.log(
        JSON.stringify({
          event: "public_markdown",
          path: canonical,
          format: path === alt ? "alternate" : "negotiated",
        }),
      );
    } else {
      const original = await next();
      if (
        original.status !== 200 ||
        !original.headers.get("content-type")?.includes("text/html")
      )
        return original;
      res = new Response(original.body, original);
      if (req.method !== "HEAD")
        res = new HTMLRewriter()
          .on("head", {
            element(el) {
              el.append(
                '<meta name="agent:instructions" content="' +
                  instructions +
                  '"><meta name="agent:endpoint" content="' +
                  endpoint +
                  '"><meta name="agent:method" content="GET"><link rel="alternate" type="text/markdown" href="' +
                  origin +
                  alt +
                  '"><link rel="ai-catalog" href="/.well-known/ai-catalog.json"><script defer src="/webmcp.js"></script>',
                { html: true },
              );
            },
          })
          .transform(res);
      res.headers.delete("etag");
      res.headers.delete("content-length");
    }
    res.headers.set(
      "Link",
      "<" +
        origin +
        canonical +
        '>; rel="canonical"; type="text/html", <' +
        origin +
        alt +
        '>; rel="alternate"; type="text/markdown", ' +
        links,
    );
    res.headers.append("Vary", "Accept");
    res.headers.set("Cache-Control", "private, no-cache");
    res.headers.set("Content-Signal", site.signal);
    return head(res);
  }
  return async (req, env, next) => secure(await handle(req, env, next));
}

// Refresh public, fixed GitHub resources on demand. Keep dated evidence on upstream failure.
async function github(resource) {
  const url = "https://api.github.com/repos/" + resource;
  try {
    const cache = caches.default;
    let res = await cache.match(url);
    if (!res) {
      const upstream = await fetch(url, {
        headers: {
          "User-Agent": "public-site-index",
          Accept: "application/vnd.github+json",
        },
        signal: AbortSignal.timeout(3000),
      });
      if (!upstream.ok) return null;
      res = Response.json(await upstream.json(), {
        headers: {
          "Cache-Control": "public, max-age=21600",
          "X-Snapshot": new Date().toISOString(),
        },
      });
      await cache.put(url, res.clone()).catch(() => {});
    }
    const data = await res.json();
    return {
      url: data.html_url,
      checkedAt: res.headers.get("X-Snapshot"),
      stars: data.stargazers_count,
      forks: data.forks_count,
      tag: data.tag_name,
      published: data.published_at,
    };
  } catch {
    return null;
  }
}
