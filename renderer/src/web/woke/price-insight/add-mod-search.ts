// "Add a mod" search: finds any trade stat by its text, every kind or one at a time.
// Pure functions over a list of stats, so tests can pass their own.
import type { Stat, StatOrGroup } from '@/assets/data'
import type { ItemCategory } from '@/parser'
import { testItemCategory } from '@/parser/stat-translations'
import type { AddedMod, AddedModKind } from '@/web/price-check/filters/interfaces'
import type { RuneLine } from './augment-runes'

export const ADD_KINDS: ReadonlyArray<{ kind: AddedModKind, label: string, title: string }> = [
  { kind: 'pseudo', label: 'Pseudo', title: 'The trade site\'s pseudo total: counts the mod wherever it is on the item' },
  { kind: 'explicit', label: 'Explicit', title: 'Prefix or suffix' },
  { kind: 'implicit', label: 'Implicit', title: 'Implicit modifier' },
  { kind: 'crafted', label: 'Crafted', title: 'Bench craft' },
  { kind: 'fractured', label: 'Fractured', title: 'Fractured modifier' },
  { kind: 'enchant', label: 'Enchant', title: 'Enchantment' },
  // PoE 2 only (no PoE 1 stat has a rune id). Typing a rune's name finds its line too.
  { kind: 'rune', label: 'Augment', title: 'A line from a rune or soul core in the item\'s sockets' }
]

// A map's mods are area mods (Guy, 2026-11-24): "Add a mod" on a map offers only the
// stats a map can roll (regular, Originator, Nightmare...), as prefix/suffix or implicit.
export const MAP_ADD_KINDS: ReadonlyArray<AddedModKind> = ['explicit', 'implicit']
export type AddScope = 'item' | 'map'
function inScope (stat: Stat, scope: AddScope): boolean {
  return scope === 'item' || stat.fromAreaMods === 'yes' || stat.fromAreaMods === 'ubermap_exclusive'
}

// The chips: every kind (the default), or one.
export type AddFilter = AddedModKind | 'all'

export interface AddHit {
  entry: AddEntry
  kind: AddedModKind
  /** Found by a rune's or soul core's name: what it gives on this gear. */
  rune?: RuneLine
  /** An explicit or fractured line outside the item's mod pool: listed last, under "Not usually on this item". */
  unusual?: true
  /** A stat your active PoB build has (add-mod-suggest.ts): listed first, with a mark. */
  build?: true
}

export interface AddEntry {
  ref: string
  // Lower case ref and the stat's other wordings, to match typed words against.
  hay: string
  ids: Partial<Record<AddedModKind, string[]>>
}

export function buildAddIndex (stats: Iterable<Stat>, scope: AddScope = 'item'): AddEntry[] {
  const byRef = new Map<string, AddEntry>()
  const kinds = scope === 'map' ? MAP_ADD_KINDS : ADD_KINDS.map(k => k.kind)
  for (const stat of stats) {
    if (!inScope(stat, scope)) continue
    const ids: AddEntry['ids'] = {}
    for (const kind of kinds) {
      const list = stat.trade.ids[kind]
      if (list?.length) ids[kind] = list
    }
    // A stat searched by an option (a passive, a temple room) needs a picker this has not got.
    if (!Object.keys(ids).length || stat.trade.option) continue
    // A ref can be listed twice (stat groups): one entry, the first id per kind.
    const had = byRef.get(stat.ref)
    if (had) {
      for (const k of Object.keys(ids) as AddedModKind[]) had.ids[k] ??= ids[k]
      continue
    }
    const words = [stat.ref, ...stat.matchers.filter(m => !m.negate).map(m => m.string)]
    byRef.set(stat.ref, {
      ref: stat.ref,
      hay: Array.from(new Set(words)).join('\n').toLowerCase(),
      ids
    })
  }
  return Array.from(byRef.values())
}

const shared: Partial<Record<AddScope, { src: unknown, index: AddEntry[] }>> = {}
// One index per stats data and scope: the source is a new function after a data reload.
export function sharedAddIndex (src: (includes: string) => Iterable<Stat>, scope: AddScope = 'item'): AddEntry[] {
  if (shared[scope]?.src !== src) shared[scope] = { src, index: buildAddIndex(src(''), scope) }
  return shared[scope]!.index
}

