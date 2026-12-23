// The loot filter guard: whatever presets are on, and however cheap prices
// call everything else, the most valuable drops still show, beep and beam.
import { beforeAll, describe, expect, it } from 'vitest'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import { loadBaseRanks } from '@/web/woke/loot-filter/base-ranks'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { LOOK_LIMITS } from '@/web/woke/loot-filter/look'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { loadGameData } from '../helpers/game-data'
import { VALUABLE, compose, dropLook, presets } from '../helpers/filter-guard'
import type { Setup } from '../helpers/filter-guard'

const LEVELS = ['0-SOFT', '2-SEMI-STRICT', '4-VERY-STRICT', '6-UBER-PLUS-STRICT']

const stack = (baseType: string, itemClass = 'Stackable Currency'): Partial<ItemFacts> => ({ itemClass, baseType, stackSize: 1 })
const belt = (baseType: string): Partial<ItemFacts> => ({ itemClass: 'Belts', baseType, rarity: 'Unique', width: 2, height: 1 })
const DROPS: Record<string, Partial<ItemFacts>> = {
  ...Object.fromEntries(['Mirror of Kalandra', 'Divine Orb', 'Mirror Shard', 'Fracturing Orb', "Awakener's Orb", 'Sacred Orb'].map(b => [b, stack(b)])),
  'The Apothecary': stack('The Apothecary', 'Divination Cards'),
  'House of Mirrors': stack('House of Mirrors', 'Divination Cards'),
  "The Maven's Writ": stack("The Maven's Writ", 'Map Fragments'),
  'Headhunter': belt('Leather Belt'),
  'Mageblood': belt('Heavy Belt'),
  'Divine Orb while levelling': { ...stack('Divine Orb'), areaLevel: 45 }
}

// Each preset that still changes the filter, at its harshest.
const HARSHEST = {
  quiet: { on: true, keepTiers: 2 },
  beams: { on: true, keepTiers: 2 },
  volume: { on: true, percent: 5 },
  look: { on: true, size: LOOK_LIMITS.size.min, background: LOOK_LIMITS.background.min, colour: LOOK_LIMITS.colour.min },
  bigger: { on: true, size: 45 },
  colourBlind: { on: true },
  hideFlasks: { on: true },
  weapons: { on: true, archetype: 'custom' as const, classes: ['Wands'] },
  dust: { on: true, fromPrices: true, line: 100 },
  sixSockets: { on: true },
  vendorQuality: { on: true },
  msBoots: { on: true },
  chaosRecipe: { on: true, slots: defaultPresets().chaosRecipe.slots }
}
// As a profile from an older version can hold them: every preset switched on,
// the ones that no longer do anything too.
const every = (() => {
  const d = presets({})
  for (const p of Object.values(d) as unknown as Array<{ on: boolean }>) p.on = true
  return normalizePresets({ ...d, ...HARSHEST })
})()
const SETUPS: Setup[] = [
  { name: 'no presets', presets: presets({}) },
  ...Object.entries(HARSHEST).map(([k, v]) => ({ name: k, presets: presets({ [k]: v }) })),
  { name: 'every preset', presets: every },
  { name: 'every preset, safety net on', presets: every, netOn: true }
]

beforeAll(async () => {
  await loadGameData()
  await loadOwnTables()
  await loadBaseRanks()
}, 600_000)

describe('valuable drops under every preset', () => {
  it('has a hostile price for each', () => {
    for (const [name, f] of Object.entries(DROPS)) expect(VALUABLE[f.baseType!], name).toBeGreaterThan(0)
  })

  it.each(LEVELS)('show, beep and beam at %s', level => {
    const lost: string[] = []
    for (const s of SETUPS) {
      const { doc } = compose(level, s)
      for (const [name, f] of Object.entries(DROPS)) {
        const l = dropLook(doc, f)
        if (!l.shown || !l.sound || !l.beam) lost.push(`${s.name}: ${name} shown ${l.shown}, sound ${l.sound}, beam ${l.beam} (${l.rule})`)
      }
    }
    expect(lost).toEqual([])
  }, 120_000)

  it('and the game can read every setup', () => {
    const bad = SETUPS.flatMap(s => validateFilter(compose('4-VERY-STRICT', s).doc).map(p => `${s.name}: ${p.message}`))
    expect(bad).toEqual([])
  }, 120_000)
})
