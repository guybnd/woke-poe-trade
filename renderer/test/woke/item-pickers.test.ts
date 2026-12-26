// Item pickers (filters/pickers): a jewel's ring, keystone, notables, a
// Kulemak unique's mods... picked in one box in place of their rows, and
// searched as picked. Both games, with items from each.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import { createSSRApp, h } from 'vue'
import { renderToString } from 'vue/server-renderer'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import type { FilterOrGroup, PickerFilter, StatFilter } from '@/web/price-check/filters/interfaces'
import type { ParsedItem } from '@/parser'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { pickList } from '@/web/price-check/filters/pickers/options'
import ItemPicker from '@/web/price-check/filters/pickers/ItemPicker.vue'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, exact: false }

function check (text: string) {
  const item = parseItem(text)
  const { presets } = createPresets(item, OPTS)
  const preset = presets[0]
  const request = () => {
    const req = createTradeRequest(preset.filters, preset.stats)
    return Data.isPoe2Data() ? toPoe2Request(req) : req
  }
  return { item, preset, request }
}
const refs = (stats: FilterOrGroup[]) => stats.filter(s => !s.group).map(s => (s as StatFilter).statRef)
// PoE 2 sends some options as "<id>|<option>", the rest as a value: either reads "<id>#<option>".
const opts = (req: { query: { stats: Array<{ filters: Array<{ id: string, value?: { option?: unknown } }> }> } }) => ids(req).map(x => x.replace('|', '#'))
const ids = (req: { query: { stats: Array<{ filters: Array<{ id: string, value?: { option?: unknown } }> }> } }) =>
  req.query.stats.flatMap(g => g.filters.map(f => f.value?.option != null ? `${f.id}#${String(f.value.option)}` : f.id))

// The box's "At least [2][3] of these N" line: the lit number, or null when it isn't there.
async function matchSwitch (filter: PickerFilter, item: ParsedItem): Promise<string | null> {
  const html = await renderToString(createSSRApp({ render: () => h(ItemPicker, { filter, item }) }))
  const foot = /data-picker-match[^>]*>([\s\S]*?)<\/div>/.exec(html)?.[1]
  return foot ? foot.replace(/<button[^>]*aria-pressed="true"[^>]*>([\s\S]*?)<\/button>/, '[$1]').replace(/<!--[\s\S]*?-->|<[^>]+>/g, ' ').replace(/\s+/g, ' ').replace('[ ', '[').replace(' ]', ']').trim() : null
}

