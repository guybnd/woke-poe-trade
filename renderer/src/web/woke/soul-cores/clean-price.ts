// What a clean level 20 copy of a gem sells for: the thing you give up by
// imbuing it. poe.ninja's clean level 20 row at your quality, else the closest
// quality under it, else the cheapest clean level 20 row. null with none.
import type { GemVersion } from '../gem-versions/versions'

export function cleanLevel20 (rows: GemVersion[], quality: number): number | null {
  const clean = rows.filter(r => !r.vaal && !r.corrupted && r.level === 20)
  if (!clean.length) return null
  const exact = clean.find(r => r.quality === quality)
  if (exact) return exact.chaos
  const below = clean.filter(r => r.quality < quality).sort((a, b) => b.quality - a.quality)[0]
  if (below) return below.chaos
  return Math.min(...clean.map(r => r.chaos))
}
