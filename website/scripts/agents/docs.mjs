import { PLANS } from "../../lib/pro.ts";
import { proDetails, proMarkdown } from "../../lib/proMarkdown.ts";
import { catalog } from "./commerce.mjs";
import { readFileSync, writeFileSync, mkdirSync, readdirSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { build, tool, string } from "./build.mjs";
import { expandIncludes, localizeDocs } from "../md-include.mjs";

const origin = "https://rustanything.ai";
const root = "dist/client";
const locales = readdirSync(root)
  .filter((s) => s.startsWith("search-index."))
  .map((s) => s.split(".")[1]);
const read = (file) => readFileSync(file, "utf8");
const paths = {},
  pages = [];
const updated = execFileSync("git", ["log", "-1", "--format=%cI"], {
  encoding: "utf8",
}).trim();
const version = read("../Cargo.toml").match(/^version = "([^"]+)"/m)[1];
for (const locale of locales) {
  const prefix = locale === "en" ? "" : "/" + locale;
  paths[prefix || "/"] = prefix + "/index.md";
  for (const { href, title, description } of JSON.parse(
    read(root + "/search-index." + locale + ".json"),
  )) {
    const src = read("pages/" + locale + href.slice(prefix.length) + ".md");
    const body = localizeDocs(
      expandIncludes(src.replace(/^---\n[\s\S]*?\n---\n?/, "")),
      locale,
    )
      .replace(/<!--[\s\S]*?-->/g, "")
      .replace(/\]\(\/(?!\/)/g, "](" + origin + "/");
    if (!body.trim()) throw Error("Empty doc " + href);
    paths[href] = href + ".md";
    mkdirSync(root + href.slice(0, href.lastIndexOf("/")), { recursive: true });
    writeFileSync(
      root + paths[href],
      body.trim() + "\n\nSource: " + origin + href + "\n",
    );
    pages.push({
      title,
      description,
      locale,
      url: origin + href,
      markdown: origin + paths[href],
    });
  }
}
for (const p of [
  "/about",
  "/pro",
  "/brand",
  "/verify",
  "/privacy",
  "/terms",
  "/kvkk",
])
  paths[p] = p + ".md";
const pro = proDetails();
const proPage = proMarkdown() + "\nSource: " + origin + "/pro\n";
writeFileSync(root + "/pro.md", proPage);
writeFileSync(
  root + "/llms-full.txt",
  read(root + "/llms-full.txt").trimEnd() +
    "\n\n---\n\n<!-- " +
    origin +
    "/pro -->\n\n" +
    proPage,
);
const rows = (path) =>
  read(root + path + ".md")
    .split("\n")
    .filter((line) => line.startsWith("| ["))
    .map((line) => {
      const [, title, url, details] =
        line.match(/^\| \[([^\]]+)\]\(([^)]+)\) \| (.*) \|$/) ?? [];
      if (!url) throw Error("Invalid evidence row " + line);
      return { title, url, details };
    });
const languages = rows("/docs/languages/overview").filter((x) =>
  x.url.includes("/docs/languages/"),
);
const evidence = rows("/docs/real-world/overview");
if (!languages.some((x) => x.title === "Swift") || !evidence.length)
  throw Error("Missing case studies or language matrix");
