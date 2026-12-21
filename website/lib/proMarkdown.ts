import { LAUNCH, MCP_URL, PLANS, PORTAL_URL, PRO, TEAM_SEAT } from './pro.ts'
import { PRO_FAQ } from './proFaq.ts'
import { SAMPLE_VERDICT } from './proSample.ts'
import { securityChecks } from './proSecurity.ts'
import { proSkills, skillGroups } from './proSkills.ts'

const ORIGIN = 'https://rustanything.ai'
const absolute = (text: string) => text.replace(/\]\(\//g, `](${ORIGIN}/`)

export const PRO_SUMMARY =
  'Rust Anything Pro is an optional subscription for people moving code to Rust. It adds a realistic speedup range, ' +
  `token costs, Rust crate lookups, ${proSkills.length} migration skills and ${securityChecks.length} local security checks to the free, MIT-licensed CLI.`

export const PRO_WHEN = [
  'You measured a Python, JavaScript or TypeScript project and want a realistic range and a token budget before you start.',
  'You import npm or PyPI packages and need the closest Rust crate and how it behaves differently.',
  'You want a migration workflow your coding agent can follow, or a report to show the people who approve the release.',
]

export const PRO_WHEN_NOT = [
  'You only need to record, compare and gate a port. The free CLI does that without an account.',
  '`rust-anything worth-it` says to keep the original.',
  'The speedup range is your only reason and your code is Go, Ruby or Java. Those languages do not have enough recorded ports yet.',
]

export const PRO_SETUP = [
  `Subscribe on Polar and copy the license key shown after checkout, or open the customer portal: ${PORTAL_URL}`,
  'Put the key in the RUST_ANYTHING_PRO_KEY environment variable yourself. Never paste it into a chat.',
  `Add ${MCP_URL} as an HTTP MCP server with the header "Authorization: Bearer" and that variable.`,
  'Ask the agent to call crate_lookup for one package to confirm access.',
]

const list = (items: readonly string[]) => items.map((item) => `- ${item}`).join('\n')

export function proDetails() {
  return {
    url: PLANS.url,
    summary: PRO_SUMMARY,
    when: PRO_WHEN,
    whenNot: PRO_WHEN_NOT,
    sample: SAMPLE_VERDICT,
    setup: { url: `${PLANS.url}/setup`, mcp: MCP_URL, steps: PRO_SETUP },
    faq: PRO_FAQ.map(({ q, a }) => ({ q, a: absolute(a) })),
    skills: skillGroups.flatMap((group) =>
      group.skills.map(({ id, title, description }) => ({
        id,
        title,
        description,
        group: group.title,
        url: `${PLANS.url}#${id}`,
      })),
    ),
    security: securityChecks.map(({ id, name }) => ({ id, name, url: `${PLANS.url}#security` })),
  }
}

export function proMarkdown() {
  const [first, ...rows] = [['', 'Free CLI', 'Pro'], ...SAMPLE_VERDICT.rows]
  return `# Rust Anything Pro

${PRO_SUMMARY}

## When Pro helps

${list(PRO_WHEN)}

## When you do not need it

${list(PRO_WHEN_NOT)}

## Pricing

| Plan | Price | How to get it |
| --- | --- | --- |
| Free | $0, MIT license | [Install the CLI](${PLANS.free.url}) |
| Pro monthly | $${PRO.monthly} per month. $${LAUNCH.monthly} per month with ${LAUNCH.code} for the first 100 monthly subscribers, kept while subscribed | [Checkout on Polar](${PLANS.pro.monthly.checkout}) |
| Pro yearly | $${PRO.yearly} per year | [Checkout on Polar](${PLANS.pro.yearly.checkout}) |
| Team | $${TEAM_SEAT.monthly} per seat per month, 2 to 25 seats | Quote from hello@rustanything.ai |
| Enterprise | 26 seats or more | Quote from hello@rustanything.ai |

USD. Paid plans renew until canceled. Only the buyer can review the total and pay. Machine-readable prices: ${ORIGIN}/api/plans.json

## Is Rust worth it? A sample answer

${SAMPLE_VERDICT.input} ${SAMPLE_VERDICT.note} Answer from ${SAMPLE_VERDICT.date}.

| ${first.join(' | ')} |
| --- | --- | --- |
${rows.map((row) => `| ${row.join(' | ')} |`).join('\n')}

${SAMPLE_VERDICT.limit}

Try the free half first: \`rust-anything worth-it . -- python3 bench.py\`. [How the verdict works](${ORIGIN}/docs/concepts/worth-it) · [Cost and speedup guide](${ORIGIN}/docs/migrate/cost-and-speedup)

## Set up

${PRO_SETUP.map((step, i) => `${i + 1}. ${step}`).join('\n')}

[Setup for Claude Code, Codex, Cursor and VS Code](${PLANS.url}/setup)

## Migration skills

${skillGroups
  .map((group) => `### ${group.title}\n\n${list(group.skills.map((s) => `[${s.title}](${PLANS.url}#${s.id}) (\`${s.id}\`): ${s.description}`))}`)
  .join('\n\n')}

## Security checks

Each check runs locally on synthetic examples and includes a suggested fix.

${list(securityChecks.map((c) => `${c.name} (\`${c.id}\`)`))}

## Questions

${PRO_FAQ.map(({ q, a }) => `### ${q}\n\n${absolute(a)}`).join('\n\n')}
`
}
