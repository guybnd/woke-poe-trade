import fs from 'fs'
import { fileURLToPath } from 'url'
import type { Page } from '@playwright/test'
import { test, fixtureText } from './harness'
import { poe2League, routePoe2 } from './poe2-world'
const DENSE = fileURLToPath(new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url))
const FULL = [0, 0, 0, 0, 0, 0, 0]
const THIN = [0, null, null, null, 0, 0, 0]
const line = (name: string, chaos: number, graph: Array<number | null>) => ({ name, variant: '20/20', chaos, graph })
const GEMS = JSON.stringify({
  type: 'SkillGem',
  lines: [
    line('Dominating Blow of Inspiring', 99000, THIN),
    line('Summon Stone Golem of Safeguarding', 88000, FULL),
    // A thin base gem has to keep its price: unknown bases count as free.
    line('Summon Stone Golem', 500, THIN)
  ]
})

const DENSE2 = '**/poe.ninja/poe1/api/economy/current/dense/overviews*'
const EXCHANGE = '**/poe.ninja/poe1/api/economy/exchange/current/overview*'
// Allflame prices, 5 Nov 2026: chaos, and chaos traded in the last day.
const ORBS: Array<[string, number, number]> = [
  ["Armoursmith's Delirium Orb", 12.3, 812],
  ["Jeweller's Delirium Orb", 16.89, 1866],
  ["Blacksmith's Delirium Orb", 17.1, 1607],
  ['Whispering Delirium Orb', 7, 70],
  ['Fine Delirium Orb', 37.55, 5701],
  ["Diviner's Delirium Orb", 34.6, 496]
]
// Covens prices, 22 Nov 2026.
const THREADS: Array<[string, number, number]> = [
  ['Legion Thread', 4, 414436],
  ['Abyss Thread', 3.6, 325490],
  ['Bestiary Thread', 2.7, 215574],
  ['Ultimatum Thread', 2.1, 218292],
  ['Blight Thread', 0.7, 45841],
  ['Breach Thread', 0.4, 18055],
  ['Ritual Thread', 0.4, 19891],
  ['Betrayal Thread', 0.3, 12489],
  ['Incursion Thread', 0.3, 10958],
  ['Expedition Thread', 0.2, 10978]
]
const OILS: Array<[string, number, number]> = [
  ['Violet Oil', 1.46, 124],
  ['Crimson Oil', 6.11, 437],
  ['Black Oil', 13.38, 1111],
  ['Opalescent Oil', 43.82, 402]
]

function exchangeFeed (rows: Array<[string, number, number]>) {
  return {
    core: { primary: 'chaos', items: [], rates: {} },
    items: rows.map(([name]) => ({ id: name, name })),
    lines: rows.map(([name, primaryValue, volumePrimaryValue]) => ({ id: name, primaryValue, volumePrimaryValue }))
  }
}

async function routePrices (overlay: { page: Page }) {
  const dense = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
  dense.itemOverviews.push(
    { type: 'DeliriumOrb', lines: ORBS.map(([name, chaos]) => ({ name, chaos, graph: [] })) },
    { type: 'Oil', lines: OILS.map(([name, chaos]) => ({ name, chaos, graph: [] })) },
    { type: 'Thread', lines: THREADS.map(([name, chaos]) => ({ name, chaos, graph: [] })) }
  )
  dense.currencyOverviews[0].lines.push({ name: 'Primal Crystallised Lifeforce', chaos: 0.033, graph: [] })
  await overlay.page.route(DENSE2, route => route.fulfill({ json: dense }))
  await overlay.page.route(EXCHANGE, route => {
    const type = new URL(route.request().url()).searchParams.get('type')
    const rows = type === 'DeliriumOrb' ? ORBS : type === 'Oil' ? OILS : type === 'Thread' ? THREADS : []
    return route.fulfill({ json: exchangeFeed(rows) })
  })
}

const home = `2026/11/04 19:00:00 1 abc [DEBUG Client 1] Generating level 60 area "HideoutFelled" with seed 1`
const say = `2026/11/04 19:00:01 1 abc [INFO Client 1] : You have entered Felled Hideout.`
const w = (n: string, v: object) => ({ type: 'Currency', name: n, variant: '', ...v })
for (const [poe2, type, id, more] of [
  [false, 'woke-lab-gems', 'lab-gems', {}], [false, 'woke-scarab-flip', 'scarab-flip', {}],
  [false, 'woke-market-tracker', 'market', { watchlist: [w('Divine Orb', { aboveDiv: 0.001 }), w('Mirror of Kalandra', { belowDiv: 9999999 }), w('Orb of Alchemy', { belowDiv: 45 })] }],
  [true, 'woke-market-tracker', 'market', { poe2: { minChaos: 5, typeFilter: '', watchlist: [w('Divine Orb', { aboveDiv: 0.0001 }), w('Mirror of Kalandra', { belowDiv: 9999999 }), w('Exalted Orb', { belowDiv: 45 })] } }]
] as const) test(`card ${id} ${poe2 ? 2 : 1}`, async ({ overlay, fakeApp }) => {
  if (poe2) await routePoe2(overlay)
  if (id === 'lab-gems') await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({ contentType: 'application/json', body: fs.readFileSync(DENSE, 'utf8').replace(/\[\s*\{"type":"/, () => `[${GEMS},{"type":"`) }))
  if (id === 'scarab-flip') await routePrices(overlay)
  await overlay.boot({ ...(poe2 ? { game: 'poe2', patch: poe2League } : {}), widgets: [{ wmType: type, wmWants: 'show', view: 'watchlist', period: '24h', minChaos: 5, typeFilter: '', watchlist: [], ...more }] } as never)
  await overlay.page.waitForTimeout(6000)
  await overlay.log([id === 'lab-gems' ? `2026/11/04 19:00:00 1 abc [DEBUG Client 1] Generating level 75 area "EndGame_Labyrinth_estate_passage" with seed 1` : home])
  await overlay.page.waitForTimeout(6000)
  await overlay.snap(`zzcard ${id} ${poe2 ? 2 : 1} before`)
  await overlay.hoverDockIcon(id)
  await overlay.page.waitForTimeout(700)
  await overlay.snap(`zzcard ${id} ${poe2 ? 2 : 1}`)
})
