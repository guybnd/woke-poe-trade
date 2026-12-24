// What a config taken in (another page's save, Settings) leaves this page with,
// in both games: the values, the order, and nothing sent back for it.
/* eslint-disable @typescript-eslint/no-explicit-any */
import { describe, it, expect, vi, beforeAll, beforeEach } from 'vitest'

// Just enough of a browser for Config.ts and what it imports.
vi.hoisted(() => {
  const g = globalThis as Record<string, unknown>
  g.window ??= { innerHeight: 1080, location: { hash: '' }, addEventListener () {} }
  g.document ??= {
    createElement: () => ({}),
    addEventListener () {},
    documentElement: { dataset: {}, style: { setProperty () {} } }
  }
})

type Payload = { contents: string, quiet?: boolean }
const handlers = new Map<string, (payload: Payload) => void>()
// What the settings file holds when the app starts.
let file: string | null = null
const sent: Array<{ name: string, payload: Payload }> = []
vi.mock('@/web/background/IPC', () => ({
  MainProcess: { onEvent () {}, sendEvent () {} },
  Host: {
    isElectron: false,
    onEvent: (name: string, fn: (payload: Payload) => void) => { handlers.set(name, fn) },
    sendEvent: (e: { name: string, payload: Payload }) => { sent.push(e) },
    getConfig: async () => file
  }
}))
vi.mock('@/web/overlay/widget-registry.js', () => ({ registry: { widgets: [] } }))

/* eslint-disable import-x/first */
import { AppConfig, defaultConfig, initConfig, onConfigTaken, saveConfig, saveConfigQuietly, updateConfig } from '@/web/Config'
import type { Config } from '@/web/Config'
import { swapPobGameFields } from '@/web/woke/pob-builds/game-fields'
import { swapLootFilterGameFields } from '@/web/woke/loot-filter/game-fields'
import { initWatchersEyeWidget } from '@/web/woke/watchers-eye/widget'
import { initMegaloWidget } from '@/web/woke/megalo/widget'

const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))
const live = () => copy(AppConfig())
const saves = () => sent.filter(e => e.name === 'CLIENT->MAIN::save-config').map(e => e.payload)
function echo (config: object) {
  handlers.get('MAIN->CLIENT::config-changed')!({ contents: JSON.stringify(config) })
}
const widget = (type: string) => AppConfig().widgets.find(w => w.wmType === type) as unknown as Record<string, any>

// PoE 1's own builds and loot filter on top, as the file has them before PoE 2 ever ran.
const pob = () => ({ wmId: 3, wmType: 'woke-pob-builds', wmTitle: 'PoB builds', wmWants: 'hide', wmZorder: 3, wmFlags: [], buildsDir: 'C:/PoB/Builds', pinned: ['Boneshatter.xml'], activeBuild: 'Boneshatter.xml' })
const loot = () => ({ wmId: 4, wmType: 'woke-loot-filter', wmTitle: 'Loot filter', wmWants: 'hide', wmZorder: 4, wmFlags: [], sourceName: 'Mine.filter', edits: [{ id: 1, kind: 'visibility', type: 'currency', tier: 't1', visibility: 'Hide' }], neversink: { level: 3 } })
function base (): Config {
  return { ...defaultConfig(), widgets: [initWatchersEyeWidget(1), initMegaloWidget(2), pob(), loot()] as unknown as Config['widgets'] }
}

let game: 'poe1' | 'poe2' = 'poe1'
beforeAll(async () => {
  await initConfig()
  onConfigTaken(config => {
    swapPobGameFields(config.widgets as never, game)
    swapLootFilterGameFields(config.widgets as never, game)
  })
})

