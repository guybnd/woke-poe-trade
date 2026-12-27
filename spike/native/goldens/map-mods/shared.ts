import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { AppConfig } from '@/web/Config'
import { normalizeMapModsWidget } from '@/web/woke/map-mods/widget'
import { poe2State } from '@/web/woke/map-mods/poe2/state'

export const json = (file: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../../renderer/public/data', file), 'utf-8'))
export function save (game: string, lines: unknown[]) {
  fs.writeFileSync(path.join(__dirname, `map-mods-${game}.ndjson.gz`), gzipSync(lines.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${lines.length} lines`)
}
// The same picks each time it runs.
export function picks (seed: number) {
  let s = seed
  const next = () => { s = (s * 1103515245 + 12345) % 2147483648; return s / 2147483648 }
  return {
    next,
    some: <T>(all: T[], n: number): T[] => { const left = [...all]; const out: T[] = []; while (out.length < n && left.length) out.push(left.splice(Math.floor(next() * left.length), 1)[0]); return out }
  }
}
export const rated = <T extends string>(mods: string[], next: () => number, words: T[]) => Object.fromEntries(mods.map(m => [m, words[Math.floor(next() * words.length)]])) as Record<string, T>

const OLD = 'Monsters reflect #% of Physical Damage'
const ENTRIES: any[] = [
  {},
  { profiles: [], activeProfile: 4, weights: null },
  { profiles: [{ id: 2, name: 'Mine', ratings: { [OLD]: 'deadly', 'Rare Monsters have Physical Thorns reflecting # Physical Damage': 'good' }, highlight: 'odd', mins: null, valdoSkip: 'x', valdoKeep: ['a'] }], activeProfile: 1, weights: { quantity: 3, other: 2 }, regexText: 5, valdoSeen: {}, farmTemplates: [{ id: 'a', name: 'A', on: [] }, { id: 1 }, null] },
  { profiles: [{ id: 1, name: 'Default', ratings: {}, highlight: 'bad', mins: { quantity: 80 }, heistRatings: { 'Guards deal #% increased Damage': 'good' } }], activeProfile: 1, aptImported: true, hotkey: 'Alt + M', regexHotkey: 'F6', regexText: 'same', stripOnPriceCheck: false, farmTemplates: 'x', poe2: { regexText: { waystone: 'same', tablet: '' }, tab: 'tablet' } },
  { profiles: [{ id: 1, name: 'Default', ratings: { [OLD]: 'warn' }, highlight: 'good', mins: {} }], activeProfile: 1, aptImported: true, aptImportedFinal: true, regexText: 'keep', poe2: { waystone: { ratings: { 'Rare Monsters have # additional Modifiers': 'deadly' }, highlight: 'bad', autoTrim: false }, tablet: { ratings: { 'Map contains # additional Shrines': 'good', 'Map contains # additional Abysses': 'warn', 'Map contains an additional Abyss': 'good' }, type: 'Breach' }, expedition: { ratings: { 'Runic Monsters apply 1 random Curse on Hit': 'deadly' } }, trials: { ratings: null }, juice: {}, tab: 'gone', planner: { goal: 'pack' } } },
  { profiles: [{ id: 1, name: 'Default', ratings: { A: 'good' }, highlight: 'good', mins: {} }], activeProfile: 1, aptImportedFinal: true, poe2: { waystone: { ratings: { 'Rare Monsters have # additional Modifiers': 'deadly' }, mins: { rarity: 40 } }, renamedV: 1, tab: 'juice', kind: 'tablet', regexText: null } }
]
/** What an older entry becomes: the page's own fill-in, then PoE 2's. */
export function entries (heist: string[]) {
  const check = {
    wmId: 1,
    wmType: 'item-check',
    maps: { profile: 1, showNewStats: false, selectedStats: [
      { matcher: OLD, decision: 'd--' }, { matcher: 'Players are Cursed with Enfeeble', decision: 'wg-' }, { matcher: heist[0] ?? 'H', decision: 'gd-' }, { matcher: heist[1] ?? 'H2', decision: '--w' }, { matcher: '', decision: 'd' }
    ] }
  }
  const out: unknown[] = []
  for (const own of ENTRIES) {
    for (const had of [null, check]) {
      const w: any = JSON.parse(JSON.stringify({ wmId: 2, wmType: 'woke-map-mods', ...own }))
      if (heist[2] && w.profiles?.[0]) w.profiles[0].ratings[heist[2]] = 'warn'
      const was = JSON.parse(JSON.stringify(w))
      ;(AppConfig() as any).widgets = had ? [had] : []
      // Twice, as its page does: the first brings profiles over that lack a list.
      normalizeMapModsWidget(w)
      normalizeMapModsWidget(w)
      const now = JSON.parse(JSON.stringify(w))
      poe2State(w)
      out.push({ entry: was, check: had, now, poe2: JSON.parse(JSON.stringify(w)).poe2 })
    }
  }
  return out
}
