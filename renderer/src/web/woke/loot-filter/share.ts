// Your changes as a code to paste to a friend (or yourself on another PC):
// edits, own rules, presets and locked price tiers, compressed. Folders,
// hotkeys and the NeverSink download setting stay out of it.
import { isPatch, isValidEdit } from './edits'
import type { FilterEdit } from './edits'
import type { OwnRule } from './rules'
import { CONDITION_KINDS, POE2_CONDITION_KINDS, conditionKind } from './rules'
import type { Presets } from './presets'
import { normalizePresets } from './presets'
import { isPoe2Loot, lootGame } from './loot-game'
import type { LootGame } from './loot-game'
import { POE2_LOOT } from './loot-numbers2'
import { SECTION_ID } from './currency-settings'
import { ALL_CATEGORIES, kindOf } from './currency-weights'
import { WEIGHT_ROWS } from './weight-settings'
import type { WeightKey } from './weight-settings'
import { CHANCING_DIV } from './chancing'
import type { SharePart } from './share-parts'
import { isSharePart } from './share-parts'

export interface SharedChanges {
  edits: FilterEdit[]
  rules: OwnRule[]
  presets: Presets
  locks: string[]
  // The parts this code holds (share-parts.ts); unset: all of them (codes
  // from before parts, and whole profiles).
  parts?: SharePart[]
  // The profile it came from, as the name for a new one.
  name?: string
  // Each item setting's Loot section as the sharer's filter had it, so the
  // pages split the same way whatever prices the importer has loaded.
  itemCats?: Record<string, string>
}

const PREFIX_DEFLATE = 'WOKEF1.'
const PREFIX_PLAIN = 'WOKEF0.'
const MAX_CODE = 2_000_000

function toB64 (bytes: Uint8Array): string {
  let s = ''
  for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000))
  return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
}

function fromB64 (text: string): Uint8Array {
  const s = atob(text.replace(/-/g, '+').replace(/_/g, '/'))
  const out = new Uint8Array(s.length)
  for (let i = 0; i < s.length; i++) out[i] = s.charCodeAt(i)
  return out
}

async function pipe (bytes: Uint8Array, stream: CompressionStream | DecompressionStream): Promise<Uint8Array> {
  const res = new Response(new Blob([bytes]).stream().pipeThrough(stream))
  return new Uint8Array(await res.arrayBuffer())
}

// JSON as a short code: deflated and base64url'd, behind a prefix that says
// what it is.
export async function packCode (value: object, prefixes: { deflate: string, plain: string }): Promise<string> {
  const json = new TextEncoder().encode(JSON.stringify(value))
  if (typeof CompressionStream === 'function') {
    return prefixes.deflate + toB64(await pipe(json, new CompressionStream('deflate-raw')))
  }
  return prefixes.plain + toB64(json)
}

// The JSON a code holds, or null when it doesn't start with these prefixes.
// Throws when it does but is damaged.
export async function unpackCode (code: string, prefixes: { deflate: string, plain: string }): Promise<Record<string, unknown> | null> {
  const text = code.trim().replace(/\s+/g, '')
  if (text.length > MAX_CODE) throw new Error('That code is too long')
  if (!text.startsWith(prefixes.deflate) && !text.startsWith(prefixes.plain)) return null
  let bytes: Uint8Array
  try {
    bytes = text.startsWith(prefixes.deflate)
      ? await pipe(fromB64(text.slice(prefixes.deflate.length)), new DecompressionStream('deflate-raw'))
      : fromB64(text.slice(prefixes.plain.length))
  } catch {
    // Not base64 or not deflated: not one of our codes at all.
    throw Object.assign(new Error('That code is damaged; copy it again'), { notCode: true })
  }
  try {
    return JSON.parse(new TextDecoder().decode(bytes))
  } catch {
    throw new Error('That code is damaged; copy it again')
  }
}

const PREFIXES = { deflate: PREFIX_DEFLATE, plain: PREFIX_PLAIN }
// PoE 2's codes, told apart so a PoE 1 editor can say so.
export const POE2_PREFIXES = { deflate: 'WOKE2F1.', plain: 'WOKE2F0.' }

export async function encodeChanges (c: SharedChanges): Promise<string> {
  return packCode({ v: 2, game: lootGame.value, ...c }, PREFIXES)
}

