import { defineHandler } from 'void'
import { EVENT_TARGETS, type EventTarget } from '../../lib/events'

const PAGE = /^\/[a-z0-9/-]{0,100}$/

export const POST = defineHandler(async (c) => {
  const origin = c.req.header('origin')
  if (!origin || origin !== new URL(c.req.url).origin) return c.body(null, 403)
  if (Number(c.req.header('content-length') ?? 0) > 300) return c.body(null, 413)
  const raw = await c.req.text()
  if (raw.length > 300) return c.body(null, 413)
  let body: unknown
  try {
    body = JSON.parse(raw)
  } catch {
    return c.body(null, 400)
  }
  const { page, to } = (body ?? {}) as Record<string, unknown>
  if (typeof page !== 'string' || !PAGE.test(page) || !EVENT_TARGETS.includes(to as EventTarget)) return c.body(null, 400)
  console.log(JSON.stringify({ event: 'pro_click', page, to }))
  return c.body(null, 204)
})
