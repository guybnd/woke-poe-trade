// PoE 2: a unique priced by name (Ctrl+Space, item menus) gets its mods as stat
// rows from data/poe2/uniques.json, as PoE 1's does from the tooltip data
// (unique-mods-by-name.test.ts): each at the bottom of its roll range,
// unticked, so the first search still finds every copy. "it doesnt bring up its
// modifiers for me to adjust".
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { readFileSync } from 'node:fs'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', language: 'en', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import * as Data from '@/assets/data'
import type { Poe2UniqueInfo } from '@/assets/data/poe2/wiki'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { poe2UniqueModLines, virtualUnique } from '@/web/woke/ui/tooltip/item-menu-logic'
import { priceCheckRequest } from '@/web/woke/ui/tooltip/item-price-check'
/* eslint-enable import-x/first */

const U: Record<string, Poe2UniqueInfo> = JSON.parse(readFileSync('public/data/poe2/uniques.json', 'utf8')).uniques
const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: true }

beforeAll(async () => {
  Data.useGameData('poe2'); await Data.init('en')
  useGameReader(POE2_READER)
  usePoe2PriceRows(POE2_PRICE_ROWS)
})
afterAll(() => usePoe2PriceRows(null))

function uniqueOf (name: string, base?: string) {
  const infos = Data.ITEM_BY_REF('UNIQUE', name)!
  const info = base ? infos.find(i => i.unique?.base === base)! : infos[0]
  return virtualUnique(info, poe2UniqueModLines(U[name], info.unique?.base))
}
function checkOf (name: string, base?: string) {
  const item = uniqueOf(name, base)
  const { presets, active } = createPresets(item, OPTS)
  const preset = presets.find(p => p.id === active)!
  return { item, preset, stats: preset.stats.filter(s => !s.group).map(s => s as Extract<typeof s, { statRef: string }>) }
}

