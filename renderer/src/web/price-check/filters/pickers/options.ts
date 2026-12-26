// What each item picker offers (pickers.ts has the search side). Most lists
// come from the trade data's own stats: a ring size, a keystone, an aura, a
// skill. The rest need more: a cluster jewel's notables from its enchant's
// pool, a Kulemak unique's mods from the game's tables (bespoke-pools.json,
// scripts/build-bespoke-pools.mjs), Forbidden notables from the tree.
//
// Loaded the first time a picker opens, never at startup.
import { STATS_ITERATOR, STAT_BY_REF_V2, isPoe2Data } from '@/assets/data'
import type { Stat } from '@/assets/data'
import type { ParsedItem } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import { tryParseTranslation } from '@/parser/stat-translations'
import { dataFileUrl } from '@/web/woke/app/live-data'
import { CLUSTER_TYPES } from '@/web/woke/cluster-type/types'
import type { PickerKind } from '../interfaces'
import { SPLIT_REFS, keyFilters, pickKey, siteFilter, statFilter, tradeId } from './pickers'
import type { PickFilter } from './pickers'

export interface PickOption {
  key: string
  label: string
  /** A heading the option sits under (a lord, an ascendancy, a tier). */
  group?: string
  /** The node's or mod's lines, for its hover. */
  lines?: string[]
  /** Sorted to the top (worth more, or the build's). */
  top?: true
  /** Forbidden: the class the notable is for. */
  cls?: string
  /** A keystone's node on the tree, for its icon (PassiveIcon). */
  passive?: { id: number, kind: 'key', icon: string }
  /** Pale Sovereign: the tag the Affinity counts, for its tag icon. */
  tag?: string
  /** A gem's name, for its icon (an aura, a skill, a support). */
  gem?: string
}

export interface PickList {
  options: PickOption[]
  /** Groups to choose between (Forbidden: classes), with the item's own first. */
  sets?: Array<{ id: string, label: string }>
  set?: string
  /** Lines in the game's tables the trade data has no stat for. */
  unknown: number
}

const NUM = /\((-?[\d.]+)-(-?[\d.]+)\)|(-?[\d.]+)/g

// "(28-56)% increased X" -> "28% increased X": a line the parser reads.
function lowRoll (line: string) {
  return line.replace(NUM, (_m, lo: string | undefined, _hi, n: string | undefined) => lo ?? n ?? '')
}

/** A mod's lines as trade filters, or null when a line has no stat. */
export function modFilters (lines: readonly string[]): PickFilter[] | null {
  const out: PickFilter[] = []
  for (const line of lines) {
    const found = tryParseTranslation({ string: lowRoll(line), unscalable: false }, ModifierType.Explicit, undefined)
    const f = found && statFilter(found.stat, found.stat.trade.option ? found.translation.value : undefined)
    if (!f) return null
    out.push(f)
  }
  return out
}

// Every option of the stats one search finds: an option stat's choices, or
// the stat itself.
function statOptions (stats: Iterable<Stat>, test: (s: Stat) => boolean, label: (s: Stat, text: string) => string = (_s, t) => t): PickOption[] {
  const out = new Map<string, PickOption>()
  for (const s of stats) {
    if (!test(s)) continue
    if (s.trade.option) {
      for (const m of s.matchers) {
        if (typeof m.value !== 'number' || m.noExplicit) continue
        const f = statFilter(s, m.value)
        if (f) out.set(pickKey([f]), { key: pickKey([f]), label: label(s, m.string) })
      }
    } else {
      const id = tradeId(s)
      if (id && !out.has(id)) out.set(id, { key: id, label: label(s, s.matchers[0]?.string ?? s.ref) })
    }
  }
  return [...out.values()]
}

const byLabel = (a: PickOption, b: PickOption) => a.label.localeCompare(b.label)

