// Raúl Jiménez's target blocks. SkillUnit owns only these paragraphs. Check
// every replacement against CLI help and source before emitting the Markdown.
import assert from 'node:assert/strict';
import { unit } from 'skillunit/node-test';
import { bits, bound, checks, errorStatus } from './checks.mjs';

const interval = 'sampleCurve:0:0:1';
const mutationLimit = 8;
const passRate = 100;
const values = {
  'cli-verification': { interval, mutationLimit },
  'cli-record-options': { bound },
  'lang-ruby-from-tests': { bound },
  'cli-contract': { bits },
  'cli-app-record': { errorStatus, passRate },
};

const blocks = {
  'cli-explain-topics': `Before reading the whole source, run \`rust-anything brief <crate>\` for a bridged unit's exports,
signatures, files, recording and last diff. Use \`rust-anything explain <topic>\` for the docs
on \`inputs\` (what each type draws), \`messages\`, \`values\` (recording markers), \`types <lang>\`,
\`status <lang>\` (what works for one language), \`dev\` or \`rust <issue>\` (a migration check).
For a move error, try \`rust-anything explain rust E0382\`. Add \`--domain web\` for HTTP behavior.`,

  'cli-go-flags': `You are the agent. Port only that function. Do not pass \`--agent\`, which hands the port to
another agent process. In that mode \`--rounds\` sets the turn limit and \`--stop-on-repeat\`
halts after two identical full replay failures.`,

  'cli-profile-hotpath': `To time functions inside an existing Rust port, run \`rust-anything profile --hotpath <crate>\`
without \`--lang\` or a workload command.`,

  'cli-verification': `- Run \`rust-anything next <crate> --json\` to get one suggested step. Inspect \`argv\` first and
  stop for human review if \`review_required\` is true. At a repository root, \`next\` names the most urgent unfinished port. With \`settles: true\`, run \`argv\` and ask again. With \`argv: null\`, stop and ask the user.
- Use \`rust-anything coverage <crate> --interval ${interval}\` to inspect a numeric
  domain. Replace \`sampleCurve\`, the zero-based argument index and the bounds with your own.
  Run \`rust-anything confidence <crate> --json\` to separate current evidence from stale results.
- Only for trusted JS/TS N-API ports, \`rust-anything mutate <crate> --limit ${mutationLimit}\` builds and runs
  deliberate changes in private copies. The CLI also accepts \`--variant <FILE>\` for a replacement
  \`src/port.rs\`. Review survivors and inconclusive trials with a person before deciding what
  to test next. \`--hunt\` looks for an input that tells each survivor apart and prints the command
  that records it. A local assessment never approves rollout.
- When you change a port that already passes, for example to make it faster, keep the old file and
  run \`rust-anything equiv <crate> --reference <FILE>\` (or \`--base <ref>\`; TS/JS N-API and PyO3
  ports). It shows an input where the two differ. A match is with the old port only, so run \`diff\`
  and \`gate\` again.`,

  'cli-record-options': `- Record test calls with \`record <crate> --from-tests -- npx jest\` (TS/JS), \`-- pytest\`
  (Python) or \`-- bundle exec rspec\` (Ruby). The tool samples up to ${bound} calls per exported
  function, skips non-data Ruby arguments such as \`Object.new\`, and restores the source.
  \`--sandbox\` isolates the original during recording and cannot be used with \`--from-tests\`.
- \`--pin-clock\` pins \`Date.now()\`, \`new Date()\` and \`Math.random()\` on TS/JS N-API.
  In Python it pins \`time.time()\`, \`time.time_ns()\`, \`datetime.now()\`, \`datetime.utcnow()\`,
  \`datetime.today()\`, \`date.today()\` and module-level \`random\` draws. Pass other sources
  such as \`time.monotonic()\` as inputs. Use \`--no-pin-clock\` to undo pinning.
- On TS/JS units, \`bridge --as-json <TYPE_PARAM>\` can send a generic data parameter as JSON.`,

  'cli-error-matching': `- Go, C and Swift compare error text by default. With \`record --no-messages\`, Go still
  checks recorded sentinels, and Swift checks the error type and any enum case it can
  parse from the recorded description. Other languages check text under \`record --messages\`.
  A mismatch only in the text is labelled \`error wording only\`.`,

  'cli-batch-sweep': `For a trusted JS/TS N-API port with a generated batch, use a recording where only the batch
parameter varies. Run \`rust-anything bench <crate> --batch-sweep <function> --json\` to find
the smallest tested batch size with a sustained win. Choose sizes with \`--batch-sizes <sizes>\`
or use the defaults. MCP \`bench\` accepts \`batch_sweep\` and \`batch_sizes\`. A mismatch stops the
sweep. This experiment does not replace the scalar benchmark or approve activation.`,

  'cli-batch-types': `- Items and other arguments: numbers, booleans and strings. The same types work for results.
  Ruby also accepts JSON values, and N-API can return \`Vec<u16>\`. C, PHP, C#, PowerShell
  and Swift refuse \`bridge --batch\`.`,

  'cli-enable-flags': `For TS/JS, Python and PowerShell, \`rust-anything enable <crate>\` switches a unit on
in place. One marked block rebinds the original functions to Rust for every caller.
For TS/JS and Python, \`--only <fn>\` selects exports and \`--partial\` selects functions whose
recorded cases all match. \`--partial\` conflicts with \`--only\` and \`--force\`. PowerShell
refuses a subset because dot-sourcing rebinds every function in the file.`,

  'cli-contract': `Run \`rust-anything contract <crate>\` to validate the recording and print its SHA-${bits} digest.
Check the built port independently with \`rust-anything contract <crate> --check <SHA${bits}>\`.
This check allows no accepted differences.`,

  'lang-php-static-classes': `The bridge uses a JSON dispatcher over PHP's FFI extension. It supports top-level functions
with scalar, string, list and associative array parameters. The port takes by-reference
parameters (\`int &$n\`) as \`&mut\`. Callables, class parameters, \`...$args\` and generators
stay in PHP.

The bridge also exports public static methods of a single \`final\` class. The file must have
no other declarations (including top-level functions) or executable code such as \`require\`
or \`define\`. The class cannot have a constructor,
public instance methods, static or public properties, public constants, inheritance,
interfaces or trait \`use\`. Even with \`--keep\`, one unsupported public static method keeps
the entire class in PHP. Private and protected helpers, whether static or instance methods,
do not block the class. The generated wrapper omits them, so port any behavior they supply.`,

  'lang-ruby-from-tests': `Run \`record <crate> --from-tests -- bundle exec rspec\` to sample test calls. The limit is
${bound} calls per exported function. Pass keyword arguments in \`--inputs\` via \`"kwargs": {...}\`.`,

  'lang-swift-no-messages': `- \`diff\` compares the type and text by default. With \`record --no-messages\` it checks the
  type and any enum case it can parse from the recorded description. A custom description
  such as \`First failure\` leaves only the type check.`,

  'cli-app-record': `Run \`rust-anything app record <repo> -- <command that runs the original>\`. It runs the
app's documented examples, \`--inputs\` and traps twice. Use \`--no-traps\` to skip the traps
and \`--normalize\` for named noise. \`--fresh <path>\` copies a snapshot into a clean working
directory before every CLI case or each HTTP server start. \`--no-fresh\` clears this setting.
If it warns that an error names a path in the repository, record again with the \`--fresh\` values
it prints: otherwise the port is compared with the original's crashes. If it only lists documented
examples that failed, check whether they should fail. Files a server writes are compared only through \`--db-dump\`.
Use \`--sandbox\` to isolate the original. On Linux, \`--sandbox\` cannot run with \`--http\` or
\`--effects\` because the server and effect sinks need loopback.

- CLI cases are trycmd files in \`rust/app-cases/\`. Use \`--stderr\` with \`exact\` or \`status-only\`
  for failing commands.
- For servers add \`--http\`. The server takes the port from \`PORT\` or \`{port}\`. Use \`--port\`
  for a fixed port, \`--arg\` for server arguments, and \`--ready "GET /health"\` with
  \`--ready-timeout\` to check startup. For HTTP status ${errorStatus} and above, \`--error-bodies\`
  accepts \`exact\` (default) or \`status-only\`. Requests come from documented \`curl\` lines
  and \`--inputs\`, and are saved under \`rust/app-cases/http/\`.
- For email, webhooks or API calls, use \`--effects http,smtp\` with \`--effect-env VAR=KIND\`
  for connection settings and \`--effect-response\` for canned HTTP replies. Use \`--db-reset\`
  and \`--db-dump\` for a database. Ask the user for the commands when it is not a local file.
- If replay fails only on a SQLite file the CLI writes (\`file data/app.db (binary)\`) and the dump
  matches, the data is the same and only the file's bytes differ (another SQLite version or page
  size can do that). \`--dumped data/app.db\` compares the file by the dump instead. It drops a
  comparison, so ask the user first; over MCP only they can set it.

Run \`rust-anything app replay <repo>\` and confirm the original passes ${passRate}% of cases.`,

  'cli-app-shadow-sampling': `Use \`--path-prefix /v1\` or \`--sample-every <N>\` to restrict \`app shadow\` comparisons to
eligible \`GET\`, \`HEAD\` and \`OPTIONS\` requests. \`--requests <N>\` stops the proxy after N
parsed requests, including those excluded from comparison.`,

  'cli-app-capture-inspect': `To capture traffic with only the original server running, start
\`rust-anything app capture --upstream <IP:PORT> --out <dir>\`. Choose \`--listen <port>\`
or let the tool pick a free loopback port. Send clients to the listener address printed
on stderr. It forwards requests to the upstream and saves only metadata in \`trace.jsonl\`
by default. For synthetic traffic, \`--save-cases\` saves plaintext replay fixtures.

Review the capture offline with \`rust-anything app inspect <dir>\`. Filter with \`--method\`,
\`--status\`, \`--min-ms\` and \`--limit\`. Use \`--show-case <N>\` without those filters only
for an exchange saved with \`--save-cases\`. Skipped exchanges have no fixture to show.`,
};

assert.deepEqual(new Set(Object.keys(blocks)), new Set(checks.keys()));
for (const [id, { file, check }] of checks) {
  unit(id, { target: file, values: values[id] }, (u) => {
    check(blocks[id]);
    u.markdown(blocks[id]);
  });
}
