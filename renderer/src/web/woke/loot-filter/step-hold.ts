// Sticky steps (Guy's pick A, 2026-12-01, WOKEPOET-858): an item the Loot
// tab steps by its price only changes step once its price has cleared the
// step's line by 20% going up or 50% going down, and stayed past it for
// about a day. A price wobbling around a line then never flips the item's
// look from one poe.ninja refresh to the next.
//
// It works on the price each item counts at (`p`, before your bias): while a
// new price would put the item on other steps, but hasn't cleared the line
// by the buffer or hasn't held a day, the item keeps counting at the price it
// had. A move that stays within the same steps just takes the new price.
// The buffers are the ones the old NeverSink re-tier used (economy.ts
// planRetier). Fake poe.ninja prices are already held before this
// (shared/price-trust.ts); this is about real prices sitting on a line.
//
// Your own changes always apply at once: a price, step, bias or Collecting
// you set, a unique you leave out of an average (the key changes), and
// Strictness or a ruler (the steps are worked out again from the held price).
// Guesses (est.) and rows with no price aren't held.
import type { CurrencyItem } from './currency-weights'
import type { CurrencySettings, ItemEdit } from './currency-settings'

// The steps an item gets at a price (currency-weights.ts stacksFor), passed
// in so this file stays out of that one's imports.
export type StepsOf = (it: CurrencyItem, cfg: CurrencySettings) => ReadonlyArray<number | null>

export const HOLD_UP = 0.2
export const HOLD_DOWN = 0.5
export const HOLD_MS = 24 * 3_600_000

export interface StepHold {
  league: string
  // The price (chaos each, before your bias) each item counts at.
  p: Record<string, number>
  // Since when a held item's new price has cleared the line.
  s: Record<string, number>
}

// What the Loot tab shows on a held item.
export interface HeldInfo {
  // poe.ninja's price now (with your bias), while the item counts at `chaos`.
  live: number
  // Since when the new price has cleared the line (absent: not by enough yet).
  since?: number
}

export function holdKey (it: Pick<CurrencyItem, 'type' | 'name' | 'cat' | 'uniques'>): string {
  // A unique base's average changes when you leave a unique out or tick a
  // boss one in: a new key, so the new price applies at once.
  const out = it.uniques?.filter(u => u.out || u.bossIn).map(u => u.name).sort().join(',')
  return `${it.cat}|${it.name}${out ? `|${out}` : ''}`
}

function holdable (it: CurrencyItem): boolean {
  return !it.est && !it.own && !it.none && !it.free && it.fixed == null && it.type !== 'gold' && it.chaos > 0
}

const multOf = (edits: Record<string, ItemEdit>, name: string) => edits[name]?.mult ?? 1

// Works out which items keep their old price. `hold` null: nothing saved yet
// (or another league), so every item starts at today's price.
export function holdSteps (items: CurrencyItem[], cfg: CurrencySettings, stacksFor: StepsOf, hold: StepHold | null, league: string, now: number): { items: CurrencyItem[], next: StepHold } {
  const prev = hold && hold.league === league ? hold : null
  const next: StepHold = { league, p: {}, s: {} }
  const out = items.map(it => {
    if (!holdable(it)) return it
    const mult = multOf(cfg.items, it.name)
    const key = holdKey(it)
    const live = it.chaos / mult
    const was = prev?.p[key]
    const keep = (chaos: number, since?: number): CurrencyItem => {
      next.p[key] = chaos
      if (since != null) next.s[key] = since
      return chaos === live ? it : { ...it, chaos: chaos * mult, held: { live: it.chaos, ...(since != null ? { since } : {}) } }
    }
    if (was == null || !(was > 0) || was === live) return keep(live)
    const steps = (chaos: number) => JSON.stringify(stacksFor({ ...it, chaos: chaos * mult }, cfg))
    const old = steps(was)
    if (steps(live) === old) return keep(live)
    const edge = live > was ? live / (1 + HOLD_UP) : live * (1 + HOLD_DOWN)
    const cleared = (live > was ? edge > was : edge < was) && steps(edge) !== old
    if (!cleared) return keep(was)
    const since = prev?.s[key] ?? now
    return now - since >= HOLD_MS ? keep(live) : keep(was, since)
  })
  return { items: out, next }
}

// The Loot tab's rows: the prices the filter counts them at (holdSteps ran
// in the last build).
export function withHold (items: CurrencyItem[], hold: StepHold | null, edits: Record<string, ItemEdit> = {}): CurrencyItem[] {
  if (!hold) return items
  return items.map(it => {
    if (!holdable(it)) return it
    const key = holdKey(it)
    const was = hold.p[key]
    const mult = multOf(edits, it.name)
    if (was == null || was === it.chaos / mult) return it
    const since = hold.s[key]
    return { ...it, chaos: was * mult, held: { live: it.chaos, ...(since != null ? { since } : {}) } }
  })
}

export function sameHold (a: StepHold | null, b: StepHold | null): boolean {
  return JSON.stringify(a) === JSON.stringify(b)
}

// Kept in <userData>/woke-docs/loot-filter/step-hold.json: a price for every
// stepped item is too much for the settings file, which is written whole.
export const STEP_HOLD_DOC = { collection: 'loot-filter', key: 'step-hold' } as const

export function normalizeHold (x: unknown): StepHold | null {
  if (!x || typeof x !== 'object') return null
  const h = x as Partial<StepHold>
  if (typeof h.league !== 'string' || !h.p || typeof h.p !== 'object') return null
  const nums = (o: unknown) => Object.fromEntries(Object.entries(o && typeof o === 'object' ? o : {}).filter(([, v]) => typeof v === 'number' && Number.isFinite(v) && v > 0)) as Record<string, number>
  return { league: h.league, p: nums(h.p), s: nums(h.s) }
}

// The hover on a held price in the Loot tab.
export function heldTitle (h: HeldInfo, at = new Date()): string {
  const c = (n: number) => `${n >= 100 ? Math.round(n).toLocaleString('en-US') : +n.toPrecision(3)}c`
  const lead = `Held so its step doesn't flip: poe.ninja says ${c(h.live)} now.`
  if (h.since == null) return `${lead} It moves once the price clears the step's line by 20% (50% going down) for a day.`
  const when = new Date(h.since + HOLD_MS)
  const time = when.toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })
  return `${lead} Past the step's line since ${new Date(h.since).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })}: it moves ${when.getDate() === at.getDate() ? 'at' : 'tomorrow at'} ${time} if it stays there.`
}