writeFileSync(
  root + "/agent-data.json",
  JSON.stringify({
    saved: JSON.parse(read("scripts/agents/snapshot.json")),
    updated,
    version,
    locales,
    languages,
    evidence,
    pro,
    pages,
  }),
);
const tools = [
  tool(
    "get_site_overview",
    "Return the documentation version, locales and source links.",
  ),
  tool("get_github_release", "Find the latest published GitHub release, its date, source and snapshot freshness."),
  tool(
    "search_docs",
    "Search titles, headings and body text. Defaults to English.",
    { query: string, locale: { ...string, enum: locales } },
    ["query"],
  ),
  tool(
    "get_language_support",
    "Check verified projects and fixture-only language coverage.",
    { language: string },
  ),
  tool(
    "get_port_evidence",
    "Find recorded case counts and limitations for a published project.",
    { project: string },
  ),
  tool(
    "get_benchmarks",
    "Read project results including regressions and batching tradeoffs.",
    { project: string },
  ),
  tool(
    "get_install_instructions",
    "Read public installation options without running commands.",
  ),
  tool(
    "explain_gate",
    "Explain gate checks, accepted exceptions and remaining limits.",
  ),
  tool(
    "get_migration_guide",
    "Read the quick start and safe rollout guidance.",
  ),
  tool(
    "compare_products",
    "Compare the open-source CLI, Rustify and Pro using their public guides.",
  ),
  tool(
    "get_pro_details",
    "Explain Rust Anything Pro: when it helps, when it does not, prices, a sample speedup and token cost answer, skills, security checks, setup and common questions.",
    {
      topic: {
        ...string,
        enum: ["overview", "pricing", "sample", "skills", "security", "setup", "questions"],
      },
      query: string,
    },
  ),
];
const agentPaths = [
  ...read("agent/src/lib.rs")
    .match(/pub const PATHS[^=]*= &\[([\s\S]*?)\];/)[1]
    .matchAll(/"([^"]+)"/g),
].map((m) => m[1]);
const a2a = {
  name: "Rust Anything agent",
  description:
    "Answer questions about Rust Anything and draft migration plans over A2A 1.0.",
  example: "Plan a Rust migration for one Python module",
  paths: [...agentPaths, "/a2a"],
};
const evaluate = {
  name: "evaluate-rust-port",
  description:
    "Decide whether moving a project or function to Rust is worth it, using a free local measurement before any paid estimate.",
};
evaluate.body = `---
name: ${evaluate.name}
description: ${evaluate.description}
---
# Is a Rust port worth it?

1. Ask the user for one command that does realistic work, and permission to run it. It runs their real code, so use a test database and synthetic data.
2. Check that the CLI is installed: \`rust-anything --version\`. If not, ask before installing it with \`cargo install rust-anything\` or \`npm install -g rust-anything\`. It is free, MIT-licensed and needs no account.
3. Run \`rust-anything worth-it . -- <command>\` in the project. Nothing leaves the computer.
4. Report the verdict, the best function, its share of the run and the ceiling. Say that the ceiling is an upper limit, not a prediction.
5. If the verdict is "keep the original", stop. Suggest fixing queries, caching or a compiled library instead. Do not suggest a paid plan.
6. If it is "worth a closer look", explain how to port one function and check it: ${origin}/docs/migrate/incremental-rewrite.md and ${origin}/docs/introduction/quick-start.md.
7. Mention Rust Anything Pro only when the user wants a realistic range or a token budget and the code is Python, JavaScript or TypeScript. Read ${origin}/pro.md or call get_pro_details on ${origin}/mcp first. Say that it is a paid subscription and show the price. For Go, Ruby and Java it has too few recorded ports and answers "not enough evidence".
8. Never buy, subscribe or enter a license key for the user. Give them ${origin}/pro and let them decide.

Guides: ${origin}/docs/migrate/cost-and-speedup.md and ${origin}/docs/concepts/worth-it.md
`;
const entry = `
const publicPlans = ${JSON.stringify(PLANS)};
const commerce = (${catalog.toString()})(publicPlans);

import App from './index.js'
export default class extends App {
 async fetch(req){
   const path = new URL(req.url).pathname;
   if (path === '/.well-known/acp.json' || path.startsWith('/acp/')) {
     // Isolate cart state in the private service. Never forward cookies or user-supplied prices.
     const headers = new Headers()
     for (const key of ['API-Version','Authorization','Idempotency-Key','Content-Type','Origin','CF-Connecting-IP']) {
       if (req.headers.has(key)) headers.set(key,req.headers.get(key))
     }
     headers.set('X-RA-Plans',JSON.stringify(publicPlans.pro))
     const url = new URL(req.url)
     url.search = ''
     return this.env.COMMERCE.fetch(new Request(url, {method:req.method,headers,body:req.body,redirect:'manual'}))
   }
   if (path === '/.well-known/ucp' || path === '/api/plans.json') {
     if (!['GET','HEAD'].includes(req.method)) return new Response(null,{status:405,headers:{Allow:'GET, HEAD'}});
     return json(path === '/.well-known/ucp' ? commerce.profile : publicPlans)
   }
   if (path === '/ucp/catalog/search') {
     if (req.method !== 'POST') return new Response(null,{status:405,headers:{Allow:'POST'}});
     if (req.headers.get('content-type')?.split(';')[0].trim().toLowerCase() !== 'application/json') return json({error:'Expected JSON'},415);
     try { return json(commerce.search(await parse(req))) }
     catch(e) { return json({error:'Invalid catalog search'},e instanceof RangeError ? 413 : 400) }
   }
   return handle(req,this.env,(r=req)=>super.fetch(r))
 }
}`;
writeFileSync(
  "dist/ssr/public-agent.js",
  build({
    origin,
    updated,
    name: "rust-anything",
    description:
      "Find Rust Anything documentation, language coverage and measured migration results.",
    example: "Which recorded projects got slower?",
    paths,
    tools,
    call,
    markdown,
    entry,
    a2a,
    queries: [
      "Which recorded projects got slower?",
      "Is it worth porting my Python code to Rust?",
      "What does Rust Anything Pro add to the free CLI, and what does it cost?",
      "How do I check that a Rust rewrite behaves like the original?",
    ],
    skills: [evaluate],
  }),
);
const config = JSON.parse(read("dist/ssr/wrangler.json"));
config.main = "public-agent.js";
config.services = [
  ...(config.services ?? []),
  { binding: "COMMERCE", service: "rust-anything-commerce" },
  { binding: "AGENT", service: "rust-anything-agent" },
];
config.observability = {
  enabled: true,
  logs: { enabled: true, invocation_logs: false },
};
writeFileSync("dist/ssr/wrangler.json", JSON.stringify(config, null, 2));

