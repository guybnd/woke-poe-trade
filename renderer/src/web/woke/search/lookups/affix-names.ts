// A base with an affix by its name in Ctrl+Space (Guy's pick, 21 Dec: "Allow
// fuzzy like dictator"), PoE 1 and PoE 2: "Dictator's Siege Axe", "dictator
// longsword", "sapphire ring of tzteosh", "dictator axe", "dictator" alone.
// Enter opens a trade search for that base with at least that tier's roll.
// The words split into an item (a base, or a class) and the affix names around
// it; an apostrophe, a missing "s" or one wrong letter still finds a name.
// Plain functions over the Craft tool's mod lists, so they test without the palette.
import { ITEMS_ITERATOR, STATS_ITERATOR, STAT_BY_REF_V2, isPoe2Data } from '@/assets/data'
import type { BaseType } from '@/assets/data/interfaces'
import type { ItemCategory } from '@/parser/meta'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import type { CraftGame, CraftMod, CraftModFile } from '../../craft/pool'
import { buildAddIndex, entriesByText, idsForItem, statKey } from '../../price-insight/add-mod-search'
import type { AddEntry } from '../../price-insight/add-mod-search'
import { tierClassKey } from '../../ui/tooltip/mod-tiers'
import { foldAccents } from '../search'
import { gearData } from './gear-data'
import { kindsOf } from './gear-lists'
import { parseClass } from './unique-lists'
import { appTradeUrl, classItems, maxLevelField, takeMaxLevel, tradeQueryOf } from './trade-words'
import type { TradeItem, TradeStat } from './trade-words'
import type { Lookup, LookupCard, LookupContext } from './types'

const lettersOf = (s: string) => foldAccents(s.toLowerCase()).replace(/[^\p{L}\p{N}]+/gu, '')
// "of the Titan" and "titan" are one name.
const bareName = (s: string) => lettersOf(s.replace(/^of (?:the )?/i, ''))
const MAX_CARDS = 3

export interface AffixBase { name: string, category: string, kind: string | null }
export interface AffixSource {
  game: CraftGame
  file: CraftModFile
  bases: readonly AffixBase[]
  /** The trade ids of a mod line on an item class; none given: any version. */
  idsOf: (line: string, cls?: ItemCategory) => string[]
  /** Letters only: is it the whole name of something in the game (a base, a gem, a card)? */
  isName: (letters: string) => boolean
}

type NamedMod = Pick<CraftMod, 'name' | 'gen' | 'text'>
type Affix = NamedMod & { tiers?: string }
// A name's mod, and which tier it is ("tier 1 of 8": [1, 8]) on each list of mods that has it.
interface Named { mod: NamedMod, kinds: Map<string, readonly [tier: number, tiers: number]> }
interface Tables { names: Map<string, Named[]>, nameKeys: string[], bases: Map<string, AffixBase>, baseKeys: string[] }

const tables = new WeakMap<AffixSource, Tables>()
function tablesOf (src: AffixSource): Tables {
  let t = tables.get(src)
  if (t) return t
  const names = new Map<string, Named[]>()
  // The file's rows as they are (craft/pool.ts): a ModPool per class built
  // every mod in full, essences too, and took a tenth of a second.
  const { classes, texts, words } = src.file
  const seen = new Map<number, Named>()
  for (const kind of Object.keys(classes)) {
    for (const row of classes[kind].mods) {
      const [gen, , , text, name] = row
      if (!words[name]) continue
      const id = (text * words.length + name) * 2 + (gen === 1 ? 1 : 0)
      let had = seen.get(id)
      if (!had) {
        had = { mod: { name: words[name], gen: gen === 1 ? 'prefix' : 'suffix', text: texts[text] }, kinds: new Map() }
        seen.set(id, had)
        const key = bareName(words[name])
        const list = names.get(key)
        if (list) list.push(had)
        else names.set(key, [had])
      }
      had.kinds.set(kind, [row[6], row[7]])
    }
  }
  const bases = new Map(src.bases.map(b => [lettersOf(b.name), b]))
  t = { names, nameKeys: [...names.keys()], bases, baseKeys: [...bases.keys()] }
  tables.set(src, t)
  return t
}

