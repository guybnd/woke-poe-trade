// Flasks on the Equipment tab (Guy's F1, 2026-11-27): a utility flask's
// score is its base rank × quality × item level, on its own line (Guy's
// flasks A, 2026-11-28) and Rare weights' steps. Ranks are yours (saved with the rare base ranks); quality matters
// because 20% is worth crafting on, item level because 85+ rolls the top
// mods. Tinctures score the same way (Guy 2026-11-28), on the same line.
// Life and mana flasks are Loot's; levelling stays the levelling rules'.
import type { FilterBlock, FilterCondition, FilterDoc } from './parse'
import { stepActions, stepOf } from './weights'
import type { Step } from './weights'
import { REF_LEVEL, WEIGHT_TYPE, defaultFlaskSet, lineAt } from './weight-settings'
import type { FlaskRank, FlaskSetKey, FlaskSettings, RankKey, WeightSettings } from './weight-settings'
import { isPoe2Loot } from './loot-game'

export const FLASK_BASES = ['Amethyst Flask', 'Aquamarine Flask', 'Basalt Flask', 'Bismuth Flask', 'Corundum Flask', 'Diamond Flask', 'Gold Flask', 'Granite Flask', 'Iron Flask', 'Jade Flask', 'Quartz Flask', 'Quicksilver Flask', 'Ruby Flask', 'Sapphire Flask', 'Silver Flask', 'Stibnite Flask', 'Sulphur Flask', 'Topaz Flask'] as const
// Every tincture base (base-facts.ts; flask-weights.test checks the list).
export const TINCTURE_BASES = ['Ashbark Tincture', 'Blood Sap Tincture', 'Borealwood Tincture', 'Fulgurite Tincture', 'Ironwood Tincture', 'Oakbranch Tincture', 'Poisonberry Tincture', 'Prismatic Tincture', 'Rosethorn Tincture', 'Sporebloom Tincture'] as const
// PoE 2's: charms (its utility flasks) and the life and mana flasks, which
// in maps go by quality and item level the same way (the parity table's
// g-flasks and g-charms rows, 2026-12-12). Every one the game drops
// (base-facts2.json; a test checks the lists against it).
export const CHARM_BASES = ['Amethyst Charm', 'Antidote Charm', 'Cleansing Charm', 'Dousing Charm', 'Golden Charm', 'Grounding Charm', 'Ruby Charm', 'Sapphire Charm', 'Silver Charm', 'Staunching Charm', 'Stone Charm', 'Thawing Charm', 'Topaz Charm'] as const
const SIZES2 = ['Lesser', 'Medium', 'Greater', 'Grand', 'Giant', 'Colossal', 'Gargantuan', 'Transcendent', 'Ultimate']
export const LIFE_MANA_BASES = [...SIZES2.flatMap(s => [`${s} Life Flask`, `${s} Mana Flask`]), 'Anemic Flask'] as const
// The sets, each a page on Equipment: its rules' classes and name.
export interface FlaskSet { id: FlaskSetKey, classes: readonly string[], bases: readonly string[], what: string, tier: string }
export const FLASK_SETS: readonly FlaskSet[] = [
  { id: 'flasks', classes: ['Utility Flasks'], bases: FLASK_BASES, what: 'flasks', tier: 'flask' },
  { id: 'tinctures', classes: ['Tinctures'], bases: TINCTURE_BASES, what: 'tinctures', tier: 'flasktinc' }
]
export const FLASK_SETS2: readonly FlaskSet[] = [
  { id: 'charms', classes: ['Charms'], bases: CHARM_BASES, what: 'charms', tier: 'flaskcharm' },
  { id: 'lifemana', classes: ['Life Flasks', 'Mana Flasks'], bases: LIFE_MANA_BASES, what: 'life and mana flasks', tier: 'flasklm' }
]
export const flaskSets = (): readonly FlaskSet[] => isPoe2Loot() ? FLASK_SETS2 : FLASK_SETS
export type FlaskSetId = FlaskSetKey
// The item level whose mods are the best: 85 in PoE 1, 81 in PoE 2 (its
// flask and charm mods' last tiers, mod-tiers.json).
export const flaskTopIlvl = (): number => isPoe2Loot() ? 81 : 85
// Fresh-profile ranks: Guy's own (screenshot, 2026-11-30). Yours replace them.
const DEFAULT_RANK: Record<string, RankKey> = {
  'Ashbark Tincture': 'r3',
  'Blood Sap Tincture': 'r3',
  'Borealwood Tincture': 'r3',
  'Fulgurite Tincture': 'r3',
  'Ironwood Tincture': 'r3',
  'Oakbranch Tincture': 'r2',
  'Poisonberry Tincture': 'r3',
  'Prismatic Tincture': 'r1',
  'Rosethorn Tincture': 'r2',
  'Sporebloom Tincture': 'r3',
  'Amethyst Flask': 'r2',
  'Aquamarine Flask': 'r3',
  'Basalt Flask': 'r2',
  'Bismuth Flask': 'r1',
  'Corundum Flask': 'r3',
  'Diamond Flask': 'r1',
  'Gold Flask': 'r1',
  'Granite Flask': 'r2',
  'Iron Flask': 'r1',
  'Jade Flask': 'r2',
  'Quartz Flask': 'r2',
  'Quicksilver Flask': 'r1',
  'Ruby Flask': 'r2',
  'Sapphire Flask': 'r2',
  'Silver Flask': 'r1',
  'Stibnite Flask': 'r3',
  'Sulphur Flask': 'r1',
  'Topaz Flask': 'r2',
  // PoE 2 (first pass): the charms that save a death and the biggest flasks.
  'Silver Charm': 'r1',
  'Thawing Charm': 'r1',
  'Golden Charm': 'r1',
  'Stone Charm': 'r2',
  'Topaz Charm': 'r2',
  'Ruby Charm': 'r2',
  'Sapphire Charm': 'r2',
  'Amethyst Charm': 'r2',
  'Ultimate Life Flask': 'r1',
  'Ultimate Mana Flask': 'r1',
  'Anemic Flask': 'r1',
  'Transcendent Life Flask': 'r2',
  'Transcendent Mana Flask': 'r2'
}
export const FLASK_RANKS: RankKey[] = ['r1', 'r2', 'r3', 'rj']
export const flaskRank = (w: Pick<WeightSettings, 'ranks'>, base: string): RankKey => {
  const r = w.ranks[base]
  return r && FLASK_RANKS.includes(r) ? r : DEFAULT_RANK[base] ?? 'r3'
}
export const FLASK_RANK_LABEL: Record<FlaskRank, string> = { r1: 'Rank 1', r2: 'Rank 2', r3: 'Rank 3', rj: "Don't care" }

