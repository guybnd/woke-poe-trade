// The Loot / + Inflation switch as it is now (inflation.ts), from the app config.
import { AppConfig } from '@/web/Config'
import { countsInflation } from './inflation'
import type { InflationHolder } from './inflation'

export function inflationNow (): boolean {
  return countsInflation(AppConfig() as unknown as InflationHolder)
}
