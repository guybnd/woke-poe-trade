/* eslint-disable @typescript-eslint/no-explicit-any -- the component's own setup state */
// A data download landing while Ctrl+Space's lists load or are held: the newer
// data wins, however late the older file arrives.
import fs from 'fs'
import path from 'path'
import { ref } from 'vue'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { mountSetup, settle, stubPage } from '../helpers/mount-setup'

const listeners = vi.hoisted(() => new Set<() => void>())
vi.mock('@/web/woke/app/live-data', async (original) => ({
  ...await original<typeof import('@/web/woke/app/live-data')>(),
  onSharedDataChange: (fn: () => void) => { listeners.add(fn); return () => { listeners.delete(fn) } }
}))
const download = () => { for (const fn of [...listeners]) fn() }
const ctx = { price: () => null } as any
const publicData = (file: string) => fs.readFileSync(path.resolve(__dirname, '../../public/data', file), 'utf8')

/** Each fetch waits until answered here, in the order asked. */
const asked: Array<{ url: string, answer: (json: unknown) => void }> = []
const realFetch = globalThis.fetch
function holdFetches () {
  asked.length = 0
  vi.stubGlobal('fetch', (url: string) => new Promise(resolve => { asked.push({ url: String(url), answer: json => { resolve(new Response(JSON.stringify(json))) } }) }))
}

/** Asks, downloads new data, asks again; then the new file arrives before the old one. */
async function oldFileLast (ask: () => unknown, file: string, older: unknown, newer: unknown) {
  // Nothing held from the test before.
  download()
  holdFetches()
  ask()
  await settle()
  download()
  ask()
  await settle()
  const mine = asked.filter(a => a.url.endsWith(file))
  expect(mine).toHaveLength(2)
  mine[1].answer(newer)
  await settle()
  mine[0].answer(older)
  await settle()
}

beforeAll(async () => {
  stubPage()
  const C = await import('@/web/Config')
  await import('@/web/background/Prices')
  C.updateConfig(C.defaultConfig())
}, 60_000)
afterEach(() => { vi.stubGlobal('fetch', realFetch) })

describe('PoE 2: the older file arrives last', () => {
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en') }, 60_000)
  const text = JSON.parse(publicData('poe2/item-text.json'))

  it('charms', async () => {
    const { provider } = await import('@/web/woke/search/poe2/charms')
    const [name, charm] = Object.entries<any>(text.flasks).find(([, f]) => f.kind === 'charm')!
    const only = (n: string) => ({ ...text, flasks: { [n]: charm } })
    await oldFileLast(() => provider.lookup(), 'item-text.json', only('Old Charm'), only(name))
    expect(JSON.stringify(provider.lookup()('charms', ctx))).toContain(name)
    expect(JSON.stringify(provider.lookup()('charms', ctx))).not.toContain('Old Charm')
  })

  it('quality', async () => {
    const { provider } = await import('@/web/woke/search/poe2/quality')
    await oldFileLast(() => provider.lookup(), 'item-text.json', { ...text, stackables: {} }, text)
    expect(provider.lookup()('quality armour', ctx).length).toBeGreaterThan(0)
  })

  it('"a vs b"', async () => {
    const { loadCompareData } = await import('@/web/woke/search/lookups/compare-data')
    const file = JSON.parse(publicData('poe2/uniques.json'))
    await oldFileLast(loadCompareData, 'uniques.json', { uniques: {} }, file)
    expect(loadCompareData()!.facts('Mageblood')).toBeTruthy()
  })
})

describe('PoE 1: "a vs b", the older file arrives last', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') }, 60_000)
  it('keeps the newer uniques', async () => {
    const { loadCompareData } = await import('@/web/woke/search/lookups/compare-data')
    const newer = { Headhunter: JSON.parse(publicData('tips/uniques.json')).Headhunter }
    download()
    holdFetches()
    loadCompareData()
    await settle()
    download()
    loadCompareData()
    await settle()
    const [old, fresh] = ['uniques.json', 'unique-extras.json'].map(f => asked.filter(a => a.url.endsWith(`/${f}`))).reduce((sides, two) => { sides[0].push(two[0]); sides[1].push(two[1]); return sides }, [[], []] as Array<typeof asked>)
    fresh.forEach((a, i) => { a.answer(i ? {} : newer) })
    await settle()
    old.forEach(a => { a.answer({}) })
    await settle()
    expect(loadCompareData()!.facts('Headhunter')).toBeTruthy()
  })
})

describe.each(['poe1', 'poe2'] as const)('%s: an item new in a download', (game) => {
  const dir = game === 'poe2' ? 'poe2/en' : 'en'
  const items = publicData(`${dir}/items.ndjson`)
  const stats = publicData(`${dir}/stats.ndjson`)
  beforeAll(async () => {
    Data.useGameData(game)
    await Data.init('en')
  }, 60_000)
  afterAll(() => { Data.useLiveData('en', items, stats) })

  it('is in Ctrl+Space without a restart', async () => {
    const WidgetSearch = (await import('@/web/woke/search/WidgetSearch.vue')).default
    const { state, unmount } = mountSetup(WidgetSearch, { config: { wmId: 1, wmType: 'woke-search', wmWants: 'hide', anchor: { pos: 'cc', x: 50, y: 50 } } }, { wm: { widgets: ref([]), active: ref(false) } })
    const names = () => state.gameItems().map((i: any) => i.name)
    expect(names()).toContain('Orb of Chance')
    expect(names()).not.toContain('Orb of Chancy')
    // As a patch would add it: the same length, so the file stays in step with its index.
    Data.useLiveData('en', items.replaceAll('Orb of Chance"', 'Orb of Chancy"'), stats)
    download()
    expect(names()).toContain('Orb of Chancy')
    unmount()
  })
})
