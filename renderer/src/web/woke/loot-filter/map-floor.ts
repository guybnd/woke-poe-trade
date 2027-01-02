// Maps on the Loot tab (Maps A, normal maps under the slider Hidden). Normal
// maps are almost all worth under a chaos, so a price would hide every one:
// they show by tier instead, from the tier you pick. One Hide rule goes just
// above NeverSink's plain map tiers, so every special map NeverSink lists
// first (unique, blighted, blight-ravaged, Valdo, Originator, influenced,
// 8-mod, corrupted implicits...) still shows.
import { act, cond, insertBlocks } from './filter-parts'
import type { FilterBlock, FilterCondition, FilterDoc } from './parse'
import type { CurrencySettings } from './currency-settings'
import { CURRENCY_TYPE } from './currency-settings'
import { OWN_REST_TYPE } from './own-base'
import { applyStyle, readStyle } from './edits'
import { MAP_BANDS, normalMapLook } from './map-classes'
import type { StylePatch } from './edits'

const PLAIN_TIER = /^maps_[a-z]_t\d+$/

// A normal map row of your own: Always hide over the slider, Always show
// under it, or a custom look. Each its own rule above the floor.
type MapRowEdit = { step?: number, supply?: number, look?: StylePatch }

// The first plain map rule; on our own skeleton, its own.
export const plainMapAnchor = (doc: FilterDoc): FilterBlock | undefined =>
  doc.blocks.find(b => b.type === 'maps' && PLAIN_TIER.test(b.tier ?? '')) ?? doc.blocks.find(b => b.type === OWN_REST_TYPE && /^maps\d+$/.test(b.tier ?? ''))

export function applyMapFloor (doc: FilterDoc, cfg: Pick<CurrencySettings, 'on' | 'mapFrom'> & Partial<Pick<CurrencySettings, 'mapNormal'>> & { items?: Record<string, MapRowEdit> }): FilterBlock | null {
  if (!cfg.on) return null
  const anchor = plainMapAnchor(doc)
  if (!anchor) return null
  const make = (show: boolean, tier: string, note: string, conds: FilterCondition[], look?: StylePatch): FilterBlock => {
    const b = {
      kind: 'block',
      index: -1,
      line: anchor.line,
      visibility: show ? 'Show' : 'Hide',
      disabled: false,
      comment: `$type->${CURRENCY_TYPE} $tier->${tier} woke: ${note}`,
      type: CURRENCY_TYPE,
      tier,
      conditions: [cond('Class', '==', ['Maps']), ...conds],
      actions: show ? [] : [act('SetFontSize', 18), act('DisableDropSound', 'True')],
      continue: false,
      section: anchor.section,
      subsection: anchor.subsection,
      raw: [],
      dirty: true,
      added: true
    } as FilterBlock
    if (look) applyStyle(b, look)
    return b
  }
  const out: FilterBlock[] = []
  // Normal maps' Show it: Always show is every tier, Always hide none, By price
  // estimate no floor (currency-weights writes each tier's price rules).
  const byPrice = cfg.mapNormal === 'auto'
  const from = cfg.mapNormal === 'always' || byPrice ? 1 : cfg.mapNormal === 'off' ? 17 : cfg.mapFrom > 1 ? cfg.mapFrom : 1
  for (let t = 16; t >= 1; t--) {
    const e = cfg.items?.[`Map (Tier ${t})`]
    if (!e || (byPrice && e.step == null && e.supply !== 1)) continue
    const tierCond = [cond('MapTier', '==', [t])]
    const shown = e.step === 0 ? false : (e.step ?? 0) > 0 || e.supply === 1 ? true : t >= from && from <= 16
    if (!shown && t >= from && from <= 16) out.push(make(false, `map${t}`, `tier ${t} maps, hidden by you`, tierCond))
    else if (shown && (byPrice || t < from || from > 16 || e.look)) out.push(make(true, `map${t}`, `tier ${t} maps, ${e.look ? 'your look' : 'shown by you'}`, tierCond, { fontSize: 35, ...normalMapLook(t), ...e.look }))
  }
  const floor = from > 1 ? make(false, 'mapfloor', `maps under tier ${from}`, [cond('MapTier', '<', [from])]) : null
  if (floor) out.push(floor)
  if (!out.length) return null
  insertBlocks(doc, doc.chunks.indexOf(anchor), out)
  return floor ?? out[0]
}

