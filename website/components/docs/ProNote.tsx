import { proCtaFor } from '../../lib/proCta'

export default function ProNote({ currentPath }: { currentPath: string }) {
  const cta = proCtaFor(currentPath)
  if (!cta) return null
  return (
    <aside aria-label="Rust Anything Pro" className="mt-12 rounded-xl border border-line px-5 py-4 text-[15px] leading-relaxed text-muted">
      <p>
        {cta.text}{' '}
        <a href={cta.href} className="font-medium text-fg underline underline-offset-4 hover:text-rust">
          {cta.label}
        </a>
      </p>
    </aside>
  )
}
