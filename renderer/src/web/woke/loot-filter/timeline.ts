// Every change to your filter settings as a list you can step back and forward
// through. It watches the settings instead of each button, so nothing that
// changes them can be missed, and a step keeps only the parts that changed: 200
// price moves aren't saved again with every font size.
import type { FilterEdit, StylePatch } from './edits'
import { DEFAULT_BG, DEFAULT_FONT, DEFAULT_TEXT, describeEdit, isPatch, isValidEdit } from './edits'
import { ruleLabel } from './parse'
import type { OwnRule } from './rules'
import type { Presets } from './presets'
import { defaultPresets } from './presets'
import type { PriceMove } from './economy'
import { tierLabel } from './names'

export interface Settings {
  edits: FilterEdit[]
  rules: OwnRule[]
  presets: Presets
  moves: PriceMove[]
  locks: string[]
}

export type SettingsPart = Partial<Settings>

export interface TimelineStep {
  ts: number
  label: string
  before: SettingsPart
  after: SettingsPart
}

export interface Timeline {
  steps: TimelineStep[]
  // How many steps are in effect; the rest can be redone.
  at: number
}

export const TIMELINE_SIZE = 50
// It's written to its own file after each change and held in memory; steps
// with many price moves are big (two applies of 100+ moves ~ 30 KB).
export const TIMELINE_MAX_CHARS = 500_000
// Preset changes to the same values this close together are one step: a
// slider dragged or a number typed in bursts, so Undo takes it all back.
export const TIMELINE_MERGE_MS = 5000

const KEYS: Array<keyof Settings> = ['edits', 'rules', 'presets', 'moves', 'locks']

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)

export function changedParts (before: Settings, after: Settings): Array<keyof Settings> {
  return KEYS.filter(k => !same(before[k], after[k]))
}

function pick (s: Settings, keys: Array<keyof Settings>): SettingsPart {
  const out: Record<string, unknown> = {}
  for (const k of keys) out[k] = JSON.parse(JSON.stringify(s[k]))
  return out as SettingsPart
}

// The same presets without how prices update (the Prices tab's choice): it
// saves by itself, so it's never part of what "unsaved" compares.
export function withoutPriceMode (p: Presets): Presets {
  return p.currency?.review === undefined ? p : { ...p, currency: modeless(p.currency) }
}
function modeless (c: Presets['currency']): Presets['currency'] {
  const out = { ...c }
  delete out.review
  return out
}

// A step that changed how prices update, and nothing else.
export function onlyPriceMode (s: TimelineStep): boolean {
  const { before: b, after: a } = s
  return Object.keys(b).join() === 'presets' && Boolean(b.presets && a.presets) &&
    !same(b.presets, a.presets) && same(withoutPriceMode(b.presets!), withoutPriceMode(a.presets!))
}

// The mark that the old presets carried over to the Loot tab (loot-presets.ts).
// The app sets it by itself when that tab first opens, so on its own it's
// neither a step nor an unsaved change.
type Marked = Record<string, unknown>
const markOf = (p: Presets) => (p.currency?.catMode as Marked | undefined)?.rcmig
function withMark (p: Presets, mark: unknown): Presets {
  if (!p.currency || markOf(p) === mark) return p
  const catMode: Marked = { ...p.currency.catMode }
  if (mark === undefined) delete catMode.rcmig
  else catMode.rcmig = mark
  return { ...p, currency: { ...p.currency, catMode: catMode as Presets['currency']['catMode'] } }
}
// The same presets, marked as `as` is.
export const markedAs = (p: Presets, as: Presets): Presets => withMark(p, markOf(as))
function onlyMark (b: SettingsPart, a: SettingsPart): boolean {
  return Boolean(b.presets && a.presets) && changedParts(b as Settings, a as Settings).join() === 'presets' &&
    same(withMark(b.presets!, undefined), withMark(a.presets!, undefined))
}

