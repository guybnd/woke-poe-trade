// Finds the filter block(s) that decide how an item drops.
//
// Each condition evaluates to true, false or unknown (the copy can't tell, e.g.
// DropLevel of an unknown base). Blocks are walked in file order like the
// game does: the first fully matching block without `Continue` wins, and
// `Continue` blocks before it layer their style underneath.
import type { FilterAction, FilterBlock, FilterCondition, FilterDoc } from './parse'
import type { ItemFacts } from './item-facts'

export type Tri = true | false | null

export interface ConditionResult {
  condition: FilterCondition
  result: Tri
}

export interface BlockMatch {
  block: FilterBlock
  result: Tri
  conditions: ConditionResult[]
}

export interface MatchResult {
  // The block that decides visibility (null: no rule matched, item shows by default).
  final: BlockMatch | null
  // Continue blocks that matched before `final`, in order.
  layers: BlockMatch[]
  // Blocks before `final` the item might match (unknown conditions).
  uncertain: BlockMatch[]
  // Merged actions as the game would apply them.
  actions: FilterAction[]
  visibility: 'Show' | 'Hide' | 'Minimal'
}

const RARITY_ORDER = ['Normal', 'Magic', 'Rare', 'Unique']

function compareNum (op: string, actual: number, expected: number): boolean {
  switch (op) {
    case '<': return actual < expected
    case '<=': return actual <= expected
    case '>': return actual > expected
    case '>=': return actual >= expected
    case '!=': case '!': return actual !== expected
    default: return actual === expected
  }
}

// Parsed once per value list (lists are replaced, never changed in place).
const numberLists = new WeakMap<string[], number[]>()

export function numeric (c: FilterCondition, actual: number | undefined): Tri {
  if (actual == null) return null
  let values = numberLists.get(c.values)
  if (!values) numberLists.set(c.values, values = c.values.map(Number).filter(v => !Number.isNaN(v)))
  if (!values.length) return null
  if (c.op === '!=' || c.op === '!') return values.every(v => actual !== v)
  return values.some(v => compareNum(c.op, actual, v))
}

export function bool (c: FilterCondition, actual: boolean | undefined): Tri {
  if (actual == null) return null
  const want = (c.values[0] ?? 'True').toLowerCase() === 'true'
  const negate = c.op === '!=' || c.op === '!'
  return (actual === want) !== negate
}

// String lists: `==` is an exact match, no operator is a substring match.
function strings (c: FilterCondition, actual: string | string[] | undefined): Tri {
  if (actual == null) return null
  const list = Array.isArray(actual) ? actual : [actual]
  // With a count (`HasExplicitMod <2 "A" "B"`) the operator is for the count:
  // how many of the item's mods match any name, as the game counts it
  // (NeverSink's 8-mod rule is `HasExplicitMod >=7 "a" "e" "i" "o" "u" "y"`).
  if (c.count != null) {
    const hits = list.filter(a => c.values.some(v => a.includes(v))).length
    return compareNum(c.op || '>=', hits, c.count)
  }
  const exact = c.op === '=='
  const hits = c.values.filter(v => list.some(a => exact ? a === v : a.includes(v))).length
  if (c.op === '!=' || c.op === '!') return hits === 0
  return hits > 0
}

function rarity (c: FilterCondition, actual: string | undefined): Tri {
  if (!actual) return null
  const a = RARITY_ORDER.indexOf(actual)
  if (c.op === '' || c.op === '=' || c.op === '==') return c.values.includes(actual)
  if (c.op === '!=' || c.op === '!') return !c.values.includes(actual)
  return c.values.some(v => compareNum(c.op, a, RARITY_ORDER.indexOf(v)))
}

// `Sockets >= 5`, `Sockets >= 6RGB`, `SocketGroup >= 5GGG`.
function sockets (c: FilterCondition, groups: string[] | undefined, linkedOnly: boolean): Tri {
  const g = groups ?? []
  return c.values.some(v => {
    const m = /^(\d*)([RGBWAD]*)$/i.exec(v)
    if (!m) return false
    const n = m[1] ? Number(m[1]) : null
    const colours = m[2].toUpperCase()
    const pools = linkedOnly ? (g.length ? g : ['']) : [g.join('')]
    return pools.some(pool => {
      if (n != null && !compareNum(c.op, pool.length, n)) return false
      for (const ch of new Set(colours)) {
        const need = [...colours].filter(x => x === ch).length
        if ([...pool].filter(x => x === ch).length < need) return false
      }
      return true
    })
  })
}

