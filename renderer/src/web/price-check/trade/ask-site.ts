// One question to the trade site: waits for its turn under the site's rules,
// sends it, and keeps the count the answer comes with.
import { tagHeader, type TradeCallTag } from '@/web/woke/trade-allowance/type-label'
import { Host } from '@/web/background/IPC'
import { poeWebApi } from '@/web/Config'
import type { AskAgain, Waiting } from './ask-again'
import { RateLimiter } from './RateLimiter'
import { noteAnswered, noteSent, preventQueueCreation, throwIfRateLimited, throwIfRestricted } from './rate-limits'

/** How long the app keeps an answer of the trade site. */
export const ANSWER_SECONDS = 300

/**
 * How long the site gets to answer, from when a request is sent: standing in our
 * own line isn't in it. It usually answers within a second. The player can ask
 * again sooner (ask-again.ts), which starts these seconds over.
 */
export const ANSWER_LIMIT_SECONDS = 10

export const NO_ANSWER = "Trade site didn't answer"

export function isNoAnswer (err: unknown): boolean {
  return err instanceof Error && err.message === NO_ANSWER
}

interface Question {
  limits: Set<RateLimiter>
  /** Sent as JSON; a question without one is a plain read. */
  body?: unknown
  /** Which tool asks, for the trade allowance card (woke/trade-allowance). */
  tag?: TradeCallTag
  /** Called when its turn has come. Throw to leave it unsent. */
  beforeSending?: () => void
  /** Lets the player ask once more while the answer is awaited. */
  again?: AskAgain
}

/** The first answer counts, whichever request it is to; the other is dropped. */
export function askTradeSite<T> (path: string, question: Question): Promise<T> {
  const { limits, again } = question
  return new Promise<T>((resolve, reject) => {
    const sent: Array<() => void> = []
    let open = 0
    let isOver = false
    let clock: ReturnType<typeof setTimeout> | undefined
    let waiting: Waiting | undefined

    function finish () {
      isOver = true
      clearTimeout(clock)
      if (waiting) again!.remove(waiting)
      for (const drop of sent) drop()
    }
    function startClock () {
      clearTimeout(clock)
      clock = setTimeout(() => {
        finish()
        reject(new Error(NO_ANSWER))
      }, ANSWER_LIMIT_SECONDS * 1000)
    }

    async function ask () {
      open += 1
      try {
        const answer = await askOnce<T>(path, question, () => isOver, (drop) => {
          sent.push(drop)
          startClock()
          waiting ??= again?.add(() => {
            // Throws the wait when there's no place for it now: nothing is sent then.
            preventQueueCreation([{ count: 1, limiters: limits }])
            startClock()
            ask().catch(reject)
          })
        })
        if (isOver) return
        finish()
        resolve(answer)
      } catch (err) {
        open -= 1
        // The other request can still be answered.
        if (isOver || open > 0) return
        finish()
        reject(err instanceof Error ? err : new Error(String(err)))
      }
    }
    ask().catch(reject)
  })
}

/** @param onSent gets what drops the request: its answer isn't waited for any longer */
async function askOnce<T> (path: string, { limits, body, tag, beforeSending }: Question, isOver: () => boolean, onSent: (drop: () => void) => void): Promise<T> {
  // Looked at before the turn is taken: a question left unsent uses none of the allowance.
  await RateLimiter.waitMulti(limits, () => {
    if (isOver()) throw new Error('Answered meanwhile')
    beforeSending?.()
    // The site can shut us out while this waits for its turn.
    throwIfRestricted(limits)
    noteSent(limits)
  })

  // Once for each request: one that's dropped keeps its place, as the site may have counted it.
  let isNoted = false
  const note = (headers: Headers | null) => {
    if (isNoted) return
    isNoted = true
    noteAnswered(limits, headers)
  }
  const stop = new AbortController()
  const { signal } = stop
  onSent(() => { stop.abort(); note(null) })
  try {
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
  } finally {
    note(null)
  }
}
