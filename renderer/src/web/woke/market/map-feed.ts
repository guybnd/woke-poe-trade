// PoE 1's volumes for the Market map: the price download has none, so the
// Map tab asks poe.ninja's exchange (chaos traded a day) and its unique pages
// (listings) while it is open, at most every 20 minutes. PoE 2's prices carry
// their volume already (background/poe2/ninja.ts), so nothing is asked there.
import { Host } from '@/web/background/IPC'
import { exchangeVolumes, listedValues } from './market-map'

// The stackable kinds poe.ninja reads off the in-game exchange.
export const EXCHANGE_TYPES = ['Currency', 'Fragment', 'Scarab', 'Essence', 'Fossil', 'Oil', 'DeliriumOrb', 'Omen', 'DivinationCard', 'Tattoo', 'Runegraft', 'Artifact']
// Uniques have no trade count on poe.ninja: sized by what is listed.
export const UNIQUE_TYPES = ['UniqueWeapon', 'UniqueArmour', 'UniqueAccessory']

const MAX_AGE_MS = 20 * 60 * 1000

export type Volumes = Map<string, { basis: 'traded' | 'listed', byName: Map<string, number> }>

let cached: { league: string, ts: number, volumes: Promise<Volumes> } | null = null

export function loadVolumes (league: string, now = Date.now()): Promise<Volumes> {
  if (cached && cached.league === league && now - cached.ts < MAX_AGE_MS) return cached.volumes
  const volumes = fetchVolumes(league)
  const mine = { league, ts: now, volumes }
  cached = mine
  // None at all (offline): ask again next time.
  volumes.then(v => { if (!v.size && cached === mine) cached = null }, () => { if (cached === mine) cached = null })
  return volumes
}

async function fetchVolumes (league: string): Promise<Volumes> {
  const q = encodeURIComponent(league)
  const out: Volumes = new Map()
  await Promise.all([
    ...EXCHANGE_TYPES.map(async type => {
      const res = await Host.proxy(`poe.ninja/poe1/api/economy/exchange/current/overview?league=${q}&type=${type}`)
      const byName = res.ok ? exchangeVolumes(await res.json()) : null
      if (byName?.size) out.set(type, { basis: 'traded', byName })
    }),
    ...UNIQUE_TYPES.map(async type => {
      const res = await Host.proxy(`poe.ninja/poe1/api/economy/stash/current/item/overview?league=${q}&type=${type}`)
      const byName = res.ok ? listedValues(await res.json()) : null
      if (byName?.size) out.set(type, { basis: 'listed', byName })
    })
  ].map(p => p.catch(() => {})))
  return out
}
