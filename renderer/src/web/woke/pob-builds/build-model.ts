// What the active build means for where you are: which skill set and item
// set fit your level or act, the link colours you need, the gems to buy in
// this town, and the facts the price check and the loot filter use.
// Pure functions; no Vue, no app data imports.
import { baseClass, CLASS_NAMES, gemData } from './gems'
import type { GemColour, GemSource } from './gems'
import type { LoadoutPick, PobDetails, PobGem, PobItem, PobItemSet, PobSkillGroup, PobSkillSet, PobStats, PobTreeSpec } from './widget'
import { passiveIds } from './passive-ids'

// ---- stages: "Act 2", "Level 12-28", "lvl 40", "Endgame" ----

// 'end': past every levelling set in the build, whatever level that is.
export interface Stage { kind: 'act' | 'level' | 'end', at: number }

// Rough character level when each act starts, to compare "Act N" titles
// with "Level N" titles. PoE 2's (active.ts sets it through useActStarts):
// each act's first area level in the real log, the interludes counting as
// act 4 (they come after it). 1.0's acts 5 and 6: their first area's level
// in the game's WorldAreas (data/poe2/areas.json, G5_1 54, G6_1 61).
const ACT_START_LEVEL = [0, 1, 13, 23, 33, 40, 45, 50, 55, 61, 64]
export const POE2_ACT_START_LEVEL = [0, 1, 16, 33, 53, 54, 61]
let actStarts: () => readonly number[] | null = () => null
export function useActStarts (fn: () => readonly number[] | null) { actStarts = fn }

export function stageOf (rawTitle: string): Stage | null {
  // "{3}" is the guide's item variant note, not a level.
  const title = rawTitle.replace(/\{[^}]*\}/g, ' ')
  const inRange = (n: number) => n >= 1 && n <= 100
  const actHit = /\b(?:act\s*|a)(\d{1,2})\b/i.exec(title)
  const act = actHit && Number(actHit[1]) >= 1 && Number(actHit[1]) <= 10 ? actHit : null
  const levelHit = /\b(?:level|lvl|lv)\.?\s*(\d{1,3})/i.exec(title)
  const named = levelHit && inRange(Number(levelHit[1])) ? levelHit : null
  // With both, the one named first is the stage: "level 49 - nodes mid act 7".
  if (act && (!named || act.index < named.index)) return { kind: 'act', at: Number(act[1]) }
  if (named) return { kind: 'level', at: Number(named[1]) }
  if (/\bend\s*game|\bfinal(?![a-z])|\blate(?:game|maps?)?(?![a-z])/i.test(title)) return { kind: 'end', at: 70 }
  if (/\bmaps?(?![a-z])|\bmapping/i.test(title)) return { kind: 'level', at: 70 }
  // A title that is a level or starts a range: "68", "31+", "13-Pre-Cyclone".
  // Numbers elsewhere are something else: "2 Stone", "Day 3", "6L", "5-link".
  const bare = /^[\s([]*(\d{1,3})\s*(?:$|[)\]]|\+|to\s+\d|[-\u2013](?!\s*link))/i.exec(title)
  if (bare && inRange(Number(bare[1]))) return { kind: 'level', at: Number(bare[1]) }
  return null
}

function stageLevel (s: Stage): number {
  const starts = actStarts() ?? ACT_START_LEVEL
  return s.kind === 'act' ? starts[Math.min(s.at, starts.length - 1)] : s.at
}

// With only one of level/act known, compare through the act start levels.
function reached (s: Stage, level: number | null, act: number | null): boolean {
  if (s.kind === 'act') {
    if (act != null) return s.at <= act
    return level != null ? stageLevel(s) <= level : s.at === 1
  }
  if (level != null) return s.at <= level
  // Past the last act (the Epilogue): as far as the table goes.
  const starts = actStarts() ?? ACT_START_LEVEL
  return act != null ? s.at <= starts[Math.min(act, starts.length - 1)] : s.at <= 1
}

export interface Picked<T> {
  item: T
  // Items whose stage starts after the picked one (for "later" gems).
  later: T[]
  // True when the title or a pick says where it fits; false for the active fallback.
  byStage: boolean
}

