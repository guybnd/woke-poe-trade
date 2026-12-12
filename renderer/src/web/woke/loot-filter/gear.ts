// The Gear page: one table instead of NeverSink's tiered gear and
// over-quality matrices. Rows are your build's bases, NeverSink's three base
// ranks and every other base; columns are magic and rare; each cell is the
// lowest 3.30 drop tier (UnidentifiedItemTier) that shows. Bases can move
// between ranks once, for every tier at once, or to Never.
//
// While the page is off nothing changes. Switched on, NeverSink's rank and
// any-base rules in gear->tiered (and its over-quality rules, when that table
// is on) are commented out and rules built from the table take their place,
// with NeverSink's own looks (your restyles included) for each rank and tier.
import { isPoe2Loot } from './loot-game'
import { baseRankTable } from './base-ranks'
import type { FilterAction, FilterBlock, FilterCondition, FilterDoc } from './parse'
import { applyStyle, isPatch } from './edits'
import type { StylePatch } from './edits'

export const GEAR_TYPE = 'woke->gear'

export type GearRow = 'build' | 'exotic' | 'r1' | 'r2' | 'r3' | 'any'
export type Rank = 'r1' | 'r2' | 'r3'
export type Lane = Rank | 'none' | 'never'
export type GearRarity = 'magic' | 'rare'

export const GEAR_ROWS: GearRow[] = ['build', 'exotic', 'r1', 'r2', 'r3', 'any']
// Over-quality has no exotic row: NeverSink's exotic rules don't look at quality.
export const QUALITY_ROWS: GearRow[] = ['build', 'r1', 'r2', 'r3', 'any']
export const RANKS: Rank[] = ['r1', 'r2', 'r3']
export const DROP_TIERS = [5, 4, 3, 2]
// The lowest drop tier shown. 0 is off (the build row: same as its rank; the
// exotic row: only NeverSink's exotic rules), 1 is every drop tier and none.
export const SHOW_FROM = [0, 1, 2, 3, 4, 5]
export const NO_TIER = 1
export const QUALITY_STEPS = [0, 21, 24, 28, 30]

// Slot groups a row can split into, by the filter's item classes.
export type SlotGroup = 'body' | 'armour' | 'offhand' | 'jewellery' | 'weapon'
export const SLOT_GROUPS: Array<{ key: SlotGroup, label: string, classes: string[] }> = [
  { key: 'body', label: 'Body armours', classes: ['Body Armours'] },
  { key: 'armour', label: 'Helmets, gloves, boots', classes: ['Helmets', 'Gloves', 'Boots'] },
  { key: 'offhand', label: 'Shields, quivers', classes: ['Shields', 'Quivers'] },
  { key: 'jewellery', label: 'Rings, amulets, belts', classes: ['Rings', 'Amulets', 'Belts'] },
  { key: 'weapon', label: 'Weapons', classes: ['Bows', 'Claws', 'Daggers', 'Rune Daggers', 'One Hand Axes', 'One Hand Maces', 'One Hand Swords', 'Thrusting One Hand Swords', 'Sceptres', 'Staves', 'Warstaves', 'Two Hand Axes', 'Two Hand Maces', 'Two Hand Swords', 'Wands'] }
]
// PoE 2's classes in the same groups (the Base ranks page sorts by them).
export const SLOT_GROUPS2: Array<{ key: SlotGroup, label: string, classes: string[] }> = [
  { key: 'body', label: 'Body armours', classes: ['Body Armours'] },
  { key: 'armour', label: 'Helmets, gloves, boots', classes: ['Helmets', 'Gloves', 'Boots'] },
  { key: 'offhand', label: 'Shields, foci, quivers', classes: ['Bucklers', 'Targes', 'Tower Shields', 'Crest Shields', 'Foci', 'Quivers'] },
  { key: 'jewellery', label: 'Rings, amulets, belts', classes: ['Rings', 'Amulets', 'Belts'] },
  { key: 'weapon', label: 'Weapons', classes: ['Bows', 'Crossbows', 'Daggers', 'Flails', 'One Hand Axes', 'One Hand Maces', 'One Hand Swords', 'Quarterstaves', 'Sceptres', 'Spears', 'Staves', 'Talismans', 'Two Hand Axes', 'Two Hand Maces', 'Two Hand Swords', 'Wands'] }
]
export const slotGroups = () => isPoe2Loot() ? SLOT_GROUPS2 : SLOT_GROUPS
// Rows that can split by slot (not the exotic row: NeverSink's own rules).
export const SLOT_ROWS: GearRow[] = ['build', 'r1', 'r2', 'r3', 'any']
export type SlotLines = Partial<Record<GearRow, Partial<Record<SlotGroup, Record<GearRarity, number>>>>>

