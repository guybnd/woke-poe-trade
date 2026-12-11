// What you changed in PoE 2's filter, kept apart from PoE 1's settings on the
// same widget (config.poe2Loot), and how it's written on top of NeverSink's
// PoE 2 filter. Changes are kept by NeverSink's tags (group and step), so they
// carry over to every strictness and to NeverSink's next version.
import { cloneDoc } from '../parse'
import type { FilterBlock, FilterDoc } from '../parse'
import { LEVELS_COUNT } from './levels'
import { POE2_CONDITION_KINDS, ruleBlocks } from '../rules'
import type { NameCheck, OwnRule } from '../rules'
import { insertBuildBlocks } from '../build-rules'
import { applyStyle, isPatch } from '../edits'
import type { Colour, StylePatch } from '../edits'
import { applyLook, lookChanges, normalizeLook } from '../look'
import { charmBlocks, charmsCount, defaultCharms2, normalizeCharms2 } from './charms2'
import type { Charms2 } from './charms2'
import { applyGearRanks, normalizeGearRanks2, nsRanks } from './gear2'
import type { GearRanks2 } from './gear2'
import { defaultWeights2, normalizeWeights2, weightBlocks, weightsOn } from './weights2'
import type { Weights2 } from './weights2'
import { poe2Lists } from './data2'
import type { Look } from '../look'
import type { StrictnessAuto } from '../strictness'
import { defaultLadder2, normalizeAuto2 } from './ladder2'
import { poe2NameCheck } from './names2'
import { baseNow, gameHasName, keepGameNames } from './filter-names'
import { normalizeBuild2 } from './build-rules2'
import { addNewWeaponClasses, knowsV1, launchRanks2 } from './launch-ranks2'
import { DEFAULT_SAFETY2, normalizeSafety2, safetyBlocks2 } from './safety2'
import type { Safety2, Safety2Input } from './safety2'
import type { Build2Switches } from './build-rules2'

export type Vis2 = 'Show' | 'Hide'

// An item moved from one step of a group to another (NeverSink's BaseType lists).
export interface Move2 { type: string, base: string, to: string }

export interface NeverSink2 {
  // Version in use (cached in the app's folder); null until first download.
  version: string | null
  style: string
  // Strictness, 0 (Soft) to 6 (Uber plus).
  level: number
  latest: string | null
  checkedAt: number | null
}

export interface Poe2LootState {
  ns: NeverSink2
  // Step key (`type|tier`) → the visibility you set.
  vis: Record<string, Vis2>
  moves: Move2[]
  // Your own rules, above NeverSink's (PoE 1's rule builder, PoE 2's conditions).
  rules: OwnRule[]
  // Step key → the look you gave that step (the step's Style editor).
  looks: Record<string, StylePatch>
  // The whole filter's text size, background and colour strength (Style page).
  look: Look
  // The Flasks and charms page: per base Show or Hide, and a quality from.
  charms: Charms2
  // The Gear page: base → rare rank (0 not ranked), over NeverSink's.
  gearRanks: GearRanks2
  // The Weights page: a rare's points and the line it shows from.
  weights: Weights2
  // Strictness by waystone tier: the ladder and whether a manual press paused it.
  auto: StrictnessAuto
  // The file the game reads, in Documents\My Games\Path of Exile 2.
  output: string
  // Your changes as last saved to that file (a signature, for "unsaved").
  savedSig: string | null
  // Rules from the active PoB build (PoB builds › Filter), and what they were
  // when last saved ('' when none were written).
  buildRules: Build2Switches
  savedBuildSig: string
  // The names the safety pass took out of that file (filter-names.ts).
  savedNames?: string
  // The last no-app copy written (../noapp.ts), to know it when the game uses it.
  noApp?: { name: string, at: number, level: number }
  // Never hide value (safety2.ts): on, and the line in divines.
  safety: Safety2
  // What the safety net listed when last saved ('' or missing: nothing).
  savedNetSig?: string
}

export const OUTPUT2 = 'NeverSink 2 (woke).filter'