// The furthest stage you have reached; before the first one, the first one;
// with no stage titles, PoB's active set. A title picked by hand beats all
// of that, unless PoB no longer has a set by that name.
export function pickStage<T extends { title: string, isActive: boolean, divider?: boolean }> (allItems: T[], level: number | null, act: number | null, chosen?: string): Picked<T> | null {
  const items = realSets(allItems)
  if (!items.length) return null
  const titled = items
    .map(item => ({ item, stage: stageOf(item.title) }))
    .filter((x): x is { item: T, stage: Stage } => x.stage != null)
  // Endgame comes after the build's last levelling set, so it doesn't lose to
  // a "Level 80" set, and from 70 when the levelling sets stop before that.
  const lastLevel = Math.max(0, ...titled.filter(x => x.stage.kind !== 'end').map(x => stageLevel(x.stage)))
  const staged = titled
    .map(x => x.stage.kind === 'end' ? { item: x.item, stage: { ...x.stage, at: Math.max(70, lastLevel + 1) } } : x)
    .sort((a, b) => stageLevel(a.stage) - stageLevel(b.stage))
  // Older saves hold titles with PoB's colour codes.
  const wanted = chosen?.replace(/\^x[0-9a-fA-F]{6}|\^\d/g, '').trim()
  const hand = wanted != null ? items.find(i => i.title === wanted) : undefined
  if (hand) {
    const at = staged.find(x => x.item === hand)?.stage
    return {
      item: hand,
      later: at ? staged.filter(x => stageLevel(x.stage) > stageLevel(at)).map(x => x.item) : [],
      byStage: true
    }
  }
  if (!staged.length || (level == null && act == null)) {
    const item = items.find(i => i.isActive) ?? items[0]
    return { item, later: [], byStage: false }
  }
  const hit = staged.filter(x => reached(x.stage, level, act)).pop()
  if (!hit) {
    // Not at any titled stage yet. An untitled set first in the file is where
    // the build starts ("Early Game" before "Endgame"); else the earliest stage.
    if (!staged.some(x => x.item === items[0])) return { item: items[0], later: [], byStage: false }
    return { item: staged[0].item, later: staged.slice(1).map(x => x.item), byStage: true }
  }
  return {
    item: hit.item,
    later: staged.filter(x => stageLevel(x.stage) > stageLevel(hit.stage)).map(x => x.item),
    byStage: true
  }
}

// Sets that are headings between real ones aren't sets you can use. A build
// with nothing else keeps them, so it still shows something.
export function realSets<T extends { divider?: boolean }> (items: T[]): T[] {
  const real = items.filter(i => !i.divider)
  return real.length ? real : items
}

export function skillSetsOf (d: PobDetails): PobSkillSet[] {
  return d.skillSets?.length ? realSets(d.skillSets) : [{ title: 'Default', isActive: true, groups: d.skills }]
}

export function itemSetsOf (d: PobDetails): PobItemSet[] {
  return realSets(d.itemSets ?? [])
}

export interface Loadout {
  skillSet: Picked<PobSkillSet> | null
  itemSet: Picked<PobItemSet> | null
  tree: PobTreeSpec | null
}

// The sets in use: the same answer for every window that asks.
export function loadoutOf (d: PobDetails, level: number | null, act: number | null, pick?: LoadoutPick): Loadout {
  // A skill set pick takes its same-named item set and tree along. An item
  // set pick changes only the gear.
  const skillTitle = pick?.skillSet
  const staged = pickStage(d.trees, level, act, skillTitle)
  const byHand = skillTitle != null && staged?.item.title === skillTitle.replace(/\^x[0-9a-fA-F]{6}|\^\d/g, '').trim()
  // Following your level, the stage goes by passive points, not just titles:
  // a guide's "Level 33" tree is all spent well before level 54. Gems and gear
  // move with it to their sets of the tree's name, so all three stay in step.
  const tree = staged && staged.byStage && !byHand ? treeAhead(d.trees, staged.item, level, act) : staged?.item ?? null
  const ahead = tree && tree !== staged?.item ? tree.title : undefined
  return {
    skillSet: pickStage(skillSetsOf(d), level, act, skillTitle ?? ahead),
    itemSet: pickStage(itemSetsOf(d), level, act, pick?.itemSet ?? pick?.skillSet ?? ahead),
    tree
  }
}

