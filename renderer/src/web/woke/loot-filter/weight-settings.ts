// Rare weights' settings: the multiplier table, the line and their defaults.
// Kept apart from the compiler (weights.ts) so the saved config doesn't pull
// it in at startup.

import { tuning } from './tuning'
import { isPoe2Loot } from './loot-game'
export const WEIGHT_TYPE = 'woke->weights'

export type WeightKey =
  | 'x1' | 'x2' | 'r1' | 'r2' | 'r3' | 'r0' | 'rj'
  | 'wr' | 'wm' | 'wn' | 'wc' | 'w86'
  | 't1' | 't2' | 't3' | 't4' | 't5'
  | 'mt1' | 'mt2' | 'mt3' | 'mt4' | 'mt5'
  | 'i68' | 'i75' | 'i83' | 'i86'
  | 'infl' | 'eld'
  // Quality per % over 20 (Guy 2026-11-30): 26% can be worth more than 24%.
  | 'q21' | 'q22' | 'q23' | 'q24' | 'q25' | 'q26' | 'q27' | 'q28' | 'q29' | 'q30'
  | 'fract' | 'synth' | 'fated' | 'mirr'
  | 'abyss' | 'strand' | 'ench' | 'cruc'
  // PoE 2: one socket more than the class rolls (oversocket2.ts).
  | 'xsock'
  | 'l4' | 'l5' | 'l6' | 'rgb'
  | 'cp' | 'ci' | 'dc'
  | 'big' | 'tiny' | 'old'
  | 'ig1' | 'ig2' | 'ig3' | 'idr' | 'idm'

export interface WeightRow { key: WeightKey, label: string, dflt: number }
export interface WeightGroup { key: string, label: string, icon: string, base?: boolean, rows: WeightRow[] }

