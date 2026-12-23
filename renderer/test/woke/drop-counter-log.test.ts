// The Drop counter's window counts maps from the live Client.txt lines, in
// each game, from the moment it's there.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import fs from 'fs'
import path from 'path'
import { createSSRApp } from 'vue'
import type { Component } from 'vue'
import { renderToString } from 'vue/server-renderer'

type Listener = (e: { lines: string[] }) => void
const { events } = vi.hoisted(() => ({ events: new Map<string, Listener[]>() }))
vi.mock('@/web/background/IPC', () => {
  const on = { onEvent: (name: string, cb: Listener) => { events.set(name, [...(events.get(name) ?? []), cb]); return { abort () {} } }, sendEvent () {} }
  return { Host: on, MainProcess: on }
})
vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), saveConfig: () => {}, AppConfig: () => ({ widgets: [] }) }))
// Only its setup runs here: nothing is drawn.
vi.mock('@/web/woke/ui', () => ({ openMenu () {}, toast () {}, vItemTip: {}, WPanel: {}, WField: {}, WButton: {}, WIcon: {} }))
vi.mock('@/web/woke/widget-specs', () => ({ widgetDropCounterSpec: {} }))
vi.mock('@/web/woke/ui/game-icons', () => ({ ninjaIcon () {}, moduleIcon: () => ({}) }))
vi.mock('@/web/overlay/Widget.vue', () => ({ default: {} }))
vi.mock('@/web/woke/dock/DockItem.vue', () => ({ default: {} }))
vi.mock('@/web/woke/dock/dock', () => ({ dockIconEl () {}, showWithOverlay: () => false }))
vi.mock('@/web/woke/ui/tooltip/item-menu', () => ({ itemMenuHead () {} }))
vi.mock('@/web/woke/ui/window-anchor', () => ({ popupAnchor: () => ({}) }))
vi.mock('@/web/woke/market/price-index', () => ({ usePriceIndex: () => ({ raw: { value: null } }) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => ({ path: null, lines: [] }) }))
// PoE 2's drop chunk (item data, prices) is still loading.
vi.mock('@/web/woke/drop-counter/poe2/drops', () => new Promise(() => {}))

/* eslint-disable import-x/first */
import * as Data from '@/assets/data'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import type { Poe2AreaFile } from '@/assets/data/poe2/areas'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { useLogReader } from '@/web/woke/campaign/log-parse'
import { countsFor } from '@/web/woke/drop-counter/drop-counter'
import type { DropCounterWidget } from '@/web/woke/drop-counter/drop-counter'
import WidgetDropCounter from '@/web/woke/drop-counter/WidgetDropCounter.vue'
/* eslint-enable import-x/first */

const AREAS = new Poe2Areas(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/poe2/areas.json'), 'utf-8')) as Poe2AreaFile)

async function open () {
  const config = { wmId: 1, wmType: 'woke-drop-counter', wmTitle: 'Drop counter', wmWants: 'hide', wmFlags: [], anchor: { pos: 'cc', x: 50, y: 50 }, items: [], maps: 0, autoCountMaps: true } as unknown as DropCounterWidget
  const app = createSSRApp(WidgetDropCounter as Component, { config })
  app.provide('wm', { show () {}, hide () {}, active: { value: false }, widgets: { value: [] } })
  await renderToString(app)
  return config
}
const area = (id: string, seed: string, level: number) => `2026/11/04 20:00:00 300000000 2caa1679 [DEBUG Client 21088] Generating level ${level} area "${id}" with seed ${seed}`
const log = (...lines: string[]) => { for (const cb of events.get('MAIN->CLIENT::game-log') ?? []) cb({ lines }) }

describe('maps counted from the live log', () => {
  beforeEach(() => { vi.spyOn(console, 'warn').mockImplementation(() => {}) })
  afterEach(() => {
    vi.restoreAllMocks()
    useAreaRules(null)
    useLogReader(null)
    Data.useGameData('poe1')
  })

  it('PoE 1: each new map once, no hideout', async () => {
    const c = await open()
    log(area('MapWorldsStrand', '11', 83), area('HideoutLuxurious', '1', 68), area('MapWorldsStrand', '11', 83), area('MapWorldsDunes', '12', 83))
    expect(countsFor(c, 'poe1').maps).toBe(2)
  })

  it('PoE 2: a map entered while its item data is still loading', async () => {
    Data.useGameData('poe2')
    useAreaRules(poe2AreaRules(AREAS))
    useLogReader(poe2LogEvent)
    const c = await open()
    log(area('MapBastille', '1604051667', 79), area('HideoutShoreline', '1', 65), area('MapUberBoss_Divinity', '5', 80))
    expect(countsFor(c, 'poe2').maps).toBe(1)
  })
})
