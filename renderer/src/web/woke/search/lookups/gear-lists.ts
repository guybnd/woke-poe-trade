// Gear lists in Ctrl+Space, PoE 1 and PoE 2 alike (Guy's picks, 17 Dec):
//
//   "crossbow bases", "bases for boots": every base of that class, highest
//     level first, with its damage or defences, implicits and uniques on it.
//   "ring mods", "boots essence mods", "body armour desecrated mods": every
//     mod the slot can get, one chip per way it gets there (rolls, essence,
//     PoE 2's alloys, desecrated, runes; PoE 2's Vaal enchantments are their
//     own search).
//
// From the Craft tool's data (gear-data.ts). Plain functions, so they test
// without the palette.
import { ModPool, sidesOf, template } from '../../craft/pool'
import type { CraftGame, CraftMod, CraftModFile, Gen } from '../../craft/pool'
import { craftBases, itemClassOf } from '../../craft/setup'
import type { CraftBase, StatsOf } from '../../craft/setup'
import type { BaseType } from '@/assets/data/interfaces'
import { CLASS_WORDS, parseClass } from './unique-lists'
import type { UniqueEntry } from './unique-lists'
import type { Lookup, LookupCard, LookupSection, LookupTableRow } from './types'

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
// PoE 2's data names "One Hand Axe" what PoE 1's names "One-Handed Axe".
const sameCategory = (c: string) => c.replace(/^(One|Two) Hand /, '$1-Handed ')
const poe2Category = (c: string) => c.replace(/^(One|Two)-Handed /, '$1 Hand ')

type ClassWord = typeof CLASS_WORDS[number]

/** A class word's item classes ("One Hand Maces", "Two Hand Maces") and the
 *  Craft file's kinds of each ("Rings"; "Boots_str", "Boots_dex"...). */
export function kindsOf (game: CraftGame, cls: ClassWord, file: CraftModFile): Array<{ name: string, kinds: string[] }> {
  const keys = Object.keys(file.classes)
  return cls.classes.map(c => {
    const name = itemClassOf(game, game === 'poe2' ? poe2Category(c) : c)
    const k = name.replace(/ /g, '_')
    // PoE 2's jewels are named after their base ("Ruby", "Time-Lost_Ruby").
    const jewel = game === 'poe2' && c === 'Jewel'
    return { name, kinds: keys.filter(key => jewel ? file.classes[key].cls === 'Jewel' : key === k || key.startsWith(`${k}_`)) }
  }).filter(g => g.kinds.length)
}

// ---- bases ----
const BASES = /^(?:(.+?) bases?|bases? (?:for |of )?(.+))$/
export const BASE_LIMIT = 40

function baseLine (b: CraftBase): string {
  if (b.weapon) {
    const ele = b.weapon.edps ? ` + ${b.weapon.edps} ele` : ''
    return `${b.weapon.dps} dps${ele} · ${b.weapon.aps.toFixed(2)} aps · ${b.weapon.crit.toFixed(2)}% crit`
  }
  return b.stats
}

export function baseListLookup (bases: readonly CraftBase[], uniques: readonly UniqueEntry[]): Lookup {
  return (query) => {
    const q = norm(query)
    const m = BASES.exec(q)
    if (!m) return []
    const { cls } = parseClass(m[1] ?? m[2])
    if (!cls) return []
    const mine = bases.filter(b => cls.classes.includes(sameCategory(b.category)))
      .sort((a, b) => b.level - a.level || b.rank - a.rank || a.name.localeCompare(b.name))
    if (!mine.length) return []
    const on = new Map<string, string[]>()
    for (const u of uniques) on.set(u.base, [...on.get(u.base) ?? [], u.name])
    const shown = mine.slice(0, BASE_LIMIT)
    const head = shown.some(b => b.weapon) ? ['Base', 'Level', 'Damage', 'Implicit', 'Uniques'] : ['Base', 'Level', 'Defences', 'Implicit', 'Uniques']
    const rows: LookupTableRow[] = shown.map(b => ({
      cells: [
        { text: '', items: [{ name: b.name, label: b.name }] },
        b.level ? String(b.level) : '',
        baseLine(b),
        b.implicits.join('; '),
        { text: '', items: (on.get(b.name) ?? []).map(n => ({ name: n, label: n })) }
      ]
    }))
    return [{
      id: `bases:${cls.label}`,
      group: 'Bases',
      name: `Bases: ${cls.label.toLowerCase()}`,
      sub: `${mine.length} · highest level first`,
      icon: shown.find(b => b.icon && /^https?:/.test(b.icon))?.icon ?? 'fas fa-shield-halved',
      sections: [
        { table: { head, rows } },
        ...mine.length > BASE_LIMIT ? [{ text: [`And ${mine.length - BASE_LIMIT} more.`] }] : [],
        { text: [`Every mod they roll: "${cls.words[0]} mods".`] }
      ],
      actions: []
    }]
  }
}

