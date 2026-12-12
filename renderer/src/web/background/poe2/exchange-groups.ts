// The trade site's PoE 2 bulk exchange groups (data/poe2/exchange-groups.json,
// scripts/poe2-exchange-groups.mjs): poe.ninja's PoE 2 exchange categories go
// by the same ids, and each group's names are every item in it, priced or not
// (the Market's list, market/poe2/catalogue.ts). Read from the live data, so a
// newer file reaches players without a release.

import BUNDLED from '../../../../public/data/poe2/exchange-groups.json'

export interface ExchangeGroup { id: string, label: string, names: string[] }

// The app's own copy, for when the live data can't be read.
export const BUNDLED_EXCHANGE_GROUPS: ExchangeGroup[] = BUNDLED.groups

let loading: Promise<ExchangeGroup[] | null> | null = null
let watching = false

function isGroups (v: unknown): v is ExchangeGroup[] {
  return Array.isArray(v) && v.every(g => g && typeof g.id === 'string' && typeof g.label === 'string' && Array.isArray(g.names))
}

export async function loadExchangeGroups (): Promise<ExchangeGroup[] | null> {
  const { dataFileUrl, onSharedDataChange } = await import('@/web/woke/app/live-data')
  if (!watching) {
    watching = true
    onSharedDataChange(() => { loading = null })
  }
  loading ??= fetch(dataFileUrl('poe2/exchange-groups.json'))
    .then(async res => res.ok ? (await res.json() as { groups?: unknown }).groups : null)
    .then(g => isGroups(g) ? g : null)
    .catch(() => null)
  const got = await loading
  // A failed read is tried again next time.
  if (!got) loading = null
  return got
}