function influence (c: FilterCondition, actual: string[]): Tri {
  if (c.values.includes('None')) return actual.length === 0
  if (c.op === '==') return c.values.every(v => actual.includes(v))
  return c.values.some(v => actual.includes(v))
}

function linkedSockets (groups: string[] | undefined): number {
  if (!groups) return 0
  return Math.max(0, ...groups.map(g => g.length > 1 ? g.length : 0))
}

// A condition on something only maps or gems have: any other item fails it,
// where a map or gem whose copy can't tell stays unknown.
function only (c: FilterCondition, applies: boolean | null, actual: number | undefined): Tri {
  return applies === false ? false : numeric(c, actual)
}

// BaseType lists run to hundreds of names, and a walk asks every one of them.
// Keyed by the list: an edit replaces it, so a set never goes stale.
const baseSets = new WeakMap<string[], Set<string>>()

function isBase (c: FilterCondition, base: string | undefined): Tri {
  if (base == null) return null
  let set = baseSets.get(c.values)
  if (!set) baseSets.set(c.values, set = new Set(c.values))
  return set.has(base)
}

export function evalCondition (c: FilterCondition, item: ItemFacts): Tri {
  const cls = item.itemClass
  switch (c.key) {
    case 'Class': return strings(c, item.itemClass)
    case 'BaseType': {
      const base = item.filterBase ?? item.baseType
      return c.op === '==' && c.count == null ? isBase(c, base) : strings(c, base)
    }
    case 'Rarity': return rarity(c, item.rarity)
    case 'ItemLevel': return numeric(c, item.itemLevel)
    case 'DropLevel': return numeric(c, item.dropLevel)
    case 'Quality': return numeric(c, item.quality)
    case 'AreaLevel': return numeric(c, item.areaLevel)
    case 'MapTier': return only(c, cls == null ? null : cls === 'Maps', item.mapTier)
    case 'GemLevel': return only(c, cls == null ? null : /Gem/.test(cls), item.gemLevel)
    case 'StackSize': return numeric(c, item.stackSize ?? 1)
    case 'Width': return numeric(c, item.width)
    case 'Height': return numeric(c, item.height)
    case 'MemoryStrands': return numeric(c, item.memoryStrands)
    case 'CorruptedMods': return numeric(c, item.corruptedMods)
    case 'EnchantmentPassiveNum': return numeric(c, item.enchantmentPassiveNum ?? (item.enchantments ? 0 : undefined))
    // PoE 2 (item-facts.ts poe2Facts): sockets by count, no links or colours.
    case 'LinkedSockets': return item.socketCount != null ? null : numeric(c, linkedSockets(item.socketGroups))
    case 'Sockets': return item.socketCount != null ? numeric(c, item.socketCount) : sockets(c, item.socketGroups, false)
    case 'WaystoneTier': return item.itemClass != null && item.itemClass !== 'Waystones' ? false : numeric(c, item.waystoneTier)
    case 'TwiceCorrupted': return bool(c, item.twiceCorrupted)
    // Only a corrupted unique can be either; an uncorrupted one is neither.
    case 'IsVaalUnique': return (item.rarity != null && item.rarity !== 'Unique') || item.corrupted === false ? bool(c, false) : bool(c, item.vaalUnique)
    case 'HasVaalUniqueMod': return (item.rarity != null && item.rarity !== 'Unique') || item.corrupted === false ? bool(c, false) : bool(c, item.vaalUniqueMod)
    case 'BaseArmour': return numeric(c, item.baseArmour)
    case 'BaseEvasion': return numeric(c, item.baseEvasion)
    case 'BaseEnergyShield': return numeric(c, item.baseEnergyShield)
    case 'SocketGroup': return item.socketCount != null ? null : sockets(c, item.socketGroups, true)
    case 'Identified': return bool(c, item.identified)
    case 'Corrupted': return bool(c, item.corrupted)
    case 'Mirrored': return bool(c, item.mirrored)
    case 'FracturedItem': return bool(c, item.fractured)
    case 'SynthesisedItem': return bool(c, item.synthesised)
    case 'Replica': return bool(c, item.replica)
    case 'Foulborn': return bool(c, item.foulborn)
    case 'Fated': return bool(c, item.fated)
    case 'Vestigial': return bool(c, item.vestigial)
    case 'TransfiguredGem': return bool(c, item.transfigured)
    case 'BlightedMap': return bool(c, item.blightedMap)
    case 'Imbued': return bool(c, item.imbued)
    case 'ZanaMemory': return bool(c, item.zanaMemory)
    case 'Exceptional': return bool(c, item.exceptional)
    case 'ShaperItem': return bool(c, item.influences.includes('Shaper'))
    case 'ElderItem': return bool(c, item.influences.includes('Elder'))
    case 'HasCruciblePassiveTree': return bool(c, item.crucibleTree)
    case 'UberBlightedMap': return bool(c, item.uberBlightedMap)
    case 'AnyEnchantment': return bool(c, item.anyEnchantment)
    case 'HasImplicitMod': return bool(c, item.hasImplicitMod)
    case 'HasSearingExarchImplicit': return numeric(c, item.exarchTier)
    case 'HasEaterOfWorldsImplicit': return numeric(c, item.eaterTier)
    // Identified gear has no drop tier: it never meets `>= N` (as presets assume).
    case 'UnidentifiedItemTier': return numeric(c, item.identified === true ? 0 : item.unidentifiedItemTier)
    case 'HasInfluence': return influence(c, item.influences)
    // An unidentified item shows no mods, so counts see none: "=0" passes.
    case 'HasExplicitMod': return strings(c, item.identified === false ? [] : item.explicitModNames)
    case 'HasEnchantment': return strings(c, item.enchantments)
    case 'EnchantmentPassiveNode': return strings(c, item.enchantPassiveNodes)
    default: return null
  }
}

