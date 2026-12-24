// PoE 1's bosses in Ctrl+Space: their entry and drops, the Nightmare ones,
// Templar Vaults, and where an item drops.
import { shallowRef } from 'vue'
import { AppConfig } from '@/web/Config'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { isModuleOn } from '../../modules'
import { BOSS_RUNS_TYPE } from '../../boss-runs/widget'
import type { BossRunsWidget } from '../../boss-runs/widget'
import { loadVaults } from '../../vaults/vaults'
import type { VaultTable } from '../../vaults/vaults'
import { bossLookup, dropLookupWith } from '../lookups/bosses'
import { nightmareLookup } from '../lookups/nightmare'
import { vaultLookup } from '../lookups/vaults'
import { fixed } from '../provider'
import type { SearchProvider } from '../provider'
import { toolOn } from '../tool-on'

// Boss runs' settings for the Nightmare cards; null with the module off.
const prefs = () => isModuleOn(AppConfig(), 'boss-runs') ? (toolOn<BossRunsWidget>(BOSS_RUNS_TYPE) ?? {} as BossRunsWidget) : null

const table = shallowRef<VaultTable | null>(null)
onSharedDataChange(() => { table.value = null })
function load () {
  if (!table.value) loadVaults().then(t => { table.value = t }).catch(() => {})
}

export const bosses = fixed('bosses', bossLookup)
export const nightmare: SearchProvider = { id: 'nightmare', lookup: () => nightmareLookup(prefs(), table.value) }
export const vaults: SearchProvider = { id: 'vaults', lookup: () => vaultLookup(table.value), open: load }
export const bossDrops: SearchProvider = { id: 'boss-drops', lookup: () => dropLookupWith(prefs()) }
