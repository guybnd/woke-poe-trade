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
  { id: 'rarity', label: 'Item rarity', words: ['rarity', 'item rarity', 'iir'], reward: 'rarity', tablet: /Rarity of Items/ },
  { id: 'pack', label: 'Pack size', words: ['pack', 'pack size', 'packs', 'density'], reward: 'pack', tablet: /Pack Size|extra packs/i },
  { id: 'waystones', label: 'Waystones', words: ['waystones', 'waystone', 'sustain', 'maps', 'quantity', 'quant'], reward: 'waystones', tablet: /Quantity of Waystones/ },
  // "Monster Rarity" is more magic and rare monsters, not item rarity.
  { id: 'monsters', label: 'Magic and rare monsters', words: ['magic', 'rares', 'rare monsters', 'monsters', 'monster rarity'], reward: 'magicRare', tablet: /increased (?:number of )?(?:Magic|Rare) Monsters|Monster Rarity|additional Rare Monsters/ },
  { id: 'encounters', label: 'Encounters', words: ['encounters', 'shrines', 'strongboxes', 'essences', 'exiles', 'chests', 'spirits'], tablet: /Shrines|Strongboxes|Essences|Rogue Exiles|Rare Chests|Azmeri Spirits|Summoning Circle/ },
  { id: 'gold', label: 'Gold', words: ['gold'], tablet: /Gold found/ },
  { id: 'xp', label: 'Experience', words: ['xp', 'exp', 'experience'], tablet: /Experience/ },
  ...['Abyss', 'Breach', 'Delirium', 'Expedition', 'Ritual', 'Temple'].map(t => ({ id: t.toLowerCase(), label: t, words: [t.toLowerCase()], type: t })),
  { id: 'overseer', label: 'Map bosses', words: ['boss', 'bosses', 'overseer'], type: 'Overseer' }
]

export function tabletModsFor (goal: JuiceGoal, mods: readonly TabletMod[]): TabletMod[] {
  return mods.filter(m => (goal.type && m.tablets?.includes(goal.type)) || (goal.tablet && m.lines.some(l => goal.tablet!.test(l))))
}
export function waystoneModsFor (goal: JuiceGoal, fams: readonly WaystoneFamily[]): WaystoneFamily[] {
  const r = goal.reward
  if (!r) return []
  return fams.filter(f => (f.rewards[r] ?? 0) > 0).sort((a, b) => (b.rewards[r] ?? 0) - (a.rewards[r] ?? 0))
}

// The Temple tablet's mods have no name in the data (only ids, blanked).
export const modName = (m: TabletMod) => (!m.name || /^TowerIncursion/.test(m.name)) ? `${m.tablets?.[0] ?? 'Tablet'} mod` : m.name
// Any tablet's mods first, then the bigger roll.
const byUse = (a: TabletMod, b: TabletMod) => Number(!!a.tablets) - Number(!!b.tablets) || top(b) - top(a)
// "Map has #% increased Magic Monsters" [30, 40] -> "Map has 30-40% increased Magic Monsters".
export function tabletLine (m: TabletMod): string {
  let i = 0
  return m.lines.join(' / ').replace(/#/g, () => { const r = m.rolls[i++]; return r ? (r[0] === r[1] ? `${r[0]}` : `${r[0]}-${r[1]}`) : '#' })
}
// A waystone mod with its best tier's rolls: "Players have 40-50% less Recovery".
export function waystoneLine (f: WaystoneFamily): string {
  const best = f.tiers?.[f.tiers.length - 1] ?? []
  let i = 0
  return f.lines.join(' / ').replace(/#/g, () => { const r = best[i++]; return r ? (r[0] === r[1] ? `${r[0]}` : `${r[0]}-${r[1]}`) : '#' })
}
const tabletsText = (m: TabletMod) => m.tablets?.length ? m.tablets.join(', ') : 'Any tablet'
// The best roll's first number, to sort by.
const top = (m: TabletMod) => m.rolls[0]?.[1] ?? 0

// A goal by its id; an unknown one (an old or hand-edited config) is rarity.
export const juiceGoal = (id: string | null | undefined): JuiceGoal => JUICE_GOALS.find(g => g.id === id) ?? JUICE_GOALS[0]

// A goal's tablet mods, any tablet's first, then by roll, and the waystone
// mods that add its reward, biggest first.
export function juiceMods (goal: JuiceGoal, data: WaystoneData): { tablet: TabletMod[], waystone: WaystoneFamily[] } {
  return { tablet: tabletModsFor(goal, data.tablet).sort(byUse), waystone: waystoneModsFor(goal, data.waystone) }
}

export const JUICE_GROUP = 'Juice'

function goalCard (goal: JuiceGoal, data: WaystoneData, mapMods: boolean): LookupCard {
  const { tablet, waystone: way } = juiceMods(goal, data)
  const rows: LookupTableRow[] = tablet.slice(0, 20).map(m => ({ cells: [{ text: modName(m), sub: tabletLine(m) }, m.kind === 'P' ? 'Prefix' : 'Suffix', tabletsText(m)] }))
  const sections: LookupCard['sections'] = []
  if (rows.length) sections.push({ label: 'Tablet mods', table: { head: ['Mod', 'Kind', 'Tablet'], rows } })
  else sections.push({ text: ['No precursor tablet mod gives this.'] })
  if (way.length) {
    sections.push({
      label: 'Waystone mods that add it',
      table: { head: ['Mod', 'Adds'], rows: way.slice(0, 8).map(f => ({ cells: [waystoneLine(f), `${f.rewards[goal.reward!]}%`] })) }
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
    actions: mapMods ? [{ label: 'Open Map mods', tool: 'woke-map-mods' }] : []
  }
}

function overview (data: WaystoneData, mapMods: boolean): LookupCard {
  const rows: LookupTableRow[] = JUICE_GOALS.map(g => {
    const best = tabletModsFor(g, data.tablet).sort(byUse)[0]
    return { cells: [g.label, best ? { text: modName(best), sub: tabletLine(best) } : '—', best ? tabletsText(best) : '—'] }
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
    actions: mapMods ? [{ label: 'Open Map mods', tool: 'woke-map-mods' }] : []
  }
}

const ASK = /^(?:juice|juicing|tablets for|tablet for)$/
export function juiceLookup (data: WaystoneData | null): Lookup {
  return (query, ctx) => {
    if (!data) return []
    const mapMods = ctx.tools.has('woke-map-mods')
    const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
    if (q.length < 4) return []
    if (ASK.test(q) || 'juice advisor'.startsWith(q)) return [overview(data, mapMods)]
    const m = /^(?:juice|juicing|tablets?)(?: for)? (.+)$/.exec(q) ?? /^(.+) juice$/.exec(q)
    if (!m) return []
    const want = m[1].trim().replace(/ tablets?$/, '')
    const goal = JUICE_GOALS.find(g => g.words.includes(want)) ?? JUICE_GOALS.find(g => want.length >= 3 && g.words.some(w => w.startsWith(want)))
    return goal ? [goalCard(goal, data, mapMods)] : []
  }
}