const CAT_IDS = new Set(ALL_CATEGORIES.map(c => c.id))
// Pages whose sections are never shared between the games (loot-game.ts sectionInGame).
const SPLIT_KINDS = new Set(['currency', 'fragments', 'cards', 'gems'])
const CLASSES_1 = new Set(['Maps', 'Warstaves', 'Rune Daggers', 'Thrusting One Hand Swords'])
const CLASSES_2 = new Set(['Waystones', 'Tablet', 'Augment', 'Omen', 'Quarterstaves', 'Crossbows', 'Spears', 'Flails', 'Talismans', 'Foci', 'Bucklers'])
const record = (v: unknown): Record<string, unknown> => v && typeof v === 'object' ? v as Record<string, unknown> : {}

// PoE 2's own weight defaults while codes were unmarked (they changed on
// 2026-12-23, weight-settings.ts POE2_MULT): kept as they were to read those.
const POE2_MULT_V11: Partial<Record<WeightKey, number>> = { wn: 0.5, mt2: 2, mt3: 3, mt4: 6, mt5: 8, i68: 1, i75: 1, r1: 12, r3: 1.2 }

// The game an unmarked code (before 2026-12-23) came from, by what only one
// game writes. Null when nothing tells, or it holds both games' settings (the
// other game's code was imported before they were refused): such a code still
// imports.
function guessGame (raw: Record<string, unknown>): LootGame | null {
  const presets = record(raw.presets)
  const c = record(presets.currency)
  const w = record(presets.weights)
  // PoE 2's prices in its own units (currency-settings.ts divV), its built-in
  // steps, its exceptional uniques.
  let two = c.divV != null || c.exceptional != null || JSON.stringify(c.from) === JSON.stringify(POE2_LOOT.from)
  // Older than PoE 2's filter in this editor (2026-12-12).
  let one = raw.v === 1 || (typeof w.v === 'number' && w.v < 8)
  // Loot sections.
  const cats = [c.bias, c.cats, c.rulers, c.offBy, c.catMode].flatMap(r => Object.keys(record(r))).concat(Object.values(record(raw.itemCats)).filter((x): x is string => typeof x === 'string'))
  for (const id of cats) {
    if (!CAT_IDS.has(id)) continue
    if (id.endsWith('2')) two = true
    else if (SPLIT_KINDS.has(kindOf(id))) one = true
  }
  // Rare weights: a code holds every row, and the games' defaults differ.
  // PoE 2 took its own at v11. Most of the rows must agree: a player who set
  // them all by hand lands on a few of the other game's numbers.
  const mult = record(w.mult)
  let lean = 0
  for (const { key, dflt } of WEIGHT_ROWS) if (key in POE2_MULT_V11) lean += mult[key] === POE2_MULT_V11[key] ? 1 : mult[key] === dflt ? -1 : 0
  if (lean >= 5) two = true
  else if (lean <= -5 && Number(w.v) >= 11) one = true
  // Your own rules: conditions and item classes.
  for (const r of Array.isArray(raw.rules) ? raw.rules : []) {
    const conds = record(r).conditions
    for (const x of Array.isArray(conds) ? conds.map(record) : []) {
      const [in1, in2] = [CONDITION_KINDS, POE2_CONDITION_KINDS].map(kinds => conditionKind(String(x.key), kinds) != null)
      const classes = x.key === 'Class' && Array.isArray(x.values) ? x.values as unknown[] : []
      if ((in2 && !in1) || classes.some(v => CLASSES_2.has(v as string))) two = true
      if ((in1 && !in2) || classes.some(v => CLASSES_1.has(v as string))) one = true
    }
  }
  return one === two ? null : two ? 'poe2' : 'poe1'
}

const NOT_CODE = 'That isn\'t a loot filter changes code (it starts with WOKEF1.)'

