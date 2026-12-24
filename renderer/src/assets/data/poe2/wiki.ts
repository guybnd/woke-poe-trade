// PoE 2 data read from poe2wiki.net by scripts/build-poe2-wiki-data.mjs
// (item-text.json from the game's own tables by scripts/build-poe2-item-text.mjs):
//
//   data/poe2/uniques.json    each unique's base, mod lines, flavour text, and
//     where it drops when that's restricted.
//   data/poe2/item-text.json  gems (tags, attribute, tier, level, description)
//     and stackables (currency, omens, runes and soul cores, fragments): what
//     they do. For Ctrl+Space.
//   data/poe2/base-drops.json the item level each gear base starts dropping
//     at, what it needs (level, attributes) and its implicit lines (the
//     game's BaseItemTypes, scripts/build-poe2-base-drops.mjs).
//   data/poe2/bosses.json     bosses (unique monsters) and, by the area id
//     Client.txt logs, which bosses an area has. Same keys as areas.json.
//
// All keyed by English name. PoE 2 only: each file is fetched the first time
// a PoE 2 tool asks, never in PoE 1. Import this module dynamically so PoE 1's
// startup JS doesn't carry it.
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { isPoe2Data } from '../index'

export interface Poe2UniqueInfo {
  base: string
  // Required level, when above 1.
  level?: number
  // Mod lines as the wiki shows them, ranges kept: "(15-30)% increased ...".
  implicit?: string[]
  explicit?: string[]
  flavour?: string[]
  // Drops only from somewhere (a boss, a league mechanic), told in `drop`.
  restricted?: true
  // Never drops (a vendor recipe, a quest reward, or gone).
  noDrop?: true
  // The wiki's drop text, plain.
  drop?: string
  // The wiki pages that text links: boss names (keys of bosses.json), areas,
  // league mechanics.
  from?: string[]
  // Other versions with their own base or mods (Grand Spectrum's Ruby and
  // Sapphire, Guiding Palm's Fire and Lightning).
  variants?: Array<{ base: string, implicit?: string[], explicit?: string[] }>
  // Not in the game: removed, or not out yet.
  removed?: true
}

export interface Poe2Gem {
  class: 'active' | 'support' | 'meta'
  tags?: string[]
  attr?: 'strength' | 'dexterity' | 'intelligence'
  tier?: number
  level?: number
  // The skill's description.
  text?: string
}

export interface Poe2Stackable {
  // The wiki's item class: StackableCurrency, Omen, SoulCore, MapFragment...
  class: string
  // What it does (the item's description).
  text?: string
  // The whole text where older apps can't read it (forReleasedApps in
  // scripts/game-data/poe2-item-text.mjs): Poe2ItemText puts it in `text`.
  now?: string
  // Stat lines some carry (tower tablets, sanctum relics).
  stats?: string[]
  // Runes, soul cores, abyssal eyes: what they add, by slot ("Armour: ...").
  augment?: { type: string, stats: string[], bonded?: string[], limit?: string }
  // How it's used ("Right click this item then ...").
  help?: string
}

export type Poe2Element = 'physical' | 'fire' | 'cold' | 'lightning' | 'chaos'

export interface Poe2Boss {
  // Monster level, when the wiki gives one.
  level?: number
  // Where the wiki says it's met, as text ("The Red Vale").
  location?: string
  // Area ids it's met in (Client.txt's, as in areas.json).
  areas?: string[]
  resist?: Poe2Element[]
  weak?: Poe2Element[]
  // Damage types it deals, as text ("Physical, Fire").
  damage?: string
  // The quest it's part of.
  quest?: string
}

export interface Poe2BossArea {
  name: string
  // Bosses the wiki places here, by name.
  bosses: string[]
  // How many bosses the game puts here, named or not.
  bossCount?: number
}

// item-text.json is built from the game's tables (`built`); the others fetched from the wiki.
interface WikiHead { source: string, fetched?: string, built?: string }
export interface Poe2UniqueFile extends WikiHead { uniques: Record<string, Poe2UniqueInfo> }
// A flask or charm from the game's Flasks table (scripts/game-data/poe2-item-text.mjs).
export interface Poe2Flask {
  kind: 'life' | 'mana' | 'charm'
  category: 'Flask' | 'Charm'
  class?: string
  w?: number
  h?: number
  // The level it needs (its drop level).
  level?: number
  // Life or mana a use recovers, over `seconds`; a charm lasts `seconds`.
  recovers?: number
  seconds?: number
  // [charges a use takes, most charges it holds]
  charges?: [number, number]
  // Its implicit ("Used when you become Ignited") and a charm's buff.
  lines?: string[]
  buff?: string[]
}
export interface Poe2ItemTextFile extends WikiHead { gems: Record<string, Poe2Gem>, stackables: Record<string, Poe2Stackable>, flasks?: Record<string, Poe2Flask> }
export interface Poe2BossFile extends WikiHead { bosses: Record<string, Poe2Boss>, areas: Record<string, Poe2BossArea> }

