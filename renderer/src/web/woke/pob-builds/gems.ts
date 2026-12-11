// Gem shopping list for a build while levelling: when each gem can be used
// and where to get it in the campaign, for the character's class.
// Data: gem-sources.json, generated from exile-leveling (MIT, see
// LICENSE-exile-leveling.txt): { name: { l: required level, a: colour,
// s: sources } }, colour = r/g/b/w (primary attribute), source = [act, quest,
// npc, 'q' (quest reward) | 'v' (vendor), class mask].
import { shallowRef } from 'vue'
import type { InjectionKey, Ref } from 'vue'
import type { PobDetails } from './widget'
import { activeGame } from '../game'

export type GemSource = [number, string, string, string, string]
type Source = GemSource
export type GemColour = 'r' | 'g' | 'b' | 'w'
type GemTable = Record<string, { l: number, a: GemColour, s: Source[] }>

// The table (~105 KB) is its own chunk, not part of the startup bundle. It
// starts loading as soon as this module runs, and everything reading it (all
// in computeds) updates when it lands, a moment after startup.
const table = shallowRef<GemTable>({})
// True once the load settled (even if it failed): code that saves what it
// derives from gems, like the loot filter's build rules, waits for it.
export const gemsLoaded = shallowRef(false)
export const gemsReady: Promise<void> = import('./gem-sources.json').then(m => {
  table.value = m.default as unknown as GemTable
}).catch(e => {
  console.warn('[gems] campaign gem table failed to load', e)
}).finally(() => {
  gemsLoaded.value = true
})

// PoE 2's gems by name, once loaded (poe2/gems.ts): colour from PoE 2's own
// data, never PoE 1's table (many names are in both, some with other colours).
export interface Poe2GemInfo { colour: GemColour, support: boolean, text?: string, uncut?: Poe2Uncut }

// PoE 2 has no gem vendors: gems are cut from Uncut Skill, Spirit and Support
// Gems, and an uncut gem of level N cuts any gem of tier N or lower. Lineage
// supports drop from bosses; skills with no tier come from an item, an
// ascendancy or a passive.
export type Poe2UncutKind = 'skill' | 'spirit' | 'support'
export type Poe2Uncut = { kind: Poe2UncutKind, level: number } | { kind: 'lineage' } | { kind: 'granted' }

export const UNCUT_NAME: Record<Poe2UncutKind, string> = { skill: 'Uncut Skill Gem', spirit: 'Uncut Spirit Gem', support: 'Uncut Support Gem' }

// One line for a gem's tooltip.
export function uncutLine (u: Poe2Uncut | undefined): string | undefined {
  if (!u) return undefined
  if (u.kind === 'lineage') return 'Lineage support: no uncut gem makes it. It drops from bosses, or trade for it'
  if (u.kind === 'granted') return 'No uncut gem makes it in 1.0: an item, your ascendancy or a passive grants it, or it left the gem list'
  return `Cut from an ${UNCUT_NAME[u.kind]} of level ${u.level} or higher`
}

export interface UncutGroup {
  key: Poe2UncutKind | 'none'
  title: string
  // level: the lowest uncut level that cuts it; null under 'none'.
  rows: Array<{ name: string, level: number | null, note?: string }>
}

// A PoE 2 build's gems by the uncut gem that makes each (Skill, Spirit,
// Support, lowest level first), then those no uncut gem makes. Gems the data
// doesn't know are left out.
export function uncutGroups (names: string[], info: ReadonlyMap<string, Poe2GemInfo>): UncutGroup[] {
  const groups: UncutGroup[] = [
    { key: 'skill', title: UNCUT_NAME.skill, rows: [] },
    { key: 'spirit', title: UNCUT_NAME.spirit, rows: [] },
    { key: 'support', title: UNCUT_NAME.support, rows: [] },
    { key: 'none', title: 'No uncut gem makes these', rows: [] }
  ]
  const byKey = new Map(groups.map(g => [g.key, g]))
  for (const name of new Set(names)) {
    const u = info.get(name)?.uncut
    if (!u) continue
    if (u.kind === 'lineage' || u.kind === 'granted') byKey.get('none')!.rows.push({ name, level: null, note: u.kind === 'lineage' ? 'Lineage: bosses, trade' : 'Not on the uncut gem list' })
    else byKey.get(u.kind)!.rows.push({ name, level: u.level })
  }
  for (const g of groups) g.rows.sort((a, b) => (a.level ?? 0) - (b.level ?? 0) || a.name.localeCompare(b.name))
  return groups.filter(g => g.rows.length)
}

