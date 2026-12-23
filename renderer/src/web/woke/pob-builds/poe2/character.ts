// PoE 2's Character tab: your character is the build Path of Building (PoE 2)
// imported from it. pathofexile.com's character pages list only PoE 1
// characters, and PoE 2's are read only through GGG's OAuth API, which needs
// an app GGG registers. PoB 2 is signed in to it: its Import tab writes the
// character's gear, skills and tree into a build, tagged with the sha1 of the
// character's name (<Import lastCharacterHash>). That build stands in for the
// read, matched against the character Client.txt names. Loads as its own chunk,
// only in PoE 2.
import { computed, shallowRef } from 'vue'
import type { Ref } from 'vue'
import { AppConfig } from '@/web/Config'
import { CAMPAIGN_TYPE } from '../../campaign/widget'
import type { CampaignWidget } from '../../campaign/widget'
import { lastBuildList, pobApi } from '../widget'
import type { LoadoutPick, PobBuildEntry, PobBuildsWidget, PobDetails, PobTreeSpec } from '../widget'
import { loadoutOf, orderedGems } from '../build-model'
import { CHARACTER_TREE, gearDiff, gemDiff, jewelDiff, poe2CharacterTree } from '../character'
import type { CharacterDiff, CharacterGemGroup } from '../character'
import { loadPassiveTree, treeDiff } from '../passive-tree'
import { passiveIds } from '../passive-ids'
import type { TreeNode } from '../passive-tree'

export interface Poe2Character {
  // From Client.txt; '' when it hasn't named one (then the newest import).
  name: string
  entry: PobBuildEntry
  details: PobDetails
}

export const poe2Character = shallowRef<Poe2Character | null>(null)
export const poe2CharacterState = shallowRef<{ pending: boolean, error: string, looked: boolean }>({ pending: false, error: '', looked: false })

// The character Client.txt last named in PoE 2 (the Campaign tool's PoE 2 part).
export function poe2CharName (): string {
  return AppConfig<CampaignWidget>(CAMPAIGN_TYPE)?.poe2?.state.charName ?? ''
}

export async function sha1Hex (text: string): Promise<string> {
  const buf = await crypto.subtle.digest('SHA-1', new TextEncoder().encode(text))
  return [...new Uint8Array(buf)].map(b => b.toString(16).padStart(2, '0')).join('')
}

// Every build PoB imported from that character (hash null: from any), best
// first. PoB keeps the tag on every later save, so a plan saved from the
// import carries it too: the one you picked first, then a file named after
// the character, then the newest.
export function importCandidates (builds: PobBuildEntry[], hash: string | null, name: string, picked?: string): PobBuildEntry[] {
  const n = name.toLowerCase()
  const rank = (b: PobBuildEntry) => (b.relPath === picked ? 0 : 2) + (n && b.name.toLowerCase().includes(n) ? 0 : 1)
  return builds.filter(b => b.importHash && (!hash || b.importHash === hash))
    .sort((a, b) => rank(a) - rank(b) || b.mtime - a.mtime)
}
export function findImport (builds: PobBuildEntry[], hash: string | null, name = '', picked?: string): PobBuildEntry | null {
  return importCandidates(builds, hash, name, picked)[0] ?? null
}

// The other builds that could be your character, for the tab's picker.
export const poe2CharacterCandidates = shallowRef<PobBuildEntry[]>([])

// Looks the builds folder over again (it's PoB that saves a new import).
let latest = 0
export async function lookForCharacter (cfg: PobBuildsWidget): Promise<void> {
  const ask = ++latest
  poe2CharacterState.value = { ...poe2CharacterState.value, pending: true, error: '' }
  try {
    const name = poe2CharName()
    const [list, hash] = await Promise.all([pobApi.list(cfg), name ? sha1Hex(name) : Promise.resolve(null)])
    lastBuildList.value = { at: Date.now(), builds: list.builds }
    const all = importCandidates(list.builds, hash, name, cfg.poe2CharacterBuild)
    const entry = all[0] ?? null
    const prev = poe2Character.value
    let next: Poe2Character | null = null
    if (entry) {
      // The same file unchanged keeps its object, so nothing recalculates.
      next = prev && prev.entry.relPath === entry.relPath && prev.entry.mtime === entry.mtime && prev.name === name
        ? prev
        : { name, entry, details: await pobApi.read(cfg, entry.relPath) }
    }
    if (ask !== latest) return
    poe2Character.value = next
    poe2CharacterCandidates.value = all
    poe2CharacterTree.value = next ? poe2CharacterTreeSpec(next) : null
    poe2CharacterState.value = { pending: false, error: '', looked: true }
  } catch (e) {
    if (ask !== latest) return
    poe2CharacterState.value = { pending: false, error: (e as Error).message, looked: true }
  }
}

// The import's gear, skills and tree as PoB has them active.
function importLoadout (d: PobDetails) {
  const items = d.itemSets?.find(s => s.isActive && !s.divider) ?? d.itemSets?.find(s => !s.divider)
  const tree = d.trees.find(t => t.isActive && !t.divider) ?? d.trees.find(t => !t.divider) ?? null
  const gems: CharacterGemGroup[] = d.skills.filter(g => g.enabled).map(g => ({
    slot: g.slot,
    gems: orderedGems(g).filter(x => x.name && x.enabled !== false).map(x => ({
      name: x.name, level: x.level, quality: x.quality, support: x.support === true, colour: ''
    }))
  })).filter(g => g.gems.length)
  return { gear: items?.slots ?? [], gems, tree }
}

