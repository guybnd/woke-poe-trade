// PoE 2's passive tree and ascendancies, read from data/poe2/passive-tree.json
// (built from GGG's export by scripts/build-poe2-tree.mjs, WOKEPOET-801).
// Groundwork for PoE 2 builds (WOKEPOET-735): nothing draws it yet.
//
// PoE 2 only: the file is fetched the first time a PoE 2 tool asks, never in
// PoE 1. Import this module dynamically so PoE 1's startup JS doesn't carry it.
// A new patch only rebuilds the JSON file.
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { isPoe2Data } from '../index'

export type Poe2NodeKind = 'small' | 'notable' | 'keystone' | 'jewel' | 'mastery' | 'start' | 'ascstart'

export interface Poe2TreeNode {
  // GGG's skill hash: the number builds and tree URLs use.
  id: number
  kind: Poe2NodeKind
  name: string
  // Plain text, one mod per line ("Minions deal 10% increased Damage").
  stats: string[]
  icon: string
  // GGG's tree coordinates. Ascendancy nodes sit off the main tree, each
  // ascendancy in its own spot.
  x: number
  y: number
  group: number
  orbit: number
  orbitIndex: number
  // The ascendancy id ("Witch1") for its nodes.
  asc?: string
  // "+5 to any Attribute": the player picks one.
  anyAttribute?: true
  // [str, dex, int] it grants.
  attributes?: [number, number, number]
  // An ascendancy notable that opens a choice, and each option's parent.
  choice?: true
  choiceOf?: number
  // Takes a point only once these nodes are taken (in that ascendancy).
  unlock?: { nodes: number[], asc?: string }
  // The skill it grants (a meta gem, a buff).
  skill?: string
  // Extra passive points it gives.
  passivePoints?: number
  // Points moved from passive to weapon set points (Weapon Master).
  pointsMoved?: { passive: number, weapon: number }
  // Taken with the ascendancy at no point cost.
  free?: true
  // A socket only a jewel opens, with no links of its own.
  sinister?: true
  // A notable only an anoint gives (Delirium's): not on the tree, no links.
  anointOnly?: true
  keystonesInRadius?: number[]
  // The three Distilled Emotions that anoint it ("Liquid Paranoia").
  recipe?: string[]
  flavour?: string[]
  // Linked, but the game draws no line.
  hideLinks?: true
}

export interface Poe2Ascendancy {
  id: string
  // null until GGG names it (ascendancies still to ship).
  name: string | null
  start?: number
  // A variant of another ascendancy (Abyssal Lich of Lich): same nodes and
  // start, with these node ids reading as the override of that id.
  variantOf?: string
  overrides?: Record<string, number>
}

export interface Poe2Class {
  name: string
  str: number
  dex: number
  int: number
  // Two classes share each start (Warrior and Marauder).
  start: number
  // The second class on a start reads some nearby nodes as others: node id ->
  // override id (Witch's "Raw Destruction" where Sorceress has "Raw Power").
  overrides?: Record<string, number>
  ascendancies: Poe2Ascendancy[]
}

export interface Poe2TreeOverride {
  name: string
  stats: string[]
  icon: string
  // Reads like a notable (for lists). The node keeps its own frame.
  notable?: true
  attributes?: [number, number, number]
  skill?: string
}

export interface Poe2TreeFile {
  source: string
  version: string
  bounds: [number, number, number, number]
  classes: Poe2Class[]
  // Jewel socket ids in the game's own order (a build's jewel index points
  // into it). Some are sockets no longer on the tree, kept for the order.
  jewelSlots: number[]
  // Group id -> its centre.
  groups: Record<string, [number, number]>
  nodes: Poe2TreeNode[]
  // [from, to], or drawn as an arc: [from, to, centre x, centre y].
  links: Array<[number, number] | [number, number, number, number]>
  overrides: Record<string, Poe2TreeOverride>
}

export class Poe2PassiveTree {
  private readonly byId = new Map<number, Poe2TreeNode>()
  private readonly adjacent = new Map<number, number[]>()
  private readonly ascById = new Map<string, { cls: Poe2Class, asc: Poe2Ascendancy }>()

