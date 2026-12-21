import { softwareOffers, PLANS } from '../lib/pro.ts'
import { PRO_FAQ } from '../lib/proFaq.ts'
import { CLICK_COUNTER } from '../lib/events.ts'
import { defineMiddleware } from 'void'
import monaSans from '@fontsource-variable/mona-sans/files/mona-sans-latin-wdth-normal.woff2?url'
import { DESCRIPTION, REPO_URL, SITE_ORIGIN } from '../lib/site.ts'
import { publicPath } from '../lib/nav.ts'
import { LOCALES, hasTranslation, localeInfo, localeOf, stripLocale, withLocale } from '../lib/locales.ts'

declare const __LAST_MODIFIED__: Record<string, string>

declare module 'void' {
  interface CloudContextVariables {
    shared: { path: string }
  }
}

const THEME_BOOTSTRAP = `(function(){
var mode="dark";
try{mode=localStorage.getItem("theme")||mode}catch{}
var light=mode==="light"||(mode==="system"&&matchMedia("(prefers-color-scheme: light)").matches);
document.documentElement.setAttribute("data-theme",light?"light":"dark")
})();`

const EXTERNAL_LINKS = `(function(){
function mark(a){if(a.host&&a.host!==location.host&&/^https?:$/.test(a.protocol)){a.target="_blank";a.rel="noopener noreferrer"}}
document.addEventListener("click",function(e){var a=e.target&&e.target.closest&&e.target.closest("a[href]");if(a)mark(a)},true);
})();`

const LOCALE_LINKS = (rest: string) =>
  LOCALES.filter((l) => hasTranslation(rest, l.code)).map((l) => `<link rel="alternate" hreflang="${l.lang}" href="${SITE_ORIGIN}${withLocale(rest, l.code)}">`).join('') +
  `<link rel="alternate" hreflang="x-default" href="${SITE_ORIGIN}${withLocale(rest, 'en')}">`

const ENGLISH_ONLY = new Set(['/about', '/brand', '/pro', '/pro/setup', '/verify', '/privacy', '/terms', '/kvkk'])

const AUTHOR = { '@type': 'Person', name: 'Erkam Yaman', url: `${SITE_ORIGIN}/about` }

const ORG_ID = `${SITE_ORIGIN}/#organization`
const ALT_NAMES = ['rust-anything', 'RustAnything']

const ORGANIZATION = {
  '@type': 'Organization',
  '@id': ORG_ID,
  name: 'Rust Anything',
  alternateName: ALT_NAMES,
  url: `${SITE_ORIGIN}/`,
  logo: `${SITE_ORIGIN}/icon-512.png`,
  founder: AUTHOR,
  sameAs: [
    REPO_URL,
    'https://crates.io/crates/rust-anything',
    'https://www.npmjs.com/package/rust-anything',
    'https://www.linkedin.com/company/145507679',
  ],
}

const jsonLd = (data: unknown) =>
  `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`

const plain = (html: string) =>
  decode(html.replace(/<a class="header-anchor"[\s\S]*?<\/a>/g, '').replace(/<[^>]+>/g, ''))
    .replace(/\u200b/g, '')
    .replace(/\s+/g, ' ')
    .trim()

type Question = { q: string; a: string }

function questionsIn(html: string): Question[] {
  const section = html.match(/<h2 id="questions"[^>]*>[\s\S]*?<\/h2>([\s\S]*?)(?=<h2[\s>]|<\/main>)/)?.[1]
  if (!section) return []
  return section
    .split(/(?=<h3[\s>])/)
    .map((part) => part.match(/^<h3[^>]*>([\s\S]*?)<\/h3>([\s\S]*)$/))
    .flatMap((m) => (m ? [{ q: plain(m[1]), a: plain(m[2]) }] : []))
}

const faqPage = (url: string, questions: Question[]) =>
  questions.length
    ? [
        {
          '@type': 'FAQPage',
          '@id': `${url}#faq`,
          mainEntity: questions.map(({ q, a }) => ({
            '@type': 'Question',
            name: q,
            acceptedAnswer: { '@type': 'Answer', text: a },
          })),
        },
      ]
    : []

const modified = (path: string) => (__LAST_MODIFIED__[path] ? { dateModified: __LAST_MODIFIED__[path] } : {})