// The table, in the order the tab shows it. Defaults are Guy's first pass
// (2026-11-27), to be tuned in the tab's simulator.
export const WEIGHT_GROUPS: WeightGroup[] = [
  {
    key: 'rank',
    label: 'Base rank',
    icon: 'fas fa-shield-alt',
    base: true,
    rows: [
      { key: 'x1', label: 'Exotic base, top', dflt: 64 },
      // Guy 2026-12-01: an exotic base shows to Very strict even as a plain
      // white at item level 75+ (×56 = 58 points), hides from Uber strict.
      { key: 'x2', label: 'Exotic base, other', dflt: 56 },
      { key: 'r1', label: 'Rank 1', dflt: 8 },
      { key: 'r2', label: 'Rank 2', dflt: 4 },
      { key: 'r3', label: 'Rank 3', dflt: 2 },
      // A base no list ranks costs (Guy, 2026-11-28): it isn't a neutral pick.
      { key: 'r0', label: 'No rank', dflt: 0.5 },
      // Bases you moved down: under the line unless a strong mark lifts them.
      { key: 'rj', label: "Don't care", dflt: 0.1 }
    ]
  },
  {
    key: 'rarity',
    label: 'Rarity',
    icon: 'fas fa-star',
    rows: [
      { key: 'wr', label: 'Rare', dflt: 1 },
      // White and magic are worth their base, item level and marks (Guy
      // 2026-11-28). Plain white crafting bases are many, so they take a cut
      // (an exotic base or a mark counts in full); magic has its own drop
      // tier rows instead (Guy 2026-12-01).
      { key: 'wm', label: 'Magic', dflt: 1 },
      { key: 'wn', label: 'White', dflt: 1 },
      { key: 'wc', label: 'Plain crafting base, white', dflt: 0.25 },
      // Crafting bases: raise (or pin) when hunting ilvl 86 white or magic bases.
      { key: 'w86', label: 'White or magic, ilvl 86', dflt: 1 }
    ]
  },
  {
    key: 'tier',
    label: 'Drop tier',
    icon: 'fas fa-gem',
    rows: [
      { key: 't1', label: 'Tier 1', dflt: 1 },
      { key: 't2', label: 'Tier 2', dflt: 2 },
      { key: 't3', label: 'Tier 3', dflt: 3 },
      { key: 't4', label: 'Tier 4', dflt: 6 },
      { key: 't5', label: 'Tier 5', dflt: 8 }
    ]
  },
  {
    // On a magic item a good drop tier is a crafting start, not a finished
    // item: gentler. White gear has no drop tier (counts as tier 1 here).
    key: 'mtier',
    label: 'Drop tier, magic and white',
    icon: 'fas fa-gem',
    rows: [
      { key: 'mt1', label: 'Tier 1', dflt: 1 },
      { key: 'mt2', label: 'Tier 2', dflt: 1.25 },
      { key: 'mt3', label: 'Tier 3', dflt: 1.5 },
      { key: 'mt4', label: 'Tier 4', dflt: 2 },
      { key: 'mt5', label: 'Tier 5', dflt: 3 }
    ]
  },
  {
    key: 'ilvl',
    label: 'Item level',
    icon: 'fas fa-signal',
    rows: [
      { key: 'i68', label: '68 to 74', dflt: 0.5 },
      { key: 'i75', label: '75 to 82', dflt: 0.85 },
      { key: 'i83', label: '83 to 85', dflt: 1 },
      { key: 'i86', label: '86', dflt: 3 }
    ]
  },
  {
    key: 'infl',
    label: 'Influence',
    icon: 'fas fa-crown',
    rows: [
      { key: 'infl', label: 'Influenced', dflt: 2 },
      { key: 'eld', label: 'Eldritch implicit', dflt: 2 }
    ]
  },
  {
    // Each % over 20 its own row (Guy 2026-11-30), in order; one mark.
    key: 'quality',
    label: 'Quality',
    icon: 'fas fa-arrow-up',
    rows: [
      { key: 'q21', label: '21%', dflt: 1 },
      { key: 'q22', label: '22%', dflt: 1.4 },
      { key: 'q23', label: '23%', dflt: 2 },
      { key: 'q24', label: '24%', dflt: 4 },
      { key: 'q25', label: '25%', dflt: 6 },
      { key: 'q26', label: '26%', dflt: 8 },
      { key: 'q27', label: '27%', dflt: 10.5 },
      { key: 'q28', label: '28%', dflt: 14 },
      { key: 'q29', label: '29%', dflt: 18 },
      { key: 'q30', label: '30%+', dflt: 24 }
    ]
  },
  {
    key: 'special',
    label: 'Special',
    icon: 'fas fa-star',
    rows: [
      { key: 'fract', label: 'Fractured', dflt: 8 },
      { key: 'synth', label: 'Synthesised', dflt: 8 },
      { key: 'fated', label: 'Fated', dflt: 2 },
      { key: 'abyss', label: 'Abyssal socket', dflt: 4 },
      { key: 'strand', label: 'Memory strands 70+', dflt: 3 },
      { key: 'ench', label: 'Enchanted or anointed', dflt: 3 },
      // PoE 2 only (Guy 2026-12-15): an exceptional base, one socket over
      // its class. Pinned by default: it always shows, as the red rule did.
      { key: 'xsock', label: 'Extra socket', dflt: 32 },
      { key: 'cruc', label: 'Crucible tree', dflt: 6 },
      { key: 'mirr', label: 'Mirrored', dflt: 0.5 }
    ]
  },
  {
    key: 'links',
    label: 'Sockets',
    icon: 'fas fa-link',
    rows: [
      { key: 'l4', label: '4-link', dflt: 1 },
      { key: 'l5', label: '5-link', dflt: 2 },
      { key: 'l6', label: '6-link', dflt: 32 },
      { key: 'rgb', label: 'Red, green and blue linked', dflt: 1.2 }
    ]
  },
  {
    key: 'corr',
    label: 'Corruption',
    icon: 'fas fa-tint',
    rows: [
      { key: 'cp', label: 'No corrupted implicit', dflt: 0.35 },
      { key: 'ci', label: 'Corrupted implicit', dflt: 2 },
      { key: 'dc', label: 'Double corrupted', dflt: 8 }
    ]
  },
  {
    key: 'size',
    label: 'Size and age',
    icon: 'fas fa-th-large',
    rows: [
      { key: 'big', label: 'Large (2×3 and up)', dflt: 0.7 },
      { key: 'tiny', label: 'Tiny (1 high)', dflt: 1.4 },
      { key: 'old', label: 'Old armour base (drop level under 40)', dflt: 0.25 }
    ]
  },
  {
    // Identified gear (Guy's pick A, 2026-11-28): each mod from the price
    // check's list of valuable mods adds by its tier, the top 5 of the list
    // most. Great: a top 5 mod at tier 1. Good: tier 2, or another listed
    // mod at tier 1. Fair: tier 3, or another at tier 2.
    key: 'idmods',
    label: 'Identified mods',
    icon: 'fas fa-scroll',
    rows: [
      { key: 'ig1', label: 'Great mod', dflt: 3 },
      { key: 'ig2', label: 'Good mod', dflt: 2 },
      { key: 'ig3', label: 'Fair mod', dflt: 1.4 },
      { key: 'idr', label: 'Identified rare', dflt: 1.5 },
      { key: 'idm', label: 'Identified magic', dflt: 1.5 }
    ]
  }
]

export const WEIGHT_ROWS: WeightRow[] = WEIGHT_GROUPS.flatMap(g => g.rows)
export const WEIGHT_LABEL = Object.fromEntries(WEIGHT_ROWS.map(r => [r.key, r.label])) as Record<WeightKey, string>

// The line's range.
export const NEED_MIN = 1 / 16
export const NEED_MAX = 1024

