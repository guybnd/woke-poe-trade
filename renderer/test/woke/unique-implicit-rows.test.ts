// A unique's base implicit that rolls (Astramentis' +(10-16) to all Attributes)
// is a row in the price check, unticked, like the unique's own mods; only a
// fixed one stays hidden. Guy, 22 Dec 2026: "why when i price check
// astramentis it doesnt include the implicit as well". Both games, a game
// copy and a unique priced by name.
import { describe, expect, it, vi, beforeAll } from 'vitest'
import { readFileSync } from 'node:fs'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', language: 'en', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import * as Data from '@/assets/data'
import type { ParsedItem } from '@/parser'
import { parseClipboard, useGameReader } from '@/parser/Parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { FilterTag, type StatFilter } from '@/web/price-check/filters/interfaces'
import { poe2UniqueModLines, uniqueModLines, virtualUnique } from '@/web/woke/ui/tooltip/item-menu-logic'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: true }

function implicitRows (item: ParsedItem) {
  const { presets, active } = createPresets(item, OPTS)
  return presets.find(p => p.id === active)!.stats.filter((s): s is StatFilter => !s.group && s.tag === FilterTag.Implicit)
}
function copy (text: string) {
  const r = parseClipboard(text)
  if (!r.isOk()) throw new Error('unparsed')
  return r.value
}

const POE1_COPY = `Item Class: Amulets
Rarity: Unique
Astramentis
Onyx Amulet
--------
Requires: Level 20
--------
Item Level: 84
--------
{ Implicit Modifier — Attribute }
+12(10-16) to all Attributes
--------
{ Unique Modifier — Attribute }
+95(80-100) to all Attributes
{ Unique Modifier — Physical, Damage }
-4 Physical Damage taken from Attack Hits`

const POE2_COPY = `Item Class: Amulets
Rarity: Unique
Astramentis
Stellar Amulet
--------
Requires: Level 24
--------
Item Level: 80
--------
{ Implicit Modifier — Attribute }
+6(5-7) to all Attributes
--------
{ Unique Modifier — Attribute }
+70(50-100) to all Attributes
{ Unique Modifier — Physical, Damage }
-4 Physical Damage taken from Attack Hits`

describe('PoE 1: a unique\'s rolled base implicit', () => {
  beforeAll(async () => {
    Data.useGameData('poe1'); await Data.init('en')
    useGameReader(null); usePoe2PriceRows(null)
  })

  it('shows as an unticked row on a game copy (Astramentis)', () => {
    const [row] = implicitRows(copy(POE1_COPY))
    expect(row.text).toBe('# to all Attributes')
    expect(row.hidden).toBeUndefined()
    expect(row.disabled).toBe(true)
    expect(row.roll?.bounds).toEqual({ min: 10, max: 16 })
    // A top roll too: the first search still finds every copy.
    const [top] = implicitRows(copy(POE1_COPY.replace('+12(10-16)', '+16(10-16)')))
    expect(top.hidden).toBeUndefined()
    expect(top.disabled).toBe(true)
  })

  it('shows on a unique priced by name, and on every unique whose implicit rolls', () => {
    const T = JSON.parse(readFileSync('public/data/tips/uniques.json', 'utf8'))
    const [row] = implicitRows(virtualUnique(Data.ITEM_BY_REF('UNIQUE', 'Astramentis')![0], uniqueModLines(T.Astramentis)))
    expect(row.hidden).toBeUndefined()
    let shown = 0
    for (const name of Object.keys(T)) {
      for (const info of Data.ITEM_BY_REF('UNIQUE', name) ?? []) {
        const item = virtualUnique(info, uniqueModLines(T[name]))
        for (const r of implicitRows(item)) {
          const b = r.roll?.bounds
          expect(r.disabled, `${name}: ${r.text}`).toBe(true)
          expect(r.hidden != null, `${name}: ${r.text}`).toBe(!(b && b.min !== b.max))
          if (!r.hidden) shown++
        }
      }
    }
    expect(shown).toBeGreaterThan(100)
  })
})

describe('PoE 2: a unique\'s rolled base implicit', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    usePoe2PriceRows((await import('@/web/price-check/filters/poe2/rows')).POE2_PRICE_ROWS)
  })

  it('shows as an unticked row on a game copy and by name (Astramentis)', () => {
    const [row] = implicitRows(copy(POE2_COPY))
    expect(row.hidden).toBeUndefined()
    expect(row.disabled).toBe(true)
    expect(row.roll?.bounds).toEqual({ min: 5, max: 7 })
    const [top] = implicitRows(copy(POE2_COPY.replace('+6(5-7)', '+7(5-7)')))
    expect(top.hidden).toBeUndefined()
    expect(top.disabled).toBe(true)
    const U = JSON.parse(readFileSync('public/data/poe2/uniques.json', 'utf8')).uniques
    const info = Data.ITEM_BY_REF('UNIQUE', 'Astramentis')![0]
    const [byName] = implicitRows(virtualUnique(info, poe2UniqueModLines(U.Astramentis, info.unique?.base)))
    expect(byName.hidden).toBeUndefined()
    expect(byName.disabled).toBe(true)
  })
})
