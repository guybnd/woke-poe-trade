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
// Strictness or a ruler (the steps are worked out again from the held price;
// a level where both prices share a step shows today's but keeps the hold).
// Guesses (est.) and rows with no price aren't held.
//
// Review price moves (Guy 2026-12-15, optional, off by default): a price
// that would change the step one of an item shows at never moves it by
// itself, whatever the buffer, the day or a 3x jump say. It waits on the
// Prices tab until you Apply it (the item takes today's price), Keep it (it
// stays put until the price moves it to yet another step) or ask for it again
// tomorrow. A move that only changes stacks (one still shows at the same
// step) follows the sticky steps as when review is off. "Review drops only"
// (Guy's pick, 2026-12-15) lets rises follow them too: a rise only makes an
// item show bigger.
import type { CurrencyItem } from './currency-weights'
import type { CurrencySettings, ItemEdit } from './currency-settings'
import { lootPriceText } from './loot-game'
import { CRAFTED_CATS } from './crafted2'

// The steps an item gets at a price (currency-weights.ts stacksFor), passed
// in so this file stays out of that one's imports.
export type StepsOf = (it: CurrencyItem, cfg: CurrencySettings) => ReadonlyArray<number | null>

export const HOLD_UP = 0.2
export const HOLD_DOWN = 0.5
export const HOLD_MS = 24 * 3_600_000
// A price three times higher or lower isn't wobbling on a line: it moved
// (Guy 2026-12-12: a PoE 2 unique base held at 0.28 ex on launch day while
// its uniques sold for 2 ex). It applies at once.
export const HOLD_JUMP = 3
// Needs a second look (Guy's pick, 2026-12-15, WOKEPOET-997): a rise of 10x
// or more, or a new price the caller doubts (price-review.ts itemDoubt: under 5
// listings, a fake-price sign), never moves an item at once. It waits until
// the new price has held 3 days past the line, and in review mode it always
// asks, even a rise under "Review drops only".
export const DOUBT_JUMP = 10
export const DOUBT_MS = 3 * HOLD_MS

// A rise of 10x or more. A 10x drop to a well-traded price isn't doubtful
// (Guy's pick, 2026-12-15, WOKEPOET-1002): launch week's guesses were thin,
// so a big drop is mostly the market correcting one. It goes to Going down
// and, in Automatic, waits the normal day (bigDrop) instead of moving at once.
export function bigJump (m: { ref: number, live: number }): boolean {
  return m.ref > 0 && m.live > 0 && m.live >= m.ref * DOUBT_JUMP
}

export function bigDrop (m: { ref: number, live: number }): boolean {
  return m.ref > 0 && m.live > 0 && m.live * DOUBT_JUMP <= m.ref
}

export interface StepHold {
  league: string
  // The reference price (chaos each, before your bias) of each item: what
  // its steps are judged from. It only moves when a new price takes over.
  p: Record<string, number>
  // Since when a held item's new price has cleared the line: positive going
  // up, negative going down (a turn the other way starts the day again).
  s: Record<string, number>
  // Items counting at their reference price in the last build instead of
  // today's (what the Loot tab marks "held").
  h?: Record<string, 1>
  // Review mode: items whose move waits for you.
  r?: Record<string, 1>
  // Review mode: items you kept where they are, with the price (chaos each,
  // before your bias) you kept them at. A move to other steps than that
  // price's asks again.
  k?: Record<string, number>
  // When you kept each (ms), for how long it has been held.
  kt?: Record<string, number>
  // The price each was counting at when you kept it: a Keep is for that move
  // only, from that step. Once the item has moved to another step since
  // (a rise under "Review drops only"), a drop asks again. Saved before
  // this: none, and the Keep holds as it did.
  kf?: Record<string, number>
  // Review mode: moves you asked about again later, until when (ms).
  z?: Record<string, number>
  // What the last build held for you on the Prices tab: kept (hk) or asked
  // about later (hz). The Loot tab marks only these: a Keep carried while
  // review is off, or for a rise "Review drops only" lets through, isn't
  // what holds the item.
  hk?: Record<string, 1>
  hz?: Record<string, 1>
  // The other leagues' holds, by league, the one left last (a few at
  // most): Standard for an evening and back keeps your Keeps and waits.
  o?: Record<string, LeagueHold>
}

