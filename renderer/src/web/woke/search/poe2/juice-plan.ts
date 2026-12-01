// Tablet and waystone juice advisor in PoE 2's Ctrl+Space: for what you want
// more of (rarity, pack size, waystones, a league mechanic), which precursor
// tablet mods give it, on which tablets, and which waystone mods add the same
// reward on top. Plain functions over the Map mods data (waystone-mods.json);
// juice.ts is the provider. Map mods' own answers (map-mods/poe2/search.ts)
// list one tablet type's mods; this one goes by the goal across them all.
import type { RewardKey, TabletMod, WaystoneData, WaystoneFamily } from '../../map-mods/poe2/waystone-rules'
import type { Lookup, LookupCard, LookupTableRow } from '../lookups/types'

export interface JuiceGoal {
  id: string
  label: string
  words: string[]
  // The waystone reward that adds the same thing.
  reward?: RewardKey
  // Tablet mod lines that give it.
  tablet?: RegExp
  // A league mechanic's own tablet.
  type?: string
}
export const JUICE_GOALS: JuiceGoal[] = [
  { id: 'rarity', label: 'Item rarity', words: ['rarity', 'iir'], reward: 'rarity', tablet: /Rarity of Items|Monster Rarity/ },
  { id: 'pack', label: 'Pack size', words: ['pack', 'pack size', 'packs', 'density'], reward: 'pack', tablet: /Pack Size|extra packs/ },
  { id: 'waystones', label: 'Waystones', words: ['waystones', 'waystone', 'sustain', 'maps'], reward: 'waystones', tablet: /Quantity of Waystones/ },
  { id: 'monsters', label: 'Magic and rare monsters', words: ['magic', 'rares', 'rare monsters', 'monsters'], reward: 'magicRare', tablet: /Magic Monsters|Rare Monsters\b/ },
  { id: 'gold', label: 'Gold', words: ['gold'], tablet: /Gold found/ },
  { id: 'xp', label: 'Experience', words: ['xp', 'exp', 'experience'], tablet: /Experience/ },
  { id: 'boss', label: 'Map bosses', words: ['boss', 'bosses'], tablet: /Map Bosses/ },
  ...['Abyss', 'Breach', 'Delirium', 'Expedition', 'Ritual', 'Temple', 'Overseer'].map(t => ({ id: t.toLowerCase(), label: t, words: [t.toLowerCase()], type: t }))
]

export function tabletModsFor (goal: JuiceGoal, mods: readonly TabletMod[]): TabletMod[] {
  return mods.filter(m => (goal.type && m.tablets?.includes(goal.type)) || (goal.tablet && m.lines.some(l => goal.tablet!.test(l))))
}
export function waystoneModsFor (goal: JuiceGoal, fams: readonly WaystoneFamily[]): WaystoneFamily[] {
  const r = goal.reward
  if (!r) return []
  return fams.filter(f => (f.rewards[r] ?? 0) > 0).sort((a, b) => (b.rewards[r] ?? 0) - (a.rewards[r] ?? 0))
}

// "Map has #% increased Magic Monsters" [30, 40] -> "Map has 30-40% increased Magic Monsters".
export function tabletLine (m: TabletMod): string {
  let i = 0
  return m.lines.join(' / ').replace(/#/g, () => { const r = m.rolls[i++]; return r ? (r[0] === r[1] ? `${r[0]}` : `${r[0]}-${r[1]}`) : '#' })
}
const tabletsText = (m: TabletMod) => m.tablets?.length ? m.tablets.join(', ') : 'Any tablet'
// The best roll's first number, to sort by.
const top = (m: TabletMod) => m.rolls[0]?.[1] ?? 0

export const JUICE_GROUP = 'Juice'

function goalCard (goal: JuiceGoal, data: WaystoneData): LookupCard {
  const tablet = tabletModsFor(goal, data.tablet).sort((a, b) => Number(!!a.tablets) - Number(!!b.tablets) || top(b) - top(a))
  const way = waystoneModsFor(goal, data.waystone)
  const rows: LookupTableRow[] = tablet.slice(0, 20).map(m => ({ cells: [{ text: m.name, sub: tabletLine(m) }, m.kind === 'P' ? 'Prefix' : 'Suffix', tabletsText(m)] }))
  const sections: LookupCard['sections'] = []
  if (rows.length) sections.push({ label: 'Tablet mods', table: { head: ['Mod', 'Kind', 'Tablet'], rows } })
  else sections.push({ text: ['No precursor tablet mod gives this.'] })
  if (way.length) {
    sections.push({
      label: 'Waystone mods that add it',
      table: { head: ['Mod', 'Adds'], rows: way.slice(0, 8).map(f => ({ cells: [f.lines.join(' / '), `${f.rewards[goal.reward!]}%`] })) }
    })
    sections.push({ text: [`${way.length} waystone mods add ${goal.label.toLowerCase()}; it stacks with the tablets. Rate them in Map mods to see them on Alt+M.`] })
  }
  sections.push({ text: ['A tablet works on the maps around its tower and is used up after a number of maps: its uses show on the tablet itself.'] })
  return {
    id: `poe2:juice:${goal.id}`,
    group: JUICE_GROUP,
    name: `Juice for ${goal.label.toLowerCase()}`,
    sub: `${tablet.length} tablet ${tablet.length === 1 ? 'mod' : 'mods'}${way.length ? ` · ${way.length} waystone mods` : ''}`,
    icon: 'fas fa-flask',
    sections,
    actions: [{ label: 'Open Map mods', tool: 'woke-map-mods' }]
  }
}

function overview (data: WaystoneData): LookupCard {
  const rows: LookupTableRow[] = JUICE_GOALS.map(g => {
    const best = tabletModsFor(g, data.tablet).sort((a, b) => top(b) - top(a))[0]
    return { cells: [g.label, best ? { text: best.name, sub: tabletLine(best) } : '—', best ? tabletsText(best) : '—'] }
  })
  return {
    id: 'poe2:juice',
    group: JUICE_GROUP,
    name: 'Juice advisor',
    sub: 'Tablet and waystone mods by what you want more of',
    icon: 'fas fa-flask',
    sections: [
      { text: ['Type juice and a goal ("juice rarity", "juice breach") for every tablet mod and waystone mod that gives it.'] },
      { table: { head: ['Goal', 'Best tablet mod', 'Tablet'], rows } }
    ],
    actions: [{ label: 'Open Map mods', tool: 'woke-map-mods' }]
  }
}

const ASK = /^(?:juice|juicing|tablets for|tablet for)$/
export function juiceLookup (data: WaystoneData | null): Lookup {
  return (query) => {
    if (!data) return []
    const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
    if (q.length < 4) return []
    if (ASK.test(q) || 'juice advisor'.startsWith(q)) return [overview(data)]
    const m = /^(?:juice|juicing|tablets? for) (.+)$/.exec(q) ?? /^(.+) juice$/.exec(q)
    if (!m) return []
    const want = m[1].trim()
    const goal = JUICE_GOALS.find(g => g.words.includes(want)) ?? JUICE_GOALS.find(g => want.length >= 3 && g.words.some(w => w.startsWith(want)))
    return goal ? [goalCard(goal, data)] : []
  }
}