// Passive points from quests done before each act starts (index = act),
// leaving out the Bandits' 2: a build may help one of them.
const QUEST_POINTS = [0, 0, 2, 3, 5, 6, 8, 11, 14, 17, 19, 22]
// PoE 2's, from Guy's log (every recent character): 4 before act 2, 8 before
// act 3, 12 before act 4 (16 to 20 by the interludes, counted here as act 4).
// Used for a character whose points weren't counted from its start. Acts 5
// and 6 (1.0) keep act 4's 12 until a real 1.0 log says what they give: on
// the low side, so a tree never moves on early.
export const POE2_QUEST_POINTS = [0, 0, 4, 8, 12, 12, 12]

// Quest passive points counted from the game's own lines, when it writes
// them (PoE 2: "You have received 2 Passive Skill Points."). Set by active.ts;
// null means use PoE 1's table by act.
let questPoints: () => number | null = () => null
export function useQuestPoints (fn: () => number | null) { questPoints = fn }

// Passive points you have by now, as a guess on the low side: null when the
// level isn't known.
export function pointsBy (level: number | null, act: number | null): number | null {
  if (level == null) return null
  return Math.max(0, level - 1) + (questPoints() ?? QUEST_POINTS[Math.min(act ?? 1, 11)])
}

// The passive points your character really spent, from its last read, and
// how to count a tree's points the same way (no class or ascendancy start,
// no ascendancy, no cluster passives). Set by active.ts (character.ts does the
// work); null when there is no fresh read of the character in play. What it
// reads is reactive, so a loadout worked out with it follows a new read.
export interface LivePoints { have: number, points: (nodes: number[]) => number }
let livePoints: () => LivePoints | null = () => null
export function useLivePoints (fn: () => LivePoints | null) { livePoints = fn }

// The tree you're working toward: past each tree your points already cover.
export function treeAhead (trees: PobTreeSpec[], tree: PobTreeSpec, level: number | null, act: number | null): PobTreeSpec {
  const live = livePoints()
  if (live) {
    // Your real points (never fewer than the guess by level): a tree is
    // passed once you have as many as it takes.
    const have = Math.max(live.have, pointsBy(level, act) ?? 0)
    const passed = new Set<PobTreeSpec>()
    // PoE 2 weapon set passives are paid with their own points: left out.
    while (tree.nodes?.length && live.points(passiveIds(tree)) <= have) {
      const next = treeAfter(trees, tree, passed)
      if (!next) break
      passed.add(tree)
      tree = next
    }
    return tree
  }
  const have = pointsBy(level, act)
  if (have == null) return tree
  const passed = new Set<PobTreeSpec>()
  // Its nodes less the class start. Ascendancy nodes count too, as the tree
  // data isn't to hand: on the safe side, a tree moves on late, never early.
  // PoE 2 weapon set passives are paid with their own points: left out.
  while (tree.nodes?.length && passiveIds(tree).length - 1 <= have) {
    const next = treeAfter(trees, tree, passed)
    if (!next) break
    passed.add(tree)
    tree = next
  }
  return tree
}

// ---- gems and links ----

export function isSupport (g: PobGem): boolean {
  if (g.support != null) return g.support
  return /support/i.test(g.name) || (gemData(g.name)?.name.endsWith(' Support') ?? false)
}

function activeGems (group: PobSkillGroup): PobGem[] {
  return group.gems.filter(g => g.enabled && g.name)
}

// A chain by where it sits and its label, with a count for twins.
export function groupKey (groups: PobSkillGroup[], g: PobSkillGroup): string {
  const same = groups.filter(x => x.slot === g.slot && x.label === g.label)
  return `${g.slot}|${g.label}|${Math.max(0, same.indexOf(g))}`
}

// The group the build is about: PoB's main group, else the biggest group
// with an active skill in it.
export function mainGroupOf (groups: PobSkillGroup[]): PobSkillGroup | null {
  const live = groups.filter(g => g.enabled && activeGems(g).length)
  const main = live.find(g => g.isMain)
  if (main) return main
  let best: PobSkillGroup | null = null
  for (const g of live) {
    if (!activeGems(g).some(x => !isSupport(x))) continue
    if (!best || activeGems(g).length > activeGems(best).length) best = g
  }
  return best ?? live[0] ?? null
}

