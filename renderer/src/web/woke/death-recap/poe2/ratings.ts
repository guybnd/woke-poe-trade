// A death's waystone mods rated with PoE 2 Map mods' own ratings
// (map-mods/poe2). The check keeps each mod as its stat wording with "#"
// ("#% more Monster Life"), which is a line of the mod data as it stands, so
// it finds its family; a line the stat data couldn't read finds it by its
// copied text.
import { fillRoll } from '../../map-mods/rules'
import type { ModRating } from '../../map-mods/rules'
import { familyKey, modTemplate } from '../../map-mods/poe2/waystone-rules'
import type { WaystoneData, WaystoneFamily } from '../../map-mods/poe2/waystone-rules'
import type { ModLine } from '../death-log'

export interface RatedDeathMod {
  text: string
  // The family's rating key; null when no family has this line.
  key: string | null
  rating: ModRating
}

function familyIndex (data: WaystoneData): Map<string, WaystoneFamily> {
  const idx = new Map<string, WaystoneFamily>()
  for (const f of data.waystone) {
    for (const l of f.lines) if (!idx.has(l)) idx.set(l, f)
  }
  return idx
}

const cache = new WeakMap<WaystoneData, Map<string, WaystoneFamily>>()
function indexOf (data: WaystoneData) {
  let idx = cache.get(data)
  if (!idx) { idx = familyIndex(data); cache.set(data, idx) }
  return idx
}

export function rateDeathMods (mods: readonly ModLine[], unknown: readonly string[], data: WaystoneData | null, ratings: Record<string, ModRating>): RatedDeathMod[] {
  const idx = data ? indexOf(data) : null
  const rate = (text: string, template: string): RatedDeathMod => {
    const fam = idx?.get(template)
    const key = fam ? familyKey(fam) : null
    return { text, key, rating: (key && ratings[key]) || 'ok' }
  }
  return [
    ...mods.map(m => rate(fillRoll(m.matcher, m.roll), m.matcher)),
    ...unknown.map(text => rate(text, modTemplate(text)))
  ]
}