// A preset's condition on something the copy can't show counts as met.
function evalMet (c: FilterCondition, item: ItemFacts): Tri {
  const r = evalCondition(c, item)
  return r === null && c.assumeMet === true ? true : r
}

export function evalBlock (block: FilterBlock, item: ItemFacts): BlockMatch {
  return evalBlockWith(block, c => evalMet(c, item))
}

// Every condition's result and the block's: false if any fails, else unknown
// if any is unknown. Shared with PoE 2's matcher (poe2/match.ts).
export function evalBlockWith (block: FilterBlock, evalOne: (c: FilterCondition) => Tri): BlockMatch {
  const conditions = block.conditions.map(condition => ({ condition, result: evalOne(condition) }))
  let result: Tri = true
  for (const c of conditions) {
    if (c.result === false) { result = false; break }
    if (c.result === null) result = null
  }
  return { block, result, conditions }
}

// Later actions replace earlier ones of the same kind.
function mergeActions (base: FilterAction[], top: FilterAction[]): FilterAction[] {
  const out = base.filter(a => !top.some(t => t.key === a.key))
  return [...out, ...top]
}

// `brief`: stops at the first failed condition, for walks that only want the
// outcome. A block that fails then lists fewer condition results.
function evalBlockBrief (block: FilterBlock, item: ItemFacts): BlockMatch {
  let result: Tri = true
  for (const condition of block.conditions) {
    const r = evalMet(condition, item)
    if (r === false) return { block, result: false, conditions: [] }
    if (r === null) result = null
  }
  return { block, result, conditions: [] }
}

// Same rule, by its tags: untagged rules can't be told apart this way.
export function sameRule (a: MatchResult, b: MatchResult): boolean {
  const x = a.final?.block
  const y = b.final?.block
  return (x?.type ?? null) === (y?.type ?? null) && (x?.tier ?? null) === (y?.tier ?? null)
}

// What you'd see on the ground: shown or hidden, and the look and sound.
const actionsKey = (m: MatchResult) => JSON.stringify(m.actions.map(x => [x.key, x.args]).sort((p, q) => p[0] < q[0] ? -1 : p[0] > q[0] ? 1 : 0))
export function sameOutcome (a: MatchResult, b: MatchResult): boolean {
  return a.visibility === b.visibility && sameRule(a, b) && actionsKey(a) === actionsKey(b)
}