// Groups worth showing as "your links": the main one first, then other
// groups with 2+ gems.
export function linkGroups (groups: PobSkillGroup[], max = 3): PobSkillGroup[] {
  const main = mainGroupOf(groups)
  const rest = groups.filter(g => g !== main && g.enabled && activeGems(g).length >= 2)
    .sort((a, b) => activeGems(b).length - activeGems(a).length)
  return [...(main ? [main] : []), ...rest].slice(0, max)
}

// Every gem group the build uses, for the full Links list: the main one
// first, then the rest by item in inventory order (swap weapons after the
// worn gear, groups tied to no item last), PoB's order within an item.
// Single gems count: an aura or a movement skill is a socket you fill too.
// Skills the tree or a mechanic grants are left out, as on the Gear tab:
// nothing for you to socket.
export function allLinkGroups (groups: PobSkillGroup[]): PobSkillGroup[] {
  const main = mainGroupOf(groups)
  const rank = (g: PobSkillGroup) => g.slot ? gearOrder(g.slot) : GEAR_ORDER.length + 1
  const rest = groups.filter(g => g !== main && g.enabled && activeGems(g).length && !(g.source && !g.slot))
    .sort((a, b) => rank(a) - rank(b))
  return [...(main ? [main] : []), ...rest]
}

// Active skill(s) first, then supports, in PoB order.
export function orderedGems (group: PobSkillGroup): PobGem[] {
  const gems = activeGems(group)
  return [...gems.filter(g => !isSupport(g)), ...gems.filter(g => isSupport(g))]
}

// A group's active skill(s) and its supports, apart: the Leveling tab's
// Skills view puts the supports under their skill.
export function skillChain (group: PobSkillGroup): { skills: PobGem[], supports: PobGem[] } {
  const gems = activeGems(group)
  return { skills: gems.filter(g => !isSupport(g)), supports: gems.filter(g => isSupport(g)) }
}

export function linkColours (group: PobSkillGroup): GemColour[] {
  return orderedGems(group).map(g => gemData(g.name)?.colour ?? 'w')
}

export const COLOUR_NAME: Record<GemColour, string> = { r: 'red', g: 'green', b: 'blue', w: 'white' }

// ---- gems to get ----

function sourcesFor (name: string, className: string): GemSource[] {
  const data = gemData(name)
  if (!data) return []
  const idx = CLASS_NAMES.indexOf(baseClass(className))
  return data.sources.filter(s => idx < 0 || s[4][idx] === '1')
}

// Unique enabled gem names of these skill sets, in order.
export function gemsOf (sets: PobSkillSet[]): string[] {
  const out: string[] = []
  for (const set of sets) {
    for (const group of set.groups) {
      if (!group.enabled) continue
      for (const g of group.gems) if (g.enabled && g.name && !out.includes(g.name)) out.push(g.name)
    }
  }
  return out
}

// Gems from the skill set for your stage and every later one; gems that
// only earlier sets used are done with.
export function relevantGems (d: PobDetails, level: number | null, act: number | null, pick?: LoadoutPick): string[] {
  const set = loadoutOf(d, level, act, pick).skillSet
  if (!set || !set.byStage) return gemsOf(skillSetsOf(d))
  return gemsOf([set.item, ...set.later])
}

export interface GemBuy {
  // As PoB names it.
  name: string
  requiredLevel: number
  npc: string
  // Quest that unlocks it at this vendor (or rewards it).
  quest: string
  act: number
}

// Where you can buy a gem while in this act: the act's own town vendors
// first, then Siosa (Library, Act 3), then Lilly Roth (every town from
// Act 6 on). Lower is better; null = not here.
function vendorRank (s: GemSource, act: number): number | null {
  if (s[3] !== 'v') return null
  if (s[2] === 'Lilly Roth') return act >= 6 ? 2 : null
  if (s[2] === 'Siosa') return act === 3 ? 1 : null
  return s[0] === act ? 0 : null
}

// How far ahead of your level to list gems, and how far behind a gem is
// assumed bought already.
const BUY_AHEAD = 3
const ASSUME_BOUGHT_BELOW = 10