  constructor (readonly file: Poe2TreeFile) {
    for (const n of file.nodes) { this.byId.set(n.id, n); this.adjacent.set(n.id, []) }
    for (const [a, b] of file.links) {
      // Links between the main tree and an ascendancy are for drawing (a class
      // start to its ascendancy starts) or one way (Pathfinder's Path of the
      // Warrior opens that start's nodes): points never flow along them.
      if ((this.byId.get(a)?.asc == null) !== (this.byId.get(b)?.asc == null)) continue
      this.adjacent.get(a)?.push(b)
      this.adjacent.get(b)?.push(a)
    }
    for (const cls of file.classes) for (const asc of cls.ascendancies) this.ascById.set(asc.id, { cls, asc })
  }

  get version () { return this.file.version }
  get classes () { return this.file.classes }
  get jewelSlots () { return this.file.jewelSlots }
  get nodeCount () { return this.byId.size }

  node (id: number): Poe2TreeNode | undefined { return this.byId.get(id) }

  // The node as a class (and ascendancy, by id or name) reads it: Witch swaps some of the
  // nodes she shares with Sorceress, and Abyssal Lich some of Lich's.
  nodeIn (id: number, className: string, ascendancy?: string): Poe2TreeNode | undefined {
    const node = this.byId.get(id)
    if (!node) return undefined
    const swap = (n: Poe2TreeNode, overrideId: number | undefined): Poe2TreeNode => {
      const o = overrideId != null ? this.file.overrides[overrideId] : undefined
      if (!o) return n
      const out: Poe2TreeNode = { ...n, name: o.name, stats: o.stats, icon: o.icon || n.icon }
      if (o.attributes) out.attributes = o.attributes; else delete out.attributes
      if (o.skill) out.skill = o.skill; else delete out.skill
      return out
    }
    const byClass = swap(node, this.class(className)?.overrides?.[id])
    return ascendancy != null ? swap(byClass, this.ascendancy(ascendancy)?.asc.overrides?.[id]) : byClass
  }

  // Linked nodes, both ways.
  neighbours (id: number): readonly number[] { return this.adjacent.get(id) ?? [] }

  // By name, any case ("monk").
  class (name: string): Poe2Class | undefined {
    const lower = name.toLowerCase()
    return this.file.classes.find(c => c.name.toLowerCase() === lower)
  }

  // By id ("Monk3") or by name ("Acolyte of Chayula"), with its class.
  ascendancy (idOrName: string): { cls: Poe2Class, asc: Poe2Ascendancy } | undefined {
    const byId = this.ascById.get(idOrName)
    if (byId) return byId
    const lower = idOrName.toLowerCase()
    for (const found of this.ascById.values()) if (found.asc.name?.toLowerCase() === lower) return found
    return undefined
  }

  // The ascendancy's nodes (a variant's are its base's), start first.
  ascendancyNodes (id: string): Poe2TreeNode[] {
    const base = this.ascById.get(id)?.asc.variantOf ?? id
    return this.file.nodes
      .filter(n => n.asc === base)
      .sort((a, b) => Number(b.kind === 'ascstart') - Number(a.kind === 'ascstart'))
  }

  // The main tree's start node for a class.
  classStart (name: string): Poe2TreeNode | undefined {
    const c = this.class(name)
    return c ? this.byId.get(c.start) : undefined
  }
}

let loading: Promise<Poe2TreeFile> | null = null
onSharedDataChange(() => { loading = null })

// The tree's file, fetched once. Rejects in PoE 1, and on a failed fetch (the
// next call tries again). Ctrl+Space reads the file alone, so the bundle
// leaves the Poe2PassiveTree class out until builds use it.
export function loadPoe2PassiveTreeFile (): Promise<Poe2TreeFile> {
  if (!isPoe2Data()) return Promise.reject(new Error('The PoE 2 passive tree is only loaded in PoE 2'))
  if (!loading) {
    loading = fetch(dataFileUrl('poe2/passive-tree.json'))
      .then(r => {
        if (!r.ok) throw new Error(`passive-tree.json: HTTP ${r.status}`)
        return r.json() as Promise<Poe2TreeFile>
      })
      .catch(e => { loading = null; throw e })
  }
  return loading
}

let tree: Poe2PassiveTree | null = null

// The tree with its lookups, built once from the file.
export async function loadPoe2PassiveTree (): Promise<Poe2PassiveTree> {
  const file = await loadPoe2PassiveTreeFile()
  if (tree?.file !== file) tree = new Poe2PassiveTree(file)
  return tree
}
