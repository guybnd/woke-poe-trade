import type { Widget, Anchor } from '@/web/overlay/widgets'
import { shallowRef } from 'vue'
import { hostRequest } from '../shared/host'
import { activeGame } from '../game'
import type { Game } from '../game-profile'
import type { GameFieldsWidget } from './game-fields'

export const POB_BUILDS_TYPE = 'woke-pob-builds'

export interface PobBuildsWidget extends Widget {
  anchor: Anchor
  // Whose fields these are, and the other game's kept aside (game-fields.ts).
  fieldsGame?: Game
  byGame?: GameFieldsWidget['byGame']
  // '' = PoB's default folder (Documents/Path of Building/Builds)
  buildsDir: string
  // Path to Path of Building.exe; '' = open the file with the system default app
  pobExe: string
  pinned: string[]
  // The build other modules (e.g. the campaign tracker) should use.
  activeBuild: string | null
  // Character name -> build file. When Client.txt shows that character
  // levelling, its build becomes the active one.
  followChars: Record<string, string>
  // Characters you stopped following: no linking them by name again.
  followOff: string[]
  // Build file -> the loadout picked by hand. No entry = follow your level.
  loadouts: Record<string, LoadoutPick>
  // The build panel's Next section folded to one line.
  nextFolded?: boolean
  // The Leveling tab's gem view: 'gems' is the list you tick off (PoE 2 by
  // uncut gem, PoE 1 in campaign order). Missing = Skills.
  levelingView?: 'skills' | 'gems'
  // Builds whose gem and gear sets are picked apart (linked by default).
  unlinkedSets?: string[]
  // Build file -> its Trade searches folder, for the build panel's Trades tab.
  tradeFolders?: Record<string, string>
  // The list (shared/use-saved-tree): your order of build files (relPaths),
  // 'manual' to show it (else latest save first), folders kept while empty,
  // their order, and the folded ones. Kept in the app; files stay as they are.
  buildOrder?: string[]
  sortBy?: 'manual'
  folders?: string[]
  folderOrder?: string[]
  closedFolders?: string[]
  // Build file -> your own notes on it, shown in the Notes tab.
  myNotes?: Record<string, string>
  // Draws the active build over the game's passive tree. Missing = the
  // default key; null = off.
  treeHotkey?: string | null
  // Clicking the dock icon with the passive tree open draws the build on it
  // (else the window opens). Missing = on.
  treeOnIconClick?: boolean
  // The tree drawing also marks nodes taken in game that the build doesn't
  // have, to refund. Missing = on.
  treeRefunds?: boolean
  // Main also reads your character (Character tab) on entering an area, at
  // most every 5 minutes. Off: only Read now. Missing = off (Guy's pick).
  characterAutoRead?: boolean
  // Gem names in the build window marked against your character (yours where
  // lower or missing, numbers in the gem's tooltip). Missing = off.
  characterGemMarks?: boolean
  // Each read of your character is saved as a PoB build, Live/<name>.xml in
  // the builds folder. Missing = on.
  characterLiveBuild?: boolean
  // PoE 2: the build picked as your character's PoB import, when several are.
  poe2CharacterBuild?: string
}

export const TREE_HOTKEY_DEFAULT = 'Alt + T'
const TREE_TARGET = 'woke-pob-tree-overlay'

// PoE 2: neither tree is drawn on the game's yet.
export const treeDrawnHere = (): boolean => activeGame.value !== 'poe2'

export function treeHotkeyOf (w: PobBuildsWidget): string | null {
  return w.treeHotkey === undefined ? TREE_HOTKEY_DEFAULT : w.treeHotkey
}

export function treeHotkeyTarget (): string {
  return TREE_TARGET
}

export function isTreeHotkeyTarget (target: string): boolean {
  return target === TREE_TARGET
}

// The tree key draws the build on the passive tree and the atlas strategy on
// the atlas tree, so either module keeps it (pobOn/atlasOn). Registered once,
// from the first PoB widget, which holds the key and is what Settings lists
// (and checks for clashes); no PoB widget, no key.
export function treeKeyOf (widgets: readonly Widget[], pobOn: boolean, atlasOn: boolean): string | null {
  if (!treeDrawnHere()) return null
  if (!pobOn && !atlasOn) return null
  const pob = widgets.find(w => w.wmType === POB_BUILDS_TYPE) as PobBuildsWidget | undefined
  return pob ? treeHotkeyOf(pob) : null
}