export function defaultPoe2Loot (): Poe2LootState {
  return { ns: { version: null, style: '', level: 1, latest: null, checkedAt: null }, vis: {}, moves: [], rules: [], looks: {}, look: normalizeLook(undefined), charms: defaultCharms2(), gearRanks: {}, weights: defaultWeights2(), auto: { on: true, paused: false, ladder: defaultLadder2() }, output: OUTPUT2, savedSig: null, buildRules: normalizeBuild2(null), savedBuildSig: '', safety: { ...DEFAULT_SAFETY2 } }
}

// Fills in anything missing or broken (an old or hand-edited config).
export function normalizePoe2Loot (raw: unknown): Poe2LootState {
  const d = defaultPoe2Loot()
  if (!raw || typeof raw !== 'object') return d
  const r = raw as Partial<Poe2LootState>
  const ns = (r.ns && typeof r.ns === 'object' ? r.ns : {}) as Partial<NeverSink2>
  const level = Number(ns.level)
  const vis: Record<string, Vis2> = {}
  if (r.vis && typeof r.vis === 'object') {
    for (const [k, v] of Object.entries(r.vis)) if (v === 'Show' || v === 'Hide') vis[k] = v
  }
  return {
    ns: {
      version: typeof ns.version === 'string' ? ns.version : null,
      style: typeof ns.style === 'string' ? ns.style : '',
      level: Number.isInteger(level) && level >= 0 && level < LEVELS_COUNT ? level : d.ns.level,
      latest: typeof ns.latest === 'string' ? ns.latest : null,
      checkedAt: typeof ns.checkedAt === 'number' ? ns.checkedAt : null
    },
    vis,
    moves: Array.isArray(r.moves) ? r.moves.filter((m): m is Move2 => !!m && typeof m.type === 'string' && typeof m.base === 'string' && typeof m.to === 'string') : [],
    rules: Array.isArray(r.rules) ? r.rules.filter(isRule2) : [],
    looks: normalizeLooks(r.looks),
    look: normalizeLook(r.look),
    charms: normalizeCharms2(r.charms),
    gearRanks: normalizeGearRanks2(r.gearRanks),
    weights: normalizeWeights2(r.weights),
    auto: normalizeAuto2(r.auto),
    output: typeof r.output === 'string' && /\.filter$/i.test(r.output) ? r.output : OUTPUT2,
    savedSig: typeof r.savedSig === 'string' ? r.savedSig : null,
    buildRules: normalizeBuild2(r.buildRules),
    savedBuildSig: typeof r.savedBuildSig === 'string' ? r.savedBuildSig : '',
    safety: normalizeSafety2(r.safety),
    ...(typeof r.savedNetSig === 'string' ? { savedNetSig: r.savedNetSig } : {}),
    ...(typeof r.savedNames === 'string' ? { savedNames: r.savedNames } : {}),
    ...(r.noApp && typeof r.noApp.name === 'string' && typeof r.noApp.at === 'number' && typeof r.noApp.level === 'number'
      ? { noApp: { name: r.noApp.name, at: r.noApp.at, level: r.noApp.level } }
      : {})
  }
}

// Step looks as kept: a patch the game can read, under a step key.
export function normalizeLooks (raw: unknown): Record<string, StylePatch> {
  const out: Record<string, StylePatch> = {}
  if (!raw || typeof raw !== 'object') return out
  for (const [k, v] of Object.entries(raw)) {
    if (/^[^|"\r\n]+\|[^|"\r\n]+$/.test(k) && isPatch(v) && safeStrings(v)) out[k] = clampPatch(v as StylePatch)
  }
  return out
}

const clampTo = (n: number, lo: number, hi: number) => Math.round(Math.min(hi, Math.max(lo, Number.isFinite(n) ? n : lo)))
const clampColour = (c: Colour): Colour => c.map(n => clampTo(n, 0, 255)) as Colour