// One league's hold, as kept aside while you play another.
export type LeagueHold = Omit<StepHold, 'league' | 'o'>
// How many other leagues' holds are kept.
export const OTHER_LEAGUES = 4

export type ReviewMode = boolean | 'drops'

// One price move the Prices tab lists in review mode (or one you kept).
export interface PriceReview {
  key: string
  name: string
  cat: string
  // The price it counts at, and poe.ninja's now (chaos each, before your bias).
  ref: number
  live: number
  // The step one of it shows at (0 hidden, 1 Small .. 5 Tink): now, and if moved.
  from: number
  to: number
  kept?: true
  // When you kept it (ms), on a kept row.
  keptAt?: number
  // Asked about again at this time (ms): not waiting until then.
  snoozed?: number
  // The Loot tab's row, for its art, tooltip and look.
  item?: CurrencyItem
  // Needs a second look: a 10x jump or a price the caller doubts.
  doubt?: true
}

// A price move the last build made by itself (the item now shows at
// another step), or one about to: what the Price updates tab logs and lists
// under Moving soon. `at`: when it moved, or when it will if the price
// stays past the step's line.
export interface StepMove {
  key: string
  name: string
  cat: string
  ref: number
  live: number
  from: number
  to: number
  at: number
  item?: CurrencyItem
  doubt?: true
}

// How long "Ask me later" waits.
export const SNOOZE_MS = 24 * 3_600_000

// What the Loot tab shows on a held item.
export interface HeldInfo {
  // poe.ninja's price now, before your bias, while the item counts at `chaos`.
  live: number
  // The price it counts at, before your bias (withHold sets it).
  ref?: number
  // Since when the new price has cleared the line (absent: not by enough yet).
  since?: number
  // Review mode: waiting on the Prices tab, or kept there by you.
  review?: true
  kept?: true
  // Ask me later: when it asks again.
  snoozed?: number
  // Needs a second look: it waits 3 days, not one.
  doubt?: true
}

export function holdKey (it: Pick<CurrencyItem, 'type' | 'name' | 'cat' | 'uniques'>): string {
  // A unique base's average changes when you leave a unique out or tick a
  // boss one in: a new key, so the new price applies at once.
  const out = it.uniques?.filter(u => u.out || u.bossIn).map(u => u.name).sort().join(',')
  return `${it.cat}|${it.name}${out ? `|${out}` : ''}`
}

function holdable (it: CurrencyItem): boolean {
  // Crafted-only PoE 2 items take today's price: no hold, nothing to review.
  return !it.est && !it.own && !it.none && !it.free && it.fixed == null && it.type !== 'gold' && it.chaos > 0 && !CRAFTED_CATS.has(it.cat)
}

// The step one item shows at: the top step a single one reaches.
export function oneStep (stacks: ReadonlyArray<number | null>): number {
  for (let i = stacks.length - 1; i >= 0; i--) if (stacks[i] != null && stacks[i]! <= 1) return i + 1
  return 0
}

const multOf = (edits: Record<string, ItemEdit>, name: string) => edits[name]?.mult ?? 1

// The hold of `league`: the saved one, or the one kept aside while you
// played another league. Null: none yet.
export function leagueHold (hold: StepHold | null, league: string): StepHold | null {
  if (!hold) return null
  if (hold.league === league) return hold
  const aside = hold.o?.[league]
  return aside ? { ...aside, league } : null
}

function asideOf (hold: StepHold): LeagueHold {
  const rest: Partial<StepHold> = { ...hold }
  delete rest.league
  delete rest.o
  return rest as LeagueHold
}

// The other leagues' holds after a build in `league`: the one saved for
// another league goes aside (newest last), this league's comes out.
function othersOf (hold: StepHold | null, league: string): Record<string, LeagueHold> | undefined {
  if (!hold) return undefined
  const list = Object.entries(hold.o ?? {}).filter(([l]) => l !== league && l !== hold.league)
  if (hold.league !== league) list.push([hold.league, asideOf(hold)])
  return list.length ? Object.fromEntries(list.slice(-OTHER_LEAGUES)) : undefined
}