// For walking many items through one filter (the safety net checks every
// priced base, on every rebuild): a rule whose exact BaseType list leaves out
// the item's base can never take it, so each base only walks the rules that
// could. Same results as matchItem on the whole doc, in about half the time.
// The doc must not change while the returned function is in use.
export function byBase (doc: FilterDoc): (item: ItemFacts) => FilterDoc {
  const open: number[] = []
  const named = new Map<string, number[]>()
  doc.blocks.forEach((b, i) => {
    if (b.disabled) return
    const list = b.conditions.find(c => c.key === 'BaseType' && c.op === '==' && c.count == null)
    if (!list) { open.push(i); return }
    for (const v of new Set(list.values)) {
      const at = named.get(v)
      if (at) at.push(i)
      else named.set(v, [i])
    }
  })
  const views = new Map<string, FilterDoc>()
  return item => {
    const base = item.filterBase ?? item.baseType
    // An unknown base leaves every exact list unknown, not false.
    if (base == null) return doc
    let view = views.get(base)
    if (!view) {
      const mine = named.get(base) ?? []
      const order: number[] = []
      let i = 0
      let j = 0
      while (i < open.length || j < mine.length) {
        if (j >= mine.length || (i < open.length && open[i] < mine[j])) order.push(open[i++])
        else order.push(mine[j++])
      }
      view = { ...doc, blocks: order.map(k => doc.blocks[k]) }
      views.set(base, view)
    }
    return view
  }
}

// Walking every block for every item is what made the editor slow: a
// NeverSink copy has ~4800 blocks, and the Preview, Equipment and Gear tabs
// run hundreds of items through it. A doc marked settled (the store's
// finished filter: nothing changes it after compose) is indexed, and a walk
// only visits blocks that could take the item:
// - a block with an exact BaseType list only for the bases on it;
// - any other block only for the item classes and rarities its Class and
//   Rarity conditions don't rule out (asked once per class and rarity).
// A skipped block is one whose conditions would come out false, so the
// result is the same as walking them all. As a guard, the index is checked
// against the doc's blocks, conditions and the lists it read once per stretch
// of synchronous work (checking ~4800 blocks costs more than a walk), and
// rebuilt if anything was replaced. Docs still being built (compose changes
// a doc and walks it again in one run) aren't settled and walk every block.
const GATE_KEYS = new Set(['Class', 'Rarity'])
const readByIndex = (c: FilterCondition) => c.key === 'BaseType' || GATE_KEYS.has(c.key)

interface DocIndex {
  blocks: FilterBlock[]
  // What was read, flat for a fast check: each block, its disabled flag and
  // condition list, then every condition (and the values and op of those the
  // index read), block after block.
  seenBlocks: FilterBlock[]
  seenDisabled: boolean[]
  seenLists: FilterCondition[][]
  seenConds: FilterCondition[]
  seenValues: Array<string[] | null>
  seenOps: Array<string | null>
  // Blocks without an exact BaseType list, by position.
  open: number[]
  named: Map<string, number[]>
  // Open blocks left for one class + rarity.
  gated: Map<string, number[]>
  // The blocks one base + class + rarity walks, in file order.
  walks: Map<string, FilterBlock[]>
}

const exactList = (b: FilterBlock) => b.conditions.find(c => c.key === 'BaseType' && c.op === '==' && c.count == null)

function buildIndex (doc: FilterDoc): DocIndex {
  const ix: DocIndex = {
    blocks: doc.blocks,
    seenBlocks: [],
    seenDisabled: [],
    seenLists: [],
    seenConds: [],
    seenValues: [],
    seenOps: [],
    open: [],
    named: new Map(),
    gated: new Map(),
    walks: new Map()
  }
  doc.blocks.forEach((b, i) => {
    ix.seenBlocks.push(b)
    ix.seenDisabled.push(b.disabled)
    ix.seenLists.push(b.conditions)
    for (const c of b.conditions) {
      const read = readByIndex(c)
      ix.seenConds.push(c)
      ix.seenValues.push(read ? c.values : null)
      ix.seenOps.push(read ? c.op : null)
    }
    if (b.disabled) return
    const list = exactList(b)
    if (!list) { ix.open.push(i); return }
    for (const v of new Set(list.values)) {
      const at = ix.named.get(v)
      if (at) at.push(i)
      else ix.named.set(v, [i])
    }
  })
  return ix
}

function indexValid (ix: DocIndex, doc: FilterDoc): boolean {
  const blocks = doc.blocks
  const n = blocks.length
  if (ix.blocks !== blocks || ix.seenBlocks.length !== n) return false
  let k = 0
  for (let i = 0; i < n; i++) {
    const b = blocks[i]
    if (b !== ix.seenBlocks[i] || b.disabled !== ix.seenDisabled[i]) return false
    const list = b.conditions
    if (list !== ix.seenLists[i]) return false
    for (let j = 0; j < list.length; j++, k++) {
      const c = list[j]
      if (c !== ix.seenConds[k]) return false
      const values = ix.seenValues[k]
      if (values !== null ? (c.values !== values || c.op !== ix.seenOps[k]) : readByIndex(c)) return false
    }
  }
  return k === ix.seenConds.length
}