// The same settings with their keys in another copy's order (its own last), at
// every depth: JSON text then compares what they say, not how they were made.
export function inOrderOf<T> (order: unknown, v: T): T {
  if (!plain(v) || !plain(order)) return v
  const out: Record<string, unknown> = {}
  for (const k of new Set([...Object.keys(order).filter(k => k in v), ...Object.keys(v)])) out[k] = inOrderOf(order[k], v[k])
  return out as T
}
const plain = (x: unknown): x is Record<string, unknown> => x != null && typeof x === 'object' && !Array.isArray(x)

export function emptyTimeline (): Timeline {
  return { steps: [], at: 0 }
}

function goodPart (p: SettingsPart): boolean {
  return (p.edits === undefined || (Array.isArray(p.edits) && p.edits.every(isValidEdit))) &&
    (p.rules === undefined || (Array.isArray(p.rules) && p.rules.every(r => r && typeof r.id === 'number' && Array.isArray(r.conditions) && isPatch(r.patch)))) &&
    (p.moves === undefined || (Array.isArray(p.moves) && p.moves.every(m => m && typeof m.type === 'string' && typeof m.base === 'string'))) &&
    (p.locks === undefined || (Array.isArray(p.locks) && p.locks.every(k => typeof k === 'string'))) &&
    (p.presets === undefined || (Boolean(p.presets) && typeof p.presets === 'object'))
}

// A saved timeline, or a new one if it's damaged.
export function normalizeTimeline (t: unknown): Timeline {
  const x = t as Partial<Timeline> | null | undefined
  if (!x || !Array.isArray(x.steps)) return emptyTimeline()
  const all = x.steps.filter(s => s && typeof s.ts === 'number' && typeof s.label === 'string' && s.before && s.after && typeof s.before === 'object' && typeof s.after === 'object')
  // Steps get applied as they are, and they depend on each other: one damaged
  // step can't be skipped, so start over rather than break the filter later.
  if (!all.every(s => goodPart(s.before) && goodPart(s.after))) return emptyTimeline()
  const at = typeof x.at === 'number' ? Math.max(0, Math.min(all.length, Math.round(x.at))) : all.length
  // Steps that only set the mark, kept by versions before 23 Dec 2026: gone
  // from the list, and Undo no longer stops on them.
  const mine = (s: TimelineStep) => !onlyMark(s.before, s.after)
  return { steps: all.filter(mine), at: all.slice(0, at).filter(mine).length }
}

function same3 (s: Settings, part: SettingsPart): boolean {
  return (Object.keys(part) as Array<keyof Settings>).every(k => k === 'presets' && part.presets
    ? same(s.presets, markedAs(part.presets, s.presets))
    : same(s[k], part[k]))
}

// Settings moved from `before` to `after`. Going back to what the last step
// came from is an undo (an Undo note did it), and to what the next step leads to
// is a redo; anything else is a new step, and steps you'd undone are dropped.
// Steps never change once made, so each one's size is worked out once (the
// whole list is ~600 KB of JSON with a few big price applies in it).
const sizeOf = new WeakMap<TimelineStep, number>()
function stepSize (s: TimelineStep): number {
  let n = sizeOf.get(s)
  if (n == null) {
    n = JSON.stringify(s).length + 1
    sizeOf.set(s, n)
  }
  return n
}

// Sizes the saved steps ahead of the first change, while nothing else runs.
export function measureSteps (t: Timeline): void {
  t.steps.forEach(stepSize)
}

// Where two values differ, as paths ("currency.rulers.essences.1"), or null
// when anything but a number changed (a toggle, a list gaining an entry).
export function numberPaths (a: unknown, b: unknown, path = '', out: string[] = []): string[] | null {
  if (same(a, b)) return out
  if (typeof a === 'number' && typeof b === 'number') {
    out.push(path)
    return out
  }
  const obj = (x: unknown) => x != null && typeof x === 'object' && !Array.isArray(x)
  const arr = (x: unknown): x is unknown[] => Array.isArray(x)
  // Arrays only as fixed rows of numbers (a ruler), never as sets.
  if ((obj(a) && obj(b)) || (arr(a) && arr(b) && a.length === b.length)) {
    for (const k of new Set([...Object.keys(a as object), ...Object.keys(b as object)])) {
      if (!numberPaths((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k], `${path}.${k}`, out)) return null
    }
    return out
  }
  return null
}