// A PoE 2 gem's uncut gem, once PoE 2's gem data has loaded.
export function poe2Uncut (name: string): Poe2Uncut | undefined {
  usePoe2Gems()
  return poe2Gems.value?.get(name)?.uncut
}
export const poe2Gems = shallowRef<ReadonlyMap<string, Poe2GemInfo> | null>(null)
let poe2Asked = false
export function usePoe2Gems () {
  if (poe2Asked) return
  poe2Asked = true
  import('./poe2/gems').then(m => m.load()).catch(e => {
    poe2Asked = false
    console.warn('[gems] PoE 2 gem data failed to load', e)
  })
}

// A gem's colour in this game's data ('w': not known).
export function gemColour (name: string): GemColour {
  if (activeGame.value !== 'poe2') return gemData(name)?.colour ?? 'w'
  usePoe2Gems()
  return poe2Gems.value?.get(name)?.colour ?? 'w'
}

export interface GemData {
  // The item name, as loot filters and the trade site spell it
  // ("Combustion Support" where PoB says "Combustion").
  name: string
  requiredLevel: number
  colour: GemColour
  sources: GemSource[]
}

export function gemData (name: string): GemData | null {
  const key = table.value[name] ? name : table.value[`${name} Support`] ? `${name} Support` : null
  if (key) {
    const d = table.value[key]
    return { name: key, requiredLevel: d.l, colour: d.a ?? 'w', sources: d.s }
  }
  // Transfigured gems ("Kinetic Blast of Clustering") aren't in the campaign
  // data: they share their base gem's colour and level, and no quest or
  // vendor hands them out.
  const i = name.lastIndexOf(' of ')
  const base = i > 0 ? table.value[name.slice(0, i)] : undefined
  return base ? { name, requiredLevel: base.l, colour: base.a ?? 'w', sources: [] } : null
}

export const CLASS_NAMES = ['Duelist', 'Marauder', 'Ranger', 'Scion', 'Shadow', 'Templar', 'Witch']
const CLASSES = CLASS_NAMES

// Ascendancies map to their base class.
const ASCENDANCY_CLASS: Record<string, string> = {
  Slayer: 'Duelist',
  Gladiator: 'Duelist',
  Champion: 'Duelist',
  Juggernaut: 'Marauder',
  Berserker: 'Marauder',
  Chieftain: 'Marauder',
  Deadeye: 'Ranger',
  Raider: 'Ranger',
  Pathfinder: 'Ranger',
  Warden: 'Ranger',
  Ascendant: 'Scion',
  Reliquarian: 'Scion',
  Assassin: 'Shadow',
  Saboteur: 'Shadow',
  Trickster: 'Shadow',
  Inquisitor: 'Templar',
  Hierophant: 'Templar',
  Guardian: 'Templar',
  Necromancer: 'Witch',
  Occultist: 'Witch',
  Elementalist: 'Witch'
}

export function baseClass (name: string): string {
  return CLASSES.includes(name) ? name : ASCENDANCY_CLASS[name] ?? ''
}

export interface NextGem {
  name: string
  requiredLevel: number
  // Cheapest way to get it: quest reward first, then the first vendor.
  source: string | null
  // Usable now (required level reached), soon (within 6 levels) or later.
  when: 'now' | 'soon' | 'later'
  // The act of the first quest that gives or unlocks it for the class; null
  // when the campaign never does (trade, drop, transfigured).
  act: number | null
  // That quest, and how: a reward from the quest giver, or bought from `npc`.
  quest: string | null
  npc: string | null
  reward: boolean
  // Where that quest falls in the campaign, for ordering (QUEST_ORDER).
  step: number
}