describe('PoE 2: a unique priced by name', () => {
  it('Ctrl+Space\'s Price check reads the mods from data/poe2/uniques.json', async () => {
    // What WidgetSearch hands openPriceCheck for a unique.
    const fetched: string[] = []
    vi.stubGlobal('fetch', async (url: string) => {
      fetched.push(url)
      return new Response(readFileSync(`public/${url.replace(/^\//, '')}`, 'utf8'))
    })
    try {
      const info = Data.ITEM_BY_REF('UNIQUE', 'Headhunter')![0]
      const input = await priceCheckRequest({ name: 'Headhunter', rarity: 'unique' }, info)
      expect(fetched).toEqual(['/data/poe2/uniques.json'])
      expect(input?.item?.uniqueBase?.refName).toBe('Heavy Belt')
      expect(input?.item?.newMods.flatMap(m => m.stats.map(s => s.stat.ref))).toContain('# to maximum Life')
    } finally {
      vi.unstubAllGlobals()
    }
  })

  it('gets its mods as stat rows, at the bottom of each roll and unticked', () => {
    const { item, preset, stats } = checkOf('Headhunter')
    expect(item.uniqueBase?.refName).toBe('Heavy Belt')
    expect(item.rollsFromData).toBe(true)
    const life = stats.find(s => s.text === '# to maximum Life')!
    expect(life.roll).toMatchObject({ value: 40, bounds: { min: 40, max: 60 } })
    expect(stats.find(s => s.text === '# to Strength')?.roll?.bounds).toEqual({ min: 10, max: 20 })
    expect(stats.find(s => s.text === 'Has # Charm Slot')?.roll?.bounds).toEqual({ min: 1, max: 2 })
    expect(stats).toHaveLength(6)
    expect(stats.every(s => s.disabled)).toBe(true)
    // The first search is still the name and base alone.
    const query = toPoe2Request(createTradeRequest(preset.filters, preset.stats)).query
    expect(query.name).toBe('Headhunter')
    expect(query.type).toBe('Heavy Belt')
    expect(query.stats.flatMap(g => g.filters).every(f => f.disabled)).toBe(true)
  })

  it('gives nearly every unique its mods, none ticked', () => {
    let withMods = 0
    const without: string[] = []
    for (const name of Object.keys(U)) {
      for (const info of Data.ITEM_BY_REF('UNIQUE', name) ?? []) {
        const item = virtualUnique(info, poe2UniqueModLines(U[name], info.unique?.base))
        expect(item.info.refName).toBe(name)
        // Rolled uniques are priced unidentified.
        if (item.isUnidentified) continue
        if (!item.newMods.length) { without.push(name); continue }
        withMods++
        for (const preset of createPresets(item, OPTS).presets) {
          for (const s of preset.stats) {
            if (s.group) continue
            expect(s.disabled, `${name}: ${s.text}`).toBe(true)
            const b = s.roll?.bounds
            if (b) expect(b.min < 0 && b.max > 0, `${name}: ${s.text}`).toBe(false)
          }
        }
      }
    }
    expect(withMods).toBeGreaterThan(500)
    // Only lines that are all random or hidden: From Nothing's <Keystone>,
    // Heart of the Well's custom mods, Tabula Rasa's hidden sockets. And Gatecrasher
    // (both its bases), dropping since 1.0.1: the wiki has no mods for it yet.
    expect(without.sort()).toEqual(['From Nothing', 'Gatecrasher', 'Gatecrasher', 'Heart of the Well', 'Tabula Rasa', 'Tabula Rasa'])
  })

  it('keeps the readable lines when one is not', () => {
    // "(2-4%) Increased ..." is the data's wording, not the game's; "(-50-0)%"
    // has no lowest roll the parser reads the same way.
    const texts = checkOf("Zerphi's Serape").stats.map(s => s.text)
    expect(texts).toContain('#% increased Evasion and Energy Shield')
    expect(texts).toContain('Life Regeneration can Overflow Maximum Life')
    expect(texts.some(t => /less Life Regeneration/.test(t))).toBe(false)
  })

  it('leaves random and hidden lines out of what it reads', () => {
    expect(poe2UniqueModLines(U['Darkness Enthroned'], 'Fine Belt')?.explicits.some(l => /<|Hidden/.test(l))).toBe(false)
    expect(poe2UniqueModLines(U['Tabula Rasa'], 'Garment')).toBeNull()
  })

  it('takes each base\'s own mods (Grand Spectrum)', () => {
    const lines = (base: string) => poe2UniqueModLines(U['Grand Spectrum'], base)?.explicits
    expect(lines('Ruby')).not.toEqual(lines('Emerald'))
    expect(lines('Ruby')?.length).toBeGreaterThan(0)
    expect(poe2UniqueModLines(U['Grand Spectrum'], 'Diamond')).toBeNull()
  })

  it('keeps only the lines every version on one base has (Guiding Palm, Byrnabas, Ungil\'s Harmony)', () => {
    for (const name of ['Guiding Palm', 'Byrnabas', "Ungil's Harmony"]) {
      const u = U[name]
      const lines = poe2UniqueModLines(u, u.base)!
      for (const v of u.variants!.filter(v => v.base === u.base)) {
        for (const l of lines.explicits) expect(v.explicit, `${name}: ${l}`).toContain(l)
      }
    }
    expect(poe2UniqueModLines(U['Guiding Palm'], 'Shrine Sceptre')!.explicits.some(l => /Cold|Fire|Lightning/.test(l))).toBe(false)
    expect(poe2UniqueModLines(U.Byrnabas, 'Wide Belt')!.explicits.some(l => /Resistance/.test(l))).toBe(false)
  })

  it('takes the one version\'s mods when the data names an older base (Silks of Veneration)', () => {
    const item = uniqueOf('Silks of Veneration')
    expect(item.newMods.length).toBeGreaterThan(3)
  })

  it('prices a rolled unique as it drops: unidentified, no rows', () => {
    for (const name of ['Mageblood', 'Megalomaniac', 'Voices', 'Morior Invictus']) {
      const item = uniqueOf(name)
      expect(item.isUnidentified, name).toBe(true)
      expect(item.newMods, name).toEqual([])
    }
  })
})