export function observe (t: Timeline, before: Settings, after: Settings, label: string, now = Date.now()): Timeline {
  const parts = changedParts(before, after)
  if (!parts.length || onlyMark(before, after)) return t
  // Only if nothing else moved with it: a second change must get its own step.
  const only = (s: TimelineStep) => parts.every(k => k in s.before)
  const last = t.steps[t.at - 1]
  if (last && only(last) && same3(after, last.before) && same3(before, last.after)) return { ...t, at: t.at - 1 }
  const next = t.steps[t.at]
  if (next && only(next) && same3(after, next.after) && same3(before, next.before)) return { ...t, at: t.at + 1 }
  // The same preset values moved again straight away: the last step grows.
  if (last && t.at === t.steps.length && now - last.ts >= 0 && now - last.ts < TIMELINE_MERGE_MS &&
    parts.length === 1 && parts[0] === 'presets' && Object.keys(last.before).join() === 'presets' && same3(before, last.after)) {
    const was = numberPaths(last.before.presets, last.after.presets)?.sort().join()
    if (was && was === numberPaths(before.presets, after.presets)?.sort().join()) {
      const grown: TimelineStep = { ts: now, label, before: last.before, after: pick(after, parts) }
      const steps = [...t.steps.slice(0, t.at - 1), grown]
      return { steps, at: steps.length }
    }
  }
  const step: TimelineStep = { ts: now, label, before: pick(before, parts), after: pick(after, parts) }
  let steps = [...t.steps.slice(0, t.at), step].slice(-TIMELINE_SIZE)
  // The list as JSON is the steps plus commas and brackets.
  const sizes = steps.map(stepSize)
  let total = sizes.reduce((a, b) => a + b, 1)
  let drop = 0
  while (steps.length - drop > 1 && total > TIMELINE_MAX_CHARS) total -= sizes[drop++]
  if (drop) steps = steps.slice(drop)
  return { steps, at: steps.length }
}

export function canUndo (t: Timeline): boolean {
  return t.at > 0
}

export function canRedo (t: Timeline): boolean {
  return t.at < t.steps.length
}

// The settings to apply to go to `at` steps in, from where the timeline is now.
export function settingsAt (t: Timeline, at: number): SettingsPart {
  const out: SettingsPart = {}
  const put = (p: SettingsPart) => Object.assign(out, JSON.parse(JSON.stringify(p)))
  for (let i = t.at - 1; i >= at; i--) put(t.steps[i].before)
  for (let i = t.at; i < at; i++) put(t.steps[i].after)
  return out
}

// ---- in words ----

const COLOUR_NAME: Record<string, string> = { text: 'text colour', border: 'border', background: 'background' }

function lookValue (key: keyof StylePatch, v: unknown): string {
  if (v == null) return 'none'
  if (key === 'fontSize') return String(v)
  if (key === 'sound') return `sound ${(v as { id: string }).id}`
  if (key === 'effect') return String((v as { color: string }).color)
  if (key === 'icon') return `${(v as { color: string }).color} ${(v as { shape: string }).shape}`
  return (v as number[]).slice(0, 3).join(' ')
}

// "font size 40 → 45", from the look it had before.
export function describePatch (patch: StylePatch, was: StylePatch): string {
  const names: Record<string, string> = { fontSize: 'font size', sound: 'sound', effect: 'beam', icon: 'map icon', ...COLOUR_NAME }
  return (Object.keys(patch) as Array<keyof StylePatch>)
    .filter(k => !same(patch[k], was[k]))
    .map(k => `${names[k]} ${lookValue(k, was[k])} → ${lookValue(k, patch[k])}`)
    .join(', ')
}