// Each set its own settings (Guy's F3): flasks or tinctures.
export const flaskSetOf = (base: string): FlaskSetKey => (TINCTURE_BASES as readonly string[]).includes(base) ? 'tinctures'
  : (CHARM_BASES as readonly string[]).includes(base) ? 'charms'
      : (LIFE_MANA_BASES as readonly string[]).includes(base) ? 'lifemana' : 'flasks'
export const flaskSettings = (w: Pick<WeightSettings, 'flasks'>, set: FlaskSetKey): FlaskSettings => w.flasks?.[set] ?? defaultFlaskSet()
// A row turned off counts as ×1.
const on = (f: FlaskSettings, key: string, x: number) => f.off.includes(key) ? 1 : x
export const flaskRankMult = (f: FlaskSettings, r: FlaskRank) => on(f, r, f.rank[r])
// Quality: nothing under 20%, then a step per % to 30%.
export function flaskQualMult (f: FlaskSettings, quality: number): number {
  if (quality < 20) return 1
  const n = Math.min(30, Math.floor(quality))
  return on(f, `q${n}`, f.q[n - 20])
}
export const flaskIlvlMult = (f: FlaskSettings, ilvl: number) => ilvl >= flaskTopIlvl() ? on(f, 'i85', f.i85) : 1

export function flaskWeight (w: Pick<WeightSettings, 'ranks' | 'flasks'>, base: string, quality: number, ilvl: number): number {
  const f = flaskSettings(w, flaskSetOf(base))
  return flaskRankMult(f, flaskRank(w, base) as FlaskRank) * flaskQualMult(f, quality) * flaskIlvlMult(f, ilvl)
}

// The line where Strictness puts it (as the Gear line), and where Normal,
// Big and Beam start.
export const flaskLine = (f: FlaskSettings, level: number) => lineAt(f.need, level)
export const flaskLoud = (f: FlaskSettings, line: number): number[] => f.loud.map(x => line * x)
export function flaskStep (w: Pick<WeightSettings, 'ranks' | 'flasks'>, base: string, quality: number, ilvl: number, level = REF_LEVEL): Step {
  const f = flaskSettings(w, flaskSetOf(base))
  const line = flaskLine(f, level)
  return stepOf(flaskWeight(w, base, quality, ilvl), line, flaskLoud(f, line))
}

const c = (key: string, op: string, values: Array<string | number>): FilterCondition => ({ key, op, count: null, values: values.map(String) } as FilterCondition)

