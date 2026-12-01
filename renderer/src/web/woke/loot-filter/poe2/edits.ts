// What you changed in PoE 2's filter, kept apart from PoE 1's settings on the
// same widget (config.poe2Loot), and how it's written on top of NeverSink's
// PoE 2 filter. Changes are kept by NeverSink's tags (group and step), so they
// carry over to every strictness and to NeverSink's next version.
import { cloneDoc } from '../parse'
import type { FilterBlock, FilterDoc } from '../parse'
import { LEVELS_COUNT } from './levels'
import { normalizeBuild2 } from './build-rules2'
import type { Build2Switches } from './build-rules2'

export type Vis2 = 'Show' | 'Hide'

// An item moved from one step of a group to another (NeverSink's BaseType lists).
export interface Move2 { type: string, base: string, to: string }

export interface NeverSink2 {
  // Version in use (cached in the app's folder); null until first download.
  version: string | null
  style: string
  // Strictness, 0 (Soft) to 6 (Uber plus).
  level: number
  latest: string | null
  checkedAt: number | null
}

export interface Poe2LootState {
  ns: NeverSink2
  // Step key (`type|tier`) → the visibility you set.
  vis: Record<string, Vis2>
  moves: Move2[]
  // The file the game reads, in Documents\My Games\Path of Exile 2.
  output: string
  // Your changes as last saved to that file (a signature, for "unsaved").
  savedSig: string | null
  // Rules from the active PoB build (PoB builds › Filter), and what they were
  // when last saved ('' when none were written).
  buildRules: Build2Switches
  savedBuildSig: string
  // The last no-app copy written (../noapp.ts), to know it when the game uses it.
  noApp?: { name: string, at: number, level: number }
}

export const OUTPUT2 = 'NeverSink 2 (woke).filter'

export function defaultPoe2Loot (): Poe2LootState {
  return { ns: { version: null, style: '', level: 1, latest: null, checkedAt: null }, vis: {}, moves: [], output: OUTPUT2, savedSig: null, buildRules: normalizeBuild2(null), savedBuildSig: '' }
}

// Fills in anything missing or broken (an old or hand-edited config).
export function normalizePoe2Loot (raw: unknown): Poe2LootState {
  const d = defaultPoe2Loot()
  if (!raw || typeof raw !== 'object') return d
  const r = raw as Partial<Poe2LootState>
  const ns = (r.ns && typeof r.ns === 'object' ? r.ns : {}) as Partial<NeverSink2>
  const level = Number(ns.level)
  const vis: Record<string, Vis2> = {}
  if (r.vis && typeof r.vis === 'object') {
    for (const [k, v] of Object.entries(r.vis)) if (v === 'Show' || v === 'Hide') vis[k] = v
  }
  return {
    ns: {
      version: typeof ns.version === 'string' ? ns.version : null,
      style: typeof ns.style === 'string' ? ns.style : '',
      level: Number.isInteger(level) && level >= 0 && level < LEVELS_COUNT ? level : d.ns.level,
      latest: typeof ns.latest === 'string' ? ns.latest : null,
      checkedAt: typeof ns.checkedAt === 'number' ? ns.checkedAt : null
    },
    vis,
    moves: Array.isArray(r.moves) ? r.moves.filter((m): m is Move2 => !!m && typeof m.type === 'string' && typeof m.base === 'string' && typeof m.to === 'string') : [],
    output: typeof r.output === 'string' && /\.filter$/i.test(r.output) ? r.output : OUTPUT2,
    savedSig: typeof r.savedSig === 'string' ? r.savedSig : null,
    buildRules: normalizeBuild2(r.buildRules),
    savedBuildSig: typeof r.savedBuildSig === 'string' ? r.savedBuildSig : '',
    ...(r.noApp && typeof r.noApp.name === 'string' && typeof r.noApp.at === 'number' && typeof r.noApp.level === 'number'
      ? { noApp: { name: r.noApp.name, at: r.noApp.at, level: r.noApp.level } }
      : {})
  }
}

export const editsSig = (s: Pick<Poe2LootState, 'vis' | 'moves'>) => JSON.stringify([Object.entries(s.vis).sort(), s.moves])

export const editCount = (s: Pick<Poe2LootState, 'vis' | 'moves'>) => Object.keys(s.vis).length + s.moves.length

function baseList (b: FilterBlock) {
  return b.conditions.find(c => c.key === 'BaseType' && c.op === '==')
}

// NeverSink's file with your changes on top. The source doc isn't touched.
export function applyEdits2 (source: FilterDoc, s: Pick<Poe2LootState, 'vis' | 'moves'>): FilterDoc {
  const doc = cloneDoc(source)
  for (const m of s.moves) {
    const group = doc.blocks.filter(b => b.type === m.type && b.tier != null)
    const into = group.filter(b => b.tier === m.to && !b.disabled && baseList(b))
    // A step with no live list of bases (none, or off at this strictness)
    // can't take one: the move waits, and the item stays where it was.
    if (!into.length) continue
    // The first rule that lists it wins, so it leaves every step above the
    // target. Steps below keep it (a catch-all like "Hidden" lists every
    // item of the group, and is never reached for it now).
    const first = into[0].index
    for (const b of group) {
      if (b.tier === m.to || b.index > first) continue
      const list = baseList(b)
      if (!list || !list.values.includes(m.base)) continue
      list.values = list.values.filter(v => v !== m.base)
      b.dirty = true
      // An empty list would be a broken rule: the step had only that item.
      if (!list.values.length) b.disabled = true
    }
    for (const b of into) {
      const list = baseList(b)!
      if (list.values.includes(m.base)) continue
      list.values = [...list.values, m.base].sort()
      b.dirty = true
    }
  }
  for (const b of doc.blocks) {
    if (!b.type || !b.tier) continue
    const want = s.vis[`${b.type}|${b.tier}`]
    if (!want || b.visibility === want) continue
    b.visibility = want
    b.dirty = true
  }
  return doc
}

// The file's first lines: says what wrote it, above NeverSink's own header.
export function header2 (ns: NeverSink2): string[] {
  return [
    '#===============================================================================================================',
    `# Written by woke's loot filter editor on top of NeverSink's PoE 2 filter ${ns.version ?? ''}.`.replace(/ \.$/, '.'),
    '# Change it in the editor (Alt+Shift+F): edits made here are lost on the next save.',
    '#==============================================================================================================='
  ]
}