// Ring sizes from smallest to largest, as the game names them.
const RINGS = ['Very Small', 'Small', 'Medium', 'Large', 'Very Large', 'Massive']
// "Medium-Large" sits between Medium and Large.
function ringOrder (label: string) {
  const parts = label.replace(/^Only affects Passives in /, '').replace(/ Ring$/, '').split('-').map(p => RINGS.indexOf(p))
  return parts.some(i => i < 0) ? 99 : parts.reduce((a, b) => a + b, 0) / parts.length
}

type Pools1 = { cluster: Record<string, { size: string, notables: string[] }>, cane: Array<{ gen: string, from: string, lines: string[] }> }
type Pools2 = { grip: Array<{ lord: string, lines: string[] }>, lich: Array<{ lines: string[] }>, lichSkills: string[] }
let pools1: Promise<Pools1> | null = null
let pools2: Promise<Pools2> | null = null
async function readPools<T> (file: string): Promise<T> {
  const res = await fetch(dataFileUrl(file))
  if (!res.ok) throw new Error(`${file}: ${res.status}`)
  return await res.json() as T
}
export const loadPools1 = () => (pools1 ??= readPools<Pools1>('bespoke-pools.json').catch(e => { pools1 = null; throw e }))
export const loadPools2 = () => (pools2 ??= readPools<Pools2>('poe2/bespoke-pools.json').catch(e => { pools2 = null; throw e }))

/** The cluster type a jewel's enchant names ("Minion Damage"), with its size. */
export function clusterType (item: ParsedItem): string | null {
  const lines = item.newMods.flatMap(m => m.stats.map(s => s.translation.string))
  for (const types of Object.values(CLUSTER_TYPES)) {
    for (const t of types) if (t.enchants.some(e => lines.includes(e))) return t.name
  }
  return null
}

function fromPool (kind: PickerKind, mods: ReadonlyArray<{ lines: string[], group?: string }>): { options: PickOption[], unknown: number } {
  const options: PickOption[] = []
  let unknown = 0
  for (const m of mods) {
    // The tables wrap a long line as "an\n enemy"; the stats have that break without its space.
    const filters = modFilters(m.lines.map(l => l.replaceAll('\n ', '\n')))
    if (!filters) { unknown++; continue }
    const lines = m.lines.map(l => l.replaceAll('\n ', ' '))
    options.push({ key: pickKey(filters.map(f => siteFilter(kind, f))), label: lines.join('\n'), group: m.group, lines })
  }
  return { options, unknown }
}

/** Notable name -> its lines, from a tree file. */
export type NotableLines = (name: string) => string[] | undefined

const split = (stats: readonly string[]) => stats.flatMap(s => s.split('\n')).map(s => s.trim()).filter(Boolean)

async function loadTree () {
  try {
    const { loadPassiveTree } = await import('@/web/woke/pob-builds/passive-tree')
    return await loadPassiveTree()
  } catch {
    return null
  }
}

// The tree's notables by name (cluster notables too), for their hovers.
// Nothing when the tree isn't downloaded yet: the options show without.
async function treeLines (): Promise<NotableLines> {
  try {
    const { loadPassiveTree, passiveTreeClusters } = await import('@/web/woke/pob-builds/passive-tree')
    const tree = await loadPassiveTree()
    const by = new Map<string, string[]>()
    for (const n of tree.values()) if (n.kind === 'notable' && !by.has(n.name)) by.set(n.name, split(n.stats))
    for (const [name, n] of Object.entries(passiveTreeClusters()?.named ?? {})) if (!by.has(name)) by.set(name, split(n.stats))
    return name => by.get(name)
  } catch {
    return () => undefined
  }
}