const own = <T>(o: Record<string, T>, k: string): T | undefined =>
  Object.prototype.hasOwnProperty.call(o, k) ? o[k] : undefined

export class Poe2Uniques {
  constructor (readonly file: Poe2UniqueFile) {}
  get (name: string) { return own(this.file.uniques, name) }
}

export class Poe2ItemText {
  constructor (readonly file: Poe2ItemTextFile) {
    for (const s of Object.values(file.stackables)) if (s.now) { s.text = s.now; delete s.now }
  }

  gem (name: string) { return own(this.file.gems, name) }
  stackable (name: string) { return own(this.file.stackables, name) }
  flask (name: string) { return own(this.file.flasks ?? {}, name) }
}

export class Poe2Bosses {
  constructor (readonly file: Poe2BossFile) {}
  get (name: string) { return own(this.file.bosses, name) }
  // The bosses of an area id, named by the wiki ([] for none or unknown).
  inArea (areaId: string): string[] { return own(this.file.areas, areaId)?.bosses ?? [] }
  // True when the game puts a boss in the area, named by the wiki or not.
  hasBoss (areaId: string) {
    const a = own(this.file.areas, areaId)
    return !!a && (a.bosses.length > 0 || (a.bossCount ?? 0) > 0)
  }
}

function loader<F, T> (file: string, wrap: (f: F) => T): () => Promise<T> {
  let loading: Promise<T> | null = null
  let failed: { at: number, error: unknown } | null = null
  onSharedDataChange(() => { loading = null; failed = null })
  return () => {
    if (!isPoe2Data()) return Promise.reject(new Error(`${file} is only loaded in PoE 2`))
    // A failed fetch isn't tried again for a minute: a tooltip asks on every hover.
    if (failed && Date.now() - failed.at < RETRY_MS) return Promise.reject(failed.error)
    if (!loading) {
      loading = fetch(dataFileUrl(`poe2/${file}`))
        .then(r => {
          if (!r.ok) throw new Error(`${file}: HTTP ${r.status}`)
          return r.json() as Promise<F>
        })
        .then(wrap)
        .catch(e => { loading = null; failed = { at: Date.now(), error: e }; throw e })
    }
    return loading
  }
}
const RETRY_MS = 60_000

// A unique no monster drops at random, so a Chance Orb can't make it either
// (the wiki: "It cannot be chanced"): restricted to a boss, Trial or league
// mechanic, never dropping, or out of the game. A unique the file lacks
// counts as a world drop.
export const notWorldDrop = (u: Poe2UniqueInfo | undefined) => Boolean(u && (u.restricted || neverDrops(u)))
// Never drops at all: a vendor recipe, a bug, or out of the game.
export const neverDrops = (u: Poe2UniqueInfo | undefined) => Boolean(u && (u.noDrop || u.removed))

// Each fetched once. Rejects in PoE 1, and on a failed fetch (tried again a
// minute later).
export const loadPoe2Uniques = loader('uniques.json', (f: Poe2UniqueFile) => new Poe2Uniques(f))
export const loadPoe2ItemText = loader('item-text.json', (f: Poe2ItemTextFile) => new Poe2ItemText(f))
export const loadPoe2Bosses = loader('bosses.json', (f: Poe2BossFile) => new Poe2Bosses(f))
// reqs: [level, str, dex, int]; implicits: lines as the item shows them.
interface Poe2BaseFile { drops: Record<string, number>, reqs?: Record<string, [number, number, number, number]>, implicits?: Record<string, string[]>, weapons?: Record<string, [number, number, number, number, Record<string, [number, number]>?]> }
const loadBaseFile = loader('base-drops.json', (f: Poe2BaseFile) => f)
export const loadPoe2BaseDrops = () => loadBaseFile().then(f => (name: string): number | undefined => own(f.drops, name))
export interface Poe2BaseNeeds { level: number, str: number, dex: number, int: number }
/** What a base needs and its implicit lines, from the same file. */
export const loadPoe2BaseReqs = () => loadBaseFile().then(f => ({
  needs: (name: string): Poe2BaseNeeds | undefined => {
    const r = own(f.reqs ?? {}, name)
    return r ? { level: r[0], str: r[1], dex: r[2], int: r[3] } : undefined
  },
  implicits: (name: string): string[] | undefined => own(f.implicits ?? {}, name),
  // A weapon's base numbers: physical [min, max], attack time (ms), crit (hundredths), other damage.
  weapon: (name: string): Poe2BaseWeapon | undefined => {
    const w = own(f.weapons ?? {}, name)
    return w ? { phys: [w[0], w[1]], attackMs: w[2], crit: w[3], ele: w[4] ?? {} } : undefined
  }
}))
export interface Poe2BaseWeapon { phys: [number, number], attackMs: number, crit: number, ele: Record<string, [number, number]> }
