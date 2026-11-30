// Maps on the Loot tab (Guy's picks, 2026-11-27: Maps A, normal maps under
// the slider Hidden). Normal maps are almost all worth under a chaos, so a
// price would hide every one: they show by tier instead, from the tier you
// pick. One Hide rule goes just above NeverSink's plain map tiers, so every
// special map NeverSink lists first (unique, blighted, blight-ravaged, Valdo,
// Originator, influenced, 8-mod, corrupted implicits...) still shows.
import type { FilterBlock, FilterCondition, FilterDoc } from './parse'
import type { CurrencySettings } from './currency-settings'
import { CURRENCY_TYPE } from './currency-settings'
import { OWN_REST_TYPE } from './own-base'
import { applyStyle, readStyle } from './edits'
import { MAP_BANDS } from './map-classes'
import type { StylePatch } from './edits'

const PLAIN_TIER = /^maps_[a-z]_t\d+$/

// A normal map row of your own (Guy's P1): Always hide over the slider,
// Always show under it, or a custom look. Each its own rule above the floor.
type MapRowEdit = { step?: number, supply?: number, look?: StylePatch }

export function applyMapFloor (doc: FilterDoc, cfg: Pick<CurrencySettings, 'on' | 'mapFrom'> & Partial<Pick<CurrencySettings, 'mapNormal'>> & { items?: Record<string, MapRowEdit> }): FilterBlock | null {
  if (!cfg.on) return null
  // On our own skeleton: above its plain map rules.
  const anchor = doc.blocks.find(b => b.type === 'maps' && PLAIN_TIER.test(b.tier ?? '')) ?? doc.blocks.find(b => b.type === OWN_REST_TYPE && /^maps\d+$/.test(b.tier ?? ''))
  if (!anchor) return null
  const cond = (key: string, op: string, values: string[]): FilterCondition => ({ key, op, count: null, values } as FilterCondition)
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
      actions: show ? [] : [{ key: 'SetFontSize', args: ['18'] }, { key: 'DisableDropSound', args: ['True'] }],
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
    const tierCond = [cond('MapTier', '==', [String(t)])]
    const shown = e.step === 0 ? false : (e.step ?? 0) > 0 || e.supply === 1 ? true : t >= from && from <= 16
    const band = MAP_BANDS.find(x => t >= x.from)!.style
    if (!shown && t >= from && from <= 16) out.push(make(false, `map${t}`, `tier ${t} maps, hidden by you`, tierCond))
    else if (shown && (byPrice || t < from || from > 16 || e.look)) out.push(make(true, `map${t}`, `tier ${t} maps, ${e.look ? 'your look' : 'shown by you'}`, tierCond, { fontSize: 35, ...band, icon: { size: 2, color: 'White', shape: 'Square' }, ...e.look }))
  }
  const floor = from > 1 ? make(false, 'mapfloor', `maps under tier ${from}`, [cond('MapTier', '<', [String(from)])]) : null
  if (floor) out.push(floor)
  if (!out.length) return null
  doc.chunks.splice(doc.chunks.indexOf(anchor), 0, ...out)
  doc.blocks.splice(doc.blocks.indexOf(anchor), 0, ...out)
  doc.blocks.forEach((x, i) => { x.index = i })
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