// Numbers the game takes (a share code or hand edit can hold any), keys in
// one order, so the same look always reads the same.
export function clampPatch (p: StylePatch): StylePatch {
  const out: StylePatch = {}
  if (p.fontSize !== undefined) out.fontSize = clampTo(p.fontSize, 1, 45)
  if (p.text !== undefined) out.text = clampColour(p.text)
  if (p.border !== undefined) out.border = p.border ? clampColour(p.border) : null
  if (p.background !== undefined) out.background = clampColour(p.background)
  if (p.sound !== undefined) out.sound = p.sound ? { id: p.sound.id, volume: clampTo(p.sound.volume, 0, 300) } : null
  if (p.effect !== undefined) out.effect = p.effect ? { color: p.effect.color, temp: Boolean(p.effect.temp) } : null
  if (p.icon !== undefined) out.icon = p.icon ? { size: clampTo(p.icon.size, 0, 2), color: p.icon.color, shape: p.icon.shape } : null
  return out
}

// Every string ends up in the filter file: no quotes or line breaks.
function safeStrings (v: unknown, depth = 0): boolean {
  if (depth > 6) return false
  if (typeof v === 'string') return !/["\r\n]/.test(v) && v.length < 200
  if (Array.isArray(v)) return v.length < 500 && v.every(x => safeStrings(x, depth + 1))
  if (v && typeof v === 'object') return Object.entries(v).every(([k, x]) => safeStrings(k, depth + 1) && safeStrings(x, depth + 1))
  return v == null || typeof v === 'number' || typeof v === 'boolean'
}

const OPS = ['', '=', '==', '!=', '!', '>=', '<=', '>', '<']

// An own rule as kept (in the config or a share code): PoE 2's conditions only.
export function isRule2 (r: unknown): r is OwnRule {
  const x = r as Partial<OwnRule> | null
  return Boolean(x && typeof x === 'object' && typeof x.id === 'number' && Number.isFinite(x.id) && typeof x.name === 'string' && typeof x.on === 'boolean' &&
    Array.isArray(x.conditions) && x.conditions.every(c => c && POE2_CONDITION_KINDS.some(k => k.key === c.key) && OPS.includes(c.op) && c.count == null && Array.isArray(c.values) && c.values.every(v => typeof v === 'string')) &&
    ['Show', 'Hide', 'Minimal'].includes(x.visibility as string) && isPatch(x.patch) && safeStrings(x))
}

type Edits = Pick<Poe2LootState, 'vis' | 'moves'> & { rules?: OwnRule[], looks?: Record<string, StylePatch>, look?: Look, charms?: Charms2, gearRanks?: GearRanks2, weights?: Weights2 }

// Looks join the signature only when there are some, so a file saved before
// step looks existed doesn't read as unsaved.
export function editsSig (s: Edits): string {
  const parts: unknown[] = [Object.entries(s.vis).sort(), s.moves, s.rules ?? []]
  const looks = Object.entries(s.looks ?? {}).sort(([a], [b]) => a.localeCompare(b)).map(([k, p]) => [k, clampPatch(p)])
  const look = s.look && lookChanges(s.look) ? s.look : null
  if (looks.length || look) parts.push(looks, look)
  // Flasks and charms only when you set some, for the same reason.
  if (charmsCount(s.charms)) parts.push({ charms: s.charms })
  if (Object.keys(s.gearRanks ?? {}).length) parts.push({ gearRanks: Object.entries(s.gearRanks!).sort(([a], [b]) => a.localeCompare(b)) })
  if (weightsOn(s.weights)) parts.push({ weights: s.weights })
  return JSON.stringify(parts)
}

export const editCount = (s: Edits) => Object.keys(s.vis).length + s.moves.length + (s.rules?.length ?? 0) +
  Object.keys(s.looks ?? {}).length + (s.look && lookChanges(s.look) ? 1 : 0) + charmsCount(s.charms) +
  Object.keys(s.gearRanks ?? {}).length + (weightsOn(s.weights) ? 1 : 0)

function baseList (b: FilterBlock) {
  return b.conditions.find(c => c.key === 'BaseType' && c.op === '==')
}

// Blocks with the base names the game doesn't know taken out of their lists
// (one unknown base fails the whole file); a block left with an empty list
// goes. The blocks given aren't touched.
export function knownBasesOnly (blocks: FilterBlock[], known: NameCheck): FilterBlock[] {
  const out: FilterBlock[] = []
  for (const b of blocks) {
    if (!b.conditions.some(c => c.key === 'BaseType' && c.values.some(v => !known('BaseType', v)))) {
      out.push(b)
      continue
    }
    const conditions = b.conditions.map(c => c.key === 'BaseType' ? { ...c, values: c.values.filter(v => known('BaseType', v)) } : c)
    if (conditions.some(c => c.key === 'BaseType' && !c.values.length)) continue
    out.push({ ...b, conditions, dirty: true })
  }
  return out
}

// NeverSink's file with your changes on top. The source doc isn't touched.
// `under`: blocks that go on top of NeverSink's but under your own rules
// (the PoB build's rules), as in PoE 1, where your rules win over everything.
// `net`: the safety net's prices (safety2.ts), on top of everything.
export function applyEdits2 (source: FilterDoc, s: Edits, under: FilterBlock[] = [], net: Safety2Input | null = null): FilterDoc {
  const doc = cloneDoc(source)
  // Before 0.5's Shields become 1.0's three classes below.
  const nsKnowsV1 = knowsV1(doc)
  // First, so nothing below counts on a name the game has dropped.
  keepGameNames(doc)
  const known = poe2NameCheck(doc)
  // 1.0's weapon classes NeverSink doesn't name yet go beside maces.
  addNewWeaponClasses(doc, c => gameHasName('Class', c) === true, nsKnowsV1)
  // The Gear page's ranks, before the moves and looks that act on steps:
  // 1.0's new bases at their estimated ranks, yours over them.
  const estimates = Object.fromEntries([...launchRanks2(doc, nsKnowsV1)].map(([b, e]) => [b, e.rank]))
  const mine = s.gearRanks ? Object.fromEntries(Object.entries(s.gearRanks).map(([b, r]) => [baseNow(b), r])) : {}
  applyGearRanks(doc, { ...estimates, ...mine }, isJewellery)
  for (const move of s.moves) {
    const m = { ...move, base: baseNow(move.base) }
    // A base the game doesn't know (from a share code, or renamed in a
    // patch) would fail the whole file: it stays out, like a move with no
    // step to take it.
    if (!known('BaseType', m.base)) continue
    const group = doc.blocks.filter(b => b.type === m.type && b.tier != null)
    const into = group.filter(b => b.tier === m.to && !b.disabled && baseList(b))
    // A step with no live list of bases (none, or off at this strictness)
    // can't take one: the move waits, and the item stays where it was.
    if (!into.length) continue
    // The first rule that lists it wins, so it leaves every step above the
    // target. Steps below keep it (a catch-all like "Hidden" lists every
    // item of the group, and is never reached for it now).
    const first = into[0].index
    for (const b of group) {
      if (b.tier === m.to || b.index > first) continue
      const list = baseList(b)
      if (!list || !list.values.includes(m.base)) continue
      list.values = list.values.filter(v => v !== m.base)
      b.dirty = true
      // An empty list would be a broken rule: the step had only that item.
      if (!list.values.length) b.disabled = true
    }
    for (const b of into) {
      const list = baseList(b)!
      if (list.values.includes(m.base)) continue
      list.values = [...list.values, m.base].sort()
      b.dirty = true
    }
  }
  for (const b of doc.blocks) {
    if (!b.type || !b.tier) continue
    const want = s.vis[`${b.type}|${b.tier}`]
    if (!want || b.visibility === want) continue
    b.visibility = want
    b.dirty = true
  }
  // Your looks for NeverSink's steps.
  if (s.looks && Object.keys(s.looks).length) {
    for (const b of doc.blocks) {
      if (!b.type || !b.tier) continue
      const patch = s.looks[`${b.type}|${b.tier}`]
      if (patch) applyStyle(b, patch)
    }
  }
  // Your rules on top: the first rule that takes an item wins. One the game
  // couldn't read (an unknown base name fails the whole file) is left out.
  insertBuildBlocks(doc, knownBasesOnly(under, known))
  // The Flasks and charms page: over NeverSink and your build, under your rules.
  // The Weights page: over NeverSink and your build, under the Charms page.
  if (weightsOn(s.weights)) insertBuildBlocks(doc, weightBlocks(s.weights, weightsInput(doc)))
  if (charmsCount(s.charms)) {
    const check = poe2NameCheck(doc)
    insertBuildBlocks(doc, charmBlocks(s.charms, charmLook(doc), (n: string) => check('BaseType', n)))
  }
  if (s.rules?.length) insertBuildBlocks(doc, ruleBlocks(s.rules, poe2NameCheck(doc), POE2_CONDITION_KINDS))
  // Again, for what your changes added.
  keepGameNames(doc)
  // Never hide value: on top, listing only what the rest still hides.
  if (net) insertBuildBlocks(doc, knownBasesOnly(safetyBlocks2(doc, net), poe2NameCheck(doc)))
  // The whole filter's look last, so your rules follow it too (as in PoE 1).
  if (s.look) applyLook(doc, s.look)
  return doc
}

export const isJewellery = (base: string) => / (Ring|Amulet|Belt)$/.test(base)

const NOT_GEAR = new Set(['Charms', 'Life Flasks', 'Mana Flasks'])

// What the Weights page needs from the doc (ranks as written) and the data.
export function weightsInput (doc: FilterDoc) {
  const ranks = nsRanks(doc)
  const lists = poe2Lists()
  const basesByRank = new Map<number, string[]>()
  const classes: string[] = []
  const add = (r: number, b: string) => { const l = basesByRank.get(r); if (l) l.push(b); else basesByRank.set(r, [b]) }
  if (lists) {
    for (const [cls, bases] of lists.gear) {
      if (NOT_GEAR.has(cls)) continue
      classes.push(cls)
      for (const b of bases) add(Math.min(5, ranks.get(b) ?? 5), b)
    }
  } else {
    for (const [b, r] of ranks) add(r, b)
  }
  // Before the item data is in: the classes NeverSink's T5 (the rest) rules name.
  if (!classes.length) {
    for (const b of doc.blocks) {
      if (b.type !== 'rr' || !/^t5/.test(b.tier ?? '')) continue
      for (const v of b.conditions.find(c => c.key === 'Class')?.values ?? []) if (!classes.includes(v)) classes.push(v)
    }
  }
  for (const l of basesByRank.values()) l.sort()
  const look = (type: string, tier: string) => doc.blocks.find(b => !b.disabled && !b.added && b.type === type && b.tier === tier)?.actions ?? null
  const looks = [null, look('rr', 't4_other') ?? look('rr', 't3_other'), look('rr', 't2_top'), look('rr', 't1_top'), look('ut->rare', 'gear4a')]
  return { basesByRank, classes: classes.sort(), looks }
}

// NeverSink's look for its best flasks and charms: the Flasks and charms
// page shows yours the same way.
function charmLook (doc: FilterDoc): FilterBlock['actions'] | null {
  const b = doc.blocks.find(x => !x.disabled && x.visibility === 'Show' && x.type === 'endgame->charms' && !x.added) ??
    doc.blocks.find(x => !x.disabled && x.visibility === 'Show' && x.type === 'endgame->flasks' && !x.added)
  return b ? b.actions : null
}

// The file's first lines: says what wrote it, above NeverSink's own header.
export function header2 (ns: NeverSink2): string[] {
  return [
    '#===============================================================================================================',
    `# Written by woke's loot filter editor on top of NeverSink's PoE 2 filter ${ns.version ?? ''}.`.replace(/ \.$/, '.'),
    '# Change it in the editor (Alt+Shift+F): edits made here are lost on the next save.',
    '#==============================================================================================================='
  ]
}