// ---- slot mods ----
type Source = 'rolls' | 'essence' | 'alloys' | 'desecrated' | 'runes' | 'genesis'
const SOURCE_WORDS: Array<[Source, RegExp]> = [['essence', /^essences?$/], ['alloys', /^alloys?$/], ['desecrated', /^(desecrated|desecration|abyss(al)?)$/], ['runes', /^(runes?|rune pools?|unlocked)$/], ['genesis', /^(genesis|birthed|wombgifts?)$/]]
const MODS = /^(?:(.+?) (?:mods?|modifiers?|affix(?:es)?|mod pool)|(?:mods?|modifiers?|affix(?:es)?) (?:for |on |of )?(.+))$/
const SOURCE_LABEL: Record<Source, string> = { rolls: 'Rolls', essence: 'Essence', alloys: 'Alloys', desecrated: 'Desecrated', runes: 'Runes', genesis: 'Genesis Tree' }

interface Family { key: string, gen: Gen, text: string, tiers: number, level: number, weight: number, label: string }

/** A pool's mods, one row per mod (its best tier), most common first. */
function families (mods: readonly CraftMod[]): Family[] {
  const by = new Map<string, Family>()
  for (const m of mods) {
    const key = `${m.gen}|${m.family}|${template(m.text)}`
    const f = by.get(key)
    if (!f) by.set(key, { key, gen: m.gen, text: m.text, tiers: 1, level: m.level, weight: m.weight, label: m.name })
    else {
      f.tiers++
      f.weight += m.weight
      // The best tier is the highest level one.
      if (m.level > f.level) { f.level = m.level; f.text = m.text; f.label = m.name }
    }
  }
  return [...by.values()]
}

interface ClassFamily extends Family { on: string }

/** Each item class's mods, a row once where the classes agree on it, else a
 *  row each (`on`: whose it is; '' when every class has it). */
function classFamilies (classes: ReadonlyArray<{ name: string, mods: readonly CraftMod[] }>): ClassFamily[] {
  const rows = new Map<string, Family & { names: string[] }>()
  for (const c of classes) {
    for (const f of families(c.mods)) {
      const same = [f.key, f.text, f.tiers, f.level, f.weight].join('|')
      const had = rows.get(same)
      if (had) had.names.push(c.name)
      else rows.set(same, { ...f, names: [c.name] })
    }
  }
  return [...rows.values()]
    .map(({ names, ...f }) => ({ ...f, on: names.length === classes.length ? '' : names.length > 4 ? `${names.slice(0, 3).join(', ')} and ${names.length - 3} more` : names.join(', ') }))
    .sort((a, b) => b.weight - a.weight || b.level - a.level || a.text.localeCompare(b.text) || a.on.localeCompare(b.on))
}
const modCount = (fams: readonly Family[]) => new Set(fams.map(f => f.key)).size

const GEN_LABEL: Record<Gen, string> = { prefix: 'Prefixes', suffix: 'Suffixes' }
const line = (text: string) => text.split('\n').join(' · ')

function familySections (fams: ClassFamily[], weighted: boolean): LookupSection[] {
  const apart = fams.some(f => f.on)
  return (['prefix', 'suffix'] as Gen[]).map(gen => {
    const mine = fams.filter(f => f.gen === gen)
    const head = ['Best tier', 'Tiers', 'At ilvl', ...weighted ? ['Weight'] : [], ...apart ? ['On'] : []]
    return {
      label: `${GEN_LABEL[gen]} · ${modCount(mine)}`,
      table: {
        head,
        rows: mine.map(f => ({ cells: [line(f.text), String(f.tiers), String(f.level), ...weighted ? [f.weight ? String(f.weight) : '?'] : [], ...apart ? [f.on] : []] }))
      }
    }
  }).filter(s => s.table.rows.length)
}