export interface WeightSettings {
  on: boolean
  // The weight a rare needs to show at Strict. Strictness moves it (Guy's
  // A, 2026-11-29): lineAt gives the line in use, ×2 a level like the
  // stages, so a line dragged off its stage stays a bias over Strictness.
  need: number
  mult: Record<WeightKey, number>
  // Rows whose gear always shows (at least Small), whatever its score.
  always: WeightKey[]
  // The Strictness level the filter is built at (compose.ts; never saved):
  // the level pins below go by it.
  level?: number
  // Where Normal, Big and Beam start (weights, rising): fixed, so moving the
  // line only hides or shows the low end.
  loud: number[]
  // Look channels: each a ranked list; the first thing on it an item has
  // paints that channel. 'score' is the score step's colour.
  look: Record<LookChannel, LookKey[]>
  // Your own rank for a base (by name), over the filter's.
  ranks: Record<string, RankKey>
  // A base's own Show it (Guy's R1 Alt+F card, 2026-11-28): every rare of it
  // always shows (at least Small) or always hides, whatever its score.
  // 'never' (Base ranks) hides its white and magic ones too.
  bases: Record<string, BaseMode>
  // Extra score in points (Guy 2026-12-23), on top of the rank's: by base name,
  // or by filter class ("One Hand Maces") for every base in it. A base adds its
  // own to its class's. Missing: none.
  extra?: Record<string, number>
  // Rows turned off (Guy 2026-11-30: click a row's icon): a mark drops its
  // rules, any other row counts as nothing (×1). The typed value stays.
  off?: WeightKey[]
  // Special cases (Guy's S5, 2026-11-30): Special gear's rows score points on
  // Rare gear's line. By row name: points, turned off (no rule), always shown.
  cases?: Record<string, number>
  caseOff?: string[]
  caseAlways?: string[]
  // The score a utility flask needs to show (Guy's flasks A, 2026-11-28):
  // its own, since rares' line is set for scores in the hundreds.
  flaskLine: number
  // Flasks and Tinctures, each its own page (Guy's F3, 2026-11-30): points
  // like Rare gear, their line follows Strictness. flaskLine is the old one.
  flasks?: Record<FlaskSetKey, FlaskSettings>
  // 1: `need` is the line at Strict (Guy's A, 2026-11-29); 0: saved before,
  // it's the line itself, until useLootFilter moves it once (lineFollows).
  // Kept apart from `v`, so an old share code or undo step moves too.
  lineV: number
  // Settings version: 1 moved No rank and Large to their penalties once.
  v: number
}

export type BaseMode = 'always' | 'off' | 'never'
// The most a base's extra score can add or take.
export const EXTRA_MAX = 99
function extraPart (x: unknown): { extra?: Record<string, number> } {
  if (!x || typeof x !== 'object') return {}
  const kept = Object.entries(x as Record<string, unknown>).flatMap(([n, p]) => typeof p === 'number' && n.length < 80 && Math.abs(p) <= EXTRA_MAX && Math.round(p) ? [[n, Math.round(p)] as const] : [])
  return kept.length ? { extra: Object.fromEntries(kept) } : {}
}
// PoE 2's charms and life and mana flasks (flask-weights.ts FLASK_SETS2).
export type FlaskSetKey = 'flasks' | 'tinctures' | 'charms' | 'lifemana'
export type FlaskRank = 'r1' | 'r2' | 'r3' | 'rj'
export interface FlaskSettings {
  // Multipliers, as Rare gear's: a base's rank, quality 20..30% (20% the
  // first), item level 85+.
  rank: Record<FlaskRank, number>
  q: number[]
  i85: number
  // The line at Strict (Strictness moves it, as the Gear line); Normal, Big
  // and Beam at these times the line.
  need: number
  loud: number[]
  // Rows turned off: 'r1'..'rj', 'q20'..'q30', 'i85'.
  off: string[]
}
// Guy's F3 (2026-11-30): Rank 1 +30, Rank 2 +20, Rank 3 +10, Don't care -33;
// quality +5 at 20% and +3 a % to +35 at 30%; item level 85+ +10; the line
// +20 at Strict, Normal, Big and Beam 10, 20 and 30 points over it.
export const FLASK_Q_DEFAULT = Array.from({ length: 11 }, (_, i) => Number(Math.pow(2, (5 + 3 * i) / 10).toFixed(2)))
export function defaultFlaskSet (rank?: Partial<Record<FlaskRank, number>>, need = 4): FlaskSettings {
  return { rank: { r1: 8, r2: 4, r3: 2, rj: 0.1, ...rank }, q: [...FLASK_Q_DEFAULT], i85: 2, need, loud: [2, 4, 8], off: [] }
}
function normalizeFlaskSet (f: Partial<FlaskSettings> | undefined, fallback: FlaskSettings): FlaskSettings {
  const ok = (v: unknown, lo: number, hi: number): v is number => typeof v === 'number' && Number.isFinite(v) && v >= lo && v <= hi
  if (!f || typeof f !== 'object') return fallback
  const d = fallback
  const rank = { ...d.rank }
  for (const k of ['r1', 'r2', 'r3', 'rj'] as FlaskRank[]) if (ok(f.rank?.[k], 0, 1000)) rank[k] = f.rank![k]
  const q = d.q.map((v, i) => ok(f.q?.[i], 1, 1000) ? f.q![i] : v)
  for (let i = 1; i < q.length; i++) q[i] = Math.max(q[i], q[i - 1])
  const loud = Array.isArray(f.loud) && f.loud.length === 3 && f.loud.every((v, i) => ok(v, 1, 4096) && (i === 0 || v >= f.loud![i - 1])) ? [...f.loud] : [...d.loud]
  return { rank, q, i85: ok(f.i85, 1, 1000) ? f.i85 : d.i85, need: ok(f.need, NEED_MIN, NEED_MAX) ? f.need : d.need, loud, off: Array.isArray(f.off) ? f.off.filter(k => typeof k === 'string' && /^(r[123j]|q(2\d|30)|i85)$/.test(k)) : [] }
}
export type RankKey = 'x1' | 'x2' | 'r1' | 'r2' | 'r3' | 'r0' | 'rj'
// Best first.
export const RANK_KEYS: readonly RankKey[] = ['x1', 'x2', 'r1', 'r2', 'r3', 'r0', 'rj']