describe('PoE 1: item pickers', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init()
  })

  it("Thread of Hope: its ring is the picker's, searched as that ring", async () => {
    const { item, preset, request } = check(fixture('pickers/poe1/thread-of-hope.txt'))
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
    expect(preset.filters.picker).toMatchObject({ kind: 'ring', picks: ['explicit.stat_3642528642|3'] })
    expect(refs(preset.stats).some(r => /Ring$/.test(r))).toBe(false)
    expect(ids(request())).toContain('explicit.stat_3642528642|3')
    const list = await pickList('ring', item)
    expect(list.options.map(o => o.label)).toEqual(['Only affects Passives in Small Ring', 'Only affects Passives in Medium Ring',
      'Only affects Passives in Large Ring', 'Only affects Passives in Very Large Ring', 'Only affects Passives in Massive Ring'])
  })

  it('Impossible Escape: its keystone, from every keystone', async () => {
    const { item, preset, request } = check(fixture('pickers/poe1/impossible-escape.txt'))
    expect(preset.filters.picker?.kind).toBe('keystone')
    expect(preset.filters.picker?.picks).toHaveLength(1)
    expect(ids(request())).toContain(preset.filters.picker!.picks[0])
    const list = await pickList('keystone', item)
    expect(list.options.length).toBeGreaterThan(40)
    const own = list.options.find(o => o.key === preset.filters.picker!.picks[0])!
    expect(own.label).toBe('Point Blank')
    // Its tree icon and lines (keystone icons, with a hover).
    expect(own.passive).toMatchObject({ kind: 'key' })
    expect(own.lines?.join(' ')).toMatch(/Projectile/)
  })

  it('Megalomaniac: its 3 notables are Musts; a Want fills a free slot', async () => {
    const { item, preset, request } = check(fixture('pickers/poe1/megalomaniac.txt'))
    const f = preset.filters.picker!
    expect(f.kind).toBe('megalo')
    expect(f.picks).toHaveLength(3)
    expect(f.must).toEqual(f.picks)
    expect(ids(request())).toEqual(expect.arrayContaining(f.picks))
    // One Must: the other two slots from the Wants.
    f.must = [f.picks[0]]
    const req = request()
    const count = req.query.stats.find(g => g.type === 'count')!
    expect(count.value).toEqual({ min: 2 })
    expect(count.filters.map(x => x.id).sort()).toEqual(f.picks.slice(1).sort())
    const list = await pickList('megalo', item)
    expect(list.options.length).toBeGreaterThan(250)
    // Always three notables in PoE 1: four Wants still ask for three, with no switch.
    f.picks = [...f.picks, list.options.find(o => !f.picks.includes(o.key))!.key]
    f.must = []
    expect(request().query.stats.find(g => g.type === 'count')!.value).toEqual({ min: 3 })
    expect(await matchSwitch(f, item)).toBeNull()
  })

  it("a cluster jewel: its notables stay rows; the box offers its enchant's other notables, at least N of those picked", async () => {
    const { item, preset, request } = check(fixture('pickers/poe1/cluster-large-fire.txt'))
    const f = preset.filters.picker!
    expect(f).toMatchObject({ kind: 'cluster', picks: [], need: 1 })
    expect(refs(preset.stats)).toEqual(expect.arrayContaining(['1 Added Passive Skill is Cremator', '1 Added Passive Skill is Smoking Remains', 'Adds # Passive Skills']))
    // Large "12% increased Fire Damage": its 10 notables less the jewel's own 2; never another type's (Blowback is Fire Damage over Time).
    const list = await pickList('cluster', item)
    expect(list.options.map(o => o.label)).toContain('Master of Fire')
    expect(list.options.map(o => o.label)).not.toContain('Blowback')
    expect(list.options.map(o => o.label)).not.toContain('Cremator')
    expect(list.options).toHaveLength(8)
    f.picks = list.options.slice(0, 3).map(o => o.key)
    f.need = 2
    const count = request().query.stats.find(g => g.type === 'count')!
    expect(count.value).toEqual({ min: 2 })
    expect(count.filters.map(x => x.id).sort()).toEqual([...f.picks].sort())
  })

  it('Forbidden Flame: the notable is the picker, searched by its stat', () => {
    const { preset, request } = check(fixture('items/unique-forbidden-flame-unnatural-strength.txt'))
    expect(preset.filters.picker?.kind).toBe('forbidden')
    expect(ids(request())).toContain(preset.filters.picker!.picks[0])
  })

  it("Aul's Uprising: the aura, out of every aura", async () => {
    const { item, preset } = check(fixture('pickers/poe1/auls-uprising.txt'))
    expect(preset.filters.picker).toMatchObject({ kind: 'auls', picks: ['explicit.stat_2189891129'] })
    // The aura's row is gone; its other mods stay rows.
    expect(refs(preset.stats).some(r => /Reservation$/.test(r))).toBe(false)
    expect(refs(preset.stats).some(r => /Strength/.test(r))).toBe(true)
    const list = await pickList('auls', item)
    expect(list.options.map(o => o.label)).toEqual(expect.arrayContaining(['Anger', 'Hatred', 'Wrath']))
    expect(list.options.find(o => o.label === 'Anger')?.gem).toBe('Anger')
  })

  it('Split Personality: its two bonuses', async () => {
    const { item, preset } = check(fixture('pickers/poe1/split-personality.txt'))
    expect(preset.filters.picker?.kind).toBe('split')
    expect(preset.filters.picker?.picks).toHaveLength(2)
    const list = await pickList('split', item)
    expect(list.options).toHaveLength(9)
  })

  it('an item with none of these gets no picker', () => {
    const { preset } = check(fixture('items/unique-headhunter.txt'))
    expect(preset.filters.picker).toBeUndefined()
  })
})