export interface GearSettings {
  // The table replaces NeverSink's tiered gear rules.
  on: boolean
  show: Record<GearRow, Record<GearRarity, number>>
  quality: { on: boolean, min: Record<GearRow, number> }
  // Base -> lane, over NeverSink's ranks. 'none' is no rank (any base).
  moves: Record<string, Lane>
  // Build lane: the PoB build's rare bases (auto), plus your own, minus removed.
  build: { auto: boolean, extra: string[], removed: string[] }
  // Labels the table shows: the game's rarity colour for the text (NeverSink
  // paints magic and rare alike), and your own look per rarity on top.
  // `quality` is the mark over-quality bases get on top of that look
  // (border, sound, beam, map icon; DEFAULT_MARK where it sets none).
  look: { rarityText: boolean, magic: StylePatch, rare: StylePatch, quality: StylePatch }
  // Per-slot lines that differ from their row's (F2); slots not listed follow the row.
  slots: SlotLines
}

export function defaultGear (): GearSettings {
  return {
    on: false,
    // Rare 3/4/5/4 is NeverSink 8.21 Very strict; readTiered gives the real
    // numbers for the file in use (gearDefaults).
    show: {
      build: { magic: 0, rare: 0 },
      exotic: { magic: 0, rare: 0 },
      r1: { magic: 3, rare: 3 },
      r2: { magic: 4, rare: 4 },
      r3: { magic: 5, rare: 5 },
      any: { magic: 4, rare: 4 }
    },
    quality: { on: false, min: { build: 21, exotic: 0, r1: 24, r2: 24, r3: 28, any: 30 } },
    moves: {},
    build: { auto: true, extra: [], removed: [] },
    look: { rarityText: true, magic: {}, rare: {}, quality: {} },
    slots: {}
  }
}

const LANES: Lane[] = ['r1', 'r2', 'r3', 'none', 'never']