// Set titles, not positions: PoB can reorder sets. Sets sharing a title form
// a loadout, so a pick also takes the same-named sets of the other kinds.
export interface LoadoutPick {
  skillSet?: string
  itemSet?: string
}

export function migratePobWidget (w: PobBuildsWidget) {
  if (!w.followChars || typeof w.followChars !== 'object') w.followChars = {}
  if (!Array.isArray(w.followOff)) w.followOff = []
  if (!Array.isArray(w.pinned)) w.pinned = []
  if (w.activeBuild === undefined) w.activeBuild = null
  if (!w.loadouts || typeof w.loadouts !== 'object') w.loadouts = {}
}

// Shapes returned by main/src/woke/pob-builds.ts
export type PobStats = Partial<Record<
  'FullDPS' | 'CombinedDPS' | 'TotalDPS' | 'TotalDotDPS' | 'MinionTotalDPS' | 'Life' | 'EnergyShield' | 'Mana' | 'TotalEHP' |
  'FireResist' | 'ColdResist' | 'LightningResist' | 'ChaosResist' |
  'FireResistOverCap' | 'ColdResistOverCap' | 'LightningResistOverCap' | 'ChaosResistOverCap' |
  'Str' | 'Dex' | 'Int' | 'ReqStr' | 'ReqDex' | 'ReqInt', number>>

export interface PobBuildEntry {
  relPath: string
  name: string
  folder: string
  mtime: number
  className: string
  ascendClassName: string
  level: number | null
  mainSkill: string
  // Older app versions don't send it.
  stats?: PobStats
  // sha1 of the character PoB last imported into it (PoB's Import tab).
  importHash?: string
}

export interface PobGem {
  name: string
  level: number | null
  quality: number | null
  enabled: boolean
  // Older app versions didn't send it; fall back to the name.
  support?: boolean
}

export interface PobSkillGroup {
  label: string
  slot: string
  enabled: boolean
  isMain: boolean
  // What grants it (an item, the tree) when no gem does. Older app versions don't send it.
  source?: string
  gems: PobGem[]
}

export interface PobTreeSpec {
  title: string
  url: string
  isActive: boolean
  // Holds nothing: a heading such as "~~~ ENDGAME ~~~" between real sets.
  divider?: boolean
  // Older app versions don't send these.
  nodes?: number[]
  jewels?: PobItem[]
  // The same jewels with the socket node each sits in.
  sockets?: Array<{ node: number, item: PobItem }>
  // Mastery node id -> the effect picked on it.
  masteries?: Record<number, number>
  // PoE 2: the ascendancy's id ("Monk1"), and where each "+5 to any
  // Attribute" passive went (node id -> attribute).
  ascendancy?: string
  attributes?: Record<number, 'str' | 'dex' | 'int'>
  // PoE 2: passives bought with weapon set points (node id -> set 1, 2 or
  // 3), also in `nodes`.
  weaponSets?: Record<number, number>
  // PoB's tree version ("0_5", "1_0").
  treeVersion?: string
}

export interface PobSkillSet {
  title: string
  isActive: boolean
  groups: PobSkillGroup[]
  divider?: boolean
}

export type PobRarity = 'NORMAL' | 'MAGIC' | 'RARE' | 'UNIQUE' | 'RELIC' | ''

export interface PobItem {
  rarity: PobRarity
  name: string
  base: string
  sockets: string
  // A jewel's radius as PoB writes it ("Large", "Variable").
  radius?: string
  // A cluster jewel's small-passive skill id and node count, as PoB writes them.
  clusterSkill?: string
  clusterNodeCount?: number
  implicits: string[]
  mods: string[]
  // Older app versions don't send the rest.
  modKinds?: Array<'' | 'crafted' | 'fractured'>
  // 'rune' and 'enchant': PoB 2's (ipc/pob-item.ts).
  // 'vestigial': a Vestigial unique's inherited implicit (trade listings only).
  implicitKinds?: Array<'' | 'crafted' | 'fractured' | 'enchant' | 'rune' | 'vestigial'>
  quality?: number
  armour?: number
  evasion?: number
  energyShield?: number
  ward?: number
  // PoE 2: a sceptre's or body armour's Spirit.
  spirit?: number
  itemLevel?: number
  // PoE 2: "Level 17 Unleash", from "Grants Skill:" (trade listings only).
  grantedSkills?: string[]
  levelReq?: number
  catalystQuality?: number
  corrupted?: boolean
  // Twice corrupted: a trade listing (3.30) or a PoB 2 item.
  twiceCorrupted?: boolean
  // PoB 2's "Sanctified" line.
  sanctified?: boolean
  mirrored?: boolean
  influences?: string[]
  // A Vestigial unique (Timeless Conflict variant).
  vestigial?: boolean
}

