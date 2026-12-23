// "Put back on the item" must undo "Remove from item": the same rows ticked as before.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, fixtureFiles } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { parseClipboard } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { removableSide, removeMod, restoreMod } from '@/web/woke/price-insight/remove-mod'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

// Every row's tick after removing a mod and putting it back, where it differs.
let tried = 0
function changed (text: string) {
  const res = parseClipboard(text)
  if (res.isErr()) return []
  const item = res.value
  const out = createPresets(item, OPTS)
  const stats = out.presets.find(p => p.id === out.active)!.stats
  const rows = () => stats.filter((s): s is StatFilter => !s.group)
  const bad: string[] = []
  for (const f of rows()) {
    if (!removableSide(f, item)) continue
    tried++
    const before = new Map(rows().map(r => [r, r.disabled]))
    removeMod(f, stats, item)
    restoreMod(f, stats, item)
    for (const r of rows()) if (before.get(r) !== r.disabled) bad.push(`${item.info.refName}: removed+restored "${f.text}" -> "${r.text}" (${r.tag}${r.inTotal ? ', in total' : ''}${r.hidden ? ', hidden' : ''}) now ${r.disabled ? 'off' : 'ON'}`)
  }
  return bad
}

describe('Remove from item, then Put back on the item', () => {
  describe('PoE 1', () => {
    beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })
    it('leaves the ticks as they were', () => {
      tried = 0
      expect(fixtureFiles('items', '.txt').flatMap(f => changed(fixture(`items/${f}`)))).toEqual([])
      expect(tried).toBeGreaterThan(20)
    })
  })
  describe('PoE 2', () => {
    beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER); usePoe2PriceRows(POE2_PRICE_ROWS) })
    afterAll(async () => { usePoe2PriceRows(null); useGameReader(null); Data.useGameData('poe1'); await Data.init('en') })
    it('leaves the ticks as they were', () => {
      tried = 0
      expect(fixtureFiles('poe2', '.txt').flatMap(f => changed(fixture(`poe2/${f}`)))).toEqual([])
      expect(tried).toBeGreaterThan(20)
    })
  })
})