// Throws with a message a player can act on.
export async function decodeChanges (code: string): Promise<SharedChanges> {
  const text = code.trim().replace(/\s+/g, '')
  if (text.startsWith(POE2_PREFIXES.deflate) || text.startsWith(POE2_PREFIXES.plain)) throw new Error(isPoe2Loot() ? 'That code is from the old PoE 2 loot filter, which can\'t be imported any more' : 'That is a PoE 2 loot filter code: import it in PoE 2')
  let raw: Record<string, unknown> | null
  try {
    raw = await unpackCode(text, PREFIXES)
  } catch (e) {
    throw (e as { notCode?: boolean }).notCode ? new Error(NOT_CODE) : e
  }
  if (!raw) throw new Error(NOT_CODE)
  if (raw?.v !== 1 && raw?.v !== 2) throw new Error('That code is from a newer version of the toolkit')
  const game = raw.game === 'poe1' || raw.game === 'poe2' ? raw.game : guessGame(raw)
  if (game && game !== lootGame.value) {
    const from = game === 'poe2' ? 'PoE 2' : 'PoE 1'
    throw new Error(`That is a ${from} loot filter code: import it in ${from}`)
  }
  const edits = Array.isArray(raw.edits) ? raw.edits.filter(isEdit) : []
  const rules = Array.isArray(raw.rules) ? raw.rules.filter(isRule) : []
  const locks = Array.isArray(raw.locks) ? raw.locks.filter((x): x is string => typeof x === 'string') : []
  const out: SharedChanges = { edits, rules, presets: normalizePresets(raw.presets as Partial<Presets>, { restored: true }), locks }
  if (Array.isArray(raw.parts)) out.parts = [...new Set(raw.parts.filter(isSharePart))]
  if (raw.itemCats && typeof raw.itemCats === 'object') {
    const cats: Record<string, string> = {}
    for (const [n, c] of Object.entries(raw.itemCats as Record<string, unknown>)) {
      if (n in out.presets.currency.items && typeof c === 'string' && SECTION_ID.test(c)) cats[n] = c
    }
    out.itemCats = cats
  }
  if (typeof raw.name === 'string') {
    // eslint-disable-next-line no-control-regex
    const name = raw.name.replace(/[\u0000-\u001f"]/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 40)
    if (name) out.name = name
  }
  return out
}

// Every string goes into the filter file: no quotes or line breaks, which
// could end a value early and add lines of their own.
function safeStrings (v: unknown, depth = 0): boolean {
  if (depth > 6) return false
  if (typeof v === 'string') return !/["\r\n]/.test(v) && v.length < 200
  if (Array.isArray(v)) return v.every(x => safeStrings(x, depth + 1))
  if (v && typeof v === 'object') return Object.entries(v).every(([k, x]) => safeStrings(k, depth + 1) && safeStrings(x, depth + 1))
  return v == null || typeof v === 'number' || typeof v === 'boolean'
}

function isEdit (e: unknown): e is FilterEdit {
  return isValidEdit(e) && safeStrings(e)
}

function isRule (r: unknown): r is OwnRule {
  const x = r as Partial<OwnRule> | null
  return Boolean(x && typeof x === 'object' && typeof x.id === 'number' && typeof x.name === 'string' &&
    Array.isArray(x.conditions) && x.conditions.every(c => c && (conditionKind(c.key) ?? (isPoe2Loot() ? conditionKind(c.key, POE2_CONDITION_KINDS) : null)) && Array.isArray(c.values) && c.values.every(v => typeof v === 'string')) &&
    ['Show', 'Hide', 'Minimal'].includes(x.visibility as string) && isPatch(x.patch) && safeStrings(x))
}

export function describeShared (c: SharedChanges): string {
  const parts: string[] = []
  if (c.edits.length) parts.push(`${c.edits.length} change${c.edits.length === 1 ? '' : 's'}`)
  if (c.rules.length) parts.push(`${c.rules.length} own rule${c.rules.length === 1 ? '' : 's'}`)
  // Chancing bases are on from the start: they count once you change them.
  const chancingSet = (p: { on: boolean, div?: number }) => !p.on || p.div !== CHANCING_DIV
  const presets = Object.entries(c.presets).filter(([k, p]) => k !== 'look' && k !== 'clusterPrices' && (k === 'chancing' ? chancingSet(p) : p.on)).length
  if (presets) parts.push(`${presets} preset${presets === 1 ? '' : 's'}`)
  if (c.locks.length) parts.push(`${c.locks.length} locked price tier${c.locks.length === 1 ? '' : 's'}`)
  return parts.join(', ') || 'nothing'
}