export type LookChannel = 'border' | 'bg' | 'text'
export type LookKey =
  | 'xsock' | 'qual' | 'synth' | 'fract' | 'infl' | 'eld' | 'abyss' | 'ench' | 'l6' | 'cruc' | 'strand' | 'l5' | 'fated' | 'mirr'
  | 'corr' | 'tier' | 'i86' | 'exotic' | 'rarity' | 'score'
  // Valuable exotic bases' Tink look (Guy, 2026-11-28): always first in
  // every channel, never on the tab's lists (weights.ts withTop).
  | 'exotop'
export const LOOK_CHANNELS: Array<{ key: LookChannel, label: string, job: string }> = [
  { key: 'border', label: 'Border', job: 'The best special mark' },
  { key: 'bg', label: 'Background', job: 'How good it is, at a glance' },
  { key: 'text', label: 'Text colour', job: 'What kind of item it is' }
]
export const LOOK_LABEL: Record<LookKey, string> = {
  xsock: 'Extra socket',
  qual: 'Over-quality',
  synth: 'Synthesised',
  fract: 'Fractured',
  infl: 'Influenced',
  eld: 'Eldritch implicit',
  abyss: 'Abyssal socket',
  ench: 'Enchanted',
  l6: '6-link',
  cruc: 'Crucible tree',
  strand: 'Memory strands 70+',
  l5: '5-link',
  fated: 'Fated',
  mirr: 'Mirrored',
  corr: 'Corrupted',
  tier: 'Drop tier',
  i86: 'Item level 86',
  exotic: 'Exotic base',
  rarity: 'Rarity',
  score: 'Score step',
  exotop: 'Valuable exotic'
}
export const LOOK_KEYS = (Object.keys(LOOK_LABEL) as LookKey[]).filter(k => k !== 'exotop')
// Guy's order (look channels page, 2026-11-27). Corrupted is an edge under
// the marks, keeping the step's ground, and drop tier a gold edge under that
// (Guy 2026-11-29: corrupted "looks all too samey" on a red ground).
export const LOOK_DEFAULT: Readonly<Record<LookChannel, readonly LookKey[]>> = {
  // Extra socket first (PoE 2 only): the red the fixed rule gave it.
  border: ['xsock', 'qual', 'synth', 'fract', 'infl', 'eld', 'abyss', 'ench', 'l6', 'cruc', 'strand', 'l5', 'fated', 'mirr', 'corr', 'tier'],
  bg: ['score'],
  // Item level 86 first (Guy 2026-11-29): the base name already tells the
  // rank, nothing on the label tells 86.
  text: ['i86', 'exotic', 'rarity']
}
const lookDefault = (): Record<LookChannel, LookKey[]> => ({ border: [...LOOK_DEFAULT.border], bg: [...LOOK_DEFAULT.bg], text: [...LOOK_DEFAULT.text] })

// Each key once, in one channel at most.
export function normalizeLook (v: unknown): Record<LookChannel, LookKey[]> {
  const raw = v as Partial<Record<LookChannel, unknown>> | undefined
  if (!raw || typeof raw !== 'object' || !LOOK_CHANNELS.every(c => Array.isArray(raw[c.key]))) return lookDefault()
  const seen = new Set<LookKey>()
  const out = { border: [], bg: [], text: [] } as Record<LookChannel, LookKey[]>
  for (const c of LOOK_CHANNELS) {
    for (const k of raw[c.key] as unknown[]) {
      if (typeof k !== 'string' || !(k in LOOK_LABEL) || k === 'exotop' || seen.has(k as LookKey)) continue
      seen.add(k as LookKey)
      out[c.key].push(k as LookKey)
    }
  }
  return out
}

// +40, +60, +80.
export const LOUD_DEFAULT: readonly number[] = [16, 64, 256]

// PoE 2's own defaults over the rows' (Guy 2026-12-15): white at -10, and
// magic's drop tiers the same as rare's. PoE 1 keeps the rows'.
// Base ranks and item levels are Guy's own tuning (2026-12-23): rank 1 +24,
// rank 2 +15, rank 3 +3; item level 65 to 74 -8, 75 to 80 -5, 82 +10.
export const POE2_MULT: Partial<Record<WeightKey, number>> = { wn: 0.5, mt2: 2, mt3: 3, mt4: 6, mt5: 8, i68: 0.5743, i75: 0.7071, i86: 2, r1: 5.278, r2: 2.828, r3: 1.2 }

