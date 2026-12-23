// PoE 2's prefixes and suffixes per kind of gear, with tier, level and spawn
// weight, plus the essence and desecrated mods each kind can take. Read from
// data/poe2/mod-tiers.json (built from the game files, weights from poe2db.tw, by
// scripts/build-poe2-mod-tiers.mjs). For the price check's tier labels
// ("T2 of 9") and craft hints (how likely a mod is, which essence gives it).
//
// PoE 2 only: the file is fetched the first time a PoE 2 tool asks, never in
// PoE 1. Import this module dynamically, like the PoE 2 item reader, so PoE 1's
// startup JS doesn't carry it.
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { isPoe2Data } from '../index'

type ModRow = [gen: number, family: number, level: number, text: number, name: number, weight: number, tier: number, tiers: number, guessed?: 1]
type EssenceRow = [gen: number, family: number, level: number, text: number, essence: number]
type DesecratedRow = [gen: number, family: number, level: number, text: number, name: number, tier: number, tiers: number]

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
    // The alloys' mods (Craft reads them; the price check doesn't yet).
    alloy?: EssenceRow[]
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
  // Spawn weight on this kind of gear; 0 when unknown (flasks, charms,
  // jewels, some weapons) and for desecrated mods.
  weight: number
  // The weight was borrowed from the nearest tier of its ladder.
  guessed?: true
  // Revealed from a desecrated mod, not rolled.
  desecrated?: true
  // 1 is the best.
  tier: number
  // How many tiers its ladder has here.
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
  private readonly rolled = new Map<string, Poe2Mod[]>()
  private readonly revealed = new Map<string, Poe2Mod[]>()

  // The kinds of gear of each class with the tags they need, for kindOf.
  private kinds: Map<string, Array<{ key: string, tags: string[] | null }>> | null = null

  constructor (readonly file: Poe2ModTierFile) {}

  get built () { return this.file.built }

  // The kind of gear a base rolls as ("Helmets_str"), or null for one the data
  // has no page for (gems, currency, the str/dex/int gloves, boots and helmets).
  kindOf (base: Poe2BaseInfo): string | null {
    const classes = this.file.classes
    // Jewels have a page per base: "Time-Lost Ruby" -> Time-Lost_Ruby.
    if (base.category === 'Jewel') {
      const key = base.name.replace(/ /g, '_')
      return Object.prototype.hasOwnProperty.call(classes, key) ? key : null
    }
    const cls = CLASS_OF[base.category]?.(base) ?? base.category
    if (!this.kinds) {
      this.kinds = new Map()
      for (const [key, c] of Object.entries(classes)) {
        const list = this.kinds.get(c.cls) ?? []
        list.push({ key, tags: c.tag ? c.tag.split(',') : null })
        this.kinds.set(c.cls, list)
      }
    }
    let untagged: string | null = null
    for (const { key, tags } of this.kinds.get(cls) ?? []) {
      if (!tags) { untagged ??= key; continue }
      if (tags.every(t => base.tags?.includes(t))) return key
    }
    return untagged
  }

  // Every prefix and suffix that rolls on this kind of gear.
  mods (kind: string): Poe2Mod[] {
    let out = this.rolled.get(kind)
    if (out) return out
    const c = this.file.classes[kind]
    if (!c) return []
    const { texts, words } = this.file
    out = c.mods.map(m => ({
      name: words[m[4]],
      gen: genOf(m[0]),
      family: words[m[1]],
      level: m[2],
      text: texts[m[3]],
      weight: m[5],
      ...(m[8] ? { guessed: true as const } : {}),
      tier: m[6],
      tiers: m[7]
    }))
    this.rolled.set(kind, out)
    return out
  }

  // The desecrated mods this kind of gear can reveal.
  desecrated (kind: string): Poe2Mod[] {
    let out = this.revealed.get(kind)
    if (out) return out
    const c = this.file.classes[kind]
    if (!c) return []
    const { texts, words } = this.file
    out = c.desecrated.map(d => ({
      name: words[d[4]],
      gen: genOf(d[0]),
      family: words[d[1]],
      level: d[2],
      text: texts[d[3]],
      weight: 0,
      desecrated: true as const,
      tier: d[5],
      tiers: d[6]
    }))
    this.revealed.set(kind, out)
    return out
  }

  // A mod by the name the advanced copy shows ({ Prefix Modifier "Impenetrable"
  // (Tier: 1) }), rolled or desecrated. A name can sit on more than one mod
  // ("of Potency" twice on Time-Lost Diamonds): `gen`, `tier` and one of the
  // item's lines under that header ("103(101-110)% increased Armour") narrow it.
  find (kind: string, name: string, opts: { gen?: Poe2Gen, tier?: number, line?: string } = {}): Poe2Mod | undefined {
    let all = [...this.mods(kind), ...this.desecrated(kind)]
      .filter(m => m.name === name && (!opts.gen || m.gen === opts.gen))
    if (opts.line != null && all.length > 1) {
      const want = itemLineWording(opts.line)
      const same = all.filter(m => m.text.split('\n').some(l => template(l) === want))
      if (same.length) all = same
    }
    return (opts.tier != null ? all.find(m => m.tier === opts.tier) : undefined) ?? all[0]
  }

  // The chance one new mod of this gen rolls as `mod`, on an item of this level:
  // its weight over the weight of every mod of its gen the level allows. The
  // families already on the item (they can't roll again) come out of the pool.
  // Null when the weight is unknown. Mods of unknown weight can't be counted
  // in the pool, so where a page has some the chance reads a little high.
  chance (kind: string, mod: Poe2Mod, itemLevel: number, taken: readonly string[] = []): number | null {
    if (!(mod.weight > 0)) return null
    const skip = new Set(taken)
    if (mod.level > itemLevel || skip.has(mod.family)) return 0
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
}

// A mod line's wording with its numbers taken out: "+(76-95) to Armour" and
// "(-10--5)% reduced Cost" -> "# to Armour", "#% reduced Cost".
export function template (text: string) {
  return text.replace(/\+?\(-?[\d.]+--?[\d.]+\)|[+-]?\d+(?:\.\d+)?/g, '#')
}

// An item's advanced-copy line in the same form: "+70(70-86) to Armour
// (desecrated)" -> "# to Armour".
export function itemLineWording (line: string) {
  return template(line
    .replace(/ \((?:desecrated|fractured|crafted|rune|implicit|enchant|augmented)\)$/, '')
    .replace(/(\d)\(-?[\d.]+--?[\d.]+\)/g, '$1'))
}

let loading: Promise<Poe2ModTiers> | null = null
onSharedDataChange(() => { loading = null })

// The table, fetched once. Rejects in PoE 1, and on a failed fetch (the next
// call tries again).
export function loadPoe2ModTiers (): Promise<Poe2ModTiers> {
  if (!isPoe2Data()) return Promise.reject(new Error('PoE 2 mod tiers are only loaded in PoE 2'))
  if (!loading) {
    loading = fetch(dataFileUrl('poe2/mod-tiers.json'))
      .then(r => {
        if (!r.ok) throw new Error(`mod-tiers.json: HTTP ${r.status}`)
        return r.json() as Promise<Poe2ModTierFile>
      })
      .then(file => new Poe2ModTiers(file))
      .catch(e => { loading = null; throw e })
  }
  return loading
}