// Build gems the vendors in this act's town sell, not ticked as got.
export function townBuys (d: PobDetails, className: string, level: number | null, act: number, got: string[], pick?: LoadoutPick): GemBuy[] {
  const lvl = level ?? 1
  const out: GemBuy[] = []
  for (const name of relevantGems(d, level, act, pick)) {
    if (got.includes(name)) continue
    const data = gemData(name)
    if (!data) continue
    if (data.requiredLevel > lvl + BUY_AHEAD || data.requiredLevel <= lvl - ASSUME_BOUGHT_BELOW) continue
    let src: GemSource | null = null
    let rank = Infinity
    for (const s of sourcesFor(name, className)) {
      const r = vendorRank(s, act)
      if (r != null && r < rank) { src = s; rank = r }
    }
    if (src) out.push({ name, requiredLevel: data.requiredLevel, npc: src[2] === 'Siosa' ? 'Siosa (Library)' : src[2], quest: src[1], act: src[0] })
  }
  return out.sort((a, b) => a.requiredLevel - b.requiredLevel || a.name.localeCompare(b.name))
}

// Build gems offered as a quest reward in this act, grouped by quest (you
// pick one gem per quest).
export function actRewards (d: PobDetails, className: string, level: number | null, act: number, got: string[], pick?: LoadoutPick): Array<{ quest: string, npc: string, gems: string[] }> {
  const byQuest = new Map<string, { quest: string, npc: string, gems: string[] }>()
  for (const name of relevantGems(d, level, act, pick)) {
    if (got.includes(name)) continue
    const src = sourcesFor(name, className).find(s => s[3] === 'q' && s[0] === act)
    if (!src) continue
    const entry = byQuest.get(src[1]) ?? { quest: src[1], npc: src[2], gems: [] }
    entry.gems.push(name)
    byQuest.set(src[1], entry)
  }
  return [...byQuest.values()]
}

// ---- gear ----

const SLOT_LABEL: Record<string, string> = {
  'Weapon 1': 'Weapon',
  'Weapon 2': 'Offhand',
  'Body Armour': 'Body',
  'Ring 1': 'Ring',
  'Ring 2': 'Ring 2',
  'Weapon 1 Swap': 'Weapon swap',
  'Weapon 2 Swap': 'Offhand swap',
  // PoE 2's third weapon set (1.0).
  'Weapon 1 Set 3': 'Weapon set 3',
  'Weapon 2 Set 3': 'Offhand set 3'
}

// A weapon in a set you swap to: PoE 1's and PoE 2's swap, PoE 2's set 3.
const SWAP_SLOT = /Swap|Set \d/i

export function slotLabel (slot: string): string {
  if (SLOT_LABEL[slot]) return SLOT_LABEL[slot]
  if (/^Flask \d/.test(slot)) return 'Flask'
  return slot
}

// As the inventory reads: weapons and armour, then jewellery, then flasks.
const GEAR_ORDER = ['Weapon 1', 'Weapon 2', 'Helmet', 'Body Armour', 'Gloves', 'Boots', 'Amulet', 'Ring 1', 'Ring 2', 'Ring 3', 'Belt', 'Flask 1', 'Flask 2', 'Flask 3', 'Flask 4', 'Flask 5']

export function gearOrder (slot: string): number {
  const i = GEAR_ORDER.indexOf(slot)
  return i < 0 ? GEAR_ORDER.length : i
}

// Gear to look for: no weapon swap and no abyssal sockets.
export function isGearSlot (slot: string): boolean {
  return !SWAP_SLOT.test(slot) && !/Abyssal|Socket|Graft/i.test(slot)
}

// A gem group as drawn on the Gear tab: socketed gems in link order, then the
// ones PoB has switched off, which sit in no socket.
export function chainGems (group: PobSkillGroup): PobGem[] {
  if (!group.enabled) return group.gems.filter(g => g.name)
  return [...orderedGems(group), ...group.gems.filter(g => !g.enabled && g.name)]
}

export interface GearRow {
  slot: string
  // Null when the skill set uses a slot this item set leaves empty.
  item: PobItem | null
  groups: PobSkillGroup[]
}