export interface PobItemSet {
  title: string
  isActive: boolean
  slots: Array<{ slot: string, item: PobItem }>
  divider?: boolean
}

export interface PobDetails {
  className: string
  ascendClassName: string
  level: number | null
  mainSkill: string
  stats?: PobStats
  statsSet?: string
  pantheonMajor?: string
  pantheonMinor?: string
  notes: string
  notesRaw?: string
  skills: PobSkillGroup[]
  skillSets?: PobSkillSet[]
  trees: PobTreeSpec[]
  itemSets?: PobItemSet[]
}

function dirArg (cfg: PobBuildsWidget) {
  return cfg.buildsDir || undefined
}

// The last build list read (by the PoB builds window or the search palette),
// so the palette can search builds without reading the folder every time.
export const lastBuildList = shallowRef<{ at: number, builds: PobBuildEntry[] } | null>(null)

export const pobApi = {
  list: (cfg: PobBuildsWidget) =>
    (hostRequest('pob-list', { dir: dirArg(cfg) }) as Promise<{ dir: string, builds: PobBuildEntry[] }>),
  read: (cfg: PobBuildsWidget, relPath: string) =>
    (hostRequest('pob-read', { dir: dirArg(cfg), relPath }) as Promise<PobDetails>),
  open: (cfg: PobBuildsWidget, relPath: string) =>
    hostRequest('pob-open', { dir: dirArg(cfg), relPath, pobExe: cfg.pobExe || undefined }),
  show: (cfg: PobBuildsWidget, relPath: string) =>
    hostRequest('pob-show', { dir: dirArg(cfg), relPath }),
  import: async (cfg: PobBuildsWidget, input: string) =>
    hostRequest('pob-import', { dir: dirArg(cfg), input }),
  rename: (cfg: PobBuildsWidget, relPath: string, name: string) =>
    hostRequest('pob-rename', { dir: dirArg(cfg), relPath, name }),
  move: (cfg: PobBuildsWidget, relPath: string, folder: string) =>
    hostRequest('pob-move', { dir: dirArg(cfg), relPath, folder }),
  moveFolder: (cfg: PobBuildsWidget, from: string, to: string) =>
    hostRequest('pob-move-folder', { dir: dirArg(cfg), from, to }),
  duplicate: (cfg: PobBuildsWidget, relPath: string) =>
    hostRequest('pob-duplicate', { dir: dirArg(cfg), relPath }),
  delete: (cfg: PobBuildsWidget, relPath: string) =>
    hostRequest('pob-delete', { dir: dirArg(cfg), relPath }),
  restore: (cfg: PobBuildsWidget, relPath: string, xml: string) =>
    hostRequest('pob-restore', { dir: dirArg(cfg), relPath, xml }),
  saveLive: (cfg: PobBuildsWidget, name: string, xml: string) =>
    hostRequest('pob-live-save', { dir: dirArg(cfg), name, xml })
}