// One letter off, or two swapped, in names of six letters or more.
function oneOff (a: string, b: string): boolean {
  if (Math.min(a.length, b.length) < 6 || Math.abs(a.length - b.length) > 1) return false
  let i = 0
  while (i < a.length && a[i] === b[i]) i++
  const rest = (x: string, n: number) => x.slice(i + n)
  return rest(a, 1) === rest(b, 1) || rest(a, 1) === rest(b, 0) || rest(a, 0) === rest(b, 1) ||
    (a[i] === b[i + 1] && a[i + 1] === b[i] && rest(a, 2) === rest(b, 2))
}

/** The mods a typed name means: that name, else one it starts (all but its last two letters), else one letter off. */
function modsNamed (t: Tables, typed: string, typos = true): Named[] {
  const q = bareName(typed)
  if (q.length < 4) return []
  const exact = t.names.get(q)
  if (exact) return exact
  const keys = t.nameKeys
  const start = keys.filter(k => k.startsWith(q) && k.length - q.length <= 2)
  return (start.length || !typos ? start : keys.filter(k => oneOff(k, q) || (k.endsWith('s') && oneOff(k.slice(0, -1), q)))).flatMap(k => t.names.get(k)!)
}

// The tier on the lists it's for; none when they number it differently.
function affixOf (n: Named, kinds: ReadonlySet<string> | null): Affix {
  const tiers = new Set([...n.kinds].filter(([k]) => !kinds || kinds.has(k)).map(([, [tier, of]]) => `tier ${tier} of ${of}`))
  return { name: n.mod.name, gen: n.mod.gen, text: n.mod.text, ...tiers.size === 1 ? { tiers: [...tiers][0] } : {} }
}

interface Target { items: TradeItem[], kinds: ReadonlySet<string> | null, label: string, base?: string }

function targetOf (src: AffixSource, t: Tables, text: string, fuzzy: boolean): Target | null {
  const key = lettersOf(text)
  // "ring of" light is a ring "of light", not a name to guess at.
  if (key.length < 3 || /(?:^| )(?:of|the)$/i.test(text)) return null
  // The class first, as "trade ring" reads it: both games have a base called just "Ring".
  const { cls, unique } = parseClass(text, src.game === 'poe2')
  if (cls && !unique) {
    return { items: classItems(cls).map(i => ({ ...i, nonunique: true as const })), kinds: new Set(kindsOf(src.game, cls, src.file).flatMap(g => g.kinds)), label: cls.label }
  }
  const close = fuzzy ? t.baseKeys.find(k => oneOff(k, key)) : undefined
  const base = t.bases.get(key) ?? (close ? t.bases.get(close) : undefined)
  if (base) {
    const cls = base.category.replace(/^(One|Two) Hand /, '$1-Handed ') as ItemCategory
    return { items: [{ type: base.name, nonunique: true, classes: [cls], label: base.name }], kinds: new Set(base.kind ? [base.kind] : []), label: base.name, base: base.name }
  }
  return null
}

export interface AffixHit { target: Target | null, mods: Affix[] }

/** What the words mean: an item with the affixes named around it, most of the words as the item first. */
export function readAffixNames (src: AffixSource, text: string): AffixHit[] {
  const ws = foldAccents(text.toLowerCase()).split(/\s+/).filter(Boolean)
  const whole = lettersOf(text)
  if (whole.length < 5 || ws.length > 10) return []
  const t = tablesOf(src)
  const hits = readSplit(src, t, ws)
  // "Sapphire Ring", "Heavy Bow", "Precision", "Gadiator Helmet": that thing, not an affix with its name.
  return hits.length && (src.isName(whole) || t.baseKeys.some(k => oneOff(k, whole))) ? [] : hits
}

