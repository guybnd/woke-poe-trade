// poe.ninja's cluster jewel prices (one request, ~800 lines), for the loot
// filter's cluster price rules. The app's price download has no cluster
// jewels, so this asks for them when the editor needs prices, at most hourly.
import { activeGame } from '../game'
import { ninjaOverview } from '../shared/ninja-overview'
import { readClusterLines } from './cluster-prices'
import type { NinjaClusterLine } from './cluster-prices'

const cluster = ninjaOverview({ type: 'ClusterJewel', parse: (lines: NinjaClusterLine[]) => readClusterLines(lines) })

export const clusterPrices = cluster.data
export const clusterPricesError = cluster.error

export function loadClusterPrices (league: string | null | undefined): Promise<void> {
  // PoE 2 has no cluster jewels, and PoE 1's poe.ninja none of its leagues.
  return activeGame.value === 'poe2' ? Promise.resolve() : cluster.load(league)
}

// This league's prices, or null.
export const clusterPricesFor = cluster.pricesFor