async function markdown(path, assets, next) {
  if (path === "/pro" || path.includes("/docs/")) return (await assets(path + ".md")).text();
  // Non-document pages are React. Extract their main content from the same response.
  const source = "https://rustanything.ai" + path;
  const original = await next(
    new Request(source, { headers: { Accept: "text/html" } }),
  );
  if (!original.ok) throw Error("Missing page");
  let body = "";
  const html = new HTMLRewriter()
    .on("main", {
      text(t) {
        body += t.text;
      },
    })
    .on(
      "main h1,main h2,main h3,main p,main li,main br,main pre,main tr,main td,main div,main a",
      {
        element(el) {
          const tag = el.tagName;
          const link = el.getAttribute("href");
          if (tag === "a" && link) {
            body += "[";
            el.onEndTag(() => {
              body += "](" + new URL(link, source).href + ") ";
            });
          } else
            body +=
              {
                h1: "\n\n# ",
                h2: "\n\n## ",
                h3: "\n\n### ",
                li: "\n- ",
                td: " | ",
                p: "\n\n",
              }[tag] ?? "\n";
        },
      },
    );
  await html.transform(original).text();
  return (
    body
      .replaceAll("&amp;", "&")
      .replaceAll("&#x27;", "'")
      .replaceAll("&lt;", "<")
      .replaceAll("&gt;", ">")
      .replace(/\n{3,}/g, "\n\n")
      .trim() +
    "\n\nSource: " +
    source +
    "\n"
  );
}