// Works out which items keep their old price. `hold` null: nothing saved yet,
// so every item starts at today's price; another league's is kept aside
// (`o`) for when you're back. Entries for items not priced in this build (a
// price gone thin for a while, a list not loaded yet) are carried over
// untouched, so they keep their hold.
export function holdSteps (items: CurrencyItem[], cfg: CurrencySettings, stacksFor: StepsOf, hold: StepHold | null, league: string, now: number, review: ReviewMode = false, doubtful?: (it: CurrencyItem) => boolean): { items: CurrencyItem[], next: StepHold, review: PriceReview[], moved: StepMove[], soon: StepMove[] } {
  const prev = leagueHold(hold, league)
  const others = othersOf(hold, league)
  // Your Keeps stay while review is off, for when it's back on.
  const next: StepHold = {
    league,
    p: { ...prev?.p },
    s: {},
    h: {},
    ...(review ? { r: {}, k: {}, kt: {}, kf: {}, z: {}, hk: {}, hz: {} } : { ...(prev?.k ? { k: { ...prev.k } } : {}), ...(prev?.kt ? { kt: { ...prev.kt } } : {}), ...(prev?.kf ? { kf: { ...prev.kf } } : {}) }),
    ...(others ? { o: others } : {})
  }
  const seen = new Set<string>()
  const listed: PriceReview[] = []
  const moved: StepMove[] = []
  const soon: StepMove[] = []
  const out = items.map(it => {
    if (!holdable(it)) return it
    const mult = multOf(cfg.items, it.name)
    const key = holdKey(it)
    const live = it.chaos / mult
    const was = prev?.p[key]
    seen.add(key)
    // Counts at today's price; `ref` stays what steps are judged from.
    const take = (ref: number) => { next.p[key] = ref; return it }
    if (was == null || !(was > 0) || was === live) return take(live)
    const doubt = bigJump({ ref: was, live }) || (doubtful?.(it) ?? false)
    const one = (chaos: number) => oneStep(stacksFor({ ...it, chaos: chaos * mult }, cfg))
    const row = (at: number): StepMove | null => {
      const from = one(was)
      const to = one(live)
      return from === to ? null : { key, name: it.name, cat: it.cat, ref: was, live, from, to, at, item: it, ...(doubt ? { doubt: true as const } : {}) }
    }
    // Takes today's price where the item showed at the old one's step: a
    // move the build made by itself.
    const moves = () => { const m = row(now); if (m) moved.push(m); return take(live) }
    if (review) {
      const from = one(was)
      const to = one(live)
      // One of it still shows at the same step (only stacks move), or a rise
      // under "Review drops only": the sticky steps below decide.
      // A rise under "Review drops only" keeps your Keep and Ask me later
      // for when you review rises again.
      // A doubtful rise asks even then.
      const passes = review === 'drops' && to > from && !doubt
      if (passes) {
        if (prev?.k?.[key] != null) next.k![key] = prev.k[key]
        if (prev?.kt?.[key] != null) next.kt![key] = prev.kt[key]
        if (prev?.kf?.[key] != null) next.kf![key] = prev.kf[key]
        // An Ask me later that has run out has nothing left to wait for.
        const until = prev?.z?.[key]
        if (until != null && until > now) next.z![key] = until
      }
      if (from !== to && !passes) {
        next.p[key] = was
        next.h![key] = 1
        const row: PriceReview = { key, name: it.name, cat: it.cat, ref: was, live, from, to, item: it, ...(doubt ? { doubt: true as const } : {}) }
        const kept = prev?.k?.[key]
        // The same move you kept: to the same step, from the step it was at.
        const keptFrom = prev?.kf?.[key]
        if (kept != null && one(kept) === to && (keptFrom == null || one(keptFrom) === from)) {
          next.k![key] = kept
          const at = prev?.kt?.[key]
          if (at != null) next.kt![key] = at
          if (keptFrom != null) next.kf![key] = keptFrom
          next.hk![key] = 1
          listed.push({ ...row, kept: true, ...(at != null ? { keptAt: at } : {}) })
          return { ...it, chaos: was * mult, held: { live, kept: true as const } }
        }
        const until = prev?.z?.[key]
        if (until != null && until > now) {
          next.z![key] = until
          next.hz![key] = 1
          listed.push({ ...row, snoozed: until })
          return { ...it, chaos: was * mult, held: { live, snoozed: until } }
        }
        next.r![key] = 1
        listed.push(row)
        return { ...it, chaos: was * mult, held: { live, review: true as const } }
      }
    }
    if (!doubt && !bigDrop({ ref: was, live }) && (live >= was * HOLD_JUMP || live * HOLD_JUMP <= was)) return moves()
    const steps = (chaos: number) => JSON.stringify(stacksFor({ ...it, chaos: chaos * mult }, cfg))
    const old = steps(was)
    // Same steps now: today's price shows. The reference only follows it
    // once it has moved past the buffer, so a Strictness or bias that lines
    // the two up for a while doesn't let a held item go.
    if (steps(live) === old) return take(live > was * (1 + HOLD_UP) || live * (1 + HOLD_DOWN) < was ? live : was)
    const up = live > was
    const edge = up ? live / (1 + HOLD_UP) : live * (1 + HOLD_DOWN)
    const cleared = (up ? edge > was : edge < was) && steps(edge) !== old
    const held = (since?: number): CurrencyItem => {
      next.p[key] = was
      next.h![key] = 1
      if (since != null) {
        next.s[key] = up ? since : -since
        const m = row(since + (doubt ? DOUBT_MS : HOLD_MS))
        if (m) soon.push(m)
      }
      return { ...it, chaos: was * mult, held: { live, ...(since != null ? { since } : {}), ...(doubt ? { doubt: true as const } : {}) } }
    }
    if (!cleared) return held()
    const mark = prev?.s[key]
    const since = mark != null && (mark > 0) === up ? Math.abs(mark) : now
    return now - since >= (doubt ? DOUBT_MS : HOLD_MS) ? moves() : held(since)
  })
  for (const [key, since] of Object.entries(prev?.s ?? {})) if (!seen.has(key)) next.s[key] = since
  if (review) {
    const carry = (from: Record<string, number> | undefined, to: Record<string, number>) => { for (const [key, v] of Object.entries(from ?? {})) if (!seen.has(key)) to[key] = v }
    carry(prev?.k, next.k!)
    carry(prev?.kt, next.kt!)
    carry(prev?.kf, next.kf!)
    for (const [key, until] of Object.entries(prev?.z ?? {})) if (!seen.has(key) && until > now) next.z![key] = until
  }
  return { items: out, next, review: listed, moved, soon }
}

