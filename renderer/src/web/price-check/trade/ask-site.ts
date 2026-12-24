// One question to the trade site: waits for its turn under the site's rules,
// sends it, and keeps the count the answer comes with.
import { tagHeader, type TradeCallTag } from '@/web/woke/trade-allowance/type-label'
import { Host } from '@/web/background/IPC'
import { poeWebApi } from '@/web/Config'
import { RateLimiter } from './RateLimiter'
import { adjustRateLimits, throwIfRateLimited, throwIfRestricted } from './rate-limits'

/** How long the app keeps an answer of the trade site. */
export const ANSWER_SECONDS = 300

interface Question {
  limits: Set<RateLimiter>
  /** Sent as JSON; a question without one is a plain read. */
  body?: unknown
  /** Which tool asks, for the trade allowance card (woke/trade-allowance). */
  tag?: TradeCallTag
  /** Called when its turn has come. Throw to leave it unsent. */
  beforeSending?: () => void
}

// Per kind of question: how many took their turn, and how many of those have been answered.
const traffic = new WeakMap<Set<RateLimiter>, { sent: number, done: number }>()

export async function askTradeSite<T> (path: string, { limits, body, tag, beforeSending }: Question): Promise<T> {
  const count = traffic.get(limits) ?? { sent: 0, done: 0 }
  traffic.set(limits, count)
  let wasQuiet = false
  let mine = 0
  // Looked at before the turn is taken: a question left unsent uses none of the allowance.
  await RateLimiter.waitMulti(limits, () => {
    beforeSending?.()
    // The site can shut us out while this waits for its turn.
    throwIfRestricted(limits)
    wasQuiet = count.sent === count.done
    mine = ++count.sent
  })

  const response = await Host.proxy(`${poeWebApi()}${path}`, body === undefined
    ? { headers: tagHeader(tag) }
    : {
        method: 'POST',
        headers: { 'Accept': 'application/json', 'Content-Type': 'application/json', ...tagHeader(tag) },
        body: JSON.stringify(body)
      }).finally(() => { count.done += 1 })
  adjustRateLimits(limits, response.headers, wasQuiet && count.sent === mine)
  throwIfRateLimited(limits, response)

  const answer = await response.json() as T & { error?: { code: number, message: string } | null }
  if (answer.error) throw new Error(answer.error.message)
  return answer
}