export function defaultWeights (): WeightSettings {
  const mult = Object.fromEntries(WEIGHT_ROWS.map(r => [r.key, r.dflt])) as Record<WeightKey, number>
  if (isPoe2Loot()) Object.assign(mult, POE2_MULT)
  return { on: false, need: GEAR_NEED_DEFAULT, mult, always: [...ALWAYS_DEFAULT], loud: [...GEAR_LOUD_DEFAULT], look: lookDefault(), ranks: {}, bases: {}, off: [], cases: {}, caseOff: [], caseAlways: [], flaskLine: 4, flasks: { flasks: defaultFlaskSet(), tinctures: defaultFlaskSet(), charms: defaultFlaskSet(), lifemana: defaultFlaskSet() }, lineV: 1, v: WEIGHTS_V }
}

// Bumped when a saved setting is moved once on load.
export const WEIGHTS_V = 12
// Rows pinned in a fresh config: an extra socket always shows (v10).
export const ALWAYS_DEFAULT: readonly WeightKey[] = ['xsock']

// The line at each strictness level (Soft to Uber plus) with `need` at its
// default: NeverSink's stage names, 10 points (×2) a level.
export const STAGE_NEED: readonly number[] = [0.25, 1, 2, 4, 8, 16, 48]
// `need` is the line at Strict.
export const REF_LEVEL = 3
const clampLine = (n: number) => Math.min(NEED_MAX, Math.max(NEED_MIN, Number(n.toPrecision(4))))
// The saved line at Strict may go further than the line itself, so every
// line in range can be reached at every level (Soft is ÷16, Uber plus ×12).
export const SAVED_NEED_MIN = NEED_MIN / 16
export const SAVED_NEED_MAX = NEED_MAX * 16
const clampSaved = (n: number) => Math.min(SAVED_NEED_MAX, Math.max(SAVED_NEED_MIN, Number(n.toPrecision(4))))
const stage = (level: number) => STAGE_NEED[Math.max(0, Math.min(STAGE_NEED.length - 1, Math.round(level)))]
// The line in use at this strictness level.
export function lineAt (need: number, level: number): number {
  return clampLine(need * stage(level) / STAGE_NEED[REF_LEVEL])
}
// The saved `need` that puts the line at `line` at this level.
export function needAt (line: number, level: number): number {
  return clampSaved(line * STAGE_NEED[REF_LEVEL] / stage(level))
}
// ---- Rare gear's step ladder (Guy 2026-11-30) ------------------------------
// Strictness no longer slides the whole ruler: each level has its own points
// for Small (the line), Normal, Big and Beam, and from Very strict on Small
// is gone (the line sits on Normal). Soft to Uber plus. Saved numbers stay
// relative to this ladder; the filter uses the tuning's own (tuning.ts:
// both tunings now keep a Small line to Uber, Guy's pick 2026-12-02).
export const GEAR_LADDER: ReadonlyArray<readonly [number | null, number, number, number]> = [
  [22, 38, 54, 80],
  [30, 44, 58, 80],
  [34, 47, 60, 80],
  [38, 50, 62, 80],
  [null, 55, 64, 80],
  [null, 60, 68, 80],
  [null, 65, 72, 80]
]
const fromPts = (p: number) => Math.pow(2, p / 10)
const pts = (x: number) => 10 * Math.log2(x)
// The active tuning's ladder (tuning.ts); saved numbers stay relative to
// GEAR_LADDER's Strict rung (REF), so a switch moves no player's drags.
// PoE 2 has its own ladder, fitted to Guy's rule (2026-12-15) for a 2x2 rare
// or magic with nothing else, before item level 82's bonus:
// Strict shows rank 2 and up at any drop tier, rank 3 from Tier 3, any rank
// at Tier 4 and 5; Very strict (Guy 2026-12-17: the step from Strict was too
// big) shows rank 1 and up at any tier, rank 2 from Tier 2, rank 3 at Tier 4
// and 5. Uber starts where Very strict did. Guy 2026-12-23: Very strict's line
// at 25, with the lower base ranks and item levels in POE2_MULT.
// rare-stages.test.ts checks it.
const POE2_LADDER: ReadonlyArray<readonly [number | null, number, number, number]> = [
  [-10, 20, 40, 70],
  [0, 25, 44, 70],
  [10, 30, 47, 70],
  [15, 34, 50, 70],
  [25, 45, 58, 75],
  [34, 50, 62, 78],
  [null, 55, 66, 80]
]
const rung = (level: number): readonly [number | null, number, number, number] => {
  const l = isPoe2Loot() ? POE2_LADDER : tuning().gearLadder
  return l[Math.max(0, Math.min(l.length - 1, Math.round(level)))]
}
// The active tuning's rung at a level (Small null: hidden there).
export const gearRung = rung
const REF = GEAR_LADDER[REF_LEVEL] as readonly [number, number, number, number]
// The saved `need` and `loud` are the steps at Strict; what a player dragged
// them off their default is an offset that rides along at every level.
export const GEAR_NEED_DEFAULT = Number(fromPts(REF[0]).toPrecision(4))
export const GEAR_LOUD_DEFAULT: readonly number[] = REF.slice(1).map(p => Number(fromPts(p).toPrecision(4)))
// Normal, Big and Beam in use at this level.
export function loudOf (loud: readonly number[], level: number): number[] {
  const r = rung(level)
  return loud.map((x, i) => Math.min(NEED_MAX * 64, Math.max(NEED_MIN, Number((x * fromPts((r[i + 1] as number) - REF[i + 1])).toPrecision(4)))))
}
// The saved Normal, Big and Beam that put them at `eff` at this level.
export function loudSaved (eff: readonly number[], level: number): number[] {
  const r = rung(level)
  return eff.map((x, i) => Number((x * fromPts(REF[i + 1] - (r[i + 1] as number))).toPrecision(4)))
}
// Saves one step (0 Normal, 1 Big, 2 Beam) dragged to `eff` at this level:
// only that one is written, and the saved steps stay in order (the ladder's
// gaps differ by level, so an in-order drag at Soft could cross at Strict).
// Where Small is hidden and the line was raised over Normal, Normal shows at
// the line, so a drag there takes the raise off.
export function setLoud (w: { need: number, loud: number[], lineV?: number }, i: number, eff: number, level: number) {
  if (i === 0 && rung(level)[0] == null) eff /= fromPts(Math.max(0, pts(w.need) - REF[0]))
  const out = [...w.loud]
  out[i] = loudSaved([eff, eff, eff], level)[i]
  for (let j = i + 1; j < out.length; j++) out[j] = Math.max(out[j], out[j - 1])
  for (let j = i - 1; j >= 0; j--) out[j] = Math.min(out[j], out[j + 1])
  w.loud = out
}
// The line in use (where Small starts) at this level. Where Small is hidden
// it sits on Normal, or over it by as much as the player raised the line.
function gearLineAt (need: number, loud: readonly number[], level: number): number {
  const r = rung(level)
  const off = pts(need) - REF[0]
  if (r[0] == null) return clampLine(loudOf(loud, level)[0] * fromPts(Math.max(0, off)))
  return clampLine(fromPts(r[0] + off))
}
// The saved `need` that puts the line at `line` at this level. Where Small
// is hidden, a line at or under Normal keeps a lowered offset as it was.
function gearNeedAt (line: number, loud: readonly number[], level: number, was?: number): number {
  const r = rung(level)
  if (r[0] == null) {
    const over = pts(line) - pts(loudOf(loud, level)[0])
    if (over <= 0) return was != null && pts(was) <= REF[0] ? was : GEAR_NEED_DEFAULT
    return clampSaved(fromPts(REF[0] + over))
  }
  return clampSaved(fromPts(REF[0] + pts(line) - r[0]))
}
// The settings with the line and steps in use at this level.
export function withLine<T extends { need: number, lineV?: number, loud?: readonly number[] }> (w: T, level: number): T {
  const need = lineOf(w, level)
  const loud = w.loud ? loudOf(w.loud, level) : undefined
  if (need === w.need && (!loud || loud.every((x, i) => x === w.loud![i]))) return w
  return loud ? { ...w, need, loud } : { ...w, need }
}
// The line in use: a line saved before it followed Strictness (lineV 0) is
// the line itself until the store moves it (useLootFilter).
export function lineOf (w: { need: number, lineV?: number, loud?: readonly number[] }, level: number): number {
  return w.lineV === 0 ? w.need : gearLineAt(w.need, w.loud ?? GEAR_LOUD_DEFAULT, level)
}
// Sets the line in use at this level, as an offset over the ladder.
export function setLine (w: { need: number, lineV?: number, loud?: readonly number[] }, line: number, level: number) {
  w.need = gearNeedAt(line, w.loud ?? GEAR_LOUD_DEFAULT, level, w.lineV === 1 ? w.need : undefined)
  w.lineV = 1
}
// Once, when the filter's level is known: a saved line stays where it is at
// that level, as an offset over it; the old default line keeps its offset.
export function lineFollows (w: { need: number, lineV?: number, loud?: readonly number[] }, level: number) {
  if (w.lineV === 1) return
  // The old untouched default (+20 at Strict) takes the new one.
  w.need = w.need === STAGE_NEED[REF_LEVEL] ? GEAR_NEED_DEFAULT : gearNeedAt(w.need, w.loud ?? GEAR_LOUD_DEFAULT, level)
  w.lineV = 1
}

