// One rule of the trade site: at most `max` requests within `window` seconds.
// Every request sent holds a place until its window has passed; a request that
// finds no place free waits for one.
import { shallowReactive, shallowRef } from 'vue'

interface Place {
  /** When it comes free, by performance.now(): the PC's clock can be put back or forward meanwhile. */
  until: number
  timer: ReturnType<typeof setTimeout>
}

export class RateLimiter {
  /** The places taken, oldest first. */
  readonly stack = shallowReactive<Place[]>([])
  /** How many requests are waiting for a place. */
  readonly queue = shallowRef(0)

  private waiting: Array<() => void> = []

  constructor (
    readonly max: number,
    readonly window: number
  ) {}

  get available (): number {
    return Math.max(this.max - this.stack.length, 0)
  }

  /** Counts one request against the rule. Look at `available` first. */
  take (): void {
    const ms = this.window * 1000
    const place: Place = {
      until: performance.now() + ms,
      timer: setTimeout(() => {
        this.stack.splice(this.stack.indexOf(place), 1)
        this.wakeAll()
      }, ms)
    }
    this.stack.push(place)
  }

  /** Lets the oldest places go before their window has passed. */
  giveBack (count: number): void {
    if (count <= 0) return
    for (const place of this.stack.splice(0, count)) clearTimeout(place.timer)
    this.wakeAll()
  }

  /** The site replaced this rule: its places are let go, and whoever waits looks at the new rules. */
  destroy (): void {
    for (const place of this.stack) clearTimeout(place.timer)
    this.stack.length = 0
    this.wakeAll()
  }

  private wakeAll (): void {
    const waiting = this.waiting
    this.waiting = []
    for (const wake of waiting) wake()
  }

  private async nextFreed (): Promise<void> {
    this.queue.value += 1
    await new Promise<void>(resolve => { this.waiting.push(resolve) })
    this.queue.value -= 1
  }

  /**
   * Waits until every rule has a place free, then takes one of each. The rules
   * are read again after each wait, as the site can replace or add one
   * meanwhile; nothing can come between the last look and the taking.
   * `beforeTaking` can throw to give the turn up without using a place.
   */
  static async waitMulti (limiters: Iterable<RateLimiter>, beforeTaking?: () => void): Promise<void> {
    for (;;) {
      const full = Array.from(limiters).filter(rule => !rule.available)
      if (!full.length) break
      await Promise.all(full.map(async rule => { await rule.nextFreed() }))
    }
    beforeTaking?.()
    for (const rule of limiters) rule.take()
  }

  /**
   * How many milliseconds from now the last of `count` requests could go out.
   * Requests already waiting aren't counted: they may be waiting for another
   * rule, so the time is too short while there are any.
   */
  static estimateTime (count: number, limiters: Iterable<RateLimiter>, asIfUnused = false): number {
    const now = performance.now()
    const rules = Array.from(limiters, rule => ({
      max: rule.max,
      ms: rule.window * 1000,
      taken: asIfUnused ? [] : rule.stack.map(place => place.until - now)
    }))

    let at = 0
    for (let sent = 0; sent < count; sent++) {
      for (;;) {
        const full = rules.filter(rule => rule.taken.length >= rule.max)
        if (!full.length) break
        at = Math.max(at, ...full.map(rule => rule.taken[0]))
        for (const rule of rules) rule.taken = rule.taken.filter(until => until > at)
      }
      for (const rule of rules) rule.taken.push(at + rule.ms)
    }
    return at
  }
}
