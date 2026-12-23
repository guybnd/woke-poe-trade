// Gems on the Loot tab (Guy's picks, 2026-11-27: Gems A, G2 + G3, L3, build
// gems always). poe.ninja prices a gem by level, quality and corruption, and
// the filter can match all three, so each poe.ninja line is a band: "Arc
// 20/20" matches an Arc of level 20+ and quality 20+. Bands are folded by
// kind. Exceptional, Awakened and Transfigured gems are Always by default,
// and any gem at 20% quality shows at least Small (a Gemcutter's Prism at
// the vendor). Levelling (under area level 68) stays NeverSink's, and gems
// in your build show above all of this (build rules).
import type { LootCategory } from './fragment-classes'
import type { SectionMode } from './currency-settings'
import { isThin } from '../market/types'
import { GEM_DROPS } from '../search/lookups/gem-drops'

export const GEM_CATEGORIES: LootCategory[] = [
  { id: 'gemexc', name: 'Exceptional', art: 'Enlighten Support' },
  { id: 'gemawk', name: 'Awakened', art: 'Awakened Multistrike Support' },
  { id: 'gemtrans', name: 'Transfigured', art: 'Ice Nova of Frostbolts' },
  { id: 'gemvaal', name: 'Vaal gems', art: 'Vaal Grace' },
  { id: 'gemsup', name: 'Supports', art: 'Multistrike Support' },
  { id: 'gemskill', name: 'Skill gems', art: 'Arc' },
  // PoE 2's (own-lists2.ts): uncut gems, by kind.
  { id: 'gemskill2', name: 'Uncut skill gems', art: 'Uncut Skill Gem' },
  { id: 'gemspirit2', name: 'Uncut spirit gems', art: 'Uncut Spirit Gem' },
  { id: 'gemsup2', name: 'Uncut support gems', art: 'Uncut Support Gem' },
  // PoE 2's lineage supports, priced by name (own-lists2.ts isLineage2).
  { id: 'gemlineage2', name: 'Lineage supports', art: "Uul-Netol's Embrace" }
]
export const GEM_IDS = new Set(GEM_CATEGORIES.map(x => x.id))

// The gem cyan, a shade per fold.
export const GEM_LOOK: Record<string, { text: [number, number, number], color: string, shape: string }> = {
  gemexc: { text: [60, 230, 230], color: 'Cyan', shape: 'Triangle' },
  gemawk: { text: [110, 210, 255], color: 'Cyan', shape: 'Triangle' },
  gemtrans: { text: [120, 240, 200], color: 'Cyan', shape: 'Triangle' },
  // Not red: red beams and map icons are kept for Tink (Guy 2026-11-27).
  gemvaal: { text: [220, 90, 90], color: 'Pink', shape: 'Triangle' },
  gemsup: { text: [27, 200, 190], color: 'Cyan', shape: 'Triangle' },
  gemskill: { text: [27, 162, 155], color: 'Cyan', shape: 'Triangle' },
  gemskill2: { text: [27, 200, 190], color: 'Cyan', shape: 'Triangle' },
  gemspirit2: { text: [110, 210, 255], color: 'Cyan', shape: 'Triangle' },
  gemsup2: { text: [27, 162, 155], color: 'Cyan', shape: 'Triangle' },
  // Lineage supports (Guy's picks 2026-12-22, B + note): gem cyan, a star on
  // the map and a gold edge (LINEAGE_EDGE), so one never reads as a cheap gem.
  gemlineage2: { text: [60, 230, 230], color: 'Cyan', shape: 'Star' }
}
export const LINEAGE_CAT = 'gemlineage2'
export const LINEAGE_EDGE: [number, number, number] = [240, 170, 50]
// At least Decent until you set a price (Guy's pick F2).
export const LINEAGE_FLOOR = 3

// PoE 2's uncut gems are everyone's levelling and crafting: Always by default.
export const GEM_MODES: Record<string, SectionMode> = { gemexc: 'always', gemawk: 'always', gemtrans: 'always', gemskill2: 'always', gemspirit2: 'always', gemsup2: 'always', gemlineage2: 'always' }

export interface GemLine { name: string, variant: string, chaos: number, thin: boolean }
export interface GemBand { level: number, quality: number, corrupted: boolean }

// "21/20c" -> level 21, quality 20, corrupted; "3" -> level 3.
export function gemBand (variant: string): GemBand | null {
  const m = /^(\d+)(?:\/(\d+))?(c?)$/.exec(variant.trim())
  if (!m) return null
  return { level: Number(m[1]), quality: Number(m[2] ?? 0), corrupted: m[3] === 'c' }
}

const EXCEPTIONAL = /^(Awakened )?(Enlighten|Empower|Enhance) Support$/
// `names`: every gem poe.ninja lists, to tell "Ice Nova of Frostbolts"
// (transfigured) from "Herald of Ice".
export function gemCategoryOf (name: string, names: ReadonlySet<string>): string {
  // The boss-drop exceptional gems (Greater Spell Echo, Eclipse...: Guy
  // 2026-11-28), not the old Greater Multiple Projectiles or Greater Volley.
  if (EXCEPTIONAL.test(name) || GEM_DROPS[name]?.voidstone) return 'gemexc'
  if (name.startsWith('Awakened ')) return 'gemawk'
  // At any " of ": "Orb of Storms of Squalls" is of Orb of Storms.
  for (let of = name.indexOf(' of '); of > 0; of = name.indexOf(' of ', of + 1)) {
    if (names.has(name.slice(0, of))) return 'gemtrans'
  }
  if (name.startsWith('Vaal ')) return 'gemvaal'
  if (name.endsWith(' Support')) return 'gemsup'
  return 'gemskill'
}

// poe.ninja's gem lines from a price snapshot.
export function gemLinesOf (items: ReadonlyArray<{ type: string, name: string, variant: string, chaos: number, gaps?: number }>): GemLine[] {
  return items.filter(i => i.type === 'SkillGem').map(i => ({ name: i.name, variant: i.variant, chaos: i.chaos, thin: isThin(i) }))
}
