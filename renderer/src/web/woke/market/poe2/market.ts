// The Market's side list in PoE 2 (WOKEPOET-729): poe.ninja's PoE 2
// categories, grouped and named like its PoE 2 economy pages. Loaded with
// import() only in PoE 2 (MarketPrices.vue), so PoE 1 never carries it.
//
// The types are the ones background/poe2/ninja.ts files rows under, as the
// Market reads them back (market/types.ts typeForSlug): poe.ninja's
// "Fragments" and "Essences" come back as PoE 1's Fragment and Essence. Its
// omens are in Ritual (its "omens" page); the Omen category is empty in PoE 2.
import type { MarketLayout } from '../browser'
import { slugForType, typeForSlug } from '../types'
import { BUNDLED_EXCHANGE_GROUPS, type ExchangeGroup } from '@/web/background/poe2/exchange-groups'

// A category without a name of its own here takes the trade site's for its
// exchange group ("Forgemarks & Bloodmarks"), so a new league's category reads
// right with no code change. A category goes under General unless placed below.
function groupLabels (groups: readonly ExchangeGroup[]): Record<string, string> {
  const out: Record<string, string> = {}
  for (const g of groups) {
    const type = typeForSlug(slugForType(g.id))
    if (type && !out[type]) out[type] = g.label
  }
  return out
}

// With a newer groups file from the live data (MarketPrices.vue), its names.
export function poe2MarketLayout (groups: readonly ExchangeGroup[]): MarketLayout {
  return { ...POE2_MARKET, labels: { ...groupLabels(groups), ...OWN_LABELS } }
}

const OWN_LABELS: Record<string, string> = {
  Abyss: 'Abyssal Bones',
  Ritual: 'Omens',
  Delirium: 'Distilled Emotions',
  Breach: 'Breach',
  Expedition: 'Expedition',
  Verisium: 'Verisium',
  Runes: 'Runes',
  SoulCores: 'Soul Cores',
  Idols: 'Idols',
  UniqueSanctumRelic: 'Unique Relics',
  UncutGems: 'Uncut Gems',
  LineageSupportGems: 'Lineage Gems'
}

export const POE2_MARKET: MarketLayout = {
  groups: [
    { label: 'General', types: ['Currency', 'Fragment', 'Abyss', 'Delirium', 'Breach', 'Expedition', 'Verisium'] },
    { label: 'Crafting', types: ['Runes', 'Essence', 'SoulCores', 'Ritual', 'Idols'] },
    { label: 'Equipment & gems', types: ['UniqueWeapon', 'UniqueArmour', 'UniqueAccessory', 'UniqueFlask', 'UniqueCharm', 'UniqueJewel', 'UniqueTablet', 'UniqueSanctumRelic', 'UncutGems', 'LineageSupportGems'] }
  ],
  labels: { ...groupLabels(BUNDLED_EXCHANGE_GROUPS), ...OWN_LABELS },
  // The item whose art stands for the category; the first priced one otherwise.
  icons: {
    Currency: 'Exalted Orb',
    Breach: 'Breachstone',
    Expedition: 'Expedition Logbook',
    Verisium: 'Verisium'
  }
}