// Normal maps' look lives in map-classes.ts (the Loot tab reads it too).
export { MAP_BANDS }

export function applyMapLooks (doc: FilterDoc, cfg: Pick<CurrencySettings, 'on'>): number {
  if (!cfg.on) return 0
  let n = 0
  for (const b of doc.blocks) {
    const m = b.type === 'maps' && b.visibility === 'Show' ? /^maps_[a-z]_t(\d+)$/.exec(b.tier ?? '') : null
    if (!m) continue
    const band = MAP_BANDS.find(x => Number(m[1]) >= x.from)!
    const icon = readStyle(b.actions).icon
    applyStyle(b, { ...band.style, ...(icon ? { icon: { ...icon, color: 'White', shape: 'Square' } } : {}) })
    b.dirty = true
    n++
  }
  return n
}

// A map's box by rarity, and its outline while nothing else colours it.
const TINT = [
  { rarity: 'Rare', bg: [255, 238, 110], edge: [190, 140, 0] },
  { rarity: 'Magic', bg: [168, 172, 255], edge: [70, 70, 210] }
]
const isRgb = (c: readonly number[] | null | undefined, want: readonly number[]) => !!c && want.every((v, i) => c[i] === v)

// Every map rule still in its own white box gets a copy per rarity above it, and a plain one a red
// outline while corrupted. It runs after your own changes, so a map in colours of your own stays as you set it.
export function tintMaps (doc: FilterDoc, colourBlind: boolean): void {
  for (const b of [...doc.blocks]) {
    const cls = b.conditions.find(c => c.key === 'Class')
    const bases = b.conditions.find(c => c.key === 'BaseType')?.values ?? []
    const map = (b.type === CURRENCY_TYPE || b.type === OWN_REST_TYPE) &&
      ((cls?.values.length === 1 && cls.values[0] === 'Maps') || (bases.length > 0 && bases.every(v => v.startsWith('Map (Tier ') || v.endsWith(' Map'))))
    if (b.visibility !== 'Show' || !map) continue
    const copies = tinted(b, colourBlind)
    const line = b.line
    insertBlocks(doc, doc.chunks.indexOf(b), copies)
    copies.forEach(x => { x.line = line })
  }
}
function tinted (b: FilterBlock, colourBlind: boolean): FilterBlock[] {
  const p = readStyle(b.actions)
  const grey = [255, 214, 168].find(v => isRgb(p.background, [v, v, v]))
  if (!isRgb(p.text, [0, 0, 0]) || grey == null) return []
  const own = b.conditions.find(c => c.key === 'Rarity')
  const plain = isRgb(p.border, [150, 150, 150])
  const out: FilterBlock[] = []
  for (const corrupt of [true, false]) {
    if (corrupt && (!plain || b.conditions.some(c => c.key === 'Corrupted'))) continue
    for (const t of [...TINT, ...(corrupt ? [{ rarity: null, bg: [255, 255, 255], edge: [0, 0, 0] }] : [])]) {
      if (t.rarity && own && !(own.op === '' && own.values.includes(t.rarity))) continue
      const x: FilterBlock = { ...b, conditions: t.rarity ? [...b.conditions.filter(c => c.key !== 'Rarity'), cond('Rarity', '', [t.rarity])] : [...b.conditions], actions: [...b.actions], added: true }
      const look: StylePatch = { background: [...t.bg.map(v => Math.round(v * grey / 255)), p.background?.[3] ?? 255] as StylePatch['background'] }
      if (corrupt) {
        x.conditions.push(cond('Corrupted', '', ['True']))
        look.border = [215, 0, 0, 255]
        if (p.icon?.color === 'White') look.icon = { ...p.icon, color: colourBlind ? 'Orange' : 'Red' }
      } else if (plain) look.border = [...t.edge, 255] as StylePatch['border']
      applyStyle(x, look)
      out.push(x)
    }
  }
  return out
}