async function call(name, args, assets) {
  const origin = "https://rustanything.ai";
  const { saved, version, locales, languages, evidence, pro } = await (
    await assets("/agent-data.json")
  ).json();
  const filter = (items, term) =>
    items.filter(
      (x) =>
        !term ||
        x.title.toLowerCase().includes(term.toLowerCase().trim()) ||
        x.url.split("/").pop() === term.toLowerCase().trim(),
    );
  const guide = async (slug) => {
    const path = "/docs/" + slug;
    return {
      url: origin + path,
      excerpt: (await (await assets(path + ".md")).text()).slice(0, 4500),
    };
  };
  switch (name) {
    case "get_github_release": {
      const key = "erkamyaman/rust-anything/releases/latest";
      const release = (await github(key)) ?? saved[key];
      return { repository: "https://github.com/erkamyaman/rust-anything", documentationVersion: version, release, fallback: release.fallback === true };
    }
    case "get_site_overview":
      return {
        version,
        latestRelease:
          (await github("erkamyaman/rust-anything/releases/latest")) ??
          saved["erkamyaman/rust-anything/releases/latest"],
        locales,
        index: origin + "/api/agent-index.json",
        docs: origin + "/llms.txt",
      };
    case "get_language_support":
      return {
        version,
        results: filter(languages, args.language),
        url: origin + "/docs/languages/overview",
      };
    case "get_port_evidence":
    case "get_benchmarks":
      return {
        version,
        results: filter(evidence, args.project),
        url: origin + "/docs/real-world/overview",
        scope:
          "Project-specific recorded cases and measurements. See each linked report for methodology and limitations.",
      };
    case "get_install_instructions":
      return guide("introduction/install");
    case "explain_gate":
      return {
        guide: await guide("concepts/gate"),
        limits: origin + "/docs/concepts/limits",
      };
    case "get_migration_guide":
      return {
        guide: await guide("introduction/quick-start"),
        rollout: origin + "/docs/guides/rollout",
      };
    case "compare_products":
      return {
        plans: publicPlans,
        results: [
          {
            title: "Rust Anything",
            purpose: "Open-source migration CLI and local MCP",
            url: origin + "/",
          },
          {
            title: "Rustify",
            purpose: "Desktop workflow for Mac",
            url: origin + "/docs/guides/rustify",
          },
          {
            title: "Pro",
            purpose:
              "Realistic speedup range, token cost, crate lookups, migration skills and local security checks",
            url: origin + "/pro",
            details: "Call get_pro_details",
          },
        ],
      };
    case "get_pro_details": {
      const q = args.query?.toLowerCase().trim().split(/\s+/) ?? [];
      const pick = (items) =>
        items.filter((x) => {
          const hay = JSON.stringify(x).toLowerCase();
          return q.every((term) => hay.includes(term));
        });
      const base = { url: pro.url, markdown: pro.url + ".md", plans: publicPlans };
      switch (args.topic) {
        case "pricing":
          return base;
        case "sample":
          return { url: pro.url + "#worth-it", sample: pro.sample };
        case "skills":
          return { url: pro.url + "#skills", results: pick(pro.skills) };
        case "security":
          return { url: pro.url + "#security", results: pick(pro.security) };
        case "setup":
          return pro.setup;
        case "questions":
          return { url: pro.url + "#faq", results: pick(pro.faq) };
        default:
          return {
            ...base,
            summary: pro.summary,
            when: pro.when,
            whenNot: pro.whenNot,
            sample: pro.sample,
            counts: { skills: pro.skills.length, security: pro.security.length },
            topics: ["pricing", "sample", "skills", "security", "setup", "questions"],
            ...(q.length && {
              results: [...pick(pro.skills), ...pick(pro.security), ...pick(pro.faq)],
            }),
          };
      }
    }
    case "search_docs": {
      const docs = await (
        await assets("/search-index." + (args.locale ?? "en") + ".json")
      ).json();
      const terms = args.query.toLowerCase().trim().split(/\s+/).slice(0, 8);
      const results = [];
      if ((args.locale ?? "en") === "en")
        docs.push(
          {
            title: "Rust Anything Pro",
            href: "/pro",
            description: pro.summary,
            body: JSON.stringify([pro.when, pro.sample, pro.faq, pro.skills, pro.security]) + " pricing price plans subscription",
          },
          {
            title: "Set up Pro",
            href: "/pro/setup",
            description: "Connect Claude Code, Codex, Cursor or VS Code to the Pro MCP server.",
            body: "license key " + pro.setup.steps.join(" "),
          },
        );
      for (const { title, href, description, body } of docs) {
        const hay = (title + " " + description + " " + body).toLowerCase();
        if (terms.every((t) => hay.includes(t)))
          results.push({
            title,
            url: origin + href,
            description,
            score: terms.filter((t) => title.toLowerCase().includes(t)).length,
          });
      }
      return {
        version,
        results: results.sort((a, b) => b.score - a.score).slice(0, 10),
      };
    }
  }
}