for (const g of ['poe1', 'poe2'] as const) {
  describe(`a config taken in, ${g}`, () => {
    beforeEach(() => {
      game = g
      updateConfig(base())
      saveConfig()
      sent.length = 0
    })

    it('holds what the other page saved: changed, new and missing fields', () => {
      const next = live()
      next.fontSize = 20
      next.leagueId = 'Standard'
      ;(next.widgets[0] as any).picks = [{ id: 'grace-1', min: 5 }]
      ;(next.widgets[1] as any).pale.tags = ['fire']
      delete (next.widgets[1] as any).minWeight
      echo(next)
      expect(live()).toEqual(next)
      expect('minWeight' in AppConfig().widgets[1]).toBe(false)
    })

    it('widgets come, go and change order as saved', () => {
      const next = live()
      next.widgets = [next.widgets[3], next.widgets[1], next.widgets[2], { ...next.widgets[0], wmId: 9 }]
      echo(next)
      expect(live()).toEqual(next)
      expect(AppConfig().widgets.map(w => w.wmId)).toEqual([4, 2, 3, 9])
    })

    it('is not sent back: the text is the same, key order too', () => {
      const next = live()
      const { language, ...rest } = next
      const moved = { ...rest, language, fontSize: 21 }
      echo(moved)
      expect(JSON.stringify(AppConfig())).toBe(JSON.stringify(moved))
      saveConfig()
      expect(saves()).toEqual([])
    })
  })
}

describe('a quiet save, then a normal one', () => {
  beforeEach(() => {
    game = 'poe1'
    updateConfig(base())
    AppConfig().fontSize = 16
    saveConfig()
    sent.length = 0
  })

  it('a change put back after a quiet save still goes out', () => {
    AppConfig().fontSize = 20
    saveConfigQuietly()
    AppConfig().fontSize = 16
    saveConfig()
    expect(saves().map(s => [JSON.parse(s.contents).fontSize, s.quiet ?? false])).toEqual([[20, true], [16, false]])
  })

  it('the other pages hear of a change saved quietly, once', () => {
    AppConfig().fontSize = 20
    saveConfigQuietly()
    saveConfig()
    saveConfig()
    expect(saves().map(s => s.quiet ?? false)).toEqual([true, false])
  })

  it('nothing changed: a quiet save makes no extra one', () => {
    saveConfigQuietly()
    saveConfig()
    expect(saves().map(s => s.quiet ?? false)).toEqual([true])
  })
})

describe("each game's own fields", () => {
  it('PoE 2 takes a file PoE 1 wrote: its own on top, PoE 1\'s kept', () => {
    game = 'poe2'
    updateConfig(base())
    expect(widget('woke-pob-builds')).toMatchObject({ fieldsGame: 'poe2', pinned: [], buildsDir: '', byGame: { poe1: { pinned: ['Boneshatter.xml'], buildsDir: 'C:/PoB/Builds' } } })
    expect(widget('woke-loot-filter')).toMatchObject({ fieldsGame: 'poe2', ownBase: true, byGame: { poe1: { sourceName: 'Mine.filter', neversink: { level: 3 } } } })
    expect(widget('woke-loot-filter').edits).toBeUndefined()
  })

  it('back in PoE 1 both come back as they were', () => {
    game = 'poe2'
    updateConfig(base())
    widget('woke-pob-builds').pinned = ['Lightning Arrow.xml']
    const saved = live()
    game = 'poe1'
    updateConfig(saved)
    expect(widget('woke-pob-builds')).toMatchObject({ pinned: ['Boneshatter.xml'], activeBuild: 'Boneshatter.xml', byGame: { poe2: { pinned: ['Lightning Arrow.xml'] } } })
    expect('fieldsGame' in widget('woke-pob-builds')).toBe(false)
    expect(widget('woke-loot-filter')).toMatchObject({ sourceName: 'Mine.filter', edits: loot().edits })
  })
})

describe('a config saved in a language that is gone', () => {
  it('reads the English game and its site, and keeps what 1.330.47 needs to open it', async () => {
    const own = ['price-check', 'item-check'].map((wmType, i) => ({ wmId: 8 + i, wmType, wmTitle: '', wmWants: 'hide', wmZorder: 8 + i, wmFlags: [] }))
    file = JSON.stringify({ ...base(), widgets: [...base().widgets, ...own], language: 'cmn-Hant', realm: 'pc-garena', useIntlSite: true, leagueId: 'Covens' })
    await initConfig()
    file = null
    expect(AppConfig()).toMatchObject({ language: 'en', realm: 'pc-ggg', useIntlSite: false, leagueId: 'Covens' })
  })
})
