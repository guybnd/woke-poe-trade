// A clean gem's corruption targets on its instant card (a market tracker idea,
// Guy's pick A, WOKEPOET-916): what a Vaal Orb's good results would be worth,
// "21/20 9 div · 20/23 4 div", from poe.ninja's corrupted rows. Only results a
// Vaal Orb can give: a level over the gem's own (an exceptional or awakened
// support's top level + 1 too) and quality up to 23. No Vue or IO.
import type { ParsedItem } from '@/parser'
import { ItemCategory } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { exactDetailsId } from '@/web/price-check/trends/getDetailsId'
import { gemForms, listVersions, parseVariant, type GemVersion, type NinjaGemRow } from './versions'

/** A Vaal Orb's quality result: +1 to +10, never over 23 (vaal-ev.ts). */
const QUALITY_CAP = 23
const QUALITY_STEP = 10

export interface GemTarget {
  id: 'level' | 'quality'
  /** "21/20", "20/23", or "Lv 4" for a gem poe.ninja lists with no quality. */
  label: string
  /** poe.ninja's variant, e.g. "21/20c". */
  key: string
  level: number
  quality: number
  chaos: number
}

export interface TargetGem {
  level: number
  /** The quality poe.ninja prices it at (16–20 count as 20, none for exceptional supports). */
  quality: number
  corrupted: boolean
  vaal: boolean
}

function label (level: number, quality: number): string {
  return quality > 0 ? `${level}/${quality}` : `Lv ${level}`
}

/**
 * The corrupted versions of the gem one Vaal Orb can reach, that poe.ninja
 * prices: one level more at the same quality, and the most quality over the
 * gem's own at the same level. None for a corrupted gem: it can't be vaaled again.
 */
export function gemTargets (versions: GemVersion[], own: TargetGem): GemTarget[] {
  if (own.corrupted || own.vaal) return []
  const corrupted = versions.filter(v => !v.vaal && v.corrupted)
  const out: GemTarget[] = []
  const up = corrupted.find(v => v.level === own.level + 1 && v.quality === own.quality)
  if (up) out.push({ id: 'level', label: label(up.level, up.quality), key: up.key, level: up.level, quality: up.quality, chaos: up.chaos })
  // Quality: only a gem that has some, so a Vaal Orb's +1 to +10 lands near the cap.
  if (own.quality > 0) {
    const top = Math.min(QUALITY_CAP, own.quality + QUALITY_STEP)
    const best = corrupted
      .filter(v => v.level === own.level && v.quality > own.quality && v.quality <= top)
      .sort((a, b) => b.quality - a.quality)[0]
    if (best) out.push({ id: 'quality', label: label(best.level, best.quality), key: best.key, level: best.level, quality: best.quality, chaos: best.chaos })
  }
  return out
}

/**
 * A copied gem's targets, from its poe.ninja rows (`rowsOf`: Prices.ts
 * findPricesByName). PoE 1 only: poe.ninja prices PoE 2's uncut and lineage
 * gems with no level, quality or corrupted versions to read targets from.
 */
export function itemGemTargets (item: ParsedItem, rowsOf: (ns: string, name: string) => NinjaGemRow[]): GemTarget[] {
  if (isPoe2Data() || item.category !== ItemCategory.Gem || item.isCorrupted) return []
  // The version poe.ninja prices it as: "20/20" for a 20/17, "3" for an Enlighten.
  const own = parseVariant(exactDetailsId(item)?.variant)
  const forms = gemForms(item)
  // Priced as another level (a 15/20 as its "1/20" row): its targets would be that one's.
  if (!own || !forms || own.level !== (item.gemLevel ?? 1)) return []
  const versions = listVersions(rowsOf('GEM', forms.base.refName), [], { vaal: false, ...own })
  return gemTargets(versions, { ...own, vaal: !!item.info.gem?.vaal })
}
