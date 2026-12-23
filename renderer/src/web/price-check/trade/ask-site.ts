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

export async function askTradeSite<T> (path: string, { limits, body, tag, beforeSending }: Question): Promise<T> {
  await RateLimiter.waitMulti(limits)
  beforeSending?.()
  // The site can shut us out while this waits for its turn.
  throwIfRestricted(limits)

  const response = await Host.proxy(`${poeWebApi()}${path}`, body === undefined
    ? { headers: tagHeader(tag) }
    : {
        method: 'POST',
        headers: { 'Accept': 'application/json', 'Content-Type': 'application/json', ...tagHeader(tag) },
        body: JSON.stringify(body)
      })
  adjustRateLimits(limits, response.headers)
  throwIfRateLimited(limits, response)

  const answer = await response.json() as T & { error?: { code: number, message: string } | null }
  if (answer.error) throw new Error(answer.error.message)
  return answer
}
