// One question to the trade site: waits for its turn under the site's rules,
// sends it, and keeps the count the answer comes with.
import { tagHeader, type TradeCallTag } from '@/web/woke/trade-allowance/type-label'
import { Host } from '@/web/background/IPC'
import { poeWebApi } from '@/web/Config'
import { RateLimiter } from './RateLimiter'
import { noteAnswered, noteSent, throwIfRateLimited, throwIfRestricted } from './rate-limits'

/** How long the app keeps an answer of the trade site. */
export const ANSWER_SECONDS = 300

/**
 * How long the site gets to answer, from when a request is sent: standing in our
 * own line isn't in it. The site usually answers within a second; one that's
 * struggling can take many, and giving up on it early only costs another request.
 */
export const ANSWER_LIMIT_SECONDS = 20

export const NO_ANSWER = "Trade site didn't answer"

export function isNoAnswer (err: unknown): boolean {
  return err instanceof Error && err.message === NO_ANSWER
}

async function inTime<T> (ask: (signal: AbortSignal) => Promise<T>): Promise<T> {
  const giveUp = new AbortController()
  let timer: ReturnType<typeof setTimeout> | undefined
  const tooLate = new Promise<never>((_resolve, reject) => {
    timer = setTimeout(() => {
      reject(new Error(NO_ANSWER))
      giveUp.abort()
    }, ANSWER_LIMIT_SECONDS * 1000)
  })
  try {
    return await Promise.race([ask(giveUp.signal), tooLate])
  } finally {
    clearTimeout(timer)
  }
}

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
  // Looked at before the turn is taken: a question left unsent uses none of the allowance.
  await RateLimiter.waitMulti(limits, () => {
    beforeSending?.()
    // The site can shut us out while this waits for its turn.
    throwIfRestricted(limits)
    noteSent(limits)
  })

  // Once for each question: one given up on keeps its place, as the site may have counted it.
  let isNoted = false
  const note = (headers: Headers | null) => {
    if (isNoted) return
    isNoted = true
    noteAnswered(limits, headers)
  }
  try {
    return await inTime(async (signal) => {
      const response = await Host.proxy(`${poeWebApi()}${path}`, body === undefined
        ? { headers: tagHeader(tag), signal }
        : {
            method: 'POST',
            headers: { 'Accept': 'application/json', 'Content-Type': 'application/json', ...tagHeader(tag) },
            body: JSON.stringify(body),
            signal
          })
      note(response.headers)
      throwIfRateLimited(limits, response)

      const answer = await response.json() as T & { error?: { code: number, message: string } | null }
      if (answer.error) throw new Error(answer.error.message)
      return answer
    })
  } finally {
    note(null)
  }
}
