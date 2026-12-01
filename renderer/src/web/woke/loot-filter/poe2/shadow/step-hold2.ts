// Sticky steps for our own PoE 2 filter (PoE 1's ../../step-hold.ts, Guy's
// pick A, 2026-12-01): an item stepped by its poe.ninja price only changes
// step once its price has cleared the line by 20% going up or 50% going down
// and stayed past it for about a day. A price wobbling around a line then
// never flips the item's look from one poe.ninja refresh to the next.
//
// NeverSink's PoE 2 filter has no prices of ours in it (its steps are its
// own lists), so this applies to our own filter only (own2.ts), which shadow
// mode judges beside it.
//
// Each item keeps a reference price `p`: the price its step is judged from.
// While a new price would put it on another step but hasn't cleared the line
// by the buffer, or hasn't held there a day, the item counts at `p`. A move
// within the same step just takes the new price. Strictness and the divine
// rate change the steps, and the steps are worked out again from `p` (a level
// where both prices share a step shows today's price but keeps the hold).

// PoE 1's buffers and day (kept apart: PoE 1's file is its filter's own).
export const HOLD_UP = 0.2
export const HOLD_DOWN = 0.5
export const HOLD_MS = 24 * 3_600_000

export interface StepHold2 {
  league: string
  // Reference price of each item (chaos), by name.
  p: Record<string, number>
  // Since when a held item's new price has cleared the line: positive going
  // up, negative going down (a turn the other way starts the day again).
  s: Record<string, number>
}

export interface Held2 {
  // The price each item counts at, by name (only priced items).
  price: Map<string, number>
  // Items counting at their reference price instead of today's.
  held: Set<string>
  next: StepHold2
}

// The step an item gets at a price (own2.ts stepOf2, at this strictness,
// divine rate and the item's group).
export type StepOf2 = (name: string, chaos: number) => string

// Which items keep their old price. `hold` null or another league's: every
// item starts at today's price. Items not priced now (thin for a while, the
// prices not in yet) keep their entries untouched.
export function holdPrices2 (live: ReadonlyMap<string, number>, stepOf: StepOf2, hold: StepHold2 | null, league: string, now: number): Held2 {
  const prev = hold && hold.league === league ? hold : null
  const next: StepHold2 = { league, p: { ...prev?.p }, s: {} }
  const price = new Map<string, number>()
  const held = new Set<string>()
  for (const [name, chaos] of live) {
    if (!(chaos > 0)) continue
    const was = prev?.p[name]
    const take = (ref: number) => { next.p[name] = ref; price.set(name, chaos) }
    if (was == null || !(was > 0) || was === chaos) { take(chaos); continue }
    const old = stepOf(name, was)
    // Same step now: today's price shows. The reference follows it only once
    // it's past the buffer, so a Strictness or divine rate that lines the two
    // up for a while doesn't let a held item go.
    if (stepOf(name, chaos) === old) { take(chaos > was * (1 + HOLD_UP) || chaos * (1 + HOLD_DOWN) < was ? chaos : was); continue }
    const up = chaos > was
    const edge = up ? chaos / (1 + HOLD_UP) : chaos * (1 + HOLD_DOWN)
    const cleared = (up ? edge > was : edge < was) && stepOf(name, edge) !== old
    const keep = (since?: number) => {
      next.p[name] = was
      if (since != null) next.s[name] = up ? since : -since
      price.set(name, was)
      held.add(name)
    }
    if (!cleared) { keep(); continue }
    const mark = prev?.s[name]
    const since = mark != null && (mark > 0) === up ? Math.abs(mark) : now
    if (now - since >= HOLD_MS) take(chaos)
    else keep(since)
  }
  for (const [name, since] of Object.entries(prev?.s ?? {})) if (!live.has(name)) next.s[name] = since
  return { price, held, next }
}

// Kept in <userData>/woke-docs/loot-filter/poe2-step-hold.json, apart from
// PoE 1's (both games have a "Standard").
export const STEP_HOLD2_DOC = { collection: 'loot-filter', key: 'poe2-step-hold' } as const

export function normalizeHold2 (x: unknown): StepHold2 | null {
  if (!x || typeof x !== 'object') return null
  const h = x as Partial<StepHold2>
  if (typeof h.league !== 'string' || !h.p || typeof h.p !== 'object') return null
  const nums = (o: unknown, ok: (v: number) => boolean) => Object.fromEntries(Object.entries(o && typeof o === 'object' ? o : {}).filter(([, v]) => typeof v === 'number' && Number.isFinite(v) && ok(v))) as Record<string, number>
  return { league: h.league, p: nums(h.p, v => v > 0), s: nums(h.s, v => v !== 0) }
}

export function sameHold2 (a: StepHold2 | null, b: StepHold2 | null): boolean {
  return JSON.stringify(a) === JSON.stringify(b)
}
