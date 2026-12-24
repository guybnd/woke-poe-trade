// Drops to try against our own filter, the preset setups to try them under,
// and hostile prices. filter-guard.test.ts runs every setup through the same
// compose path the editor saves with; other tests use the small helpers.
import { composeFilter } from '@/web/woke/loot-filter/compose'
import type { ComposeInput } from '@/web/woke/loot-filter/compose'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { FilterBlock, FilterDoc } from '@/web/woke/loot-filter/parse'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'
import { tierNumber } from '@/web/woke/loot-filter/preset-rules'
import type { Presets } from '@/web/woke/loot-filter/presets'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { ownTables } from '@/web/woke/loot-filter/own-lists'

export function facts (p: Partial<ItemFacts>): ItemFacts {
  return {
    name: p.baseType ?? 'x',
    rarity: 'Normal',
    influences: [],
    explicitModNames: [],
    areaLevel: 83,
    itemLevel: 83,
    identified: true,
    corrupted: false,
    mirrored: false,
    fractured: false,
    synthesised: false,
    replica: false,
    foulborn: false,
    vestigial: false,
    crucibleTree: false,
    transfigured: false,
    imbued: false,
    exceptional: false,
    zanaMemory: false,
    blightedMap: false,
    uberBlightedMap: false,
    anyEnchantment: false,
    hasImplicitMod: false,
    enchantments: [],
    enchantPassiveNodes: [],
    exarchTier: 0,
    eaterTier: 0,
    corruptedMods: 0,
    memoryStrands: 0,
    quality: 0,
    socketGroups: [],
    ...p
  }
}

// ---- How a drop looks ----

const SOUND_KEYS = ['PlayAlertSound', 'PlayAlertSoundPositional', 'CustomAlertSound', 'CustomAlertSoundOptional']

export interface Look {
  shown: boolean
  sound: boolean
  beam: boolean
  icon: boolean
  font: number
  rule: string
  // The rule's rank (1 the top), null when it has none.
  rank: number | null
}

export function lookOf (actions: FilterBlock['actions'], visibility: string, block: FilterBlock | null): Look {
  const font = actions.find(a => a.key === 'SetFontSize')
  return {
    shown: visibility !== 'Hide',
    // DisableDropSound only stops the game's plain drop sound, not these.
    sound: actions.some(a => SOUND_KEYS.includes(a.key)),
    beam: actions.some(a => a.key === 'PlayEffect' && a.args[0] !== 'None'),
    icon: actions.some(a => a.key === 'MinimapIcon' && a.args[0] !== '-1'),
    font: font ? Number(font.args[0]) : 32,
    rule: block ? `${block.type}/${block.tier}` : '(none)',
    rank: block ? tierNumber(block) : null
  }
}

export function dropLook (doc: FilterDoc, f: Partial<ItemFacts>): Look {
  const m = matchItem(doc, facts(f))
  return lookOf(m.actions, m.visibility, m.final?.block ?? null)
}

// ---- Hostile prices ----
// Everything not named here is worth almost nothing, so every price rule hides
// as much as it ever could.
export const VALUABLE: Record<string, number> = {
  'Mirror of Kalandra': 100_000,
  'Divine Orb': 200,
  'Mirror Shard': 5_000,
  'Fracturing Orb': 1_500,
  "Awakener's Orb": 400,
  'Sacred Orb': 300,
  'Leather Belt': 30_000,
  'Heavy Belt': 60_000,
  'The Apothecary': 40_000,
  'House of Mirrors': 100_000,
  "The Maven's Writ": 300
}

export function hostilePrices (): ComposeInput['prices'] {
  const lookup: PriceLookup = (_g, base) => ({ chaos: VALUABLE[base] ?? 0.01, thin: false })
  return { lookup, safety: lookup, loot: lookup, pricedTypes: null }
}

export interface Setup {
  name: string
  presets: Presets
  netOn?: boolean
}

// Our own PoE 1 filter at a strictness, under a setup.
export function compose (level: string, s: Setup) {
  return composeFilter(ownBaseText(level), {
    presets: s.presets,
    rules: [],
    edits: [],
    buildRules: { ...DEFAULT_BUILD_RULES },
    build: { buildName: 'Arc', gems: ['Arc'], linkColours: [], uniqueBases: [], rareBases: [], weaponClasses: ['Wands'] },
    safetyNet: { on: s.netOn ?? false, minChaos: 20 },
    prices: hostilePrices(),
    // As disenchant/calc dustBases makes it: only bases where every unique is
    // cheap enough, so never one a precious unique drops on.
    dustList: ['Ezomyte Burgonet', 'Iron Ring'],
    heldBack: () => false,
    stackHeld: () => false,
    own: ownTables.value
  })
}

// The Loot and Equipment tabs on, as every filter has them, and the rest as given.
export function presets (patch: Partial<Presets>): Presets {
  const d = defaultPresets()
  d.currency.on = true
  d.weights.on = true
  return normalizePresets({ ...d, ...JSON.parse(JSON.stringify(patch)) })
}
