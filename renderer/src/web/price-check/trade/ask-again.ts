// While the trade site takes its time, the player can ask the same once more. The
// first request stays under way: whichever is answered first counts (ask-site.ts).
import { shallowReactive } from 'vue'

/** A request this long without an answer can be asked again. */
export const TRY_AGAIN_AFTER_SECONDS = 5

export interface Waiting {
  isSlow: boolean
  isAskedAgain: boolean
  timer: ReturnType<typeof setTimeout>
  /** Sends it once more. Throws the wait when the rate limit has no place for it. */
  ask: () => void
}

/** The questions of one search that are waiting for an answer, first asked first. */
export class AskAgain {
  private readonly waiting = shallowReactive<Waiting[]>([])

  add (ask: () => void): Waiting {
    const added: Waiting = shallowReactive({
      isSlow: false,
      isAskedAgain: false,
      timer: setTimeout(() => { added.isSlow = true }, TRY_AGAIN_AFTER_SECONDS * 1000),
      ask
    })
    this.waiting.push(added)
    return added
  }

  remove (waiting: Waiting): void {
    clearTimeout(waiting.timer)
    const at = this.waiting.indexOf(waiting)
    if (at !== -1) this.waiting.splice(at, 1)
  }

  // Only the first counts: one press sends one request, and once for each question.
  get isReady (): boolean {
    const first = this.waiting.at(0)
    return !!first && first.isSlow && !first.isAskedAgain
  }

  get isAskedAgain (): boolean {
    return this.waiting.at(0)?.isAskedAgain === true
  }

  /** What stops it, when the rate limit does; else null. */
  press (): string | null {
    if (!this.isReady) return null
    const first = this.waiting[0]
    try {
      first.ask()
    } catch (err) {
      return (err as Error).message
    }
    first.isAskedAgain = true
    return null
  }
}