// The rows a pin (always show) can go on: ones a rule can name on their own.
export const PIN_ROWS: ReadonlySet<WeightKey> = new Set<WeightKey>(['w86', 'x1', 'x2', 'r1', 'r2', 'r3', 'l6', 'l5', 'l4', 'rgb', 'infl', 'eld', 'q21', 'q22', 'q23', 'q24', 'q25', 'q26', 'q27', 'q28', 'q29', 'q30', 'fract', 'synth', 'fated', 'mirr', 'abyss', 'strand', 'ench', 'xsock', 'cruc', 'cp', 'ci', 'dc', 'ig1'])

// Marks only add (×1 or more): a mark under ×1 would split every rule.
export const MARK_ROWS: WeightKey[] = ['w86', 'l6', 'l5', 'l4', 'infl', 'eld', 'q21', 'q22', 'q23', 'q24', 'q25', 'q26', 'q27', 'q28', 'q29', 'q30', 'fract', 'synth', 'fated', 'ench', 'xsock', 'strand', 'cruc', 'abyss', 'rgb']
// Identified mods only add too: the filter counts them, it can't take away.
export const ID_ROWS: WeightKey[] = ['ig1', 'ig2', 'ig3', 'idr', 'idm']
// Rows that stay in order, lowest first: a higher drop tier or item level is
// never worth less than a lower one.
export const ORDERED_ROWS: WeightKey[][] = [['t1', 't2', 't3', 't4', 't5'], ['mt1', 'mt2', 'mt3', 'mt4', 'mt5'], ['i68', 'i75', 'i83', 'i86'], ['ig3', 'ig2', 'ig1'], ['q21', 'q22', 'q23', 'q24', 'q25', 'q26', 'q27', 'q28', 'q29', 'q30']]