const settled = new WeakSet<FilterDoc>()
const indexes = new WeakMap<FilterDoc, DocIndex>()
let checked = new WeakSet<DocIndex>()
let resetQueued = false

// Marks a finished doc that nothing will change: matchItem indexes it.
export function settleDoc<T extends FilterDoc | null> (doc: T): T {
  if (doc) settled.add(doc)
  return doc
}

function freshIndex (doc: FilterDoc): DocIndex {
  let ix = indexes.get(doc)
  if (ix && checked.has(ix)) return ix
  if (!ix || !indexValid(ix, doc)) indexes.set(doc, ix = buildIndex(doc))
  checked.add(ix)
  if (!resetQueued) {
    resetQueued = true
    queueMicrotask(() => { checked = new WeakSet(); resetQueued = false })
  }
  return ix
}

function walkFor (doc: FilterDoc, item: ItemFacts): FilterBlock[] {
  const base = item.filterBase ?? item.baseType
  // An unknown base leaves every exact list unknown, not false.
  if (base == null) return doc.blocks
  if (!settled.has(doc)) return doc.blocks
  const ix = freshIndex(doc)
  // An unknown class leaves Class conditions unknown, where '' fails them.
  const gateKey = `${item.itemClass === undefined ? '\u0000' : item.itemClass}\u0001${item.rarity ?? ''}`
  const walkKey = `${base}\u0002${gateKey}`
  const walk = ix.walks.get(walkKey)
  if (walk) return walk
  let gated = ix.gated.get(gateKey)
  if (!gated) {
    // Only the class and rarity matter to these conditions.
    const probe = { itemClass: item.itemClass, rarity: item.rarity } as ItemFacts
    gated = ix.open.filter(i => !doc.blocks[i].conditions.some(c => GATE_KEYS.has(c.key) && evalCondition(c, probe) === false))
    ix.gated.set(gateKey, gated)
  }
  const mine = ix.named.get(base) ?? []
  const order: FilterBlock[] = []
  let i = 0
  let j = 0
  while (i < gated.length || j < mine.length) {
    if (j >= mine.length || (i < gated.length && gated[i] < mine[j])) order.push(doc.blocks[gated[i++]])
    else order.push(doc.blocks[mine[j++]])
  }
  ix.walks.set(walkKey, order)
  return order
}

export function matchItem (doc: FilterDoc, item: ItemFacts, opts: { brief?: boolean } = {}): MatchResult {
  // Most blocks fail: the brief check stops at their first false condition,
  // and only a block that may take the item gets every condition's result.
  return walkBlocks(walkFor(doc, item), block => {
    const m = evalBlockBrief(block, item)
    return m.result === false || opts.brief ? m : evalBlock(block, item)
  })
}

// matchItem with another game's conditions (PoE 2's matchItem2): the same
// index for settled docs, and the same brief check first. `evalOne` must
// answer Class, Rarity and exact BaseType lists as evalCondition does, which
// is what the index relies on to skip blocks.
export function matchItemWith (doc: FilterDoc, item: ItemFacts, evalOne: (c: FilterCondition) => Tri): MatchResult {
  return walkBlocks(walkFor(doc, item), block => {
    for (const c of block.conditions) {
      if (evalOne(c) === false) return { block, result: false, conditions: [] }
    }
    return evalBlockWith(block, evalOne)
  })
}

// Walks blocks as the game does: the first block that takes the item wins,
// Continue blocks on the way add their look. `check` gives each block's match.
// Shared with PoE 2's matcher (poe2/match.ts).
export function walkBlocks (blocks: Iterable<FilterBlock>, check: (block: FilterBlock) => BlockMatch): MatchResult {
  const layers: BlockMatch[] = []
  const uncertain: BlockMatch[] = []
  let actions: FilterAction[] = []
  let visibility: MatchResult['visibility'] = 'Show'
  for (const block of blocks) {
    if (block.disabled) continue
    const m = check(block)
    if (m.result === false) continue
    if (m.result === null) {
      // Continue blocks only layer style, so they can't steal the item.
      if (!block.continue) uncertain.push(m)
      continue
    }
    actions = mergeActions(actions, block.actions)
    visibility = block.visibility
    if (block.continue) {
      layers.push(m)
      continue
    }
    return { final: m, layers, uncertain, actions, visibility }
  }
  // Ran off the end: the last Continue block (if any) decides.
  const last = layers.pop() ?? null
  return { final: last, layers, uncertain, actions, visibility }
}