export type ReviewAnswer = 'apply' | 'keep' | 'unkeep' | 'snooze'

// Your answer on the Prices tab: Apply moves the items to today's price (the
// steps it gives), Keep holds them where they are, Let it move (or Ask now)
// asks again, and Ask me later asks again in a day.
export function answerReview (hold: StepHold, moves: ReadonlyArray<Pick<PriceReview, 'key' | 'live'>>, how: ReviewAnswer, now = Date.now()): StepHold {
  const next: StepHold = { ...hold, p: { ...hold.p }, s: { ...hold.s }, h: { ...hold.h }, r: { ...hold.r }, k: { ...hold.k }, kt: { ...hold.kt }, kf: { ...hold.kf }, z: { ...hold.z }, hk: { ...hold.hk }, hz: { ...hold.hz } }
  const drop = new Set<string>()
  for (const m of moves) {
    drop.add(m.key)
    if (how === 'apply') next.p[m.key] = m.live
  }
  const without = <T>(rec: Record<string, T>, keep: (key: string) => boolean): Record<string, T> =>
    Object.fromEntries(Object.entries(rec).filter(([key]) => keep(key)))
  const gone = (key: string) => !drop.has(key)
  next.r = without(next.r!, gone)
  next.z = without(next.z!, gone)
  next.hk = without(next.hk!, gone)
  next.hz = without(next.hz!, gone)
  if (how !== 'keep') {
    next.k = without(next.k!, gone)
    next.kt = without(next.kt!, gone)
    next.kf = without(next.kf!, gone)
  }
  if (how === 'apply') {
    next.h = without(next.h!, gone)
    next.s = without(next.s, gone)
  }
  for (const m of moves) {
    if (how === 'keep') {
      next.k![m.key] = m.live
      next.kt![m.key] = now
      // The price it counts at now (held where it is): the step it's kept at.
      const at = hold.p[m.key]
      if (at > 0) next.kf![m.key] = at
      next.hk![m.key] = 1
    } else if (how === 'snooze') {
      next.z![m.key] = now + SNOOZE_MS
      next.hz![m.key] = 1
    }
  }
  return next
}