export function slotModsLookup (game: CraftGame, file: CraftModFile): Lookup {
  return (query) => {
    const q = norm(query)
    const m = MODS.exec(q)
    if (!m) return []
    // "genesis tree" is one source word.
    let words = (m[1] ?? m[2]).replace(/\bgenesis tree\b/, 'genesis').split(' ')
    let source: Source = 'rolls'
    const named = words.findIndex(w => SOURCE_WORDS.some(([, re]) => re.test(w)))
    if (named >= 0) {
      source = SOURCE_WORDS.find(([, re]) => re.test(words[named]))![0]
      words = words.filter((_, i) => i !== named)
    }
    const { cls } = parseClass(words.join(' '), game === 'poe2')
    // Map and waystone mods are Map mods' own answers.
    if (!cls) return []
    const groups = kindsOf(game, cls, file).map(g => ({ name: g.name, pools: g.kinds.map(k => new ModPool(game, k, file)) }))
    if (!groups.length) return []
    const pools = groups.flatMap(g => g.pools)
    const uniq = <T>(list: T[], key: (t: T) => string) => [...new Map(list.map(x => [key(x), x])).values()]
    // A list's mods per item class: one- and two-hand maces have their own tiers.
    const perClass = (pick: (p: ModPool) => readonly CraftMod[]) => classFamilies(groups.map(g => ({
      name: g.name,
      mods: uniq(g.pools.flatMap(pick), x => `${x.name}|${x.tier}|${x.text}|${x.pool ?? ''}`)
    })))
    const rolls = uniq(pools.flatMap(p => p.mods), x => `${x.name}|${x.tier}|${x.text}`)
    const essenceOrAlloy = uniq(pools.flatMap(p => p.essences), x => `${x.essence}|${x.text}`)
    const essence = essenceOrAlloy.filter(e => !e.alloy)
    const alloys = essenceOrAlloy.filter(e => e.alloy)
    const desecrated = uniq(pools.flatMap(p => p.desecrated), x => `${x.name}|${x.tier}|${x.text}`)
    const unlocked = uniq(pools.flatMap(p => p.unlocked), x => `${x.name}|${x.tier}|${x.text}|${x.pool}`)
    // The Genesis Tree's pools ride with the rune pools in the data; their own chip here.
    const runes = unlocked.filter(m => !/^Genesis /.test(m.pool ?? ''))
    const genesis = unlocked.filter(m => /^Genesis /.test(m.pool ?? ''))
    const has: Record<Source, number> = { rolls: rolls.length, essence: essence.length, alloys: alloys.length, desecrated: desecrated.length, runes: runes.length, genesis: genesis.length }
    if (!has[source]) return []
    const word = cls.words[0]
    const chips = (Object.keys(has) as Source[]).filter(s => has[s]).map(s => ({
      label: SOURCE_LABEL[s],
      search: s === 'rolls' ? `${word} mods` : `${word} ${s} mods`,
      active: s === source
    }))
    // PoE 2's Vaal Orb enchantments answer "vaal <slot>" (poe2/corruption.ts).
    if (game === 'poe2') chips.push({ label: 'Vaal', search: `vaal ${word}`, active: false })
    let sections: LookupSection[]
    if (source === 'rolls') sections = familySections(perClass(p => p.mods), rolls.some(r => r.weight > 0))
    else if (source === 'desecrated') sections = familySections(perClass(p => p.desecrated), false)
    else if (source === 'runes' || source === 'genesis') {
      const list = source === 'runes' ? runes : genesis
      const fams = perClass(p => p.unlocked.filter(m => /^Genesis /.test(m.pool ?? '') === (source === 'genesis')))
      const apart = fams.some(f => f.on)
      sections = [{ table: { head: [source === 'runes' ? 'Rune pool' : 'Genesis pool', 'Mod', 'At ilvl', ...apart ? ['On'] : []], rows: fams.map(f => ({ cells: [(list.find(r => r.text === f.text)?.pool ?? '').replace(/^Genesis /, ''), line(f.text), String(f.level), ...apart ? [f.on] : []] })) } }]
    } else {
      const list = source === 'alloys' ? alloys : essence
      const byGen = (gen: Gen) => list.filter(e => sidesOf(e).includes(gen)).sort((a, b) => a.essence.localeCompare(b.essence))
      sections = (['prefix', 'suffix'] as Gen[]).map(gen => ({
        label: GEN_LABEL[gen],
        table: { head: [source === 'alloys' ? 'Alloy' : 'Essence', 'Mod'], rows: byGen(gen).map(e => ({ cells: [{ text: '', items: [{ name: e.essence, label: e.essence }] }, line(e.text)] })) }
      })).filter(s => s.table.rows.length)
    }
    if (sections.length) sections[0] = { ...sections[0], sort: { options: chips } }
    const total = source === 'essence' ? essence.length : source === 'alloys' ? alloys.length : families({ rolls, desecrated, genesis, runes }[source]).length
    const card: LookupCard = {
      id: `slot-mods:${cls.label}:${source}`,
      group: 'Mods',
      name: source === 'rolls' ? `Mods: ${cls.label.toLowerCase()}` : `${SOURCE_LABEL[source]} mods: ${cls.label.toLowerCase()}`,
      sub: `${total} · prefixes and suffixes`,
      icon: 'fas fa-list-ul',
      sections,
      actions: []
    }
    return [card]
  }
}

// The Craft tool's base list for a game, worked out once per data.
let cached: { file: CraftModFile, list: CraftBase[] } | null = null
export function basesOf (game: CraftGame, file: CraftModFile, stats: StatsOf, items: () => Iterable<BaseType>): CraftBase[] {
  if (cached?.file === file) return cached.list
  const list = craftBases(game, items(), file, stats)
  cached = { file, list }
  return list
}
