// What Strictness does to the Loot settings: the level in force, the least a
// slot of the inventory has to be worth at it, and the settings as they apply
// (scaled).
import type { CurrencySettings } from './currency-settings'
import { isPoe2Loot } from './loot-game'
import { POE2_LOOT } from './loot-numbers2'
import { isPage, kindOf } from './loot-sections'
import { tuning } from './tuning'

// A number set per level, 0 (Soft) to 6 (Uber plus).
export const atLevel = <T>(row: readonly T[], level: number): T => row[Math.max(0, Math.min(6, level))]

// NeverSink's strictness level from its header ("4-VERYSTRICT" → 4);
// Semi-strict (2) when the filter doesn't say.
export function levelOf (strictness: string | null): number {
  const n = Number(/^(\d)/.exec(strictness ?? '')?.[1])
  return Number.isFinite(n) && n >= 0 && n <= 6 ? n : 2
}
// The multiplier a strictness level gives: ×1 at Semi-strict, ×1.25 a level
// stricter, ÷1.25 a level looser, in 0.05s.
export function strictMult (level: number): number {
  return Math.round(1.25 ** (level - 2) * 20) / 20
}
// The strictness level the Strictness slider shows: the filter's, or the
// nearest level to a multiplier set by hand (a filter file's own level).
// The Gear line follows it too (Guy's A, 2026-11-29).
export function shownLevel (c: Pick<CurrencySettings, 'mult'>, strictness: string | null): number {
  const m = c.mult
  if (m == null) return levelOf(strictness)
  return [0, 1, 2, 3, 4, 5, 6].reduce((a, n) => Math.abs(Math.log(strictMult(n) / m)) < Math.abs(Math.log(strictMult(a) / m)) ? n : a, 0)
}
// League start mode (league-start.ts): no stricter than its cap. A level
// over it is held at the cap as a multiplier, so the slot floor, gold, Faint
// and the Gear line all read the capped level.
export function startCapped<T extends Pick<CurrencySettings, 'mult' | 'start'>> (c: T, strictness: string | null): T {
  if (c.start == null || shownLevel(c, strictness) <= c.start) return c
  return { ...c, mult: strictMult(c.start) }
}
// The settings with league start mode on (its cap), or as they are.
export function withStart<T extends Pick<CurrencySettings, 'start'>> (c: T, cap: number | null | undefined): T {
  return cap == null ? c : { ...c, start: cap }
}
// The Strictness multiplier in force: the player's own, or the filter's level's.
function multOf (c: Pick<CurrencySettings, 'mult'>, strictness: string | null): number {
  return c.mult ?? strictMult(levelOf(strictness))
}
// Faint is on while the multiplier is under its "until" (Guy's T1).
export function faintOn (c: Pick<CurrencySettings, 'mult' | 'faint'>, strictness: string | null): boolean {
  return !!c.faint?.on && multOf(c, strictness) < c.faint.until
}

// The min price a slot of the inventory has to be worth to show, by level
// (Guy's pick F1, 2026-11-29): 0.2c at Semi-strict, about ×2.1 a level, so
// at Uber plus a 1x1 shows from 4c and a 2x4 unique from 32c.
export const SLOT_FLOOR = [0.05, 0.1, 0.2, 0.42, 0.9, 1.9, 4] as const
// Fixed: saved lines are relative to it, whatever the tuning.
const SLOT_REF = SLOT_FLOOR[2]
// What the saved Small price (the line) is multiplied by at this level.
// PoE 2's: loot-numbers2.ts, relative to its own built-in line.
const slotFloorAt = (level: number): number => atLevel(isPoe2Loot() ? POE2_LOOT.slotFloor : tuning().slotFloor, level)
export const slotMult = (level: number): number => slotFloorAt(level) / (isPoe2Loot() ? POE2_LOOT.slotFloor[2] : SLOT_REF)
// PoE 2's currency steps (loot-numbers2.ts): Small stays put until Uber.
const isCurrencyRuler = (key: string): boolean => key === 'currency' || (!isPage(key) && kindOf(key) === 'currency')
// What Strictness multiplies a ruler's own Small by at this level (a price
// typed or dragged on it is stored divided by this).
export const rulerSmallMult = (key: string, level: number): number =>
  isPoe2Loot() && isCurrencyRuler(key) ? atLevel(POE2_LOOT.currencyStrict, level) : slotMult(level)

// PoE 2's Big starts at least here, in loot units, by level (Guy 2026-12-18: a
// 16 ex Coming Calamity showed Big; "25 ex from strict and up, on uber to
// 50", at about 250 ex a divine: 0.1 and 0.2 div, kept in divines from
// 2026-12-19). Under Strict, and in PoE 1, Big starts where you put it.
const poe2BigFloor = (level: number): number => isPoe2Loot() ? atLevel(POE2_LOOT.bigFloor, level) : 0
// Big (from[2]) raised to the floor; Tink never under Big.
function bigFrom (from: CurrencySettings['from'], floor: number): CurrencySettings['from'] {
  if (!floor || from[2] >= floor) return from
  return [from[0], from[1], floor, Math.max(from[3], floor)]
}
// A section's own ruler (Small, Normal, Decent, Big, Tink): the same floor.
function bigRuler (r: number[], floor: number): number[] {
  if (!floor || r.length !== 5 || r[3] >= floor) return r
  return [r[0], r[1], r[2], floor, Math.max(r[4], floor)]
}
const mapRulers = (c: CurrencySettings, f: (r: number[], key: string) => number[]): CurrencySettings['rulers'] =>
  Object.fromEntries(Object.entries(c.rulers ?? {}).map(([key, r]) => [key, f(r, key)]))
// The settings as they apply. Per slot (slotV 1): Small (the line, and each
// section ruler's first price) × the level's slot floor; the louder steps
// stay at their prices. Before (slotV 0): every step's price × the
// multiplier, with the size cut.
export function scaled (c: CurrencySettings, strictness: string | null): CurrencySettings {
  c = startCapped(c, strictness)
  const m = multOf(c, strictness)
  const gold = m === 1 ? [...c.gold] : c.gold.map(v => Math.max(1, Math.round(v * m)))
  if (c.slotV === 1) {
    const level = shownLevel(c, strictness)
    const k = slotMult(level)
    // Small gold piles hide from Very strict up (Guy 2026-11-30): Small is
    // squeezed out, so a pile under Normal's size hides.
    // Unless you turned Small on again (goldSmall).
    if (!c.goldSmall && level >= tuning().goldSmallOffFrom) gold[0] = gold[1]
    const big = poe2BigFloor(level)
    return {
      ...c,
      level,
      sizeOn: false,
      estLine: Math.min(c.line, c.line * k),
      line: c.line * k,
      gold,
      from: bigFrom(c.from, big),
      rulers: mapRulers(c, (r, key) => bigRuler(r.map((v, i) => i ? v : v * rulerSmallMult(key, level)), big))
    }
  }
  // The size cut: Auto turns it on from Strict (×1.25) up (Guy's W2).
  const sizeOn = c.sizeCut === 'on' || (c.sizeCut !== 'off' && m >= 1.25)
  if (m === 1) return sizeOn === Boolean(c.sizeOn) ? c : { ...c, sizeOn }
  return {
    ...c,
    sizeOn,
    ...(levelOf(strictness) === 0 && c.mult == null ? { soft: true } : {}),
    line: c.line * m,
    from: c.from.map(f => f * m) as CurrencySettings['from'],
    gold,
    rulers: mapRulers(c, r => r.map(v => v * m))
  }
}
