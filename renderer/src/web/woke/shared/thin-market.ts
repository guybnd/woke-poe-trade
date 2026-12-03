// The one thin-market rule and its one wording (WOKEPOET-906): the price
// check, the Market tracker and the Market's Prices tab all ask here, and all
// show the answer the same way, WThin's "!" after the price with thinText on
// hover. Pure and tiny: no Vue or IO, so startup windows can use it.
//
// PoE 1: poe.ninja had no price on THIN_GAPS or more of the last 7 days
// (gaps already scaled to the days the league has prices, market/parse.ts
// graphGaps). PoE 2: poe.ninja's PoE 2 prices have no 7-day line of their own,
// so only the traded volume says a market is thin there (Guy's pick P3 A,
// 2026-12-01): under THIN_VOLUME_DIV divines traded. A PoE 2 row without a
// volume (stash items) is never thin.
//
// PoE 1 gear (uniques and gems) is never thin here: its 7-day lines are mostly
// gaps even when the price is real, the same skip the price check's doubt line
// makes (shared/price-trust.ts ninjaDoubt).
import { isPoe2Data } from '@/assets/data'

/** PoE 1: thin when poe.ninja had no price on this many of the last 7 days. */
export const THIN_GAPS = 3
/** PoE 2: an exchange row traded under this many divines is thin straight away. */
export const THIN_VOLUME_DIV = 0.05

export interface ThinMark {
  /** Days of the last 7 with no poe.ninja price (0 in PoE 2). */
  gaps: number
  /** PoE 2: what poe.ninja saw traded, in divines. */
  vol?: number
}

/** poe.ninja types whose PoE 1 lines are gappy by nature: uniques and gems. */
export function isGearType (type: string | undefined): boolean {
  return !!type && (type.startsWith('Unique') || type === 'SkillGem')
}

export interface ThinInput { gaps?: number, vol?: number, /** poe.ninja type: PoE 1 gear is never thin. */ type?: string }

/** Whether a poe.ninja price comes from a thin market, and why; null when it doesn't. */
export function thinMark (p: ThinInput | null | undefined, poe2 = isPoe2Data()): ThinMark | null {
  if (!p) return null
  if (poe2) return typeof p.vol === 'number' && p.vol < THIN_VOLUME_DIV ? { gaps: 0, vol: p.vol } : null
  if (isGearType(p.type)) return null
  const gaps = p.gaps ?? 0
  return gaps >= THIN_GAPS ? { gaps } : null
}

/** A PoE 2 traded volume in divines: "0.03 div", "0 div". */
export function volText (vol: number): string {
  return `${vol > 0 ? Number(vol.toPrecision(2)) : 0} div`
}

/** The hover of the thin "!", on every screen that shows it. */
export function thinText (m: ThinMark): string {
  if (m.vol != null) return `Thin market: only ${volText(m.vol)} traded on poe.ninja, so one listing can set it.`
  return `Thin market: poe.ninja had no price on ${m.gaps} of the last 7 days, so one listing can set it.`
}

/** The hover of a "Skip low confidence" chip, in the rule of the game being played. */
export function skipThinTitle (poe2 = isPoe2Data()): string {
  return poe2
    ? `Leave thin-market items out (the ! after a price): under ${THIN_VOLUME_DIV} div traded on poe.ninja, so their prices are easy to fake.`
    : `Leave thin-market items out (the ! after a price): poe.ninja had no price on ${THIN_GAPS} or more of the last 7 days, so their prices are easy to fake.`
}

/** Shorthand for a WPrice's `thin` prop: the hover text, or false. */
export function thinTip (p: ThinInput | null | undefined): string | false {
  const m = thinMark(p)
  return m ? thinText(m) : false
}
