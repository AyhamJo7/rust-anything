import { PRO_FAQ } from '../../lib/proFaq'
import Rich from '../Rich'

const link = 'text-fg underline underline-offset-4 hover:text-rust'
export default function Faq() {
  return (
    <section id="faq" aria-labelledby="faq-title" className="mt-12">
      <h2 id="faq-title" className="font-display text-2xl font-semibold">
        Before you subscribe
      </h2>
      <div className="mt-4 divide-y divide-line border-y border-line">
        {PRO_FAQ.map(({ q, a }) => (
          <details key={q} className="group">
            <summary className="flex cursor-pointer items-center justify-between gap-4 py-4 font-medium hover:text-rust">
              {q}
              <span aria-hidden="true" className="text-muted group-open:rotate-45">
                +
              </span>
            </summary>
            <p className="max-w-2xl pb-5 text-[15px] leading-relaxed text-muted [&_a]:text-fg [&_a]:underline [&_a]:underline-offset-4 [&_a:hover]:text-rust">
              <Rich text={a} />
            </p>
          </details>
        ))}
      </div>
      <div id="maintainers" className="mt-8">
        <h3 className="text-lg font-semibold">Open-source maintainers</h3>
        <p className="mt-2 text-sm leading-relaxed text-muted">
          Apply for 12 free months of Pro, renewable while you qualify. You need one of the following.
        </p>
        <ul className="my-3 list-disc space-y-1 ps-5 text-sm text-muted marker:text-rust">
          <li>A repository you maintain with at least 1,000 GitHub stars</li>
          <li>50,000 monthly downloads on npm, PyPI, crates.io or a similar registry</li>
          <li>10 outside contributors with merged pull requests in the last 12 months</li>
          <li>A listed maintainer role on a foundation or language project</li>
        </ul>
        <a
          href="mailto:hello@rustanything.ai?subject=Rust%20Anything%20Pro%20for%20open%20source"
          className={`${link} text-sm`}
        >
          Apply with your repository link
        </a>
      </div>
    </section>
  )
}
