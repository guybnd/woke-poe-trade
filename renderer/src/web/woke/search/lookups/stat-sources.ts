// "Where do I get X" in Ctrl+Space (Guy's picks, 17 Dec): a stat people hunt
// for, typed on its own ("spirit", "crit bonus", "movement speed", "spirit
// sources"), gives the gear that rolls it (each kind's best tier and the item
// level it needs) and the bases that have it as an implicit. Only the stats below, so mod words in longer searches
// ("life boots", "cold res ring") stay with the answers that own them.
import { ModPool } from '../../craft/pool'
import type { CraftGame, CraftModFile } from '../../craft/pool'
import type { CraftBase } from '../../craft/setup'
import type { Lookup, LookupTableRow } from './types'

export interface HuntedStat {
  label: string
  words: string[]
  line: RegExp
  game?: CraftGame
}

export const HUNTED: HuntedStat[] = [
  { label: 'Spirit', words: ['spirit'], line: /\b(to|increased) Spirit$/, game: 'poe2' },
  { label: 'Critical hit chance', words: ['crit', 'crit chance', 'critical chance', 'critical hit chance', 'critical strike chance'], line: /Critical (Hit|Strike) Chance/ },
  { label: 'Critical damage bonus', words: ['crit bonus', 'crit damage', 'crit multi', 'critical damage bonus', 'critical strike multiplier'], line: /Critical (Damage Bonus|Strike Multiplier)/ },
  { label: 'Movement speed', words: ['movement speed', 'move speed', 'movespeed'], line: /increased Movement Speed$/ },
  { label: 'Skill levels', words: ['skill levels', '+skills', 'plus skills', 'gem levels', '+1 skills', 'skill level'], line: /Level of all .*(Skill|Gem)s?/ },
  { label: 'Attack speed', words: ['attack speed'], line: /increased Attack Speed$/ },
  { label: 'Cast speed', words: ['cast speed'], line: /increased Cast Speed$/ },
  { label: 'Resistances', words: ['resistances', 'all res', 'all resistances', 'res'], line: /Resistances?$/ },
  { label: 'Maximum life', words: ['life', 'maximum life', 'max life'], line: /(to|increased) maximum Life$/ }
]

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
const ASK = /^(?:where (?:to get|do i get) |how to get |sources? of )?(.+?)(?: sources?| where)?$/

/** The stat a search names, in this game, or null. */
export function huntedStat (query: string, game: CraftGame): HuntedStat | null {
  const m = ASK.exec(norm(query))
  if (!m) return null
  const word = m[1].replace(/^\+ /, '+')
  return HUNTED.find(s => (!s.game || s.game === game) && s.words.includes(word)) ?? null
}

// "Body_Armours_str_dex" -> "Body Armours".
const kindLabel = (k: string) => k.replace(/(_(str|dex|int))+$/, '').replace(/_/g, ' ')

export function statSourcesLookup (game: CraftGame, file: CraftModFile, bases: readonly CraftBase[]): Lookup {
  return (query) => {
    const stat = huntedStat(query, game)
    if (!stat) return []
    // Each kind of gear's best tier of a mod with the stat.
    const best = new Map<string, { text: string, level: number, gen: string, tiers: number }>()
    for (const kind of Object.keys(file.classes)) {
      const pool = new ModPool(game, kind, file)
      for (const m of pool.mods) {
        if (!m.text.split('\n').some(l => stat.line.test(l))) continue
        const label = kindLabel(kind)
        const key = `${label}|${m.family}`
        const had = best.get(key)
        if (!had || m.level > had.level) best.set(key, { text: m.text, level: m.level, gen: m.gen, tiers: m.tiers })
      }
    }
    const gear: LookupTableRow[] = [...best].sort((a, b) => a[0].localeCompare(b[0]))
      .map(([key, v]) => ({ cells: [key.split('|')[0], v.text.split('\n').join(' · '), v.gen === 'prefix' ? 'Prefix' : 'Suffix', String(v.level)] }))
    const implicit = bases.filter(b => b.implicits.some(l => stat.line.test(l)))
      .sort((a, b) => a.category.localeCompare(b.category) || b.level - a.level)
    if (!gear.length && !implicit.length) return []
    return [{
      id: `stat-sources:${stat.label}`,
      group: 'Answer',
      name: `Where to get ${stat.label.toLowerCase()}`,
      sub: `${new Set(gear.map(r => r.cells[0])).size} kinds of gear${implicit.length ? ` · ${implicit.length} bases` : ''}`,
      icon: 'fas fa-magnifying-glass-chart',
      sections: [
        ...gear.length ? [{ label: 'Gear mods (best tier)', table: { head: ['Gear', 'Best tier', 'Affix', 'At ilvl'], rows: gear } }] : [],
        ...implicit.length
          ? [{ label: 'Bases with it', table: { head: ['Base', 'Implicit'], rows: implicit.slice(0, 20).map(b => ({ cells: [{ text: '', items: [{ name: b.name, label: b.name }] }, b.implicits.filter(l => stat.line.test(l)).join('; ')] })) } }]
          : []
      ],
      actions: []
    }]
  }
}
