import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { runInNewContext } from "node:vm";

const base = process.argv[2];
const get = (path, accept = "*/*") =>
  fetch(base + path, { headers: { accept } });
const md = (path) => get(path, "text/markdown");
const fetchJson = async (path) => (await get(path)).json();
const rpc = async (method, params = {}, notification = false) =>
  fetch(base + "/mcp", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      Accept: "application/json, text/event-stream",
    },
    body: JSON.stringify({
      id: notification ? undefined : 1,
      method,
      jsonrpc: "2.0",
      params,
    }),
  });
const call = async (name, args = {}) => {
  const res = await (await rpc("tools/call", { name, arguments: args })).json();
  assert.ok(res.result?.structuredContent, name);
  return res.result.structuredContent;
};
const index = await fetchJson("/api/agent-index.json");
const personal = !!index.talks;
const urls = [
  ...(await (await get("/sitemap.xml")).text()).matchAll(
    /<loc>([^<]+)<\/loc>/g,
  ),
].map((x) => new URL(x[1]).pathname);
assert.ok(urls.length >= 7);
const paths = process.argv.includes("--all")
  ? urls
  : personal
    ? ["/", "/talks/", "/projects/"]
    : ["/", "/pro", "/tr", "/docs/concepts/gate", "/docs/languages/overview"];
for (const path of paths) {
  const res = await md(path);
  assert.equal(res.status, 200, path);
  assert.match(res.headers.get("content-type"), /^text\/markdown/);
  assert.match(res.headers.get("vary"), /accept/i);
  const alt = res.headers.get("link").match(/<([^>]+)>; rel="alternate"/)[1];
  const body = await res.text();
  assert.ok(body.length > 180 && !body.includes("<!doctype html>"), path);
  if (paths.length < 12)
    assert.equal(await (await get(new URL(alt).pathname)).text(), body, path);
}
for (const path of ["/", "/mcp", "/unpublished-404-probe", "/webmcp.js"]) {
  const { headers } = await get(path);
  assert.match(headers.get("strict-transport-security"), /^max-age=/, path);
  assert.equal(headers.get("x-content-type-options"), "nosniff", path);
  assert.equal(headers.get("x-frame-options"), "SAMEORIGIN", path);
  assert.match(
    headers.get("content-security-policy"),
    /frame-ancestors 'self'/,
    path,
  );
}
const home = await get("/", "text/html,text/markdown;q=0.5");
assert.match(await home.text(), /webmcp\.js/);
assert.equal((await md("/unpublished-404-probe")).status, 404);
assert.match(
  await (await md("/.well-known/search?q=Rust")).text(),
  /https:\/\//,
);
const skill = (await fetchJson("/.well-known/agent-skills/index.json"))
  .skills[0];
assert.equal(
  skill.digest,
  "sha256:" +
    createHash("sha256")
      .update(await (await get(skill.url)).text())
      .digest("hex"),
);
const init = await (
  await rpc("initialize", {
    protocolVersion: "2025-06-18",
    capabilities: {},
    clientInfo: { name: "check", version: "1" },
  })
).json();
assert.equal(init.result.protocolVersion, "2025-06-18");
assert.equal((await rpc("notifications/initialized", {}, true)).status, 202);
const { tools } = (await (await rpc("tools/list")).json()).result;
assert.deepEqual(
  tools,
  (await fetchJson("/.well-known/mcp/server-card.json")).tools,
);
const script = await (await get("/webmcp.js")).text();
assert.match(script, /registerTool/);
if (
  new URL(base).hostname === "127.0.0.1" ||
  new URL(base).hostname === "localhost"
) {
  const registered = [];
  runInNewContext(script, {
    document: { modelContext: { registerTool: (t) => registered.push(t) } },
    fetch: (path, opts) => fetch(base + path, opts),
  });
  assert.deepEqual(
    registered.map((t) => t.name),
    [...tools.map((t) => t.name), "show_results_on_page"],
  );
  assert.ok((await registered[0].execute({})).structuredContent);
}
for (const t of tools) {
  assert.ok(t.annotations.readOnlyHint);
  await call(t.name, t.name.startsWith("search_") ? { query: "Rust" } : {});
}
for (const params of [
  { name: "no_such_tool" },
  { name: tools[0].name, arguments: { bad: true } },
  {
    name: tools.find((t) => t.name.startsWith("search_")).name,
    arguments: { query: " " },
  },
]) {
  assert.equal(
    (await (await rpc("tools/call", params)).json()).error.code,
    -32602,
  );
}
if (personal) {
  assert.equal((await call("get_project_metrics")).snapshots.length, 4);
  assert.ok(
    (await call("list_talks", { recorded: true })).results.some((t) =>
      t.video?.includes("3rdrEx3HTvM"),
    ),
  );
  assert.ok(
    (await call("list_talks", { language: "tr" })).results.some(
      (t) => t.slides,
    ),
  );
  assert.ok(
    (await call("list_projects", { query: "Rust Anything" })).results.length,
  );
} else {
  assert.ok((await call("get_site_overview")).latestRelease.tag);
  assert.match(
    (await call("get_language_support", { language: "Swift" })).results[0]
      .details,
    /fixture/,
  );
  assert.match(
    (await call("get_benchmarks", { project: "vercel/ms" })).results[0].details,
    /slower/,
  );
  assert.ok(
    (
      await call("search_docs", { locale: "tr", query: "Rust" })
    ).results[0].url.includes("/tr/"),
  );
}

