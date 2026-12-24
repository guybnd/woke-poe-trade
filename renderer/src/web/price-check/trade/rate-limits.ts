// How often the trade site may be asked. Each answer says which rules hold for
// searches, bulk exchange or listings, and how much of them this connection has
// used; the app keeps the same count, so that it waits by itself instead of
// being turned away.
import { shallowReactive } from 'vue'
import { AppConfig } from '@/web/Config'
import type { PriceCheckWidget } from '@/web/overlay/interfaces'
import { RateLimiter } from './RateLimiter'

type Limits = Set<RateLimiter>

// One request in five seconds, until the first answer brings the real rules.
const untilTold = (): Limits => shallowReactive(new Set([new RateLimiter(1, 5)]))

export const RATE_LIMIT_RULES = {
  SEARCH: untilTold(),
  EXCHANGE: untilTold(),
  FETCH: untilTold()
}

// A connection that asked too often is shut out for longer than the rule's own
// window, so the count alone would let the next request through too soon. By
// performance.now(): the PC's clock can be put back or forward meanwhile.
const shutOutUntil = new WeakMap<Limits, number>()
const UNKNOWN_PENALTY_SECONDS = 60

export function restrictedMs (limits: Limits): number {
  return Math.max((shutOutUntil.get(limits) ?? 0) - performance.now(), 0)
}

function shutOut (limits: Limits, seconds: number): void {
  const ms = Math.max(restrictedMs(limits), seconds * 1000)
  shutOutUntil.set(limits, performance.now() + ms)
}

// retry-countdown.ts reads the seconds back out of this text.
const retryAfter = (seconds: number) => new Error(`Retry after ${seconds} seconds`)

export function throwIfRestricted (limits: Limits): void {
  const ms = restrictedMs(limits)
  if (ms > 0) throw retryAfter(Math.ceil(ms / 1000))
}

/** Call after `adjustRateLimits`: a 429 becomes the wait the site asked for. */
export function throwIfRateLimited (limits: Limits, response: Response): void {
  if (response.status !== 429) return
  if (!restrictedMs(limits)) shutOut(limits, UNKNOWN_PENALTY_SECONDS)
  throwIfRestricted(limits)
}

interface SiteRule { max: number, window: number, used: number, penalty: number }

// x-rate-limit-rules: Ip,Account
// x-rate-limit-ip: 8:10:60,15:60:120        requests : seconds : seconds shut out
// x-rate-limit-ip-state: 1:10:0,4:60:0      used : seconds : seconds still shut out
function siteRules (headers: Headers): SiteRule[] {
  const table = (header: string) => (headers.get(header) ?? '').split(',').map(row => row.split(':').map(Number))
  const names = (headers.get('x-rate-limit-rules') ?? '').split(',').map(name => name.trim()).filter(Boolean)
  return names.flatMap(name => {
    const state = table(`x-rate-limit-${name}-state`)
    return table(`x-rate-limit-${name}`).map(([max, window], i) => ({
      max, window, used: state[i]?.[0] || 0, penalty: state[i]?.[2] || 0
    }))
  })
}

/**
 * Takes over the rules and the count an answer came with.
 * @param alone nothing else was asked between this question and its answer, so
 *   the site's count is the whole truth, also when it's lower than the app's
 */
export function adjustRateLimits (limits: Limits, headers: Headers, alone = false): void {
  const told = siteRules(headers)

  const penalty = Math.max(Number(headers.get('retry-after')) || 0, ...told.map(rule => rule.penalty))
  if (penalty > 0) shutOut(limits, penalty)

  // The site starts a window when the request reaches it, later than the app does.
  const latency = AppConfig<PriceCheckWidget>('price-check')!.apiLatencySeconds
  const rules = told
    .filter(rule => rule.max > 0 && rule.window > 0)
    .map(rule => ({ ...rule, window: rule.window + latency }))
  if (!rules.length) return

  const isSame = (a: { max: number, window: number }, b: { max: number, window: number }) =>
    a.max === b.max && a.window === b.window

  for (const limit of limits) {
    if (rules.some(rule => isSame(rule, limit))) continue
    limits.delete(limit)
    limit.destroy()
  }

  for (const rule of rules) {
    let limit = Array.from(limits).find(known => isSame(rule, known))
    if (!limit) {
      limit = new RateLimiter(rule.max, rule.window)
      limits.add(limit)
    }
    // Requests the app doesn't know of (the browser, another app on this
    // connection). The site can count past its own limit; the app stops at it.
    for (let missing = Math.min(rule.used, rule.max) - limit.stack.length; missing > 0; missing--) limit.take()
    // Requests found out about late (above, or on the app's start) hold their
    // place for a whole window from then, longer than the site counts them.
    // The question itself is always counted: a 0 is a count that wasn't sent.
    if (alone && rule.used > 0) limit.giveBack(limit.stack.length - rule.used)
  }
}

/**
 * Throws the wait when these requests would have to stand in line for `most`
 * milliseconds or more. A wait they'd have even with nothing used yet isn't held against them.
 */
export function preventQueueCreation (targets: Array<{ count: number, limiters: Limits }>, most = 1500): void {
  for (const target of targets) throwIfRestricted(target.limiters)

  const waits = targets.map(({ count, limiters }) => {
    const ms = RateLimiter.estimateTime(count, limiters)
    return ms === RateLimiter.estimateTime(count, limiters, true) ? 0 : ms
  })
  const longest = Math.max(...waits)
  if (longest >= most) throw retryAfter(Math.round(longest / 1000))
}