export interface GearLayout {
  // The item holding the build's main skill.
  main: GearRow | null
  // Other items with gems or sockets, most gems first.
  linked: GearRow[]
  // Items with neither: jewellery and flasks, mostly.
  plain: GearRow[]
  // Gem groups PoB doesn't tie to any item.
  loose: PobSkillGroup[]
}

function linkedSockets (item: PobItem | null): boolean {
  return socketGroups(item?.sockets ?? '').some(g => g.some(c => c !== 'a'))
}

function gemCount (row: GearRow): number {
  return row.groups.reduce((n, g) => n + (g.enabled ? activeGems(g).length : 0), 0)
}

// Puts the gems on the items that hold them. PoB stores a slot per gem group
// and nothing per socket, so a group is all we can place. Weapon swap only
// shows when it holds gems, as most builds keep a stat stick there.
export function gearLayout (slots: PobItemSet['slots'], groups: PobSkillGroup[]): GearLayout {
  const shown = groups.filter(g => g.gems.some(x => x.name))
  const mainGroup = mainGroupOf(groups)
  const rows = new Map<string, GearRow>()
  for (const { slot, item } of slots) {
    if (/Abyssal|Socket|Graft/i.test(slot)) continue
    rows.set(slot, { slot, item, groups: [] })
  }
  const loose: PobSkillGroup[] = []
  for (const g of shown) {
    if (!g.slot) {
      // Granted by the tree or a mechanic: nothing for you to socket, unless
      // it is what the build is about.
      if (!g.source || g === mainGroup) loose.push(g)
      continue
    }
    const row = rows.get(g.slot)
    if (row) row.groups.push(g)
    else rows.set(g.slot, { slot: g.slot, item: null, groups: [g] })
  }
  const all = [...rows.values()]
    .filter(r => r.groups.length || !SWAP_SLOT.test(r.slot))
    .sort((a, b) => gearOrder(a.slot) - gearOrder(b.slot))
  const main = all.find(r => mainGroup && r.groups.includes(mainGroup)) ?? null
  if (main && mainGroup) main.groups = [mainGroup, ...main.groups.filter(g => g !== mainGroup)]
  const rest = all.filter(r => r !== main)
  return {
    main,
    linked: rest.filter(r => r.groups.length || linkedSockets(r.item)).sort((a, b) => gemCount(b) - gemCount(a)),
    plain: rest.filter(r => !r.groups.length && !linkedSockets(r.item)),
    loose
  }
}

// For normal and magic items PoB only keeps the full name; the caller can
// resolve a base from it (APT's item data).
// Guides write some rare bases with a note PoB keeps: "Two-Stone Ring
// (Fire/Cold)". The filter and the trade site know only the base.
export function itemBase (item: PobItem): string {
  const base = item.base || (item.rarity === 'NORMAL' ? item.name : '')
  return base.replace(/\s+\([^()]*\)\s*$/, '')
}

export interface BuildFacts {
  uniques: Array<{ name: string, base: string }>
  // Bases of rare (and normal) items in the item set for your stage.
  bases: Array<{ base: string }>
  // Item names, as filters and the trade site spell them.
  gems: string[]
  // Bases of items in weapon slots.
  weaponBases: string[]
}

export function buildFacts (d: PobDetails, level: number | null, act: number | null, pick?: LoadoutPick): BuildFacts {
  const facts: BuildFacts = { uniques: [], bases: [], gems: [], weaponBases: [] }
  const sets = itemSetsOf(d)
  // Uniques from every item set (levelling uniques and endgame ones).
  for (const set of sets) {
    for (const { slot, item } of set.slots) {
      if (!isGearSlot(slot)) continue
      if ((item.rarity === 'UNIQUE' || item.rarity === 'RELIC') && !facts.uniques.some(u => u.name === item.name)) {
        facts.uniques.push({ name: item.name, base: item.base })
      }
    }
  }
  const worn = loadoutOf(d, level, act, pick).itemSet?.item
  for (const { slot, item } of worn?.slots ?? []) {
    if (!isGearSlot(slot)) continue
    const base = itemBase(item)
    if (/^Weapon [12]$/.test(slot) && base) facts.weaponBases.push(base)
    if (item.rarity === 'UNIQUE' || item.rarity === 'RELIC' || !base) continue
    if (!facts.bases.some(b => b.base === base)) facts.bases.push({ base })
  }
  for (const name of gemsOf(skillSetsOf(d))) {
    const data = gemData(name)
    if (data && !facts.gems.includes(data.name)) facts.gems.push(data.name)
  }
  return facts
}

