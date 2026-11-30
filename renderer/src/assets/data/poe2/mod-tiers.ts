// PoE 2's prefixes and suffixes per kind of gear, with tier, level and spawn
// weight, plus the essence and desecrated mods each kind can take. Read from
// data/poe2/mod-tiers.json (built from poe2db.tw by
// scripts/build-poe2-mod-tiers.mjs). For the price check's tier labels
// ("T2 of 9") and craft hints (how likely a mod is, which essence gives it).
//
// PoE 2 only: the file is fetched the first time a PoE 2 tool asks, never in
// PoE 1. Import this module dynamically, like the PoE 2 item reader, so PoE 1's
// startup JS doesn't carry it.
import { isPoe2Data } from '../index'

type ModRow = [gen: number, family: number, level: number, text: number, name: number, weight: number, tier: number]
type EssenceRow = [gen: number, family: number, level: number, text: number, essence: number]
type DesecratedRow = [gen: number, family: number, level: number, text: number, name: number]

export interface Poe2ModTierFile {
  v: number
  source: string
  built: string
  texts: string[]
  words: string[]
  classes: Record<string, {
    cls: string
    tag: string
    mods: ModRow[]
    essence: EssenceRow[]
    desecrated: DesecratedRow[]
  }>
}

export type Poe2Gen = 'prefix' | 'suffix'

export interface Poe2Mod {
  name: string
  gen: Poe2Gen
  family: string
  level: number
  // "+(30-39) to maximum Life"; several lines joined by "\n".
  text: string
  // Spawn weight on this kind of gear; 0 when unknown (flasks, charms).
  weight: number
  // 1 is the best.
  tier: number
  // How many tiers its kind has here.
  tiers: number
}

export interface Poe2EssenceMod {
  essence: string
  gen: Poe2Gen
  family: string
  level: number
  text: string
}

// What the data needs to know about a base (items.ndjson).
export interface Poe2BaseInfo {
  name: string
  // craftable.category: "Helmet", "Body Armour", "Jewel".
  category: string
  tags?: readonly string[]
}

const genOf = (g: number): Poe2Gen => g === 1 ? 'prefix' : 'suffix'
const genNo = (g: Poe2Gen) => g === 'prefix' ? 1 : 2

// The data's class name where it differs from the base's category.
const CLASS_OF: Record<string, (base: Poe2BaseInfo) => string> = {
  Charm: () => 'UtilityFlask',
  Flask: (b) => /\bMana Flask$/.test(b.name) ? 'ManaFlask' : 'LifeFlask'
}

export class Poe2ModTiers {
  private readonly cache = new Map<string, Poe2Mod[]>()

  constructor (readonly file: Poe2ModTierFile) {}

  get built () { return this.file.built }

  // The kind of gear a base rolls as ("Helmets_str"), or null for one the data
  // has no mods for (gems, currency, uniques' own bases still have their class).
  kindOf (base: Poe2BaseInfo): string | null {
    const classes = this.file.classes
    // Jewels have a page per base: "Time-Lost Ruby" -> Time-Lost_Ruby.
    if (base.category === 'Jewel') {
      const key = base.name.replace(/ /g, '_')
      return Object.prototype.hasOwnProperty.call(classes, key) ? key : null
    }
    const cls = CLASS_OF[base.category]?.(base) ?? base.category
    const tags = new Set(base.tags ?? [])
    let untagged: string | null = null
    for (const [key, c] of Object.entries(classes)) {
      if (c.cls !== cls) continue
      if (!c.tag) { untagged ??= key; continue }
      if (c.tag.split(',').every(t => tags.has(t))) return key
    }
    return untagged
  }

  // Every prefix and suffix that rolls on this kind of gear.
  mods (kind: string): Poe2Mod[] {
    let out = this.cache.get(kind)
    if (out) return out
    const c = this.file.classes[kind]
    if (!c) return []
    const { texts, words } = this.file
    const counts = new Map<string, number>()
    const groupKey = (m: ModRow) => `${m[0]}|${m[1]}|${template(texts[m[3]])}`
    for (const m of c.mods) counts.set(groupKey(m), (counts.get(groupKey(m)) ?? 0) + 1)
    out = c.mods.map(m => ({
      name: words[m[4]],
      gen: genOf(m[0]),
      family: words[m[1]],
      level: m[2],
      text: texts[m[3]],
      weight: m[5],
      tier: m[6],
      tiers: counts.get(groupKey(m)) ?? 1
    }))
    this.cache.set(kind, out)
    return out
  }

  // A mod by the name the advanced copy shows ({ Prefix Modifier "Impenetrable" ... }).
  // A name can sit on more than one kind of mod; `gen` and `tier` narrow it.
  find (kind: string, name: string, gen?: Poe2Gen, tier?: number): Poe2Mod | undefined {
    const all = this.mods(kind).filter(m => m.name === name && (!gen || m.gen === gen))
    return (tier != null ? all.find(m => m.tier === tier) : undefined) ?? all[0]
  }

  // The chance one new mod of this gen rolls as `mod`, on an item of this level:
  // its weight over the weight of every mod of its gen the level allows. The
  // families already on the item (they can't roll again) come out of the pool.
  // Null when the weights are unknown.
  chance (kind: string, mod: Poe2Mod, itemLevel: number, taken: readonly string[] = []): number | null {
    if (!(mod.weight > 0)) return null
    if (mod.level > itemLevel) return 0
    const skip = new Set(taken)
    let total = 0
    for (const m of this.mods(kind)) {
      if (m.gen === mod.gen && m.level <= itemLevel && !skip.has(m.family)) total += m.weight
    }
    return total > 0 ? mod.weight / total : null
  }

  // The essences that give a mod of this gen and family here, best first.
  essences (kind: string, gen: Poe2Gen, family: string): Poe2EssenceMod[] {
    const c = this.file.classes[kind]
    if (!c) return []
    const { texts, words } = this.file
    return c.essence
      .filter(e => e[0] === genNo(gen) && words[e[1]] === family)
      .sort((a, b) => b[2] - a[2])
      .map(e => ({ essence: words[e[4]], gen, family, level: e[2], text: texts[e[3]] }))
  }

  // The desecrated mods this kind of gear can reveal.
  desecrated (kind: string): Array<Omit<Poe2Mod, 'weight' | 'tier' | 'tiers'>> {
    const c = this.file.classes[kind]
    if (!c) return []
    const { texts, words } = this.file
    return c.desecrated.map(d => ({ name: words[d[4]], gen: genOf(d[0]), family: words[d[1]], level: d[2], text: texts[d[3]] }))
  }
}

// A mod line's wording with its numbers taken out (as the build script groups
// tiers).
export function template (text: string) {
  return text.replace(/\+?\(-?[\d.]+-[\d.]+\)|[+-]?\d+(?:\.\d+)?/g, '#')
}

let loading: Promise<Poe2ModTiers> | null = null

// The table, fetched once. Rejects in PoE 1, and on a failed fetch (the next
// call tries again).
export function loadPoe2ModTiers (): Promise<Poe2ModTiers> {
  if (!isPoe2Data()) return Promise.reject(new Error('PoE 2 mod tiers are only loaded in PoE 2'))
  if (!loading) {
    loading = fetch(`${import.meta.env.BASE_URL}data/poe2/mod-tiers.json`)
      .then(r => {
        if (!r.ok) throw new Error(`mod-tiers.json: HTTP ${r.status}`)
        return r.json() as Promise<Poe2ModTierFile>
      })
      .then(file => new Poe2ModTiers(file))
      .catch(e => { loading = null; throw e })
  }
  return loading
}
