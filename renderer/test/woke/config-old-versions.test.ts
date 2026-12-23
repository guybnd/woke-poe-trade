// A first start can take over the settings of an old Awakened PoE Trade. What
// each kept setting becomes is pinned here, from the oldest file we can read.
import { describe, expect, it } from 'vitest'
import { bringUpToDate, LATEST_VERSION } from '@/web/config/old-versions'

const widget = (wmType: string, wmId: number, more = {}) => ({ wmType, wmId, wmTitle: '', wmFlags: ['skip-menu', 'hide-on-blur'], ...more })
const fresh = (wmType: string) => ({ wmType, wmId: 0, wmTitle: 'new', wmFlags: [], wmZorder: 7, ...(wmType === 'image-strip' ? { images: [{ id: 9, url: 'app-file://a.png' }] } : {}) })

const version2 = () => ({
  configVersion: 2,
  language: 'zh_TW',
  logLevel: 'debug',
  priceCheckKey: 'D',
  priceCheckKeyHold: 'Ctrl',
  priceCheckLocked: 'Ctrl + Alt + D',
  mapCheckKey: 'F6',
  wikiKey: 'Alt + W',
  delveGridKey: 'F7',
  commands: [{ text: '/hideout', hotkey: 'F5' }],
  widgets: [
    widget('menu', 1, { alwaysShow: true }),
    widget('price-check', 2),
    widget('map-check', 5, {
      selectedStats: [
        { matchRef: 'Reflects', valueDanger: true, valueWarning: true },
        { matchRef: 'No Regen', valueDesirable: true },
        { matchRef: 'Extra Life' }
      ]
    })
  ]
}) as Parameters<typeof bringUpToDate>[0]

describe('old settings files', () => {
  it('keeps what a version 2 file held, in the shape of today', () => {
    const config = version2()
    bringUpToDate(config, fresh)
    const one = (wmType: string) => config.widgets.find(w => w.wmType === wmType)

    expect(config).toMatchObject({ configVersion: LATEST_VERSION, language: 'cmn-Hant', realm: 'pc-ggg', useIntlSite: true, logKeys: false })
    expect(config.commands).toEqual([{ text: '/hideout', hotkey: 'F5', send: true }])
    expect(config.widgets.map(w => w.wmType).sort()).toEqual(['delve-grid', 'image-strip', 'item-check', 'item-search', 'menu', 'price-check', 'settings'])
    expect(config.widgets[0].wmType).toBe('settings')
    expect(new Set(config.widgets.map(w => w.wmId)).size).toBe(config.widgets.length)

    expect(one('menu')).toMatchObject({ alwaysShow: false, wmFlags: ['menu::skip', 'hide-on-blur'] })
    expect(one('price-check')).toMatchObject({
      hotkey: 'D', hotkeyHold: 'Ctrl', hotkeyLocked: 'Ctrl + Alt + D', chaosPriceThreshold: 0, showRateLimitState: true, merchantOnly: true, defaultCurrency: null
    })
    expect(one('item-check')).toMatchObject({
      hotkey: 'F6',
      wikiKey: 'Alt + W',
      maps: { profile: 1, selectedStats: [{ matcher: 'Reflects', decision: 'd--' }, { matcher: 'No Regen', decision: 'g--' }, { matcher: 'Extra Life', decision: 's--' }] }
    })
    expect(one('delve-grid')!.toggleKey).toBe('F7')
    expect(one('image-strip')!.images).toEqual([{ id: 0, url: 'a.png' }])
  })

  it('leaves a file of today as it is', () => {
    const now = version2()
    bringUpToDate(now, fresh)
    const again = JSON.parse(JSON.stringify(now))
    bringUpToDate(again, fresh)
    expect(again).toEqual(JSON.parse(JSON.stringify(now)))
  })

  it("refuses a file that isn't one of these", () => {
    expect(() => bringUpToDate({ configVersion: 2, widgets: [] }, fresh)).toThrow()
  })
})
