// The price check's right-click menu on a mod: search only it, leave it out,
// always tick it, and nothing else (Guy's pick, 2026-12-23). Both games.
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref, type Ref } from 'vue'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

const ui = vi.hoisted(() => ({ openMenu: vi.fn(), refreshMenu: vi.fn() }))
const config = vi.hoisted((): { wokeTickPrefs?: Record<string, 'on' | 'off'> } & Record<string, unknown> =>
  ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }))
vi.mock('@/web/woke/ui', () => ui)
vi.mock('@/web/woke/shared/hints', () => ({ retireHint: vi.fn() }))
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}'), onEvent: () => {}, sendEvent: () => {} } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => config,
  saveConfig: () => {},
  saveConfigQuietly: () => {},
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import type { ParsedItem } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import type { FilterOrGroup, StatFilter } from '@/web/price-check/filters/interfaces'
import { fracturedOnlyIds, isFracturedOnly, setFracturedOnly } from '@/web/woke/price-insight/row-search'
import { provideStatActions } from '@/web/woke/price-insight/stat-actions'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

interface Entry { label?: string, heading?: string, checked?: boolean, action?: () => void, options?: Array<{ label: string, on: boolean, action: () => void }> }

function load (file: string) {
  const item = parseItem(fixture(file))
  const out = createPresets(item, OPTS)
  const stats = ref(out.presets.find(p => p.id === out.active)!.stats) as Ref<FilterOrGroup[]>
  // provide() outside a component only warns.
  const warn = vi.spyOn(console, 'warn').mockImplementation(() => {})
  const actions = provideStatActions(ref(item) as Ref<ParsedItem>, stats)
  warn.mockRestore()
  const rows = stats.value.filter((f): f is StatFilter => !f.group)
  const open = async (f: StatFilter): Promise<Entry[]> => {
    ui.openMenu.mockClear()
    await actions.menu({ target: null } as MouseEvent, f)
    return ui.openMenu.mock.calls[0][1]
  }
  return { item, rows, open }
}
const words = (menu: Entry[]) => menu.map(m => m.label ?? m.heading ?? m.options?.map(o => o.label).join('/'))

function suite (file: string) {
  beforeEach(() => {
    delete config.wokeTickPrefs
    // The menu checks its row is still on the page; there is no page here.
    vi.stubGlobal('Element', class {})
  })
  afterAll(() => { vi.unstubAllGlobals() })

  const plain = (rows: StatFilter[]) => rows.find(f => f.tag === 'explicit' && f.sources.length === 1 && f.roll)!

  it('offers three things on a plain mod, two on a total', async () => {
    const { rows, open } = load(file)
    expect(words(await open(plain(rows)))).toEqual(['Search only this', 'Leave it out', 'Next price checks, tick this mod', 'Auto/Always/Never'])
    expect(words(await open(rows.find(f => f.tag === 'pseudo')!))).toEqual(['Search only this', 'Next price checks, tick this mod', 'Auto/Always/Never'])
  })

  it('leaves a mod out without a range, and puts its range and tick back', async () => {
    const { rows, open } = load(file)
    const f = plain(rows)
    f.disabled = true
    const min = f.roll!.min
    const leaveOut = async () => (await open(f)).find(m => m.label === 'Leave it out')!
    ;(await leaveOut()).action!()
    expect(f).toMatchObject({ not: true, disabled: false, roll: { min: '', max: '' } })
    const again = await leaveOut()
    expect(again.checked).toBe(true)
    again.action!()
    expect(f.not).toBeUndefined()
    expect(f.disabled).toBe(true)
    expect(f.roll!.min).toBe(min)
  })

  it('Search only this unticks every other row', async () => {
    const { rows, open } = load(file)
    const f = plain(rows)
    ;(await open(f))[0].action!()
    expect(rows.filter(r => !r.disabled)).toEqual([f])
  })

  it('Always ticks the mod and is remembered; Auto forgets it', async () => {
    const { rows, open } = load(file)
    const f = plain(rows)
    f.disabled = true
    const sw = (await open(f)).find(m => m.options)!.options!
    sw[1].action()
    expect(f.disabled).toBe(false)
    expect(Object.values(config.wokeTickPrefs!)).toEqual(['on'])
    expect(sw.map(o => o.on)).toEqual([false, true, false])
    sw[0].action()
    expect(config.wokeTickPrefs).toEqual({})
  })

  it('a mod can search its fractured copy and back, unless it is left out', () => {
    const { item, rows } = load(file)
    const f = rows.find(r => fracturedOnlyIds(r, item))!
    const was = f.tradeId
    f.disabled = true
    setFracturedOnly(f, item, true)
    expect(isFracturedOnly(f, item)).toBe(true)
    expect(f.tradeId[0]).toMatch(/^fractured\./)
    expect(f.disabled).toBe(false)
    setFracturedOnly(f, item, false)
    expect(f.tradeId).toEqual(was)
    expect(fracturedOnlyIds({ ...f, not: true }, item)).toBeUndefined()
    expect(fracturedOnlyIds(f, { ...item, rarity: 'Unique' as typeof item.rarity })).toBeUndefined()
  })
}

describe('PoE 1: the mod menu', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })
  suite('items/rare-body-armour-es.txt')
})

describe('PoE 2: the mod menu', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })
  afterAll(async () => {
    usePoe2PriceRows(null)
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })
  suite('poe2/ArmourHighValueRareItem.txt')
})