function readSplit (src: AffixSource, t: Tables, ws: string[]): AffixHit[] {
  for (const fuzzy of [false, true]) {
    for (let n = ws.length - 1; n >= 1; n--) {
      for (let i = 0; i + n <= ws.length; i++) {
        const around = [ws.slice(0, i).join(' '), ws.slice(i + n).join(' ')].filter(Boolean)
        // The names first: they're a lookup, a misspelt base is a walk over every base.
        const named = around.map(a => modsNamed(t, a))
        if (named.some(m => !m.length)) continue
        const target = targetOf(src, t, ws.slice(i, i + n).join(' '), fuzzy)
        if (!target) continue
        const fit = named.map(list => list.filter(m => [...m.kinds.keys()].some(k => target.kinds!.has(k))).map(m => affixOf(m, target.kinds)))
        if (fit.some(m => !m.length)) continue
        if (fit.length === 1) return fit[0].map(mod => ({ target, mods: [mod] }))
        const pairs = fit[0].flatMap(a => fit[1].filter(b => b.gen !== a.gen).map(b => ({ target, mods: [a, b] })))
        if (pairs.length) return pairs
      }
    }
  }
  // A name alone: that mod on anything.
  return modsNamed(t, ws.join(' '), false).map(m => ({ target: null, mods: [affixOf(m, null)] }))
}