// v4 (Guy 2026-11-29): Corrupted moves from the background to the end of
// the edges, and Drop tier joins the edges last, once.
function lookV4 (l: Record<LookChannel, LookKey[]>, v: number | undefined): Record<LookChannel, LookKey[]> {
  if ((v ?? 0) >= 4) return l
  const out = { border: [...l.border], bg: [...l.bg], text: [...l.text] }
  if (out.bg.includes('corr')) {
    out.bg = out.bg.filter(k => k !== 'corr')
    if (!out.border.includes('corr')) out.border.push('corr')
  }
  if (![...out.border, ...out.bg, ...out.text].includes('tier')) out.border.push('tier')
  return out
}
// v5 (Guy 2026-11-29): Item level 86 joins the text colour first, once.
function lookV5 (l: Record<LookChannel, LookKey[]>, v: number | undefined): Record<LookChannel, LookKey[]> {
  if ((v ?? 0) >= 5 || [...l.border, ...l.bg, ...l.text].includes('i86')) return l
  return { border: [...l.border], bg: [...l.bg], text: ['i86', ...l.text] }
}
// v10 (Guy 2026-12-15): Extra socket joins the edges first, once.
function lookV10 (l: Record<LookChannel, LookKey[]>, v: number | undefined): Record<LookChannel, LookKey[]> {
  if ((v ?? 0) >= 10 || [...l.border, ...l.bg, ...l.text].includes('xsock')) return l
  return { border: ['xsock', ...l.border], bg: [...l.bg], text: [...l.text] }
}
// An old Quality 24%+ pin pins 24% and up.
const QUAL_PINS: WeightKey[] = ['q24', 'q25', 'q26', 'q27', 'q28', 'q29', 'q30']
// PoE 1's default for each row PoE 2 has its own for (v11).
export const POE1_DFLT: Partial<Record<WeightKey, number>> = Object.fromEntries(WEIGHT_ROWS.filter(r => r.key in POE2_MULT).map(r => [r.key, r.dflt]))
// `restored`: an older copy taken back (a timeline step, a profile, a share
// code), not the saved config loading. The once-only switches that override
// a choice (v9 weights on, v10 Extra socket pinned and edged) ran on the
// config itself; a copy keeps what it says. Moved defaults still move.
export interface NormalizeOpts { restored?: boolean }
export function normalizeWeights (w: Partial<WeightSettings> | undefined, opts: NormalizeOpts = {}): WeightSettings {
  const d = defaultWeights()
  const once = (v: number) => !opts.restored && !((w?.v ?? 0) >= v)
  const ok = (v: unknown, lo: number, hi: number): v is number => typeof v === 'number' && Number.isFinite(v) && v >= lo && v <= hi
  const mult = { ...d.mult }
  for (const r of WEIGHT_ROWS) {
    const v = w?.mult?.[r.key]
    if (ok(v, 0, 1000)) mult[r.key] = v
  }
  // v1 (Guy's penalty X, 2026-11-28): No rank still at 0 points and Large
  // at 0 or the old -2 take the new penalties, once.
  if (w?.mult && !((w.v ?? 0) >= 1)) {
    if (mult.r0 === 1) mult.r0 = 0.5
    if (mult.big === 1 || mult.big === 0.85) mult.big = 0.7
  }
  // v2 (Guy 2026-11-28, NeverSink retirement M8): white and magic at the old
  // ×0.1 go to ×1 (plain crafting bases take the new row instead), and
  // identified magic at ×1 to ×1.5, once.
  if (w?.mult && !((w.v ?? 0) >= 2)) {
    if (mult.wm === 0.1) mult.wm = 1
    if (mult.wn === 0.1) mult.wn = 1
    if (mult.idm === 1) mult.idm = 1.5
  }
  // v6 (Guy 2026-11-30): Quality 24%+ became a row per %; a moved old row
  // carries over to 24% and up, once.
  const oldQual = (w?.mult as Record<string, number> | undefined)?.qual
  if (ok(oldQual, 1, 1000) && oldQual !== 8 && !((w?.v ?? 0) >= 6) && w?.mult?.q24 == null) {
    for (const k of ['q24', 'q25', 'q26', 'q27', 'q28', 'q29', 'q30'] as WeightKey[]) mult[k] = k === 'q24' ? oldQual : Math.max(oldQual, mult[k])
  }
  // v8 (Guy 2026-12-01): "Exotic base, other" left at the old ×8 goes to
  // ×56, once, so exotic bases show to Very strict.
  if (w?.mult && !((w.v ?? 0) >= 8) && mult.x2 === 8) mult.x2 = d.mult.x2
  // v11 (bug hunt 2026-12-15): a PoE 2 config saved before PoE 2 had its own
  // defaults (POE2_MULT) kept PoE 1's: each of those rows still at PoE 1's
  // default takes PoE 2's, once. A number you changed stays.
  if (isPoe2Loot() && w?.mult && !((w.v ?? 0) >= 11)) {
    for (const k of Object.keys(POE2_MULT) as WeightKey[]) if (mult[k] === POE1_DFLT[k]) mult[k] = POE2_MULT[k]!
  }
  // v12 (Guy 2026-12-23): Very strict's line went up a point in PoE 2. A line
  // dragged one point up (+25 there) is that new default, so the drag goes, once.
  let need = ok(w?.need, SAVED_NEED_MIN, SAVED_NEED_MAX) ? w.need : d.need
  if (isPoe2Loot() && w?.lineV === 1 && !((w.v ?? 0) >= 12) && Math.round(pts(need) - REF[0]) === 1) need = d.need
  for (const k of [...MARK_ROWS, ...ID_ROWS]) mult[k] = Math.max(1, mult[k])
  for (const row of ORDERED_ROWS) for (let i = 1; i < row.length; i++) mult[row[i]] = Math.max(mult[row[i]], mult[row[i - 1]])
  return {
    // v9 (Guy 2026-12-15): Rare weights on for every saved config, once; it
    // only decides gear of item level 68 and up (65 in PoE 2), past the campaign.
    on: typeof w?.on === 'boolean' ? w.on || once(9) : false,
    need,
    mult,
    loud: Array.isArray(w?.loud) && w.loud.length === 3 && w.loud.every((v, i) => ok(v, NEED_MIN, NEED_MAX * 64) && (i === 0 || v >= w.loud![i - 1])) ? [...w.loud] : [...GEAR_LOUD_DEFAULT],
    // v10: a saved config pins Extra socket once, as a fresh one does.
    always: Array.isArray(w?.always) ? [...new Set([...w.always.flatMap(k => (k as string) === 'qual' ? QUAL_PINS : [k]), ...(once(10) ? ALWAYS_DEFAULT : [])].filter(k => PIN_ROWS.has(k)))] : [...ALWAYS_DEFAULT],
    look: lookV10(lookV5(lookV4(normalizeLook(w?.look), w?.v), w?.v), opts.restored ? WEIGHTS_V : w?.v),
    // v3 (NeverSink retirement M8): the flask line at the old 8 goes to 4,
    // so Good flasks show and Low ones show with quality or item level 85+.
    flaskLine: ok(w?.flaskLine, NEED_MIN, NEED_MAX) ? (w.flaskLine === 8 && !((w.v ?? 0) >= 3) ? d.flaskLine : w.flaskLine) : d.flaskLine,
    lineV: w == null || w.lineV === 1 ? 1 : 0,
    // v7 (Guy's F3): flasks and tinctures get their own settings, from the
    // ranks' multipliers and the flask line they shared with Rare gear.
    flasks: (() => {
      const was = defaultFlaskSet({ r1: mult.r1, r2: mult.r2, r3: mult.r3, rj: mult.rj }, ok(w?.flaskLine, NEED_MIN, NEED_MAX) ? w.flaskLine : 4)
      const fresh = w?.flasks == null && (w?.v ?? 0) >= 7 ? defaultFlaskSet() : was
      return { flasks: normalizeFlaskSet(w?.flasks?.flasks, fresh), tinctures: normalizeFlaskSet(w?.flasks?.tinctures, fresh), charms: normalizeFlaskSet(w?.flasks?.charms, defaultFlaskSet()), lifemana: normalizeFlaskSet(w?.flasks?.lifemana, defaultFlaskSet()) }
    })(),
    v: WEIGHTS_V,
    ranks: w?.ranks && typeof w.ranks === 'object'
      ? Object.fromEntries(Object.entries(w.ranks).filter(([n, r]) => typeof n === 'string' && n.length < 80 && RANK_KEYS.includes(r)))
      : {},
    bases: w?.bases && typeof w.bases === 'object'
      ? Object.fromEntries(Object.entries(w.bases).filter(([n, m]) => typeof n === 'string' && n.length < 80 && (m === 'always' || m === 'off' || m === 'never')))
      : {},
    // No key when there's none: a filter saved before this still reads as saved.
    ...extraPart(w?.extra),
    off: Array.isArray(w?.off) ? [...new Set(w.off.filter(k => WEIGHT_LABEL[k] != null))] : [],
    cases: w?.cases && typeof w.cases === 'object' ? Object.fromEntries(Object.entries(w.cases).filter(([n, p]) => typeof n === 'string' && n.length < 80 && ok(p, -99, 300))) : {},
    caseOff: Array.isArray(w?.caseOff) ? [...new Set(w.caseOff.filter(n => typeof n === 'string' && n.length < 80))] : [],
    caseAlways: Array.isArray(w?.caseAlways) ? [...new Set(w.caseAlways.filter(n => typeof n === 'string' && n.length < 80))] : []
  }
}