// Every quest that rewards or unlocks gems, in the order the campaign
// reaches them. Vendors start selling a gem when its quest is done, and Lilly
// Roth sells everything from Act 6. A quest missing here sorts last in its act.
const QUEST_ORDER = [
  'Enemy at the Gate',
  'Mercy Mission',
  'Breaking Some Eggs',
  'The Caged Brute',
  "The Siren's Cadence",
  'Intruders in Black',
  'Sharp and Cruel',
  'The Root of the Problem',
  'Lost in Love',
  'Sever the Right Hand',
  'A Fixture of Fate',
  'Breaking the Seal',
  'The Eternal Nightmare',
  'Fallen from Grace'
]

function questStep (s: Source): number {
  const i = QUEST_ORDER.indexOf(s[1])
  return s[0] * 100 + (i < 0 ? 99 : i)
}

// The first source the class can use: earliest quest, the reward before a
// vendor at the same quest.
function firstSource (name: string, cls: string): Source | null {
  const entry = table.value[name] ?? table.value[`${name} Support`]
  if (!entry) return null
  const idx = CLASSES.indexOf(cls)
  const fits = entry.s.filter(s => idx < 0 || s[4][idx] === '1')
  const rank = (s: Source) => questStep(s) * 2 + (s[3] === 'q' ? 0 : 1)
  return [...fits].sort((a, b) => rank(a) - rank(b))[0] ?? null
}

function sourceLabel (pick: Source | null): string | null {
  if (!pick) return null
  return `${pick[3] === 'q' ? 'Reward' : 'Buy from ' + pick[2]}: ${pick[1]} (Act ${pick[0]})`
}

// Every way the class gets the gem in the campaign: the quest reward, and the
// first vendor that sells it. One line each, for a gem's tooltip.
export function gemWhere (name: string, className: string): string {
  const entry = table.value[name] ?? table.value[`${name} Support`]
  if (!entry) return gemData(name) ? 'Not in the campaign: buy or drop' : ''
  const idx = CLASSES.indexOf(baseClass(className))
  const fits = entry.s.filter(s => idx < 0 || s[4][idx] === '1')
  const byQuest = [...fits].sort((a, b) => questStep(a) - questStep(b))
  const reward = byQuest.find(s => s[3] === 'q')
  const vendor = byQuest.find(s => s[3] === 'v')
  const lines: string[] = []
  if (reward) lines.push(`Reward: ${reward[1]} (Act ${reward[0]})`)
  if (vendor) lines.push(`Buy from ${vendor[2]}: ${vendor[1]} (Act ${vendor[0]})`)
  return lines.length ? lines.join('\n') : 'Not sold to this class in the campaign: buy or drop'
}

// The build panel hands its class to every gem name inside it.
export const GEM_CLASS = Symbol('pob gem class') as InjectionKey<Ref<string>>

export function requiredLevel (name: string): number | null {
  return gemData(name)?.requiredLevel ?? null
}

// Every enabled gem in the build (or just `names`), ordered by the level you
// can use it, or with order 'campaign' by when the campaign hands it out (act,
// then quest, then level); gems it never gives come last, by level.
export function nextGems (details: PobDetails, charLevel: number | null, className: string, names?: string[], order: 'level' | 'campaign' = 'level'): NextGem[] {
  const cls = baseClass(className || details.className)
  const level = charLevel ?? 1
  const list = names ?? details.skills
    .filter(g => g.enabled)
    .flatMap(g => g.gems.filter(x => x.enabled).map(x => x.name))
  const seen = new Set<string>()
  const out: NextGem[] = []
  for (const name of list) {
    if (!name || seen.has(name)) continue
    seen.add(name)
    const req = requiredLevel(name)
    if (req == null) continue
    const first = firstSource(name, cls)
    out.push({
      name,
      requiredLevel: req,
      source: sourceLabel(first),
      when: req <= level ? 'now' : req <= level + 6 ? 'soon' : 'later',
      act: first ? first[0] : null,
      quest: first ? first[1] : null,
      npc: first ? first[2] : null,
      reward: first?.[3] === 'q',
      step: first ? questStep(first) : Infinity
    })
  }
  const byLevel = (a: NextGem, b: NextGem) => a.requiredLevel - b.requiredLevel || a.name.localeCompare(b.name)
  return out.sort(order === 'campaign' ? (a, b) => (a.step - b.step) || byLevel(a, b) : byLevel)
}