function describeEditStep (prev: FilterEdit | undefined, next: FilterEdit, lookOf: (type: string, tier: string) => StylePatch): string {
  if (next.kind === 'style') {
    // With the game's defaults for what the rule doesn't set.
    const was = { fontSize: DEFAULT_FONT, text: DEFAULT_TEXT, background: DEFAULT_BG, ...lookOf(next.type, next.tier), ...(prev?.kind === 'style' ? prev.patch : {}) }
    const what = describePatch(next.patch, was)
    if (what) return `${ruleLabel(next.type, next.tier)}: ${what}`
  }
  return describeEdit(next)
}

// "A, B and 3 more": enough to tell steps apart, short enough for one line.
// Only the ones shown get described: a step can hold hundreds.
function listOf<T> (items: T[], say: (x: T) => string, show = 2): string {
  const named = items.slice(0, show).map(say)
  if (items.length <= show) return named.join(' and ')
  return `${named.join(', ')} and ${items.length - show} more`
}

// A saved step in words, worked out again from what it changed, so steps saved
// with the older, vaguer labels read like new ones.
export function describeSavedStep (step: TimelineStep, lookOf: (type: string, tier: string) => StylePatch = () => ({})): string {
  const base: Settings = { edits: [], rules: [], presets: defaultPresets(), moves: [], locks: [] }
  try {
    return describeStep({ ...base, ...step.before }, { ...base, ...step.after }, lookOf)
  } catch {
    return step.label
  }
}

// A step in a line, for the Changes tab.
export function describeStep (before: Settings, after: Settings, lookOf: (type: string, tier: string) => StylePatch = () => ({})): string {
  const parts: string[] = []
  if (!same(before.edits, after.edits)) {
    const prev = new Map(before.edits.map(e => [e.id, e]))
    const ids = new Set(after.edits.map(e => e.id))
    const changed = after.edits.filter(e => !same(prev.get(e.id), e))
    const dropped = before.edits.filter(e => !ids.has(e.id))
    if (changed.length === 1 && !dropped.length) parts.push(describeEditStep(prev.get(changed[0].id), changed[0], lookOf))
    else if (!changed.length && dropped.length === 1) parts.push(`Took back: ${describeEdit(dropped[0])}`)
    else if (!changed.length) parts.push(`Took back ${listOf(dropped, describeEdit)}`)
    else if (!dropped.length) parts.push(listOf(changed, e => describeEditStep(prev.get(e.id), e, lookOf)))
    else parts.push(`${listOf(changed, e => describeEditStep(prev.get(e.id), e, lookOf))}; took back ${listOf(dropped, describeEdit)}`)
  }
  if (!same(before.moves, after.moves)) {
    // A move to another tier is still a move, not a put-back.
    const key = (m: PriceMove) => `${m.type}|${m.base}`
    const was = new Map(before.moves.map(m => [key(m), m.to]))
    const has = new Set(after.moves.map(key))
    const added = after.moves.filter(m => was.get(key(m)) !== m.to)
    const gone = before.moves.filter(m => !has.has(key(m)))
    const move = (m: PriceMove) => `${m.base} ${tierLabel(m.from)} → ${tierLabel(m.to)}`
    if (!after.moves.length) parts.push('Back to NeverSink\'s tiers')
    else if (added.length) parts.push(`Prices moved ${listOf(added, move)}${gone.length ? `; put back ${listOf(gone, m => m.base)}` : ''}`)
    else if (gone.length) parts.push(`Prices put back ${listOf(gone, m => m.base)}`)
    else parts.push('Price moves changed')
  }
  if (!same(before.rules, after.rules)) {
    const names = new Map(before.rules.map(r => [r.id, r]))
    const added = after.rules.filter(r => !names.has(r.id))
    const gone = before.rules.filter(r => !after.rules.some(x => x.id === r.id))
    if (added.length === 1 && !gone.length) parts.push(`New rule: ${added[0].name}`)
    else if (gone.length === 1 && !added.length) parts.push(`Deleted rule: ${gone[0].name}`)
    else {
      const edited = after.rules.find(r => names.has(r.id) && !same(names.get(r.id), r))
      parts.push(edited ? `Changed rule: ${edited.name}` : 'Changed your rules')
    }
  }
  if (!same(before.presets, after.presets)) {
    // A snapshot from before a preset existed reads it as its default.
    const was = (k: keyof Presets) => before.presets[k] ?? defaultPresets()[k]
    const key = (Object.keys(after.presets) as Array<keyof Presets>).find(k => !same(was(k), after.presets[k]))
    if (key === 'weights') parts.push(after.presets.weights.on ? (was('weights').on ? 'Changed rare weights' : 'Rare weights on') : 'Rare weights off')
    else if (key === 'currency') parts.push(after.presets.currency.on ? (was('currency').on ? (currencyItemStep(before.presets.currency ?? defaultPresets().currency, after.presets.currency) ?? 'Changed currency weights') : 'Currency weights on') : 'Currency weights off')
    else if (key === 'gear') parts.push(after.presets.gear.on ? (was('gear').on ? 'Changed the Gear table' : 'Gear table on') : 'Gear back to NeverSink')
    else parts.push(key ? `Preset: ${PRESET_NAMES[key]} ${after.presets[key].on ? (was(key).on ? 'changed' : 'on') : 'off'}` : 'Changed presets')
  }
  if (!same(before.locks, after.locks) && !parts.length) {
    const base = (k: string) => k.slice(k.lastIndexOf('|') + 1)
    const kept = after.locks.filter(k => !before.locks.includes(k))
    const freed = before.locks.filter(k => !after.locks.includes(k))
    parts.push(kept.length
      ? `Kept ${listOf(kept, base)} where ${kept.length === 1 ? 'it is' : 'they are'}`
      : `Let prices move ${listOf(freed, base)} again`)
  }
  return parts.join('; ') || 'Changed settings'
}