function structuredData(path: string, title: string, description: string, html: string): string {
  const rest = stripLocale(path)
  const url = `${SITE_ORIGIN}${path}`
  if (rest === '/about') {
    return jsonLd({
      '@context': 'https://schema.org',
      '@type': 'ProfilePage',
      url,
      name: title,
      description,
      mainEntity: {
        ...AUTHOR,
        alternateName: 'kæm',
        jobTitle: 'Software Engineer',
        image: 'https://github.com/erkamyaman.png?size=192',
        email: 'mailto:hello@rustanything.ai',
        homeLocation: { '@type': 'Place', name: 'Istanbul, Türkiye' },
        sameAs: [
          'https://erkamyaman.dev',
          'https://github.com/erkamyaman',
          'https://x.com/erkamyaman_ng',
          'https://bsky.app/profile/erkamyaman.dev',
          'https://www.linkedin.com/in/erkamyaman',
        ],
      },
    })
  }
  if (rest === '/pro') {
    return jsonLd({
      '@context': 'https://schema.org',
      '@graph': [
        ORGANIZATION,
        {
          '@type': 'WebPage',
          '@id': `${url}#webpage`,
          url,
          name: 'Rust Anything Pro',
          description,
          ...modified(path),
          author: AUTHOR,
          publisher: { '@id': ORG_ID },
          mainEntity: { '@id': `${PLANS.url}#plan-pro` },
        },
        ...faqPage(url, PRO_FAQ.map(({ q, a }) => ({ q, a: a.replace(/\[([^\]]+)\]\([^)]+\)/g, '$1').replace(/`/g, '') }))),
        { '@type': 'SoftwareApplication', name: PLANS.free.name, url: PLANS.free.url,
          license: 'https://opensource.org/licenses/MIT',
          offers: { '@type': 'Offer', price: PLANS.free.price, priceCurrency: PLANS.currency } },
        ...softwareOffers(),
      ],
    })
  }
  if (rest === '/' || rest === '') {
    return jsonLd({
      '@context': 'https://schema.org',
      '@graph': [
        ORGANIZATION,
        ...(path === '/' ? softwareOffers() : []),
        {
          '@type': 'WebSite',
          '@id': `${SITE_ORIGIN}/#website`,
          name: 'Rust Anything',
          alternateName: ALT_NAMES,
          url: `${SITE_ORIGIN}/`,
          publisher: { '@id': ORG_ID },
        },
        {
          '@type': 'SoftwareApplication',
          name: 'Rust Anything',
          alternateName: ALT_NAMES,
          image: `${SITE_ORIGIN}/og/index.png`,
          applicationCategory: 'DeveloperApplication',
          operatingSystem: 'macOS, Linux, Windows',
          description,
          url: SITE_ORIGIN,
          downloadUrl: 'https://crates.io/crates/rust-anything',
          softwareHelp: `${SITE_ORIGIN}/docs/introduction/quick-start`,
          codeRepository: REPO_URL,
          license: 'https://opensource.org/licenses/MIT',
          offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
          author: AUTHOR,
          publisher: { '@id': ORG_ID },
          sameAs: [REPO_URL, 'https://crates.io/crates/rust-anything', 'https://www.npmjs.com/package/rust-anything'],
        },
      ],
    })
  }
  if (rest.startsWith('/docs/')) {
    return jsonLd({
      '@context': 'https://schema.org',
      '@graph': [
        {
          '@type': 'TechArticle',
          headline: title,
          description,
          url,
          mainEntityOfPage: url,
          ...modified(path),
          author: AUTHOR,
          publisher: { '@type': 'Organization', '@id': ORG_ID, name: 'Rust Anything', url: `${SITE_ORIGIN}/` },
        },
        {
          '@type': 'BreadcrumbList',
          itemListElement: [
            { '@type': 'ListItem', position: 1, name: 'Rust Anything', item: `${SITE_ORIGIN}${withLocale('/', localeOf(path))}` },
            { '@type': 'ListItem', position: 2, name: 'Docs', item: `${SITE_ORIGIN}${withLocale('/docs/introduction/what-is-rust-anything', localeOf(path))}` },
            { '@type': 'ListItem', position: 3, name: title, item: url },
          ],
        },
        ...faqPage(url, questionsIn(html)),
      ],
    })
  }
  return ''
}

const escapeAttr = (s: string) =>
  s.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

const decode = (s: string) =>
  s
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&amp;/g, '&')

function ogImageFor(path: string): string {
  const p = stripLocale(path)
  return p.startsWith('/docs/') ? `/og${p}.png` : '/og/index.png'
}

export default defineMiddleware(async (c, next) => {
  const raw = c.isRewritten() ? (c.originalUrl()?.pathname ?? c.req.path) : c.req.path
  const path = publicPath(raw)
  const reqUrl = new URL(c.req.url)
  if (reqUrl.hostname.startsWith('www.')) {
    return new Response(null, {
      status: 301,
      headers: { Location: `https://${reqUrl.hostname.slice(4)}${path}${reqUrl.search}` },
    })
  }
  const untranslated = stripLocale(path)
  if (untranslated !== path && ENGLISH_ONLY.has(untranslated)) {
    return new Response(null, { status: 301, headers: { Location: `${untranslated}${reqUrl.search}` } })
  }
  c.set('shared', { path })
  c.set('headDefaults', {
    script: [{ innerHTML: THEME_BOOTSTRAP }, { innerHTML: EXTERNAL_LINKS }, { innerHTML: CLICK_COUNTER }],
    meta: [
      { property: 'og:image', content: `${SITE_ORIGIN}${ogImageFor(path)}` },
      { name: 'twitter:image', content: `${SITE_ORIGIN}${ogImageFor(path)}` },
    ],
  })
  await next()

  if (c.req.method !== 'GET' && c.req.method !== 'HEAD') return
  const res = c.res
  if (!(res.headers.get('content-type') ?? '').includes('text/html')) return
  // Void emits focusable heading links hidden from assistive technology.
  // Give each permalink the same accessible name as its visible heading.
  const html = (await res.text()).replace(
    /<a class="header-anchor" href="#([^"]+)" aria-hidden="true">/g,
    '<a class="header-anchor" href="#$1" aria-labelledby="$1">',
  )
  const headEnd = html.indexOf('</head>')
  const rebuild = (body: string) => {
    const headers = new Headers(res.headers)
    headers.delete('content-length')
    c.res = new Response(body, { status: res.status, statusText: res.statusText, headers })
  }
  if (headEnd === -1) return rebuild(html)
  const head = html.slice(0, headEnd)
  const title =
    decode(head.match(/<title>([\s\S]*?)<\/title>/i)?.[1] ?? '').replace(/\s+·\s+Rust Anything\s*$/, '') ||
    'Rust Anything'
  const descMatch = head.match(/<meta[^>]*name="description"[^>]*content="([^"]*)"/i)
  const description = descMatch ? decode(descMatch[1]) : DESCRIPTION
  const found = res.status < 400
  const rest = stripLocale(path)
  const home = found && (rest === '/' || rest === '')
  const pageTitle = home ? `Rust Anything: ${title}` : ''
  const socialTitle = path === '/pro' ? 'Rust Anything Pro' : pageTitle || title
  const tags = [
    `<link rel="preload" href="${monaSans}" as="font" type="font/woff2" crossorigin>`,
    descMatch ? '' : `<meta name="description" content="${escapeAttr(description)}">`,
    `<meta property="og:title" content="${escapeAttr(socialTitle)}">`,
    `<meta property="og:description" content="${escapeAttr(description)}">`,
    `<meta name="twitter:title" content="${escapeAttr(socialTitle)}">`,
    `<meta name="twitter:description" content="${escapeAttr(description)}">`,
    found ? `<meta property="og:url" content="${SITE_ORIGIN}${path}">` : '',
    found ? `<link rel="canonical" href="${SITE_ORIGIN}${path}">` : '',
    `<link rel="alternate" type="text/plain" title="llms.txt" href="${SITE_ORIGIN}/llms.txt">`,
    found ? structuredData(path, title, description, html) : '',
  ].join('')
  const info = localeInfo(localeOf(path))
  const htmlOpen = `<html lang="${info.lang}"${'rtl' in info && info.rtl ? ' dir="rtl"' : ''}`
  const alternates = found && (rest === '/' || rest.startsWith('/docs/')) ? LOCALE_LINKS(rest) : ''
  const titledHead = pageTitle
    ? head.replace(/<title>[\s\S]*?<\/title>/i, `<title>${escapeAttr(pageTitle)}</title>`)
    : head
  rebuild((titledHead + tags + alternates + html.slice(headEnd)).replace(/<html lang="en"/, htmlOpen))
})