// The character's tree as a tree window set, to compare with the build's.
export function poe2CharacterTreeSpec (c: Poe2Character): PobTreeSpec | null {
  const t = importLoadout(c.details).tree
  return t ? { ...t, title: CHARACTER_TREE, isActive: false } : null
}

// The build (as picked) against the import, as PoE 1's Character tab shows it.
export function poe2CharacterDiff (c: Poe2Character, d: PobDetails, nodes: Map<number, TreeNode> | null, pick?: LoadoutPick): CharacterDiff {
  const mine = importLoadout(c.details)
  const l = loadoutOf(d, null, null, pick)
  const gear = gearDiff(l.itemSet?.item.slots ?? [], mine.gear)
  const gems = gemDiff(l.skillSet?.item.groups ?? d.skills, mine.gems)
  const treeSpec = l.tree ?? d.trees.find(t => t.isActive) ?? null
  // Jewels by socket node: the import's sockets stand in for the read's slots.
  const sockets = mine.tree?.sockets ?? []
  // Every socket either side uses, so the build's jewels show as missing
  // on a character without any.
  const slots = [...new Set([...sockets.map(s => s.node), ...(treeSpec?.sockets ?? []).map(s => s.node)])]
  const at = new Map(slots.map((node, x) => [node, x]))
  return {
    gear,
    gearOff: gear.filter(r => r.state === 'differs' || r.state === 'missing').length,
    gems,
    gemsMissing: gems.reduce((n, g) => n + g.gems.filter(x => !x.have).length, 0),
    tree: treeSpec?.nodes && mine.tree?.nodes ? treeDiff(nodes, passiveIds(mine.tree), passiveIds(treeSpec), { className: d.className, ascendancy: treeSpec.ascendancy }) : null,
    treeTitle: treeSpec?.title ?? null,
    jewels: jewelDiff(treeSpec?.sockets ?? [], sockets.map(s => ({ x: at.get(s.node)!, item: s.item })), slots, nodes, treeSpec?.nodes)
  }
}

const nodes = shallowRef<Map<number, TreeNode> | null>(null)
let nodesLoading = false
export function poe2TreeNodes (): Ref<Map<number, TreeNode> | null> {
  if (!nodes.value && !nodesLoading) {
    nodesLoading = true
    loadPassiveTree().then((n) => { nodes.value = n }, () => {}).finally(() => { nodesLoading = false })
  }
  return nodes
}

export function usePoe2CharacterDiff (details: Ref<PobDetails | null>, pick: Ref<LoadoutPick | undefined>, relPath: Ref<string | undefined>) {
  const n = poe2TreeNodes()
  return computed(() => {
    const c = poe2Character.value
    // The import itself has nothing to compare with.
    if (!c || !details.value || c.entry.relPath === relPath.value) return null
    return poe2CharacterDiff(c, details.value, n.value, pick.value)
  })
}

// Resists and attributes, from what PoB worked out for the import (you) and
// for the build (with its gear), and the attributes the build asks for that
// you don't have yet. null when either file has no saved stats.
export const POE2_RESISTS = ['Fire', 'Cold', 'Lightning', 'Chaos'] as const
export const POE2_ATTRIBUTES = [['Str', 'Strength'], ['Dex', 'Dexterity'], ['Int', 'Intelligence']] as const
export type Poe2Resist = typeof POE2_RESISTS[number]
export interface Poe2Side { res: Record<Poe2Resist, number>, over: Record<Poe2Resist, number>, attr: Record<'Str' | 'Dex' | 'Int', number> }
export interface Poe2Defences { now: Poe2Side, withBuild: Poe2Side | null, needs: Array<{ attr: string, need: number, have: number }> }

function sideOf (s: PobDetails['stats']): Poe2Side | null {
  if (!s || s.FireResist == null) return null
  const res = {} as Record<Poe2Resist, number>
  const over = {} as Record<Poe2Resist, number>
  for (const r of POE2_RESISTS) {
    res[r] = s[`${r}Resist`] ?? 0
    over[r] = s[`${r}ResistOverCap`] ?? 0
  }
  return { res, over, attr: { Str: s.Str ?? 0, Dex: s.Dex ?? 0, Int: s.Int ?? 0 } }
}

export function poe2Defences (c: Poe2Character, d: PobDetails): Poe2Defences | null {
  const now = sideOf(c.details.stats)
  if (!now) return null
  const needs: Poe2Defences['needs'] = []
  // An import PoB saved no attributes for has nothing to compare.
  if (c.details.stats?.Str != null) {
    for (const [k, name] of POE2_ATTRIBUTES) {
      const need = d.stats?.[`Req${k}`] ?? 0
      if (need > now.attr[k]) needs.push({ attr: name, need, have: now.attr[k] })
    }
  }
  return { now, withBuild: sideOf(d.stats), needs }
}