/** A stat line's wording without its numbers or their plus: "+(30-39) to
 *  maximum Life" and "+# to maximum Life" are both "# to maximum life". */
export const statKey = (text: string) => text.replace(/\+?\(-?[\d.]+--?[\d.]+\)|[+-]?\d+(?:\.\d+)?/g, '#').replace(/\+#/g, '#').toLowerCase().trim()

const keyed = new WeakMap<object, Map<string, AddEntry>>()
/** Every wording (statKey) of a stat with an explicit version, to its entry. */
export function entriesByText (index: readonly AddEntry[]): ReadonlyMap<string, AddEntry> {
  let map = keyed.get(index)
  if (!map) {
    map = new Map()
    const explicit = index.filter(e => e.ids.explicit)
    for (const e of explicit) map.set(statKey(e.ref), e)
    for (const e of explicit) for (const line of e.hay.split('\n')) if (!map.has(statKey(line))) map.set(statKey(line), e)
    keyed.set(index, map)
  }
  return map
}

function words (query: string): string[] {
  return query.toLowerCase().split(/[\s#%+]+/).filter(Boolean)
}

// Every typed word must appear. Words matched at a word start rank first,
// then the shorter text (the plain mod before its rarer variants). With every
// kind, each matching mod lists its kinds in chip order, pseudo first.
// off: rune.stat ids no socketable gives on this gear (augmentIdsOffItem): a
// mod whose every Augment id is in it has no Augment copy here.
const runeOff = (e: AddEntry, off: ReadonlySet<string> | undefined) => !!off?.size && !!e.ids.rune?.length && e.ids.rune.every(id => off.has(id))
const kindsOf = (e: AddEntry, off: ReadonlySet<string> | undefined) => (Object.keys(e.ids) as AddedModKind[]).filter(k => k !== 'rune' || !runeOff(e, off))

// pool: the trade stat numbers the item's prefixes and suffixes can carry
// (explicit-pools.ts). An explicit or fractured line with none of them goes
// last, marked unusual: never hidden, as the pool can miss a source.
const POOLED: ReadonlyArray<AddedModKind> = ['explicit', 'fractured']
const UNUSUAL_SHOWN = 3
export function isUnusual (e: AddEntry, kind: AddedModKind, pool: ReadonlySet<number> | undefined): boolean {
  if (!pool || !POOLED.includes(kind)) return false
  const ids = e.ids[kind]
  return !!ids?.length && !ids.some(id => pool.has(Number(id.slice(id.lastIndexOf('_') + 1))))
}

export function searchAddIndex (index: readonly AddEntry[], query: string, filter: AddFilter, limit = 12, runes: readonly RuneLine[] = [], off?: ReadonlySet<string>, pool?: ReadonlySet<number>, build?: ReadonlySet<string>): AddHit[] {
  const ws = words(query)
  if (!ws.length) return []
  // A rune's or soul core's name ("iron rune") first: its line on this gear, as an Augment row.
  const byName = (filter === 'all' || filter === 'rune') ? runeHits(index, ws, runes) : []
  const esc = (w: string) => w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const starts = ws.map(w => new RegExp(`(^|[^a-z0-9])${esc(w)}`))
  const hits: Array<{ e: AddEntry, score: number }> = []
  for (const e of index) {
    const kinds = kindsOf(e, off)
    if (!kinds.length) continue
    if (filter !== 'all' && !kinds.includes(filter)) continue
    if (!ws.every(w => e.hay.includes(w))) continue
    let score = 0
    for (const re of starts) if (!re.test(e.hay)) score += 1
    hits.push({ e, score })
  }
  // A mod the trade site lists under several kinds before one with a single kind
  // and the same words, like a map's "Quality (Rarity): #%".
  const reach = (e: AddEntry) => Math.min(2, Object.keys(e.ids).length)
  // With every kind, mods with a pseudo total come first: otherwise a total-only
  // mod (one kind) sinks under every multi-kind one and never shows.
  const lead = (e: AddEntry) => (filter === 'all' && e.ids.pseudo) ? 0 : 1
  // Your build's stats before all others, where the words start its words.
  const mine = (h: { e: AddEntry, score: number }) => h.score === 0 && build?.has(h.e.ref) ? 0 : 1
  hits.sort((a, b) => mine(a) - mine(b) || a.score - b.score || lead(a.e) - lead(b.e) || reach(b.e) - reach(a.e) ||
    a.e.ref.length - b.e.ref.length || a.e.ref.localeCompare(b.e.ref))
  const out: AddHit[] = byName.slice(0, limit)
  const last: AddHit[] = []
  for (const { e } of hits) {
    // Enough of both: the usual lines fill the list, a few unusual ones keep their place.
    if (out.length >= limit && last.length >= UNUSUAL_SHOWN) break
    const own = kindsOf(e, off)
    const kinds = filter === 'all' ? ADD_KINDS.map(k => k.kind).filter(k => own.includes(k)) : [filter]
    for (const kind of kinds) {
      if (isUnusual(e, kind, pool)) last.push({ entry: e, kind, unusual: true })
      else if (out.length < limit) out.push({ entry: e, kind, ...build?.has(e.ref) ? { build: true as const } : {} })
    }
  }
  // The unusual lines keep up to UNUSUAL_SHOWN rows at the end, so a long
  // list of usual ones never pushes every one of them out.
  const keep = Math.min(last.length, UNUSUAL_SHOWN)
  return [...out.slice(0, Math.max(byName.length, limit - keep)), ...last].slice(0, limit)
}

function runeHits (index: readonly AddEntry[], ws: string[], runes: readonly RuneLine[]): AddHit[] {
  if (!runes.length) return []
  const byRef = new Map<string, AddEntry>()
  for (const e of index) if (e.ids.rune) byRef.set(e.ref, e)
  const out: AddHit[] = []
  for (const r of runes) {
    const name = r.rune.toLowerCase()
    if (!ws.every(w => name.includes(w))) continue
    const entry = byRef.get(r.ref)
    if (entry) out.push({ entry, kind: 'rune', rune: r })
  }
  // The plain rune before its Lesser, Greater and Perfect tiers, then by name.
  return out.sort((a, b) => a.rune!.rune.length - b.rune!.rune.length || a.rune!.rune.localeCompare(b.rune!.rune))
}

// How many matches each kind has, for the chips.
export function kindCounts (index: readonly AddEntry[], query: string, runes: readonly RuneLine[] = [], off?: ReadonlySet<string>): Record<AddFilter, number> {
  const out = { all: 0, pseudo: 0, explicit: 0, implicit: 0, crafted: 0, fractured: 0, enchant: 0, rune: 0 }
  const ws = words(query)
  if (!ws.length) return out
  const named = runeHits(index, ws, runes).length
  out.rune += named
  out.all += named
  for (const e of index) {
    if (!ws.every(w => e.hay.includes(w))) continue
    for (const k of kindsOf(e, off)) { out[k]++; out.all++ }
  }
  return out
}

// A stat with a local and a global version ("+# to maximum Energy Shield" on a body
// armour is local, on a belt global) is one entry with the first version's ids.
// Guy's pick: choose by the item's category, the way the item's own mods are read:
// armour, shields and weapons get the local stat, everything else the global one.
export function idsForItem (entry: AddEntry, kind: AddedModKind, group: StatOrGroup | undefined, category: ItemCategory | undefined): string[] {
  const own = entry.ids[kind]!
  if (!group || !('stats' in group) || group.resolve.strat !== 'select') return own
  const test = group.resolve.test
  let at = test.findIndex(t => t !== null && testItemCategory(category ?? null, t))
  if (at === -1) at = test.indexOf(null)
  const stat = group.stats[at]
  if (!stat || stat.ref !== entry.ref) return own
  return stat.trade.ids[kind]?.length ? stat.trade.ids[kind] : own
}

// The ref is the trade site's own wording, and the site stores a number the way
// that wording shows it, so what the player types is sent as typed: no flip.
export function addedModFrom (entry: AddEntry, kind: AddedModKind, pick?: { group: StatOrGroup | undefined, category: ItemCategory | undefined }): AddedMod {
  return {
    statRef: entry.ref,
    kind,
    tradeId: pick ? idsForItem(entry, kind, pick.group, pick.category) : entry.ids[kind]!,
    min: '',
    max: '',
    disabled: false
  }
}