// Exercise the local worker's request boundaries before deployment.
if (new URL(base).hostname === '127.0.0.1') {
  for (const [headers, body, status] of [
    [{ Origin: 'https://unrelated.invalid' }, '{}', 403],
    [{ 'Content-Type': 'text/plain' }, '{}', 415],
    [{}, 'x'.repeat(16385), 413],
  ]) {
    const response = await fetch(base + '/mcp', { method: 'POST', headers: { 'Content-Type': 'application/json', ...headers }, body });
    assert.equal(response.status, status);
  }
}

const releaseInfo = await call('get_github_release');
assert.ok(releaseInfo.release.checkedAt && releaseInfo.release.tag);
assert.ok(releaseInfo.release.url.startsWith('https://github.com/erkamyaman/rust-anything/releases/'));
console.log(base, paths.length, "pages checked,", tools.length, "tools passed");

if (!personal) {
  const plans = await (await fetch(base + '/api/plans.json')).json();
  assert.deepEqual((await call('compare_products')).plans, plans);
  const profile = await (await fetch(base + '/.well-known/ucp')).json();
  assert.ok(profile.ucp.capabilities['dev.ucp.shopping.catalog.search']);
  const search = await fetch(base + '/ucp/catalog/search', {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({query:'Pro'}),
  });
  assert.equal(search.status, 200);
  const {products} = await search.json();
  assert.equal(products.length, 1);
  assert.deepEqual(products[0].variants.map(v => v.price.amount), [1900, 19000]);
  for (const page of ['/', '/pro']) {
    const html = await (await fetch(base + page)).text();
    for (const offer of [plans.pro.monthly, plans.pro.yearly]) assert.ok(html.includes(offer.checkout));
  }
  console.log('Public plans, Polar links, MCP and UCP catalog agree');
}

if (!personal) {
  const details = await call('get_pro_details');
  assert.ok(details.when.length && details.whenNot.length && details.sample.rows.length);
  assert.equal((await call('get_pro_details', { topic: 'skills' })).results.length, details.counts.skills);
  assert.ok((await call('get_pro_details', { topic: 'questions', query: 'trial' })).results.length);
  assert.ok((await call('search_docs', { query: 'Pro pricing' })).results.some((r) => r.url.endsWith('/pro')));
  const proPage = await (await md('/pro')).text();
  assert.match(proPage, /\| Pro monthly \|/);
  assert.match(proPage, /When you do not need it/);
  const { skills } = await fetchJson('/.well-known/agent-skills/index.json');
  for (const s of skills) {
    const text = await (await get(s.url)).text();
    assert.equal(s.digest, 'sha256:' + createHash('sha256').update(text).digest('hex'), s.name);
  }
  console.log('Pro details, Pro Markdown and', skills.length, 'agent skills agree');
}