async function forbiddenList (item: ParsedItem): Promise<PickList> {
  const [{ loadPassiveTree }, F] = await Promise.all([import('@/web/woke/pob-builds/passive-tree'), import('@/web/woke/forbidden/notables')])
  const tree = await loadPassiveTree()
  const flame = item.info.refName === F.FLAME
  const all = F.forbiddenNotables(STATS_ITERATOR('matching modifier on Forbidden'), id => tree.get(id))
  const options = all.map(n => ({
    key: `${flame ? n.flameStat : n.fleshStat}|${n.node}`,
    label: n.name,
    group: n.group,
    lines: n.stats,
    cls: n.cls
  }))
  const own = item.newMods.flatMap(m => m.stats).map(s => tradeId(s.stat)).find(Boolean)
  return {
    options,
    sets: F.CLASSES.map(c => ({ id: c, label: c })),
    set: options.find(o => o.key === own)?.cls,
    unknown: 0
  }
}

export async function pickList (kind: PickerKind, item: ParsedItem, notableLines?: NotableLines): Promise<PickList> {
  if (!notableLines && (kind === 'megalo' || kind === 'cluster')) notableLines = await treeLines()
  const poe2 = isPoe2Data()
  const plain = (options: PickOption[]): PickList => ({ options, unknown: 0 })
  switch (kind) {
    case 'ring': {
      const opts = statOptions(STATS_ITERATOR('Only affects Passives in'), s => /^Only affects Passives in /.test(s.ref))
      return plain(opts.sort((a, b) => ringOrder(a.label) - ringOrder(b.label)))
    }
    case 'radius':
      return plain(statOptions(STATS_ITERATOR('Upgrades Radius to'), s => s.ref === 'Upgrades Radius to #'))
    case 'keystone': {
      const opts = statOptions(STATS_ITERATOR('can be Allocated'), s => /^Passive(s| Skills) in Radius of .+ can be Allocated/.test(s.ref),
        (_s, text) => /Radius of (.+?) can be/.exec(text)?.[1] ?? text).sort(byLabel)
      // Each keystone's icon and lines from the tree: the option is its node.
      const tree = await loadTree()
      return plain(opts.map(o => {
        const id = Number(/[#|](\d+)$/.exec(o.key)?.[1])
        const n = tree?.get(id)
        return n ? { ...o, lines: split(n.stats), passive: { id: n.id, kind: 'key' as const, icon: n.icon } } : o
      }))
    }
    case 'prism':
      return plain(statOptions(STATS_ITERATOR('to Level of all'), s => s.ref === '# to Level of all # Skills',
        (_s, text) => /all (.+) Skills$/.exec(text)?.[1] ?? text).sort(byLabel).map(o => ({ ...o, gem: o.label })))
    case 'auls':
      return plain(statOptions(STATS_ITERATOR('has no Reservation'), s => / has no Reservation$/.test(s.ref) && Boolean(s.trade.ids.explicit),
        (_s, text) => text.replace(/ has no Reservation$/, '')).sort(byLabel).map(o => ({ ...o, gem: o.label })))
    case 'imbued':
      return plain(statOptions(STATS_ITERATOR('Supported by Level 1'), s => /^Supported by Level 1 /.test(s.ref) && Boolean(s.trade.ids.imbued),
        (_s, text) => text.replace(/^Supported by Level 1 /, '')).sort(byLabel).map(o => ({ ...o, gem: `${o.label} Support` })))
    case 'split': {
      if (poe2) {
        return plain(statOptions(STATS_ITERATOR('starting point'), s => /^Can Allocate Passive Skills from the .+'s starting point$/.test(s.ref),
          (_s, text) => /the (.+)'s starting/.exec(text)?.[1] ?? text))
      }
      // Some refs are a group (local and global Armour...): the one with that ref.
      const stats = SPLIT_REFS.map(r => { const s = STAT_BY_REF_V2(r); return s && 'stats' in s ? s.stats.find(x => x.ref === r) : s })
        .filter((s): s is Stat => Boolean(s))
      return plain(statOptions(stats, s => Boolean(s.trade.ids.explicit), (_s, text) => text.replace(/^\+# to /, '')))
    }
    case 'pale': {
      // Each Affinity's tag and lines from the game's tables (megalo/pale), for its icon and hover.
      const file = await readPools<{ list: Array<{ tier: string, name: string, tag: string, lines: string[] }> }>('poe2/affinities.json').catch(() => ({ list: [] }))
      const by = new Map(file.list.map(a => [`${a.tier} ${a.name}`, a]))
      return plain(statOptions(STATS_ITERATOR('Affinity'), s => /^Grants (Lesser|Moderate|Greater) .+ Affinity$/.test(s.ref))
        .map(o => {
          const group = /^Grants (\w+)/.exec(o.label)?.[1]
          const label = o.label.replace(/^Grants (Lesser|Moderate|Greater) /, '').replace(/ Affinity$/, '')
          const a = by.get(`${group} ${label}`)
          return { ...o, group, label, ...(a ? { tag: a.tag, lines: a.lines } : {}) }
        })
        .sort((a, b) => TIERS.indexOf(a.group!) - TIERS.indexOf(b.group!) || byLabel(a, b)))
    }
    case 'megalo': {
      const opts = poe2
        ? statOptions(STATS_ITERATOR('Allocates #'), s => s.ref === 'Allocates #', (_s, t) => t.replace(/^Allocates /, ''))
        : statOptions(STATS_ITERATOR('1 Added Passive Skill is'), s => /^1 Added Passive Skill is /.test(s.ref) && Boolean(s.trade.ids.explicit),
            (_s, t) => t.replace(/^1 Added Passive Skill is /, ''))
      return plain(opts.map(o => ({ ...o, key: pickKey(keyFilters(o.key).map(f => siteFilter('megalo', f))), lines: notableLines?.(o.label) })).sort(byLabel))
    }
    case 'cluster': {
      const pools = await loadPools1()
      const type = clusterType(item)
      // The jewel's own notables are rows already.
      const own = new Set(item.newMods.flatMap(m => m.stats).map(s => s.stat.ref))
      const names = (type ? pools.cluster[type]?.notables ?? [] : []).filter(n => !own.has(`1 Added Passive Skill is ${n}`))
      const options: PickOption[] = []
      let unknown = 0
      for (const name of names) {
        const stat = STAT_BY_REF_V2(`1 Added Passive Skill is ${name}`)
        const id = stat && !('stats' in stat) ? stat.trade.ids.explicit?.[0] : undefined
        if (!id) { unknown++; continue }
        options.push({ key: id, label: name, lines: notableLines?.(name) })
      }
      // The game's order is the order they sit on the jewel.
      return { options, unknown }
    }
    case 'cane': {
      const pools = await loadPools1()
      const { options, unknown } = fromPool(kind, pools.cane.map(m => ({ lines: m.lines, group: m.from === 'Catarina' ? "Catarina's" : m.from === 'Chosen' ? 'Chosen' : 'of the Order' })))
      return { options, unknown }
    }
    case 'grip': {
      const pools = await loadPools2()
      return fromPool(kind, pools.grip.map(m => ({ lines: m.lines, group: m.lord })))
    }
    case 'lich': {
      const pools = await loadPools2()
      const mods = fromPool(kind, pools.lich)
      const skills = statOptions(STATS_ITERATOR('Grants Skill: Level #'), s => pools.lichSkills.some(n => s.ref === `Grants Skill: Level # ${n}`),
        (_s, t) => t.replace(/^Grants Skill: Level # /, '')).map(o => ({ ...o, group: 'Granted skill' }))
      return { options: [...mods.options, ...skills], unknown: mods.unknown }
    }
    case 'forbidden':
      return await forbiddenList(item)
  }
}

const TIERS = ['Lesser', 'Moderate', 'Greater']

/** A pick's own words when the list hasn't loaded: its stats' text. */
export function keyLabel (key: string): string {
  return keyFilters(key).map(f => f.id).join(' + ')
}