describe('PoE 2: item pickers', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init()
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })
  afterAll(async () => {
    usePoe2PriceRows(null)
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init()
  })

  it('Controlled Metamorphosis: its ring, as an option of "# Ring"', async () => {
    const { item, preset, request } = check(fixture('poe2/ControlledMetamorphosisAdvanced.txt'))
    expect(preset.filters.picker?.kind).toBe('ring')
    const [key] = preset.filters.picker!.picks
    expect(key).toMatch(/^explicit\.stat_3642528642#\d+$/)
    expect(opts(request())).toContain(key)
    const list = await pickList('ring', item)
    expect(list.options.length).toBeGreaterThanOrEqual(6)
  })

  // One drops with 2 or 3 notables, so several Wants ask for 2 unless you say 3. The copy is put together from the
  // unique's data in a real jewel's layout (From Nothing): no real one is saved yet.
  it('Megalomaniac: Wants ask for at least 2, or 3 with the switch', async () => {
    const { item, preset, request } = check(fixture('pickers/poe2/megalomaniac.txt'))
    const f = preset.filters.picker!
    expect(f).toMatchObject({ kind: 'megalo', picks: ['enchant.stat_2954116742#3492', 'enchant.stat_2954116742#15829'] })
    expect(f.must).toEqual(f.picks)
    expect(await matchSwitch(f, item)).toBeNull()
    const count = () => request().query.stats.find(g => g.type === 'count')
    expect(count()).toBeUndefined()

    const more = (await pickList('megalo', item)).options.filter(o => !f.picks.includes(o.key)).slice(0, 2).map(o => o.key)
    f.picks = [...f.picks, ...more]
    f.must = []
    expect(count()!.value).toEqual({ min: 2 })
    expect(count()!.filters).toHaveLength(4)
    expect(await matchSwitch(f, item)).toBe('At least [2] 3 of these 4')
    f.need = 3
    expect(count()!.value).toEqual({ min: 3 })
    expect(await matchSwitch(f, item)).toBe('At least 2 [3] of these 4')

    // One Must counts towards the number.
    f.must = [f.picks[0]]
    expect(count()!.value).toEqual({ min: 2 })
    f.need = 2
    expect(count()!.value).toEqual({ min: 1 })
    expect(count()!.filters).toHaveLength(3)
    // Two Musts: a Want is the third notable, as before, so there is nothing to choose.
    f.must = f.picks.slice(0, 2)
    expect(count()!.value).toEqual({ min: 1 })
    expect(await matchSwitch(f, item)).toBeNull()
    // Two Wants alone: both.
    f.must = []
    f.picks = f.picks.slice(0, 2)
    expect(count()!.value).toEqual({ min: 2 })
    expect(await matchSwitch(f, item)).toBeNull()
  })

  it('From Nothing: its keystone', async () => {
    const { item, preset, request } = check(fixture('pickers/poe2/from-nothing.txt'))
    expect(preset.filters.picker?.kind).toBe('keystone')
    expect(opts(request())).toContain(preset.filters.picker!.picks[0])
    const list = await pickList('keystone', item)
    expect(list.options.find(o => o.key === preset.filters.picker!.picks[0])?.label).toBe('Chaos Inoculation')
  })

  it('Prism of Belief: its skill, at a level', async () => {
    const { item, preset } = check(fixture('poe2/PrismOfBelief.txt'))
    expect(preset.filters.picker?.kind).toBe('prism')
    const list = await pickList('prism', item)
    expect(list.options.find(o => o.key === preset.filters.picker!.picks[0])?.label).toBe('Shadow Extraction')
  })

  it("Pale Sovereign's Demand: its three Affinities", async () => {
    const { item, preset, request } = check(fixture('poe2/PaleSovereignsDemand.txt'))
    expect(preset.filters.picker?.kind).toBe('pale')
    expect(preset.filters.picker?.picks).toHaveLength(3)
    expect(ids(request()).length).toBeGreaterThanOrEqual(3)
    const list = await pickList('pale', item)
    expect(new Set(list.options.map(o => o.group))).toEqual(new Set(['Lesser', 'Moderate', 'Greater']))
    // Each with its tag (for the tag icon) and lines, from the game's tables.
    const molten = list.options.find(o => o.group === 'Lesser' && o.label === 'Molten')!
    expect(molten.tag).toBe('Fire')
    expect(molten.lines?.[0]).toMatch(/Fire Damage/)
  })

  it("Grip of Kulemak: its rolled mods are the picker's; its fixed lines stay rows", async () => {
    const { item, preset, request } = check(fixture('pickers/poe2/grip-of-kulemak.txt'))
    const f = preset.filters.picker!
    expect(f.kind).toBe('grip')
    expect(f.picks).toHaveLength(2)
    expect(refs(preset.stats)).toEqual(expect.arrayContaining(['#% increased Presence Area of Effect', '#% increased Light Radius']))
    expect(refs(preset.stats)).not.toContain('#% increased Armour')
    const list = await pickList('grip', item)
    const mine = f.picks.map(k => list.options.find(o => o.key === k))
    expect(mine.map(o => o?.group)).toEqual(['Amanamu', 'Kurgal'])
    expect(opts(request())).toEqual(expect.arrayContaining(f.picks.flatMap(k => k.split('+'))))
  })

  it('The Unborn Lich: its unrevealed mods are counted, all of them or one side\'s', () => {
    const text = ['Item Class: Staves', 'Rarity: Unique', 'The Unborn Lich', 'Ravenous Staff', '--------', 'Requires: Level 65, 109 (augmented) Int', '--------', 'Item Level: 86', '--------', 'Grants Skill: Level 20 Feast of Flesh', '--------', '{ Unique Modifier }', '78(60-80)% increased Desecrated Modifier magnitudes — Unscalable Value', '{ Prefix Modifier "" }', 'Desecrated Prefix', '{ Prefix Modifier "" }', 'Desecrated Prefix', '{ Suffix Modifier "of the Veil" }', 'Desecrated Suffix', '{ Suffix Modifier "of the Veil" }', 'Desecrated Suffix', '--------', 'In ghastly pits beneath the world,', 'Kulemak grows countless new bodies,', 'each more powerful than the last.', 'Not all of his abominations survive.'].join('\n')
    const { item, preset } = check(text)
    expect(item.unknownModifiers).toEqual([])
    expect(preset.filters.veiled).toBeUndefined()
    const rows = preset.stats.flatMap(s => 'tradeId' in s && s.tradeId[0].includes('unrevealed') ? [[s.statRef, s.roll!.min, s.disabled]] : [])
    expect(rows).toEqual([['# Unrevealed Modifiers', 4, false], ['# Unrevealed Prefix Modifiers', 2, true], ['# Unrevealed Suffix Modifiers', 2, true]])
  })

  it('Grip of Kulemak and The Unborn Lich: their mods, from the game\'s own tables', async () => {
    const item = parseItem(fixture('poe2/PrismOfBelief.txt'))
    const grip = await pickList('grip', item)
    // Every mod has its stat: one without can't be picked, and shows as a bare id on a ring that has it.
    expect(grip.unknown).toBe(0)
    expect(grip.options.length).toBeGreaterThan(70)
    expect(new Set(grip.options.map(o => o.group))).toEqual(new Set(['Amanamu', 'Kurgal', 'Ulaman']))
    const lich = await pickList('lich', item)
    // 6 skills; the trade data lists 5 (His Dark Horizon has no stat there yet).
    expect(lich.options.filter(o => o.group === 'Granted skill').map(o => o.label)).toEqual(expect.arrayContaining(['His Foul Emergence', 'His Grave Command', 'His Winnowing Flame']))
    expect(lich.options.length).toBeGreaterThanOrEqual(10)
  })
})