// ---- the next step ----

// The tree's next step: from the tree in use to the next one that adds
// points (past an empty placeholder spec).
export function treeStep (trees: PobTreeSpec[], l: Loadout | null): { from: PobTreeSpec | null, to: PobTreeSpec | null } {
  const now = l?.tree ?? null
  return { from: now, to: now ? treeAfter(trees, now) : null }
}

// The next stage after this set, leaving out side sets such as "PS Swap"
// between "25 - 32" and "32 - 40". Without stages in the titles, the next in the
// file: guides list their sets in the order you use them.
export function nextSet<T extends { title: string, divider?: boolean }> (items: T[], current: T | null | undefined): T | null {
  const real = realSets(items)
  const i = current ? real.indexOf(current) : -1
  if (i < 0) return null
  const place = (s: Stage) => s.kind === 'end' ? Infinity : stageLevel(s)
  const here = stageOf(real[i].title)
  if (here && here.kind !== 'end') {
    const later = real
      .map(item => ({ item, stage: stageOf(item.title) }))
      .filter((x): x is { item: T, stage: Stage } => x.stage != null && place(x.stage) > place(here))
      .sort((a, b) => place(a.stage) - place(b.stage))
    if (later.length) return later[0].item
  }
  return real[i + 1] ?? null
}

// The tree to work toward once this one is all taken: the next stage, past
// trees that add nothing to it (an empty placeholder spec, say). `passed`
// holds trees already handed over from, so a run of them never loops.
export function treeAfter (trees: PobTreeSpec[], current: PobTreeSpec, passed: Set<PobTreeSpec> = new Set()): PobTreeSpec | null {
  const have = new Set(current.nodes ?? [])
  const seen = new Set([current, ...passed])
  // File order past the last stage can lead back to an earlier one.
  const at = stageOf(current.title)
  const lvl = (s: Stage | null) => s ? (s.kind === 'end' ? Infinity : stageLevel(s)) : -1
  for (let t = nextSet(trees, current); t && !seen.has(t); t = nextSet(trees, t)) {
    if (lvl(stageOf(t.title)) >= lvl(at) && (t.nodes ?? []).some(id => !have.has(id))) return t
    seen.add(t)
  }
  return null
}

export interface GemChange { add: string[], drop: string[] }

export function gemChange (from: PobSkillSet, to: PobSkillSet): GemChange {
  const before = gemsOf([from])
  const after = gemsOf([to])
  return { add: after.filter(g => !before.includes(g)), drop: before.filter(g => !after.includes(g)) }
}

export interface GearChange { slot: string, was: PobItem | null, now: PobItem | null }

// Gear slots holding something new in the next set: whole items compare, since
// guides name their rares "New Item". An item moving slot, like rings changing
// hands, isn't new.
export function gearChange (from: PobItemSet, to: PobItemSet): GearChange[] {
  const key = (item: PobItem | null) => item ? JSON.stringify(item) : ''
  const before = new Set(from.slots.map(s => key(s.item)))
  const slots = [...new Set([...from.slots, ...to.slots].map(s => s.slot))].filter(isGearSlot).sort((a, b) => gearOrder(a) - gearOrder(b))
  const out: GearChange[] = []
  for (const slot of slots) {
    const was = from.slots.find(s => s.slot === slot)?.item ?? null
    const now = to.slots.find(s => s.slot === slot)?.item ?? null
    if (key(was) === key(now) || (now && before.has(key(now)))) continue
    out.push({ slot, was, now })
  }
  return out
}

// ---- saved stats ----

// 5604073 -> "5.6M", 63487 -> "63k", 4145 -> "4,145".
export function shortNumber (n: number): string {
  // The unit goes by the rounded value: 999,600 is "1.0M", not "1000k".
  const abs = Math.abs(n)
  if (Number((abs / 1e6).toFixed(1)) >= 1000) return `${(n / 1e9).toFixed(1)}B`
  if (Math.round(abs / 1e3) >= 1000) return `${(n / 1e6).toFixed(1)}M`
  if (abs >= 1e4) return `${Math.round(n / 1e3)}k`
  return Math.round(n).toLocaleString('en-US')
}

