export const PRO_FAQ: { q: string; a: string }[] = [
  {
    q: 'What does Pro add to the free CLI?',
    a: 'The free CLI measures a run, records the original, compares the port and runs the gate. Pro adds a [realistic speedup range and token cost](/pro#worth-it) from recorded ports, a [lookup of Rust crates](/pro#lookup) for npm and PyPI packages, [migration skills](/pro#skills) for your coding agent and [local security checks](/pro#security).',
  },
  {
    q: 'Do I need Pro to verify a port?',
    a: 'No. The free CLI records behavior, compares outputs and runs the gate. You can add any test input yourself. Pro adds specialist workflows for checking business rules and preparing a report. You still need to review changes and [check the resulting behavior](/verify).',
  },
  {
    q: 'Which languages get a speedup range?',
    a: 'Python and JavaScript or TypeScript. A range needs recorded ports of at least five different functions in your language. Go, Ruby and Java do not have them yet, so Pro answers "not enough evidence" for those instead of guessing. The [free measurement](/docs/concepts/worth-it) works for them too.',
  },
  {
    q: 'Is there a free trial?',
    a: 'No. Start with `rust-anything worth-it`, which is free. If it says to keep the original, you do not need Pro.',
  },
  {
    q: 'Does Pro work with Rustify?',
    a: "Yes. Save your key on Rustify's Assess page and click Score with Pro to see whether Rust is worth it for a project: a verdict, a realistic speedup range and the token cost of each plan. Function and file names stay on your computer. [Set it up](/pro/setup#rustify).",
  },
  {
    q: 'Does a passing report mean the migration is complete?',
    a: 'A pass covers the comparisons you ran. The report separates matches from accepted differences, skipped cases and missing evidence. Review the remaining risks, measure how often calls still use the original and [test your rollback plan](/docs/guides/rollout) before switching traffic.',
  },
  {
    q: 'Will Pro cover my dependencies?',
    a: 'The hosted index covers npm and PyPI packages. Some packages have no direct Rust equivalent. If a specific dependency matters to your decision, [ask about coverage](mailto:hello@rustanything.ai?subject=Pro%20package%20coverage) before subscribing.',
  },
  {
    q: 'What does the Pro server receive?',
    a: 'Your client sends the license key for authentication and tool arguments such as package names and search terms. The gap detector and report generator run locally. Keep recordings, database snapshots and license keys out of prompts and search terms. Your agent provider has its own data policies. Downloaded skills carry a short license reference in SKILL.md, never your name or email. The free CLI needs no account and sends nothing. See the [privacy page](/privacy).',
  },
  {
    q: 'Who handles payment, tax and cancellation?',
    a: 'Polar handles recurring payments and invoices. Review the plan, included tax and total on Polar before paying. Cancel from the billing link in your receipt or the [customer portal](https://polar.sh/rust-anything/portal). Access continues through the paid period. For refund questions, email us with your order reference. See the [terms](/terms).',
  },
]