// Quality bands (under 20, each % to 29, 30 and up) by item level (under 85,
// 85 and up): one rule per band and step for the bases that land there; then
// the rest hide. Maps only.
export const FLASK_Q_BANDS = [0, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30]
// From Strict, deep in maps, plain ones (white or magic, under 20% quality)
// hide whatever their rank: everything drops at the top item level there, so
// the item level bonus put every size over the line (Guy 2026-12-17). Special
// bases stay on their points.
export const PLAIN_FLASKS_OFF_FROM = 3
export const PLAIN_FLASKS_AREA = 75
const SPECIAL_FLASKS: readonly string[] = ['Anemic Flask']
export function compileFlasks (w: WeightSettings, classic = true, level = REF_LEVEL): FilterBlock[] {
  const out: FilterBlock[] = []
  const top = flaskTopIlvl()
  // Maps: area 68 in PoE 1, 65 in PoE 2.
  const maps = isPoe2Loot() ? 65 : 68
  for (const set of flaskSets()) {
    const base = [c('AreaLevel', '>=', [maps]), c('Class', '==', [...set.classes]), c('Rarity', '', ['Normal', 'Magic'])]
    const plain = set.bases.filter(b => !SPECIAL_FLASKS.includes(b))
    if (level >= PLAIN_FLASKS_OFF_FROM && plain.length) {
      out.push(block(set.tier, 0, [c('AreaLevel', '>=', [PLAIN_FLASKS_AREA]), ...base.slice(1), c('BaseType', '==', plain), c('Quality', '<', [20])], `plain ${set.what} from area ${PLAIN_FLASKS_AREA}`, classic))
    }
    for (const q of [...FLASK_Q_BANDS].reverse()) {
      for (const i of [top, 0]) {
        const by = new Map<Step, string[]>()
        for (const name of set.bases) {
          const s = flaskStep(w, name, q, i, level)
          if (s > 0) by.set(s, [...(by.get(s) ?? []), name])
        }
        for (const [s, names] of [...by].sort((x, y) => y[0] - x[0])) {
          const conds = [...base, c('BaseType', '==', names)]
          conds.push(q === 0 ? c('Quality', '<', [20]) : c('Quality', q === 30 ? '>=' : '', [q]))
          conds.push(c('ItemLevel', i ? '>=' : '<', [top]))
          out.push(block(set.tier, s, conds, `${set.what}, quality ${q ? `${q}%${q === 30 ? '+' : ''}` : 'under 20%'}, item level ${i ? `${top}+` : `under ${top}`}`, classic))
        }
      }
    }
    out.push(block(set.tier, 0, [...base, c('BaseType', '==', [...set.bases])], `${set.what} under the line`, classic))
  }
  return out
}

// Rare weights' loudness, but the flasks' own map icon: a pink raindrop for
// flasks and tinctures on the Classic palette (Guy 2026-11-29: one icon per
// class; gear is the hexagon). Colourful keeps the gear icon.
export function flaskActions (step: Step, classic = true): ReturnType<typeof stepActions> {
  if (!classic) return stepActions(step)
  return stepActions(step).map(x => x.key === 'MinimapIcon' ? { ...x, args: [x.args[0], 'Pink', 'Raindrop'] } : x.key === 'PlayEffect' ? { ...x, args: ['Pink', ...x.args.slice(1)] } : x)
}

function block (tier: string, step: Step, conds: FilterCondition[], note: string, classic: boolean): FilterBlock {
  return {
    kind: 'block',
    index: -1,
    line: 1,
    visibility: step === 0 ? 'Hide' : 'Show',
    disabled: false,
    comment: `$type->${WEIGHT_TYPE} $tier->${tier}${step} woke: rare weights, ${note}`,
    type: WEIGHT_TYPE,
    tier: `${tier}${step}`,
    conditions: conds,
    actions: flaskActions(step, classic),
    continue: false,
    section: '[[0050]] Rare weights (woke)',
    subsection: '',
    raw: [],
    dirty: true,
    added: true
  } as FilterBlock
}

// Above everything NeverSink has, with the rare weights; only while they're on.
// `classic`: the Loot palette is Classic (currency-weights.ts PALETTES).
export function applyFlasks (doc: FilterDoc, w: WeightSettings, classic = true, level = REF_LEVEL): FilterBlock[] {
  if (!w.on) return []
  const blocks = compileFlasks(w, classic, level)
  const first = doc.chunks.findIndex(ch => ch.kind === 'block')
  doc.chunks.splice(first < 0 ? doc.chunks.length : first, 0, ...blocks)
  const line = doc.blocks[0]?.line ?? 1
  blocks.forEach(b => { b.line = line })
  doc.blocks.unshift(...blocks)
  doc.blocks.forEach((b, i) => { b.index = i })
  return blocks
}
