// PoE 2's exceptional uniques: their kinds, multipliers and rules.
import type { CStep, CurrencySettings, ExceptionalId } from './currency-settings'
import { cond } from './filter-parts'
import { gateConds } from './levelling'
import { uniqueTop } from './loot-item'
import type { CurrencyItem } from './loot-item'
import { currencyLook } from './loot-looks'
import { block } from './loot-rules'
import { stepAtPrice } from './loot-steps'
import { OVERSOCKET } from './oversocket2'
import type { FilterBlock, FilterCondition } from './parse'

// PoE 2's exceptional uniques (Guy 2026-12-16): one counts as the priciest
// unique on its base times its kind's multiplier, so a cheap unique with an
// extra socket still shows loud. Through Uber strict every one shows at
// least Small; at Uber plus the multiplied price decides. First match wins,
// so the kinds go biggest multiplier first. Your Off sections and steps
// don't hide them: they sit above the unique rows.
export interface ExceptionalKind { id: ExceptionalId, label: string, mult: number, conds: FilterCondition[][] }
export const EXCEPTIONAL_KINDS: readonly ExceptionalKind[] = [
  { id: 'twice', label: 'twice corrupted', mult: 50, conds: [[cond('TwiceCorrupted', '', ['True'])]] },
  // One socket more than the class rolls (oversocket2.ts); a corruption's
  // extra socket isn't one.
  { id: 'socket', label: 'extra socket', mult: 25, conds: OVERSOCKET.map(([n, cls]) => [cond('Corrupted', '', ['False']), cond('Sockets', '>=', [n]), cond('Class', '==', [...cls])]) },
  { id: 'q28', label: '28%+ quality', mult: 20, conds: [[cond('Quality', '>=', [28])]] },
  // Corrupted with one socket more than the class rolls (Guy 2026-12-17: a
  // corrupted 3-socket Briskwrap hid at 0.75 ex): often a Vaal Orb's, so less.
  { id: 'socketc', label: 'extra socket, corrupted', mult: 12, conds: OVERSOCKET.map(([n, cls]) => [cond('Corrupted', '', ['True']), cond('Sockets', '>=', [n]), cond('Class', '==', [...cls])]) },
  { id: 'q25', label: '25%+ quality', mult: 12, conds: [[cond('Quality', '>=', [25])]] },
  { id: 'q23', label: '23%+ quality', mult: 8, conds: [[cond('Quality', '>=', [23])]] },
  { id: 'q21', label: '21%+ quality', mult: 5, conds: [[cond('Quality', '>=', [21])]] }
]
// Our own PoE 2 skeleton's unique specials the priced rules replace.
export const EXCEPTIONAL_SPECIALS = new Set(['own2xcorrupted', 'ownoverqual'])
// The kinds with your multipliers (the Uniques page's Exceptional rows),
// biggest first: an item of two kinds gets the bigger one.
export function exceptionalKinds (cfg: Pick<CurrencySettings, 'exceptional'>): ExceptionalKind[] {
  return EXCEPTIONAL_KINDS.map(k => ({ ...k, mult: cfg.exceptional?.[k.id] ?? k.mult })).sort((a, b) => b.mult - a.mult)
}
// Through this level every exceptional unique shows at least Small.
const EXCEPTIONAL_FLOOR_UNTIL = 5
// One exceptional unique's step at this level.
function exceptionalStep (cfg: CurrencySettings, it: Pick<CurrencyItem, 'chaos' | 'uniques' | 'cat'>, mult: number): CStep {
  const s = stepAtPrice(cfg, it.cat, uniqueTop(it) * mult)
  return cfg.level != null && cfg.level <= EXCEPTIONAL_FLOOR_UNTIL ? Math.max(1, s) as CStep : s
}
// Per kind: the step most rows get is one rule with no BaseType (an unknown
// base gets it too); the bases with another step are listed above it.
export function exceptionalBlocks (cfg: CurrencySettings, items: CurrencyItem[]): FilterBlock[] {
  const area = gateConds(cfg)
  const out: FilterBlock[] = []
  const floor = cfg.level != null && cfg.level <= EXCEPTIONAL_FLOOR_UNTIL ? 1 : 0
  for (const k of exceptionalKinds(cfg)) {
    const by = new Map<CStep, string[]>()
    for (const it of items) {
      const s = exceptionalStep(cfg, it, k.mult)
      const list = by.get(s) ?? []
      list.push(...(it.bts ?? [it.bt ?? it.name]))
      by.set(s, list)
    }
    const common = ([...by.entries()].sort((x, y) => y[1].length - x[1].length || y[0] - x[0])[0]?.[0] ?? floor) as CStep
    const look = (s: CStep) => currencyLook(s, 'uniqplain', cfg)
    for (const conds of k.conds) {
      for (const [s, bases] of [...by.entries()].sort((x, y) => y[0] - x[0])) {
        if (s === common || s === 0) continue
        out.push(block(s, [...area, cond('Rarity', '', ['Unique']), ...conds, cond('BaseType', '==', [...new Set(bases)].sort())], `exceptional unique, ${k.label} (×${k.mult})`, look(s), 'uniqplain'))
      }
      // Under the line at Uber plus: the bases that pass were listed; the
      // rest goes on to the unique rows, whose plain price is lower still.
      if (common > 0) out.push(block(common, [...area, cond('Rarity', '', ['Unique']), ...conds], `exceptional unique, ${k.label} (×${k.mult})`, look(common), 'uniqplain'))
    }
  }
  return out
}