// Undo for your answers on the Prices tab: what the answered items had
// before, put back over the hold as it is now, so prices that came in
// since stay. Another league's answer can't be undone.
export interface ReviewUndo { league: string, keys: string[], was: Partial<Record<HoldField, Record<string, number>>> }
type HoldField = 'p' | 's' | 'h' | 'r' | 'k' | 'kt' | 'kf' | 'z' | 'hk' | 'hz'
const FIELDS: HoldField[] = ['p', 's', 'h', 'r', 'k', 'kt', 'kf', 'z', 'hk', 'hz']
export function reviewUndo (hold: StepHold, keys: string[]): ReviewUndo {
  const was: ReviewUndo['was'] = {}
  for (const f of FIELDS) {
    const rec = hold[f] as Record<string, number> | undefined
    was[f] = Object.fromEntries(keys.filter(k => rec?.[k] != null).map(k => [k, rec![k]]))
  }
  return { league: hold.league, keys, was }
}
// The answer Undo takes back: the newest one in the league played now (a
// list can hold another league's from before a switch). -1: none.
export function lastUndo (list: readonly ReviewUndo[], hold: StepHold | null): number {
  if (!hold) return -1
  return list.findLastIndex(u => u.league === hold.league)
}
export function undoReview (hold: StepHold, undo: ReviewUndo): StepHold | null {
  if (hold.league !== undo.league) return null
  const drop = new Set(undo.keys)
  const fields: Partial<Record<HoldField, Record<string, number>>> = {}
  for (const f of FIELDS) {
    const kept = Object.entries((hold[f] ?? {}) as Record<string, number>).filter(([k]) => !drop.has(k))
    fields[f] = { ...Object.fromEntries(kept), ...undo.was[f] }
  }
  return { ...hold, ...fields } as StepHold
}

// The Loot tab's rows: the prices the filter counts them at (holdSteps ran
// in the last build). Rows come without your bias; it goes on after.
// doubtful: the same check the build holds with (few listings, fake-price
// sign); a 10x rise counts too, so the hover says 3 days like the hold.
export function withHold (items: CurrencyItem[], hold: StepHold | null, doubtful?: (it: CurrencyItem) => boolean): CurrencyItem[] {
  if (!hold?.h) return items
  return items.map(it => {
    if (!holdable(it)) return it
    const key = holdKey(it)
    const was = hold.p[key]
    if (!hold.h![key] || !(was > 0)) return it
    const since = hold.s[key]
    const until = hold.z?.[key]
    // Only what the last build held for you: a Keep or Ask me later still
    // saved while review is off (or a rise passes under "Review drops only")
    // isn't why it's held now.
    const mark = hold.hk?.[key] && hold.k?.[key] != null ? { kept: true as const } : hold.r?.[key] ? { review: true as const } : hold.hz?.[key] && until != null ? { snoozed: until } : {}
    let doubt = bigJump({ ref: was, live: it.chaos })
    if (!doubt && doubtful) { try { doubt = doubtful(it) } catch {} }
    return { ...it, chaos: was, held: { live: it.chaos, ref: was, ...(since != null ? { since: Math.abs(since) } : {}), ...mark, ...(doubt ? { doubt: true as const } : {}) } }
  })
}