/** The lowest number a line's tier rolls, as the trade site counts it: "Adds # to #" by its average. */
export function lowRoll (line: string): number | null {
  if (/-\(|\(-|(?:^|\s)-\d/.test(line)) return null
  const lows = [...line.matchAll(/\((\d+(?:\.\d+)?)-\d+(?:\.\d+)?\)|\d+(?:\.\d+)?/g)].map(m => Number(m[1] ?? m[0]))
  if (!lows.length) return null
  if (lows.length > 1 && !/# to #/.test(statKey(line))) return lows[0]
  return Math.floor(lows.reduce((a, b) => a + b, 0) / lows.length * 10) / 10
}

const GEN = { prefix: 'Prefix', suffix: 'Suffix' } as const
const tierText = (m: Affix) => `${GEN[m.gen]} "${m.name}"${m.tiers ? `, ${m.tiers}` : ''}`

function cardOf (src: AffixSource, hit: AffixHit, item: TradeItem | null, query: string, maxLevel: number | null, urlOf: (q: Record<string, unknown>, ctx: LookupContext) => string | null, ctx: LookupContext): LookupCard | null {
  const lines = hit.mods.flatMap(m => m.text.split('\n'))
  const classes = item?.classes ?? []
  const stats: Array<TradeStat & { min: number }> = []
  for (const line of lines) {
    const ids = [...new Set(classes.length ? classes.flatMap(c => src.idsOf(line, c)) : src.idsOf(line))]
    const min = lowRoll(line)
    if (ids.length && min != null) stats.push({ ids, min, label: line })
  }
  if (!stats.length) return null
  const [first, second] = hit.mods
  const pre = hit.mods.filter(m => m.gen === 'prefix').map(m => m.name)
  const suf = hit.mods.filter(m => m.gen === 'suffix').map(m => m.name)
  const label = !item ? 'gear' : hit.target?.base ?? item.label.toLowerCase()
  const url = urlOf(tradeQueryOf({ item, stats, props: [], maxLevel, uses: null, unknown: [] }), ctx)
  return {
    id: `affix:${label}:${hit.mods.map(m => `${m.gen}:${m.name}:${m.text}`).join('|')}`,
    group: 'Trade',
    name: [...pre, label, ...suf].join(' '),
    sub: [...lines, ...maxLevel != null ? [`up to level ${maxLevel}`] : []].join(' · '),
    icon: 'fas fa-scale-balanced',
    ...hit.target?.base ? { tip: { name: hit.target.base } } : { notItem: 'an affix on a kind of gear, not one item' },
    sections: [
      { fields: [maxLevelField(query)] },
      ...hit.target?.base ? [{ rows: [{ label: hit.target.base, item: { name: hit.target.base } }] }] : [],
      ...[first, second].filter((m): m is Affix => !!m).map(m => ({
        label: tierText(m),
        rows: m.text.split('\n').map(line => {
          const s = stats.find(x => x.label === line)
          return { label: line, ...s ? { value: `${s.min} or more` } : { value: 'not searched', dim: true } }
        })
      })),
      ...url ? [] : [{ text: ['Pick a league in the settings first.'] }]
    ],
    actions: url ? [{ label: 'Open in trade', url }] : []
  }
}

/** `source`: made at the first search that can be a name, not with an empty box. */
export function affixNamesLookup (source: () => AffixSource, urlOf: (q: Record<string, unknown>, ctx: LookupContext) => string | null): Lookup {
  return (query, ctx) => {
    const said = query.trim().replace(/^(?:trade|wtb|buy) /i, '')
    const { rest, value } = takeMaxLevel(said)
    const out: LookupCard[] = []
    if (lettersOf(rest).length < 5) return out
    const src = source()
    for (const hit of readAffixNames(src, rest)) {
      for (const item of hit.target?.items ?? [null]) {
        const card = out.length < MAX_CARDS ? cardOf(src, hit, item, query.trim(), value, urlOf, ctx) : null
        if (card && !out.some(c => c.id === card.id)) out.push(card)
      }
    }
    return out
  }
}

// ---- the app's data ----
// The stat a mod line is, as "Add a mod"'s index of every stat has it. Only the
// stats with the line's longest run of words are read: the whole index took a
// third of a second at the first search.
const lineStats = new Map<string, AddEntry | null>()
let lineStatsFrom: unknown = null
function statOfLine (line: string): AddEntry | null {
  // A new function after a data reload.
  if (lineStatsFrom !== STATS_ITERATOR) { lineStats.clear(); lineStatsFrom = STATS_ITERATOR }
  const key = statKey(line)
  let entry = lineStats.get(key)
  if (entry === undefined) {
    const words = line.split(/[^\p{L} ',%]+/u).reduce((a, b) => b.length > a.length ? b : a, '').trim()
    entry = words ? entriesByText(buildAddIndex(STATS_ITERATOR(words))).get(key) ?? null : null
    lineStats.set(key, entry)
  }
  return entry
}

/** A mod line's explicit trade ids on an item class, as "Add a mod" picks them. */
export function lineTradeIds (line: string, cls?: ItemCategory): string[] {
  const entry = statOfLine(line)
  if (!entry) return []
  const group = STAT_BY_REF_V2(entry.ref)
  if (cls) return idsForItem(entry, 'explicit', group, cls)
  const all = !group ? [] : 'stats' in group ? group.stats : [group]
  return [...new Set([...entry.ids.explicit!, ...all.filter(s => s.ref === entry.ref).flatMap(s => s.trade.ids.explicit ?? [])])]
}

/** Every base that can be magic or rare, with its list of mods. */
export function affixBases (file: CraftModFile, items: Iterable<BaseType>, kindOf: (b: BaseType) => string | null): AffixBase[] {
  const out = new Map<string, AffixBase>()
  for (const b of items) {
    const category = b.craftable?.category
    if (b.namespace !== 'ITEM' || !category || b.craftable?.uniqueOnly || out.has(b.refName)) continue
    const kind = kindOf(b)
    if (kind && Object.hasOwn(file.classes, kind)) out.set(b.refName, { name: b.refName, category, kind })
  }
  return [...out.values()]
}

const poe1Kind = (b: BaseType) => tierClassKey(b.craftable!.category, b.armour ? { ar: b.armour.ar, ev: b.armour.ev, es: b.armour.es, wd: b.armour.ward } as never : undefined, b.refName)

/** Whether letters are an item's whole name: reads the items that start with the
 *  first of them, once per letter, not every item in the game. */
export function nameTest (): (letters: string) => boolean {
  const starting = new Map<string, Set<string>>()
  return (letters) => {
    const first = letters.charAt(0)
    let names = starting.get(first)
    if (!names) {
      names = new Set()
      for (const key of ['name', 'refName'] as const) {
        for (const i of ITEMS_ITERATOR(`"${key}":"${first.toUpperCase()}`)) names.add(lettersOf(i[key]))
      }
      starting.set(first, names)
    }
    return names.has(letters)
  }
}

let made: { file: CraftModFile, src: AffixSource } | null = null
/** The source for the game's data, made once per data. */
export function affixSource (game: CraftGame, file: CraftModFile, kinds: () => (b: BaseType) => string | null, idsOf: AffixSource['idsOf'] = lineTradeIds): AffixSource {
  if (made?.file !== file) made = { file, src: { game, file, bases: affixBases(file, ITEMS_ITERATOR('"namespace":"ITEM"', ['"craftable"']), kinds()), idsOf, isName: nameTest() } }
  return made.src
}

export function poe1AffixNames (): Lookup {
  const gear = gearData()
  if (!gear || gear.game !== 'poe1' || isPoe2Data()) return () => []
  return affixNamesLookup(() => affixSource('poe1', gear.mods, () => poe1Kind), appTradeUrl(getTradeEndpoint()))
}