// A base name from a saved config or a share code ends up quoted in the
// filter: a quote or a line break would write rules of its own.
const safeName = (s: string) => s.length > 0 && s.length <= 200 && !/["\r\n]/.test(s)

export function normalizeGear (g: Partial<GearSettings> | undefined): GearSettings {
  const d = defaultGear()
  const pick = (v: unknown, steps: number[], dflt: number) => typeof v === 'number' && steps.includes(v) ? v : dflt
  const show = {} as GearSettings['show']
  const min = {} as GearSettings['quality']['min']
  for (const row of GEAR_ROWS) {
    show[row] = {
      magic: pick(g?.show?.[row]?.magic, SHOW_FROM, d.show[row].magic),
      rare: pick(g?.show?.[row]?.rare, SHOW_FROM, d.show[row].rare)
    }
    min[row] = pick(g?.quality?.min?.[row], QUALITY_STEPS, d.quality.min[row])
  }
  // The first builds had an on/off switch for exotics at any drop tier.
  if ((g as { exoticAlways?: unknown } | undefined)?.exoticAlways === true && !g?.show?.exotic) show.exotic = { magic: NO_TIER, rare: NO_TIER }
  const slots: SlotLines = {}
  for (const row of SLOT_ROWS) {
    for (const sg of SLOT_GROUPS) {
      const v = g?.slots?.[row]?.[sg.key]
      if (!v || typeof v !== 'object') continue
      ;(slots[row] ??= {})[sg.key] = { magic: pick(v.magic, SHOW_FROM, show[row].magic), rare: pick(v.rare, SHOW_FROM, show[row].rare) }
    }
  }
  const moves: Record<string, Lane> = {}
  if (g?.moves && typeof g.moves === 'object') {
    for (const [base, lane] of Object.entries(g.moves)) if (LANES.includes(lane) && safeName(base)) moves[base] = lane
  }
  const strings = (v: unknown) => Array.isArray(v) ? [...new Set(v.filter((x): x is string => typeof x === 'string' && safeName(x)))] : []
  return {
    on: typeof g?.on === 'boolean' ? g.on : false,
    show,
    quality: { on: typeof g?.quality?.on === 'boolean' ? g.quality.on : false, min },
    moves,
    build: {
      auto: typeof g?.build?.auto === 'boolean' ? g.build.auto : true,
      extra: strings(g?.build?.extra),
      removed: strings(g?.build?.removed)
    },
    slots,
    look: {
      rarityText: typeof g?.look?.rarityText === 'boolean' ? g.look.rarityText : true,
      magic: isPatch(g?.look?.magic) ? { ...g!.look!.magic } : {},
      rare: isPatch(g?.look?.rare) ? { ...g!.look!.rare } : {},
      quality: isPatch(g?.look?.quality) ? cleanMark(g!.look!.quality) : {}
    }
  }
}

// ---- Reading NeverSink's rules -------------------------------------------

const RANK_TIER = /^t([2-5])r([1-3])$/
const ANY_TIER = /^any([2-9])$/
const QUALITY_TIER = /^(armors|weapon)/
const ANY_QUALITY_TIER = /^anyoverquality/

interface CellSource {
  block: FilterBlock
  live: boolean
}

export interface TieredSource {
  // NeverSink's base lists per rank (first block that lists them).
  ranks: Record<Rank, string[]>
  // Rank row and drop tier -> NeverSink's block for it.
  cells: Map<string, CellSource>
  // Any-base blocks in file order, with the lowest drop tier each catches.
  any: Array<{ min: number, block: FilterBlock, live: boolean }>
  // Blocks the table replaces, in file order.
  replaced: FilterBlock[]
  // The block the table's rules go in front of (null: the end of the file).
  at: FilterBlock | null
  // NeverSink's over-quality rules, and the lowest quality its any-base rules show.
  quality: { replaced: FilterBlock[], anyClasses: string[] | null, anyMin: number }
}

const key = (row: string, tier: number) => `${row}:${tier}`

// NeverSink's any-base tiers: anyN catches drop tier N-1 and up (any2 and
// any3 both from 2). Read from the name, since a preset (hide low item tiers)
// may have moved the line itself.
function anyTierMin (tier: string): number | null {
  const m = ANY_TIER.exec(tier)
  return m ? Math.max(2, Number(m[1]) - 1) : null
}

export function readTiered (doc: FilterDoc): TieredSource | null {
  // The ranks are our own table (base-ranks.ts); NeverSink's rules still
  // give the cells.
  const t = baseRankTable()
  const ranks: Record<Rank, string[]> = { r1: [...t.r1], r2: [...t.r2], r3: [...t.r3] }
  const cells = new Map<string, CellSource>()
  const any: TieredSource['any'] = []
  const replaced: FilterBlock[] = []
  for (const b of doc.blocks) {
    if (b.type !== 'gear->tiered' || !b.tier) continue
    const m = RANK_TIER.exec(b.tier)
    if (m) {
      const rank = `r${m[2]}` as Rank
      cells.set(key(rank, Number(m[1])), { block: b, live: !b.disabled })
      replaced.push(b)
      continue
    }
    if (ANY_TIER.test(b.tier)) {
      const min = anyTierMin(b.tier)
      if (min == null) continue
      any.push({ min, block: b, live: !b.disabled })
      replaced.push(b)
    }
  }
  if (!replaced.length) return null
  const qualityReplaced: FilterBlock[] = []
  let anyClasses: string[] | null = null
  let anyMin = 0
  for (const b of doc.blocks) {
    if (b.type !== 'crafting->qualityperfection' || !b.tier) continue
    if (QUALITY_TIER.test(b.tier) || ANY_QUALITY_TIER.test(b.tier)) {
      qualityReplaced.push(b)
      if (ANY_QUALITY_TIER.test(b.tier)) {
        if (!anyClasses) anyClasses = b.conditions.find(c => c.key === 'Class')?.values ?? null
        const q = Number(b.conditions.find(c => c.key === 'Quality')?.values[0])
        if (!b.disabled && b.visibility === 'Show' && Number.isFinite(q)) anyMin = anyMin ? Math.min(anyMin, q) : q
      }
    }
  }
  // Where the table goes: after NeverSink's fractured and veiled stranded
  // rules when they sit among the rank rules, so special gear still comes first.
  const first = replaced[0]
  const special = doc.blocks.filter(b => b.type === 'gear->tiered' && /^stranded/.test(b.tier ?? '') && b.index > first.index)
  const at = special.length ? doc.blocks[special[special.length - 1].index + 1] ?? null : first
  return { ranks, cells, any, replaced, at, quality: { replaced: qualityReplaced, anyClasses, anyMin } }
}

// The ranks to show and move bases between: NeverSink's tiered rules when
// the file has them, else our own table with no cells (our own base, Guy
// 2026-11-28: every base read "Unranked" there).
export function rankSource (doc: FilterDoc): TieredSource {
  const src = readTiered(doc)
  if (src) return src
  const t = baseRankTable()
  return { ranks: { r1: [...t.r1], r2: [...t.r2], r3: [...t.r3] }, cells: new Map(), any: [], replaced: [], at: null, quality: { replaced: [], anyClasses: null, anyMin: 0 } }
}

// What NeverSink shows today, as table values (both rarities alike: its rules
// take Normal, Magic and Rare together).
export function sourceShowFrom (src: TieredSource): Record<Exclude<GearRow, 'build' | 'exotic'>, number> {
  const out = { r1: 0, r2: 0, r3: 0, any: 0 }
  for (const rank of RANKS) {
    for (const t of [...DROP_TIERS].reverse()) {
      const c = src.cells.get(key(rank, t))
      if (c?.live && c.block.visibility === 'Show') { out[rank] = t; break }
    }
  }
  const shown = src.any.filter(a => a.live && a.block.visibility === 'Show').map(a => a.min)
  out.any = shown.length ? Math.min(...shown) : 0
  return out
}

// Defaults for a fresh table: NeverSink's numbers for this file.
export function gearDefaults (doc: FilterDoc): GearSettings {
  const d = defaultGear()
  const src = readTiered(doc)
  if (!src) return d
  const from = sourceShowFrom(src)
  for (const row of ['r1', 'r2', 'r3', 'any'] as const) d.show[row] = { magic: from[row], rare: from[row] }
  const q = src.quality.anyMin
  if (q) d.quality.min.any = [...QUALITY_STEPS].reverse().find(s => s && s <= q) ?? QUALITY_STEPS[1]
  return d
}

// NeverSink's Exotic bases (talismans, experimented and other special bases):
// their own rules show them before the table, by base and sometimes item
// level or drop tier. Base -> the exotic tiers that list it (live Show rules).
export function exoticBases (doc: FilterDoc): Map<string, string[]> {
  const out = new Map<string, string[]>()
  for (const b of doc.blocks) {
    if (b.type !== 'exoticbases' || b.disabled || b.visibility !== 'Show' || !b.tier) continue
    for (const v of b.conditions.find(c => c.key === 'BaseType' && c.op === '==')?.values ?? []) {
      const list = out.get(v) ?? []
      if (!list.includes(b.tier)) list.push(b.tier)
      out.set(v, list)
    }
  }
  // No NeverSink exotic rules (our own base): our table's exotic bases.
  if (!doc.blocks.some(b => b.type === 'exoticbases')) {
    const t = baseRankTable()
    for (const v of t.x1) out.set(v, ['exotic_valuable'])
    for (const v of t.x2) if (!out.has(v)) out.set(v, ['exotic'])
  }
  return out
}

// ---- Lanes ------------------------------------------------------------------

export function laneOf (src: TieredSource | null, g: GearSettings, base: string): Lane {
  const moved = g.moves[base]
  if (moved) return moved
  if (src) for (const r of RANKS) if (src.ranks[r].includes(base)) return r
  return 'none'
}

export function rankLists (src: TieredSource, g: GearSettings): Record<Rank, string[]> & { never: string[] } {
  const out = { r1: [] as string[], r2: [] as string[], r3: [] as string[], never: [] as string[] }
  const seen = new Set<string>()
  const put = (base: string) => {
    if (seen.has(base)) return
    seen.add(base)
    const lane = laneOf(src, g, base)
    if (lane === 'none') return
    out[lane].push(base)
  }
  for (const r of RANKS) src.ranks[r].forEach(put)
  Object.keys(g.moves).sort().forEach(put)
  return out
}

export function buildBases (g: GearSettings, auto: string[]): string[] {
  const list = g.build.auto ? [...auto, ...g.build.extra] : [...g.build.extra]
  const removed = new Set(g.build.removed)
  return [...new Set(list)].filter(b => !removed.has(b) && g.moves[b] !== 'never').sort()
}

// ---- Writing the table --------------------------------------------------------

const RARITY_NAME: Record<GearRarity, string> = { magic: 'Magic', rare: 'Rare' }

function copyConditions (b: FilterBlock): FilterCondition[] {
  return b.conditions
    .filter(c => !['BaseType', 'UnidentifiedItemTier', 'Rarity'].includes(c.key))
    .map(c => ({ ...c, values: [...c.values] }))
}

function copyActions (b: FilterBlock, hide: boolean): FilterAction[] {
  const acts = b.actions.map(a => ({ ...a, args: [...a.args] }))
  if (!hide) return acts.filter(a => a.key !== 'DisableDropSound')
  // Hidden like NeverSink hides its own: look kept, no sounds.
  const quiet = acts.filter(a => !['PlayAlertSound', 'PlayAlertSoundPositional', 'CustomAlertSound', 'CustomAlertSoundOptional', 'PlayEffect', 'MinimapIcon', 'EnableDropSound'].includes(a.key))
  if (!quiet.some(a => a.key === 'DisableDropSound')) quiet.push({ key: 'DisableDropSound', args: ['True'] })
  return quiet
}

const exoticsMark = (b: FilterBlock) => /!exotics_\w+/.exec(b.comment)?.[0] ?? ''

function gearBlock (from: FilterBlock, tier: string, note: string, visibility: 'Show' | 'Hide', conditions: FilterCondition[], section: string): FilterBlock {
  const mark = exoticsMark(from)
  return {
    kind: 'block',
    index: -1,
    line: from.line,
    visibility,
    disabled: false,
    comment: `$type->${GEAR_TYPE} $tier->${tier}${mark ? ` ${mark}` : ''} woke: ${note}`,
    type: GEAR_TYPE,
    tier,
    conditions,
    actions: copyActions(from, visibility === 'Hide'),
    continue: false,
    section,
    subsection: from.subsection,
    raw: [],
    dirty: true,
    added: true,
    inherited: true
  }
}

const cond = (k: string, op: string, values: Array<string | number>): FilterCondition => ({ key: k, op, count: null, values: values.map(String) })

// White gear follows the rare column: NeverSink's rules took all three.
function rarityCondition (rs: GearRarity[]): FilterCondition {
  const values = rs.map(r => RARITY_NAME[r])
  if (rs.includes('rare')) values.unshift('Normal')
  return { key: 'Rarity', op: '', count: null, values }
}

// Splits two rarities into Show / Hide / leave (to later rules) groups.
// Shown rarities with looks of their own stay apart.
let splitShown = false
function byDecision (decide: (r: GearRarity) => 'Show' | 'Hide' | null): Array<{ vis: 'Show' | 'Hide', rarities: GearRarity[] }> {
  const out: Array<{ vis: 'Show' | 'Hide', rarities: GearRarity[] }> = []
  for (const r of ['magic', 'rare'] as GearRarity[]) {
    const vis = decide(r)
    if (!vis) continue
    const same = out.find(o => o.vis === vis && !(vis === 'Show' && splitShown))
    if (same) same.rarities.push(r)
    else out.push({ vis, rarities: [r] })
  }
  return out
}

// The table's look on a shown block: rarity text colour, then your patch.
function lookUp (b: FilterBlock, g: GearSettings): void {
  const rarity = b.conditions.find(c => c.key === 'Rarity')?.values ?? []
  if (g.look.rarityText) b.actions = b.actions.filter(a => a.key !== 'SetTextColor')
  const only: GearRarity | null = rarity.includes('Magic') && !rarity.includes('Rare') ? 'magic' : rarity.includes('Rare') && !rarity.includes('Magic') ? 'rare' : null
  // Both rarities in one block only when their looks are the same.
  const patch = only ? g.look[only] : g.look.rare
  if (Object.keys(patch).length) applyStyle(b, patch)
}

// The conditions limited to these classes: an existing Class line is narrowed
// (null when nothing is left), otherwise one is added.
function withClasses (conds: FilterCondition[], classes: string[]): FilterCondition[] | null {
  // No classes left (every slot of the row has its own line): no rule, as
  // the game rejects a Class line without values.
  if (!classes.length) return null
  const at = conds.findIndex(c => c.key === 'Class')
  if (at < 0) return [...conds, cond('Class', '==', classes)]
  const left = conds[at].values.filter(v => classes.includes(v))
  if (!left.length) return null
  return conds.map((c, i) => i === at ? { ...c, op: '==', values: left } : c)
}

function insertAt (doc: FilterDoc, before: FilterBlock | null, blocks: FilterBlock[]): void {
  if (!blocks.length) return
  const at = before ? doc.chunks.indexOf(before) : -1
  doc.chunks.splice(at < 0 ? doc.chunks.length : at, 0, ...blocks)
  doc.blocks = doc.chunks.filter((c): c is FilterBlock => c.kind === 'block')
  doc.blocks.forEach((b, i) => { b.index = i })
}

function retire (b: FilterBlock): void {
  if (b.disabled) return
  b.disabled = true
  b.dirty = true
}

export interface GearResult {
  blocks: number
  replaced: number
}

// Puts the table into the filter. `auto` is the build's rare bases.
export function applyGear (doc: FilterDoc, g: GearSettings, auto: string[]): GearResult {
  const res: GearResult = { blocks: 0, replaced: 0 }
  if (!g.on) return res
  splitShown = JSON.stringify(g.look.magic) !== JSON.stringify(g.look.rare)
  const src = readTiered(doc)
  if (!src) return res
  const lists = rankLists(src, g)
  const never = new Set(lists.never)
  const build = buildBases(g, auto)
  const anchor = src.replaced[0]
  const section = anchor.section
  // Every rank block holds the same conditions apart from bases and tier.
  const template = copyConditions(anchor)
  const out: FilterBlock[] = []
  // A row's rules: first one set per slot group with a line of its own (with
  // that group's classes), then one for every other slot.
  const perSlot = (row: GearRow, conds: FilterCondition[], emit: (line: (r: GearRarity) => number, conds: FilterCondition[], tag: string) => void) => {
    const rest: string[] = []
    let split = false
    for (const sg of SLOT_GROUPS) {
      const own = g.slots[row]?.[sg.key]
      if (!own) { rest.push(...sg.classes); continue }
      split = true
      const cls = withClasses(conds, sg.classes)
      if (cls) emit(r => own[r], cls, `-${sg.key}`)
    }
    // A slot with its own line never falls into the row's rule, even where
    // its own answer is "leave it to later rules".
    if (!split) { emit(r => g.show[row][r], conds, ''); return }
    const restConds = withClasses(conds, rest)
    if (restConds) emit(r => g.show[row][r], restConds, '')
  }

  if (lists.never.length) {
    const from = src.cells.get(key('r3', 2))?.block ?? anchor
    out.push(gearBlock(from, 'never', 'bases you never want, any drop tier or none', 'Hide', [
      ...template, rarityCondition(['magic', 'rare']), cond('BaseType', '==', lists.never)
    ], section))
  }

  // Exotic bases: shown on top of NeverSink's exotic rules from the row's tier.
  const exoticList = [...exoticBases(doc).keys()].filter(b => !never.has(b))
  if (exoticList.length) {
    // The look of NeverSink's exotic rule with a drop tier, else its first.
    const from = doc.blocks.find(b => b.type === 'exoticbases' && b.tier === 'exoticstiered') ??
      doc.blocks.find(b => b.type === 'exoticbases') ?? anchor
    for (const { vis, rarities } of byDecision(r => g.show.exotic[r] ? 'Show' : null)) {
      for (const line of [...new Set(rarities.map(r => g.show.exotic[r]))]) {
        const rs = rarities.filter(r => g.show.exotic[r] === line)
        out.push(gearBlock(from, `exotic-${line === NO_TIER ? 'any' : `t${line}`}`, `exotic bases, ${line === NO_TIER ? 'any drop tier' : `drop tier ${line}+`}`, vis, [
          ...(line === NO_TIER ? [] : [cond('UnidentifiedItemTier', '>=', [line])]), rarityCondition(rs), cond('BaseType', '==', exoticList)
        ], section))
      }
    }
  }

  for (const t of DROP_TIERS) {
    // Your build's bases: lifted above their rank where the build row says so.
    if (build.length) {
      const from = src.cells.get(key('r1', t))?.block ?? anchor
      perSlot('build', template, (line, conds, tag) => {
        for (const { vis, rarities } of byDecision(r => {
          const v = line(r)
          return v && t >= v ? 'Show' : null
        })) {
          out.push(gearBlock(from, `build${tag}-t${t}`, `your build's bases${tag ? ` (${tag.slice(1)})` : ''}, drop tier ${t}`, vis, [
            ...conds, cond('UnidentifiedItemTier', '>=', [t]), rarityCondition(rarities), cond('BaseType', '==', build)
          ], section))
        }
      })
    }
    for (const rank of RANKS) {
      const bases = lists[rank]
      const cell = src.cells.get(key(rank, t))
      if (!bases.length || !cell) continue
      perSlot(rank, template, (line, conds, tag) => {
        for (const { vis, rarities } of byDecision(r => {
          const v = line(r)
          if (v && t >= v) return 'Show'
          // Below the line: hidden, except where NeverSink leaves it to later
          // rules (and the unranked row wouldn't catch it there).
          const a = g.show.any[r]
          return cell.live || (a && t >= a) ? 'Hide' : null
        })) {
          out.push(gearBlock(cell.block, `${rank}${tag}-t${t}`, `rank ${rank.slice(1)} bases${tag ? ` (${tag.slice(1)})` : ''}, drop tier ${t}`, vis, [
            ...conds, cond('UnidentifiedItemTier', '>=', [t]), rarityCondition(rarities), cond('BaseType', '==', bases)
          ], section))
        }
      })
    }
    // Any other base: NeverSink's class-wide rule that catches this tier.
    const anyRule = src.any.find(a => t >= a.min)
    if (anyRule) {
      perSlot('any', copyConditions(anyRule.block), (line, conds, tag) => {
        for (const { vis, rarities } of byDecision(r => {
          const v = line(r)
          if (v && t >= v) return 'Show'
          return anyRule.live ? 'Hide' : null
        })) {
          out.push(gearBlock(anyRule.block, `any${tag}-t${t}`, `any other base${tag ? ` (${tag.slice(1)})` : ''}, drop tier ${t}`, vis, [
            ...conds, cond('UnidentifiedItemTier', '>=', [t]), rarityCondition(rarities)
          ], section))
        }
      })
    }
  }

  // "No tier": the row's bases without a drop tier too, after every tier.
  const noTier = (row: GearRow, bases: string[] | null, from: FilterBlock, conditions: FilterCondition[]) => {
    perSlot(row, conditions, (line, conds, tag) => {
      for (const { vis, rarities } of byDecision(r => line(r) === NO_TIER ? 'Show' : null)) {
        out.push(gearBlock(from, `${row}${tag}-notier`, `${row === 'any' ? 'unranked' : row === 'build' ? 'your build\'s' : `rank ${row.slice(1)}`} bases${tag ? ` (${tag.slice(1)})` : ''} with no drop tier`, vis, [
          ...conds, rarityCondition(rarities), ...(bases ? [cond('BaseType', '==', bases)] : [])
        ], section))
      }
    })
  }
  if (build.length) noTier('build', build, src.cells.get(key('r1', 2))?.block ?? anchor, template)
  for (const rank of RANKS) if (lists[rank].length) noTier(rank, lists[rank], src.cells.get(key(rank, 2))?.block ?? anchor, template)
  const lowAny = src.any[src.any.length - 1]
  if (lowAny) {
    // Ranked bases without Always don't fall into the unranked row's Always.
    const lineIn = (row: GearRow, sg: SlotGroup, r: GearRarity) => g.slots[row]?.[sg]?.[r] ?? g.show[row][r]
    const sliced = Object.keys(g.slots.any ?? {}).length > 0
    for (const rank of RANKS) {
      if (!lists[rank].length) continue
      const from = src.cells.get(key(rank, 2))?.block ?? anchor
      // Slot by slot when the any row is split, as each slot's Always differs.
      const groups: Array<{ key: SlotGroup | null, classes: string[] | null }> = sliced || Object.keys(g.slots[rank] ?? {}).length
        ? SLOT_GROUPS.map(sg => ({ key: sg.key, classes: sg.classes }))
        : [{ key: null, classes: null }]
      for (const grp of groups) {
        const rs = (['magic', 'rare'] as GearRarity[]).filter(r => grp.key
          ? lineIn('any', grp.key, r) === NO_TIER && lineIn(rank, grp.key, r) !== NO_TIER
          : g.show.any[r] === NO_TIER && g.show[rank][r] !== NO_TIER)
        if (!rs.length) continue
        out.push(gearBlock(from, `${rank}${grp.key ? `-${grp.key}` : ''}-notier-hide`, `rank ${rank.slice(1)} bases${grp.key ? ` (${grp.key})` : ''} with no drop tier`, 'Hide', [
          ...template, ...(grp.classes ? [cond('Class', '==', grp.classes)] : []), rarityCondition(rs), cond('BaseType', '==', lists[rank])
        ], section))
      }
    }
    noTier('any', null, lowAny.block, copyConditions(lowAny.block))
  }

  // Over-quality bases: the look of their row and drop tier, with your mark
  // on top. Right after Never, so they win over the table's own lines (and
  // still show where the table hides their tier).
  const quality = g.quality.on && src.quality.replaced.length ? qualityBlocks(src, g, lists, build, never, section) : []
  // Bases moved to Never come out of NeverSink's other gear rules' lists only
  // through this table: the Never rule sits first.
  for (const b of [...out, ...quality]) if (b.visibility === 'Show') lookUp(b, g)
  for (const b of quality) applyStyle(b, markOf(g))
  out.splice(lists.never.length ? 1 : 0, 0, ...quality)
  src.replaced.forEach(retire)
  // The table owns over-quality while it's on, even with every row Off.
  const ownQuality = g.quality.on && src.quality.replaced.length > 0
  if (ownQuality) src.quality.replaced.forEach(retire)
  insertAt(doc, src.at, out)
  res.blocks += out.length
  res.replaced += src.replaced.length + (ownQuality ? src.quality.replaced.length : 0)
  return res
}

// The over-quality mark, over the tier's look (Guy's pick B): a pink border
// and pink beam unless you set your own. What the mark sets wins over the
// tier's; the rest stays the tier's.
export const DEFAULT_MARK: StylePatch = { border: [255, 122, 217, 255], effect: { color: 'Pink', temp: false } }
const MARK_KEYS = ['border', 'sound', 'effect', 'icon'] as const
// What the mark adds: a setting turned off adds nothing (the row keeps its own).
export function markOf (g: GearSettings): StylePatch {
  const all = { ...DEFAULT_MARK, ...g.look.quality } as Record<string, unknown>
  return Object.fromEntries(Object.entries(all).filter(([, v]) => v != null)) as StylePatch
}
// Only what a mark can set: the label itself stays the table's.
export function cleanMark (p: StylePatch): StylePatch {
  const out: StylePatch = {}
  for (const k of MARK_KEYS) if (p[k] !== undefined) (out as Record<string, unknown>)[k] = p[k]
  return out
}

// The block an over-quality line of this row and drop tier (null: no tier)
// takes its look from: the table's own line for it.
export function qualityLookFrom (src: TieredSource, row: GearRow, t: number | null): FilterBlock {
  const anchor = src.replaced[0]
  const lowAny = src.any[src.any.length - 1]?.block
  if (row === 'any') return (t == null ? lowAny : src.any.find(a => t >= a.min)?.block) ?? lowAny ?? anchor
  const rank: Rank = row === 'build' || row === 'exotic' ? 'r1' : row
  return src.cells.get(key(rank, t ?? 2))?.block ?? anchor
}

function qualityBlocks (src: TieredSource, g: GearSettings, lists: Record<Rank, string[]>, build: string[], never: Set<string>, section: string): FilterBlock[] {
  const base = [cond('Mirrored', '', ['False']), cond('Corrupted', '', ['False'])]
  const out: FilterBlock[] = []
  // Never bases stay hidden at any item level: the any-base row goes by class.
  const mins = QUALITY_ROWS.map(r => g.quality.min[r]).filter(Boolean)
  if (never.size && mins.length) {
    out.push(gearBlock(src.cells.get(key('r3', 2))?.block ?? src.replaced[0], 'quality-never', 'bases you never want, with quality', 'Hide', [
      ...base, cond('Quality', '>=', [Math.min(...mins)]), rarityCondition(['magic', 'rare']), cond('BaseType', '==', [...never].sort())
    ], section))
  }
  const rows: Array<[GearRow, string[] | null]> = [['build', build], ['r1', lists.r1], ['r2', lists.r2], ['r3', lists.r3], ['any', null]]
  for (const [row, bases] of rows) {
    const min = g.quality.min[row]
    if (!min) continue
    const list = (bases ?? []).filter(b => !never.has(b))
    if (bases && !list.length) continue
    if (!bases && !src.quality.anyClasses) continue
    const what = bases ? cond('BaseType', '==', list) : cond('Class', '==', src.quality.anyClasses!)
    const label = row === 'build' ? 'your build\'s bases' : row === 'any' ? 'any base' : `rank ${row.slice(1)} bases`
    // Each drop tier in the look the table gives it, then no tier at all.
    for (const t of [...DROP_TIERS, null]) {
      for (const { rarities } of byDecision(() => 'Show')) {
        out.push(gearBlock(qualityLookFrom(src, row, t), `quality-${row}-${t == null ? 'notier' : `t${t}`}`, `${label} with ${min}%+ quality, ${t == null ? 'no drop tier' : `drop tier ${t}`}`, 'Show', [
          ...base, cond('Quality', '>=', [min]), ...(t == null ? [] : [cond('UnidentifiedItemTier', '>=', [t])]), rarityCondition(rarities), what
        ], section))
      }
    }
  }
  return out
}

// The first change to an untouched table starts from NeverSink's numbers for
// this file, so it is the only change.
export function takeOver (g: GearSettings, doc: FilterDoc): void {
  if (g.on) return
  if (readTiered(doc)) {
    const d = gearDefaults(doc)
    g.show = d.show
    if (!g.quality.on) g.quality.min.any = d.quality.min.any
  }
  g.on = true
}

// ---- Sweeping changes --------------------------------------------------------

// Every line in the table: each row's, then each slot line of its own.
function allLines (g: GearSettings): Array<Record<GearRarity, number>> {
  return [...GEAR_ROWS.map(row => g.show[row]), ...Object.values(g.slots).flatMap(s => Object.values(s ?? {}))]
}

export function shiftAll (g: GearSettings, by: number): void {
  for (const line of allLines(g)) {
    for (const r of ['magic', 'rare'] as GearRarity[]) {
      const v = line[r]
      // Off and "no tier" stay: one is a choice, the other has no tier to move.
      if (!v || v === NO_TIER) continue
      line[r] = Math.min(5, Math.max(2, v + by))
    }
  }
}

export function magicOff (g: GearSettings): void {
  for (const line of allLines(g)) line.magic = 0
}

export function magicLikeRares (g: GearSettings): void {
  for (const line of allLines(g)) line.magic = line.rare
}