// After a build file moves: every setting that names it follows it. `to` null
// forgets it (deleted). Returns what to put back for Undo.
export function moveBuildRefs (w: PobBuildsWidget, from: string, to: string | null): () => void {
  // Undo puts back only this build's references, so other changes made since stay.
  const at = to ?? from
  const pinAt = w.pinned.indexOf(from)
  const wasActive = w.activeBuild === from
  const chars = Object.entries(w.followChars).filter(([, rel]) => rel === from).map(([c]) => c)
  const before = w.loadouts[from]
  const undo = () => {
    w.pinned = w.pinned.filter(p => p !== at)
    if (pinAt >= 0) w.pinned = [...w.pinned.slice(0, pinAt), from, ...w.pinned.slice(pinAt)]
    if (wasActive && (w.activeBuild === at || w.activeBuild == null)) w.activeBuild = from
    w.followChars = { ...Object.fromEntries(Object.entries(w.followChars).filter(([c, rel]) => !(chars.includes(c) && rel === at))), ...Object.fromEntries(chars.map(c => [c, from])) }
    const rest = Object.fromEntries(Object.entries(w.loadouts).filter(([rel]) => rel !== at))
    w.loadouts = before ? { ...rest, [from]: before } : rest
  }
  w.pinned = to ? w.pinned.map(p => p === from ? to : p) : w.pinned.filter(p => p !== from)
  if (w.activeBuild === from) w.activeBuild = to
  w.followChars = Object.fromEntries(Object.entries(w.followChars)
    .flatMap(([c, rel]) => rel !== from ? [[c, rel]] : to ? [[c, to]] : []))
  const pick = w.loadouts[from]
  const loadouts = Object.fromEntries(Object.entries(w.loadouts).filter(([rel]) => rel !== from))
  w.loadouts = pick && to ? { ...loadouts, [to]: pick } : loadouts
  // The set link and the Trades folder: keyed by the file, so they follow it too.
  const orderAt = (w.buildOrder ?? []).indexOf(from)
  const wasUnlinked = (w.unlinkedSets ?? []).includes(from)
  const folder = w.tradeFolders?.[from]
  const notes = w.myNotes?.[from]
  const moveExtras = (a: string, b: string | null) => {
    // Its place in the order you set.
    if (orderAt >= 0) {
      const rest = (w.buildOrder ?? []).filter(r => r !== a)
      w.buildOrder = b ? [...rest.slice(0, orderAt), b, ...rest.slice(orderAt)] : rest
    }
    if (wasUnlinked) w.unlinkedSets = [...(w.unlinkedSets ?? []).filter(r => r !== a), ...(b ? [b] : [])]
    if (folder != null) {
      const rest = Object.fromEntries(Object.entries(w.tradeFolders ?? {}).filter(([rel]) => rel !== a))
      w.tradeFolders = b ? { ...rest, [b]: folder } : rest
    }
    if (notes != null) {
      const rest = Object.fromEntries(Object.entries(w.myNotes ?? {}).filter(([rel]) => rel !== a))
      w.myNotes = b ? { ...rest, [b]: notes } : rest
    }
  }
  moveExtras(from, to)
  return () => {
    undo()
    moveExtras(at, from)
  }
}

export function buildMatches (b: PobBuildEntry, query: string): boolean {
  const q = query.trim().toLowerCase()
  if (!q) return true
  return [b.name, b.folder, b.className, b.ascendClassName, b.mainSkill]
    .some(f => f.toLowerCase().includes(q))
}

// Pinned first (in pin order), then most recently saved.
export function sortBuilds (builds: PobBuildEntry[], pinned: string[]): PobBuildEntry[] {
  return [...builds].sort((a, b) => {
    const pa = pinned.indexOf(a.relPath)
    const pb = pinned.indexOf(b.relPath)
    if (pa !== -1 || pb !== -1) {
      if (pa === -1) return 1
      if (pb === -1) return -1
      return pa - pb
    }
    return b.mtime - a.mtime
  })
}

export interface BuildGroup {
  // The folder under the builds folder; '' for builds directly in it.
  folder: string
  label: string
  builds: PobBuildEntry[]
}

// Pinned builds first, then a group per folder with the latest saved on top.
export function groupBuilds (builds: PobBuildEntry[], pinned: string[]): BuildGroup[] {
  const sorted = sortBuilds(builds, pinned)
  const pins = sorted.filter(b => pinned.includes(b.relPath))
  const byFolder = new Map<string, PobBuildEntry[]>()
  for (const b of sorted) {
    if (pinned.includes(b.relPath)) continue
    // The top folder: subfolders of a league stay with that league.
    const top = b.folder.split('/')[0]
    byFolder.set(top, [...(byFolder.get(top) ?? []), b])
  }
  const groups = [...byFolder.entries()].map(([folder, list]) => ({ folder, label: folder || 'Other', builds: list }))
  // Sorted by latest save, so each group's first build is its latest.
  groups.sort((a, b) => b.builds[0].mtime - a.builds[0].mtime)
  return pins.length ? [{ folder: PINNED_GROUP, label: 'Pinned', builds: pins }, ...groups] : groups
}

export const PINNED_GROUP = '\0pinned'

export function describe (b: { className: string, ascendClassName: string, level: number | null, mainSkill: string }): string {
  return [
    b.mainSkill,
    b.ascendClassName || b.className,
    b.level != null ? `lvl ${b.level}` : ''
  ].filter(Boolean).join(' · ')
}