// One item's own Show it changed (an Alt+F card, the Loot tab): named, with
// what it is now. Null when anything else in currency weights moved too.
type CurrencyPart = Presets['currency']
function currencyItemStep (before: CurrencyPart, after: CurrencyPart): string | null {
  const { items: a, ...restA } = before
  const { items: b, ...restB } = after
  if (!same(before.review, after.review) && same(modeless(before), modeless(after))) {
    return `Price moves: ${after.review === 'drops' ? 'Ask about drops' : after.review ? 'Ask about every move' : 'Automatic'}`
  }
  if (!same(restA, restB)) return null
  const names = [...new Set([...Object.keys(a ?? {}), ...Object.keys(b ?? {})])].filter(n => !same(a?.[n], b?.[n]))
  if (names.length !== 1) return null
  const n = names[0]
  const e = b?.[n]
  const was = a?.[n]
  // Only what its own edit says: with none, a row follows its section or its
  // fixed step, which this can't see, so that's named as such.
  const mode = (x: typeof e) => x?.step === 0 ? 'Always hide' : (x?.step ?? 0) > 0 || (x?.supply === 1 && x.step == null) ? 'Always show' : x?.priced ? 'By price' : null
  const now = mode(e)
  if (now !== mode(was)) return `${n}: ${now ?? 'Show it back to its default'}`
  return `${n}: changed its own settings`
}

export const PRESET_NAMES: Record<keyof Presets, string> = {
  cheapCurrency: 'hide cheap currency',
  chaosRecipe: 'chaos recipe',
  quiet: 'quiet mode',
  bigger: 'bigger labels',
  colourBlind: 'colour-blind colours',
  sixSockets: '6-socket items',
  dust: 'dust uniques',
  hideGear: 'hide white and blue gear',
  cheapCards: 'hide cheap cards',
  lowMaps: 'hide low maps',
  hideFlasks: 'hide flasks',
  cheapUniques: 'hide cheap uniques',
  chancing: 'chancing bases',
  cheapSplinters: 'hide cheap splinters',
  msBoots: 'movement speed boots',
  clusterPrices: 'cluster jewel prices',
  hideRgb: 'hide R-G-B items',
  vendorQuality: 'quality gems and flasks',
  volume: 'drop sound volume',
  beams: 'fewer beams',
  weapons: 'weapons for your build',
  look: 'label look',
  lowTiers: 'hide low item tiers',
  gear: 'gear table',
  weights: 'rare weights',
  currency: 'currency weights'
}
