// The tiers of a price check row's mod, for its tooltip (mod-tip.ts). From
// public/data/mod-tiers.json (poedb's tier tables per item class); no trade search.

import type { ParsedItem } from '@/parser'
import { ItemRarity } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { ModifierType } from '@/parser/modifiers'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { FilterTag } from '@/web/price-check/filters/interfaces'
import { lineLadder, loadModTiers, tierClassKey } from '@/web/woke/ui/tooltip/mod-tiers'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import type { LadderStep, TierData } from '@/web/woke/ui/tooltip/mod-tiers'
import type { TipBase } from '@/web/woke/ui/tooltip/tip-content'

export interface RowLadder {
  steps: LadderStep[]
  /** The row's own tier. */
  mine: number
  /** Not a plain mod's: "veiled", "elder", "desecrated"... */
  source?: string
}

let data: TierData | null = null
// One read at a time: two hovers share it instead of each starting one.
let loading: Promise<TierData | null> | null = null
// A newer download is read on the next hover.
onSharedDataChange(() => { data = null; loading = null })

/** The tier data, waiting at most a moment for its first read. */
export async function tierDataSoon (waitMs = 400): Promise<TierData | null> {
  if (data) return data
  // PoE 2 reads its own tiers (poe2db's), in its own chunk.
  let job = loading
  if (!job) {
    const mine: Promise<TierData | null> = (isPoe2Data() ? import('./poe2/tier-data').then(m => m.loadPoe2TierData()) : loadModTiers())
      // A read a newer download overtook doesn't write its older data.
      .then(d => { if (loading === mine) data = d; return d })
      // A failed read is tried again next time.
      .catch(() => null)
      .finally(() => { if (loading === mine) loading = null })
    loading = job = mine
  }
  return await Promise.race([job, new Promise<null>(resolve => setTimeout(() => resolve(null), waitMs))])
}

// "+# to maximum Life" -> "# to maximum Life", as mod-tiers.ts reads lines.
const template = (text: string) => text.replace(/[+-]?#/g, '#')

/** The data's class of a row whose one mod could have a tier table (a
 *  rolled, searched-for-more explicit with the copy's tier), else null. */
export function ladderKey (d: TierData, item: ParsedItem, f: StatFilter): string | null {
  const roll = f.roll
  if (!roll || f.not || roll.isNegated || roll.better == null || roll.better === 0) return null
  if (f.tag === FilterTag.Property || f.sources.length !== 1 || item.rarity === ItemRarity.Unique) return null
  const { modifier, stat } = f.sources[0]
  const type = modifier.info.type
  if (type !== ModifierType.Explicit && type !== ModifierType.Fractured) return null
  if (modifier.info.tier == null || !stat.roll) return null
  const base: TipBase = { ar: item.armourAR ? [1, 1] : undefined, ev: item.armourEV ? [1, 1] : undefined, es: item.armourES ? [1, 1] : undefined, wd: item.armourWARD ? [1, 1] : undefined }
  const key = d.keyOf ? d.keyOf(item) : tierClassKey(item.category, base, item.info.refName)
  // A kind of item the data has no list for (flasks, cluster jewels) has no table.
  return key && d.classes[key] ? key : null
}

// The copy's mechanic -> the tier data's source ("explicit-elder" -> "elder").
const SOURCES = new Set(['explicit-veiled', 'explicit-shaper', 'explicit-elder', 'explicit-crusader', 'explicit-redeemer', 'explicit-hunter', 'explicit-warlord'])

/** The row's one mod's tiers, when the data knows them and agrees with the
 *  tier the item itself shows (a disagreement means the data is out of date). */
export function rowLadder (d: TierData, item: ParsedItem, f: StatFilter): RowLadder | null {
  const key = ladderKey(d, item, f)
  if (!key) return null
  const { modifier, stat } = f.sources[0]
  // An "Adds # to #" line reads both numbers; a hybrid's line reads among
  // whole hybrids with the same other lines (the data lists only those).
  const text = template(stat.translation.string)
  const values = stat.roll!.pair ?? [stat.roll!.value]
  if ((text.match(/#/g) ?? []).length !== values.length) return null
  const others = modifier.stats.filter(s => s.stat.ref !== stat.stat.ref).map(s => template(s.translation.string))
  const mech = modifier.info.mechanic
  // PoE 2's desecrated mods say so in the header (info.origin), not by mechanic.
  const source = modifier.info.origin === 'desecrated'
    ? 'desecrated'
    : mech && SOURCES.has(mech) ? mech.slice('explicit-'.length) : undefined
  const ladder = lineLadder(d, key, text, values, modifier.info.generation, others, modifier.info.tier, source)
  if (!ladder || ladder.mine !== modifier.info.tier) return null
  return ladder
}