export function sameHold (a: StepHold | null, b: StepHold | null): boolean {
  return JSON.stringify(a) === JSON.stringify(b)
}

// Kept in <userData>/woke-docs/loot-filter/step-hold.json: a price for every
// stepped item is too much for the settings file, which is written whole.
export const STEP_HOLD_DOC = { collection: 'loot-filter', key: 'step-hold' } as const

// A saved hold. One saved before holds were kept per league (no `o`) reads
// as that league's, as it always did.
export function normalizeHold (x: unknown): StepHold | null {
  const one = leagueOf(x)
  if (!one) return null
  const o = (x as { o?: unknown }).o
  const others: Record<string, LeagueHold> = {}
  if (o && typeof o === 'object') {
    for (const [league, v] of Object.entries(o)) {
      if (league === one.league) continue
      const aside = leagueOf(v && typeof v === 'object' ? { ...v, league } : null)
      if (aside) others[league] = asideOf(aside)
    }
  }
  return { ...one, ...(Object.keys(others).length ? { o: others } : {}) }
}

function leagueOf (x: unknown): StepHold | null {
  if (!x || typeof x !== 'object') return null
  const h = x as Partial<StepHold>
  if (typeof h.league !== 'string' || !h.p || typeof h.p !== 'object') return null
  const nums = (o: unknown, ok: (v: number) => boolean) => Object.fromEntries(Object.entries(o && typeof o === 'object' ? o : {}).filter(([, v]) => typeof v === 'number' && Number.isFinite(v) && ok(v))) as Record<string, number>
  const ones = (o: unknown) => nums(o, v => v === 1) as Record<string, 1>
  return {
    league: h.league,
    p: nums(h.p, v => v > 0),
    s: nums(h.s, v => v !== 0),
    h: ones(h.h),
    ...(h.r ? { r: ones(h.r) } : {}),
    ...(h.k ? { k: nums(h.k, v => v > 0) } : {}),
    ...(h.kt ? { kt: nums(h.kt, v => v > 0) } : {}),
    ...(h.kf ? { kf: nums(h.kf, v => v > 0) } : {}),
    ...(h.z ? { z: nums(h.z, v => v > 0) } : {}),
    ...(h.hk ? { hk: ones(h.hk) } : {}),
    ...(h.hz ? { hz: ones(h.hz) } : {})
  }
}

// The hover on a held price in the Loot tab.
export function heldTitle (h: HeldInfo, at = new Date()): string {
  // In the Loot tab's unit (exalts in PoE 2).
  const c = (n: number) => lootPriceText(n)
  if (h.review) return `Waiting for you: poe.ninja says ${c(h.live)} now. Apply or Keep it on the Prices tab.`
  if (h.snoozed != null) {
    const when = new Date(h.snoozed)
    const time = when.toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })
    return `You said ask me later: poe.ninja says ${c(h.live)} now. It asks again on the Prices tab ${when.getDate() === at.getDate() ? 'at' : 'tomorrow at'} ${time}.`
  }
  if (h.kept) return `You kept it here: poe.ninja says ${c(h.live)} now. A price that moves it to other steps asks again.`
  const lead = h.doubt
    ? `Held until the price proves real: poe.ninja says ${c(h.live)} now, from few listings or a 10x rise.`
    : `Held so its step doesn't flip: poe.ninja says ${c(h.live)} now.`
  const span = h.doubt ? '3 days' : 'a day'
  if (h.since == null) return `${lead} It moves once the price clears the step's line by 20% (50% going down) for ${span}.`
  const when = new Date(h.since + (h.doubt ? DOUBT_MS : HOLD_MS))
  const time = when.toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })
  const day = when.toDateString() === at.toDateString() ? 'at' : h.doubt ? `${when.toLocaleDateString('en-US', { weekday: 'short' })} at` : 'tomorrow at'
  return `${lead} Past the step's line since ${new Date(h.since).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })}: it moves ${day} ${time} if it stays there.`
}