// PoB fills in full DPS only when skills are marked for it, older files lack
// combined DPS, and a minion build's damage is the minion's: take the largest.
export function buildDps (stats: PobStats | undefined): number {
  return Math.max(stats?.FullDPS ?? 0, stats?.CombinedDPS ?? 0, stats?.TotalDPS ?? 0, stats?.TotalDotDPS ?? 0, stats?.MinionTotalDPS ?? 0)
}

// One line for a build in a list: its damage and how much it survives.
export function statLine (stats: PobStats | undefined): string {
  const dps = buildDps(stats)
  const ehp = stats?.TotalEHP ?? 0
  return [dps ? `${shortNumber(dps)} DPS` : '', ehp ? `${shortNumber(ehp)} EHP` : ''].filter(Boolean).join(' · ')
}

// The resist cap a resist shows short under (underlined in the detail).
export const RES_CAP = 75

export type StatColour = 'life' | 'es' | 'fire' | 'cold' | 'lightning'
export interface StatCell {
  label: string
  value: string
  // Coloured like the word in item text (item-words.css).
  ele?: StatColour
  // Resists: each in its element's colour.
  res?: Array<{ name: string, value: number, ele: StatColour }>
}

// The detail's stat strip: what PoB saved, Life and ES in their colours and
// each resist in its element's (Guy's round 2 pick). Both games.
export function statCellsOf (st: PobStats | undefined): StatCell[] {
  if (!st) return []
  const cells: StatCell[] = []
  const dps = buildDps(st)
  if (dps) cells.push({ label: 'DPS', value: shortNumber(dps) })
  if (st.Life && st.Life > 1) cells.push({ label: 'Life', value: shortNumber(st.Life), ele: 'life' })
  if (st.EnergyShield) cells.push({ label: 'ES', value: shortNumber(st.EnergyShield), ele: 'es' })
  if (st.TotalEHP) cells.push({ label: 'EHP', value: shortNumber(st.TotalEHP) })
  const { FireResist: fire, ColdResist: cold, LightningResist: light } = st
  if (fire != null && cold != null && light != null) {
    cells.push({
      label: 'Resists',
      value: `${fire} / ${cold} / ${light}`,
      res: [
        { name: 'Fire', value: fire, ele: 'fire' },
        { name: 'Cold', value: cold, ele: 'cold' },
        { name: 'Lightning', value: light, ele: 'lightning' }
      ]
    })
  }
  return cells
}

// ---- notes ----

// PoB's ^0-^9 codes. Black and dark grey would vanish on the panel.
const NOTE_COLOURS: Array<string | null> = [null, '#ff5555', '#55ff55', '#7f9fff', '#ffff55', '#ff55ff', '#55ffff', '#ffffff', '#b0b0b0', null]

function readable (hex: string): string | null {
  const n = parseInt(hex, 16)
  const luma = 0.299 * (n >> 16) + 0.587 * ((n >> 8) & 255) + 0.114 * (n & 255)
  return luma < 70 ? null : `#${hex}`
}

// "^xFF0000Fire ^7and ice" -> coloured runs; null = the panel's text colour.
export function noteRuns (raw: string): Array<{ text: string, colour: string | null }> {
  const out: Array<{ text: string, colour: string | null }> = []
  let colour: string | null = null
  let at = 0
  const push = (text: string) => { if (text) out.push({ text, colour }) }
  for (const m of raw.matchAll(/\^x([0-9a-fA-F]{6})|\^(\d)/g)) {
    push(raw.slice(at, m.index))
    colour = m[1] ? readable(m[1]) : NOTE_COLOURS[Number(m[2])]
    at = m.index + m[0].length
  }
  push(raw.slice(at))
  return out
}

// ---- sockets on an item ----

// "R-G-B B" -> [['r','g','b'], ['b']]
export function socketGroups (sockets: string): string[][] {
  return sockets.trim().toLowerCase().split(/\s+/).filter(Boolean).map(g => g.split('-').filter(Boolean))
}
