// The small cues of the Boss runs window (Guy's polish picks, 2026-12-20):
// the Drops tab's notes as one chip row (b1), a glyph for where each chance
// comes from (b2), the Luck check's top-drop bar (b3) and the settable
// Run time / Fragments a kill cells (b4). Plain data, no Vue, so it's tested
// on its own (renderer/test/woke/boss-runs-notes.test.ts).
import type { BossResult, KillRecord, RateSource } from './calc'
import { OWN_RATE_KILLS } from './calc'

export type NoteAct = 'checkTrade' | 'freeEntry'

export interface DropNote {
  key: 'rates' | 'estimate' | 'out' | 'unrated' | 'unpriced' | 'varies' | 'entry'
  // A Font Awesome class, or null when the glyph is a character (~, ?).
  icon: string | null
  glyph?: string
  text: string
  warn: boolean
  // The sentence the chip stands for, in its themed tip.
  tip: string
  // A click on the chip does this; its word goes in the chip after a dot.
  act?: { id: NoteAct, label: string }
}

const plural = (n: number, one: string, many: string) => n === 1 ? one : many

// Only the notes that apply, in the order the eye wants them: where the rates
// come from, then what's rough, left out or missing.
export function dropNotes (r: BossResult, o: { poe2: boolean, plannedRuns: number, estimateLabel: string }): DropNote[] {
  const out: DropNote[] = []
  if (r.kills >= OWN_RATE_KILLS) {
    out.push({ key: 'rates', icon: 'fas fa-user', text: `mine · ${r.kills} kills`, warn: false, tip: `Using your own drop rates from ${r.kills} logged kills.` })
  } else if (r.boss.source) {
    out.push({ key: 'rates', icon: 'fas fa-users', text: `community · ${r.kills}/${OWN_RATE_KILLS} mine`, warn: false, tip: `Rates: ${r.boss.source.label}. Your own rates take over after ${OWN_RATE_KILLS} logged kills.` })
  }
  if (r.estimated) {
    out.push({ key: 'estimate', icon: null, glyph: '~', text: `${r.estimated} ${plural(r.estimated, 'estimate', 'estimates')}`, warn: true, tip: `~ is an estimated chance (${o.estimateLabel}). Loot and profit are rough.` })
  }
  if (r.excluded) {
    const why = o.plannedRuns ? ` (rarer than 1 in ${o.plannedRuns} runs, or switched off)` : ''
    out.push({ key: 'out', icon: 'fas fa-ban', text: `${r.excluded} left out`, warn: false, tip: `${r.excluded} ${plural(r.excluded, 'drop', 'drops')} left out of the loot${why}.` })
  }
  if (r.unrated) {
    out.push({ key: 'unrated', icon: null, glyph: '?', text: `${r.unrated} no rate`, warn: false, tip: '? has no known drop rate and counts as 0. Log kills or type a rate under Rates & sources.' })
  }
  if (r.unpriced) {
    out.push({ key: 'unpriced', icon: 'fas fa-tag', text: `${r.unpriced} unpriced`, warn: true, tip: `${r.unpriced} ${plural(r.unpriced, 'drop has', 'drops have')} no price yet and ${plural(r.unpriced, 'counts', 'count')} as 0.` })
  }
  if (r.varies.length) {
    const n = r.varies.length
    const names = clip(r.varies.join(', '), 70)
    out.push({
      key: 'varies',
      icon: 'fas fa-gem',
      text: `${n} unidentified`,
      warn: false,
      tip: `Unidentified ${names}: price depends on the hidden roll, counted as 0 until checked.`,
      // PoE 2 has no Search trade: the chip only says so.
      act: o.poe2 ? undefined : { id: 'checkTrade', label: 'Check' }
    })
  }
  if (r.entryMissing.length) {
    out.push({
      key: 'entry',
      icon: 'fas fa-puzzle-piece',
      text: 'no entry price',
      warn: true,
      tip: `No price for ${clip(r.entryMissing.join(', '), 70)}. Profit is hidden.`,
      act: { id: 'freeEntry', label: 'Count as free' }
    })
  }
  return out
}

function clip (s: string, n: number) {
  return s.length > n ? `${s.slice(0, n - 1).trimEnd()}…` : s
}

// Where a chance comes from, as a glyph and a colour (b2). The tip names it.
export interface RateCue { icon: string | null, glyph?: string, tone: 'gold' | 'dim' | 'warn' | 'faint', words: string }
export function rateCue (src: RateSource): RateCue {
  switch (src) {
    case 'custom': return { icon: 'fas fa-user', tone: 'gold', words: 'Your rate' }
    case 'mine': return { icon: 'fas fa-skull', tone: 'gold', words: 'From your logged kills' }
    case 'community': return { icon: 'fas fa-users', tone: 'dim', words: 'Community rate' }
    case 'estimate': return { icon: null, glyph: '~', tone: 'warn', words: "Estimated from the boss's pool, not measured" }
    case 'none': return { icon: null, glyph: '?', tone: 'faint', words: 'No known rate: counts as 0' }
  }
}

// The Luck check's bar (b3): the top drop's share of the loot, with the mark
// where Steady turns to Swingy.
export const SWINGY_AT = 0.4
export interface LuckBar { share: number, swingy: boolean, word: 'Swingy' | 'Steady', tip: string }
export function luckBar (topShare: number): LuckBar {
  const share = Math.max(0, Math.min(1, topShare))
  const pct = Math.round(share * 100)
  const swingy = share >= SWINGY_AT
  return {
    share,
    swingy,
    word: swingy ? 'Swingy' : 'Steady',
    tip: swingy
      ? `Swingy: ${pct}% of the value is one drop. Plan for many runs.`
      : `Steady: no single drop carries most of the value (top drop ${pct}%).`
  }
}

// One wheel notch on the Run time cell: 10 seconds, never under 10 (b4).
export const RUN_STEP_S = 10
export function stepRunTime (seconds: number, dir: 1 | -1): number {
  const on = Math.round(seconds / RUN_STEP_S) * RUN_STEP_S
  // Off the grid (3:45): the first notch lands on it.
  const next = on === Math.round(seconds) ? on + dir * RUN_STEP_S : (dir > 0 ? Math.ceil(seconds / RUN_STEP_S) : Math.floor(seconds / RUN_STEP_S)) * RUN_STEP_S
  return Math.max(RUN_STEP_S, next)
}

// One wheel notch on Fragments a kill: half a fragment, 0.5 to 20 (b4).
export function stepFrags (n: number, dir: 1 | -1): number {
  const next = Math.round((n + dir * 0.5) * 10) / 10
  return Math.min(20, Math.max(0.5, next))
}

// A logged kill's drops as icons with counts (b5): one per name, counts added.
export function killIcons (kill: KillRecord): Array<{ name: string, variant?: string, qty: number }> {
  const by = new Map<string, { name: string, variant?: string, qty: number }>()
  for (const d of kill.drops) {
    const had = by.get(d.name)
    if (had) had.qty += d.qty
    else by.set(d.name, { name: d.name, variant: d.variant, qty: d.qty })
  }
  return [...by.values()]
}
