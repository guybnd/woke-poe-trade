// PoE 1's crafts and profits in Ctrl+Space: the bench and Harvest, Blood Altar
// recipes, what map mods give, and Flips. Data files, read as it opens.
import { computed, shallowRef } from 'vue'
import { SCARAB_FLIP_TYPE } from '../../scarab-flip/widget'
import type { ScarabFlipWidget } from '../../scarab-flip/widget'
import { bestiaryLookup } from '../lookups/bestiary'
import { bestiaryData, loadBestiary } from '../lookups/bestiary-load'
import { craftLookup } from '../lookups/craft'
import type { CraftData } from '../lookups/craft'
import { flipsLookup } from '../lookups/flips'
import { loadCraftTable } from '../lookups/table-files'
import type { Lookup } from '../lookups/types'
import type { SearchProvider } from '../provider'
import { toolOn } from '../tool-on'

const table = shallowRef<CraftData | null>(null)
export const crafts: SearchProvider = {
  id: 'crafts',
  lookup: () => craftLookup(table.value),
  open: () => {
    if (!table.value) loadCraftTable().then(d => { table.value = d }).catch(() => {})
  }
}

export const beastRecipes: SearchProvider = {
  id: 'beast-recipes',
  lookup: () => bestiaryLookup(bestiaryData.value),
  open: () => { loadBestiary().catch(() => {}) }
}

// What map mods give (map-mods/bonuses.ts, from poedb): the data file and the
// lookup, both fetched on first open. The lookup is built from the live data,
// so a newer download shows up.
const bonusMods = shallowRef<{ lookup: typeof import('../lookups/map-bonus'), bonuses: typeof import('../../map-mods/bonuses') } | null>(null)
let bonusLoading = false
function loadBonuses () {
  if (bonusMods.value || bonusLoading) return
  bonusLoading = true
  Promise.all([import('../lookups/map-bonus'), import('../../map-mods/bonuses')])
    .then(async ([lookup, bonuses]) => {
      // A failed read is tried again on the next open.
      if (await bonuses.loadMapBonuses()) bonusMods.value = { lookup, bonuses }
    })
    .catch(() => {})
    .finally(() => { bonusLoading = false })
}
const bonusLookup = computed<Lookup>(() => {
  const mods = bonusMods.value
  const data = mods?.bonuses.mapBonusData.value
  return mods && data ? mods.lookup.mapBonusLookup(data) : () => []
})
export const mapBonus: SearchProvider = { id: 'map-bonus', lookup: () => bonusLookup.value, open: loadBonuses }

// With the Flips panel's settings, while it's switched on.
export const flips: SearchProvider = { id: 'flips', lookup: () => flipsLookup(toolOn<ScarabFlipWidget>(SCARAB_FLIP_TYPE) ?? null) }
