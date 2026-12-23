// poe.ninja's exchange pages for a few currencies, as real replies cut to 9
// days (fixtures/ninja-exchange): PoE 1 Covens, PoE 2 Fate of the Vaal. Used by
// the Flips Sell for specs and by any spec that needs real currency rows.
import type { Page } from '@playwright/test'
import { fixtureText } from './harness'
import { siteDir } from './site-snap'

const page = (name: string) => JSON.parse(fixtureText(`ninja-exchange/${name}.json`))

// The overview's busiest currencies, with the divine's price as poe.ninja
// sends it (PoE 1: divines a chaos; PoE 2: exalts and chaos a divine).
// The website's pictures (site-snap.ts): poe.ninja's own replies, today's league.
export async function liveExchange (p: Page, game: 'poe1' | 'poe2') {
  await p.route(`**/poe.ninja/${game}/api/economy/exchange/**`, async route => {
    const url = new URL(route.request().url().replace(/^.*?poe\.ninja\//, 'https://poe.ninja/'))
    url.searchParams.set('league', game === 'poe1' ? 'Allflame' : 'Conquerors of Wraeclast')
    const reply = await fetch(url)
    await route.fulfill({ status: reply.status, contentType: 'application/json', body: await reply.text() })
  })
}

export async function routeExchange (p: Page, game: 'poe1' | 'poe2') {
  if (siteDir) return await liveExchange(p, game)
  const files: Record<string, string> = game === 'poe1'
    ? { 'divine-orb': 'poe1-covens-divine', 'orb-of-fusing': 'poe1-covens-orb-of-fusing', 'regal-orb': 'poe1-covens-regal-orb', 'exalted-orb': 'poe1-covens-exalted-orb' }
    : { 'divine-orb': 'poe2-fotv-divine-orb', 'orb-of-annulment': 'poe2-fotv-orb-of-annulment', 'orb-of-alchemy': 'poe2-fotv-orb-of-alchemy' }
  const overview = game === 'poe1'
    ? {
        core: { primary: 'chaos', secondary: 'divine', rates: { divine: 0.005818 }, items: [] },
        items: [
          { id: 'divine', name: 'Divine Orb', detailsId: 'divine-orb' }, { id: 'chaos', name: 'Chaos Orb', detailsId: 'chaos-orb' },
          { id: 'fusing', name: 'Orb of Fusing', detailsId: 'orb-of-fusing' }, { id: 'regal', name: 'Regal Orb', detailsId: 'regal-orb' },
          { id: 'exalted', name: 'Exalted Orb', detailsId: 'exalted-orb' }
        ],
        lines: [
          { id: 'divine', primaryValue: 171.9, volumePrimaryValue: 8194101 }, { id: 'chaos', primaryValue: 1, volumePrimaryValue: 8000000 },
          { id: 'fusing', primaryValue: 0.1524, volumePrimaryValue: 29607 }, { id: 'regal', primaryValue: 0.2419, volumePrimaryValue: 3750 },
          { id: 'exalted', primaryValue: 1.23, volumePrimaryValue: 47942 }
        ]
      }
    : {
        core: { primary: 'divine', secondary: 'chaos', rates: { exalted: 161.3, chaos: 33.03 }, items: [] },
        items: [
          { id: 'divine', name: 'Divine Orb', detailsId: 'divine-orb' }, { id: 'exalted', name: 'Exalted Orb', detailsId: 'exalted-orb' },
          { id: 'annul', name: 'Orb of Annulment', detailsId: 'orb-of-annulment' }, { id: 'alch', name: 'Orb of Alchemy', detailsId: 'orb-of-alchemy' }
        ],
        lines: [
          { id: 'divine', primaryValue: 1, volumePrimaryValue: 1616 }, { id: 'exalted', primaryValue: 0.0062, volumePrimaryValue: 1346 },
          { id: 'annul', primaryValue: 0.1198, volumePrimaryValue: 2825 }, { id: 'alch', primaryValue: 0.0026, volumePrimaryValue: 26 }
        ]
      }
  await p.route(`**/poe.ninja/${game}/api/economy/exchange/current/overview*`, route => {
    const type = new URL(route.request().url()).searchParams.get('type')
    return route.fulfill({ json: type === 'Currency' ? overview : { core: overview.core, items: [], lines: [] } })
  })
  await p.route(`**/poe.ninja/${game}/api/economy/exchange/current/details*`, route => {
    const url = new URL(route.request().url())
    const file = url.searchParams.get('type') === 'Currency' ? files[url.searchParams.get('id') ?? ''] : undefined
    return file ? route.fulfill({ json: page(file) }) : route.fulfill({ status: 404, json: {} })
  })
}
