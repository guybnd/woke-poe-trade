import { describe, it, expect, beforeAll, vi } from 'vitest'
import { fixture, parseItem, loadGameData } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))
/* eslint-disable */
import { createPresets } from '@/web/price-check/filters/create-presets'
import { type StatFilter } from '@/web/price-check/filters/interfaces'
import { isEmptyRow, sideOf } from '@/web/price-check/filters/affix-sides'
import { affixSlots } from '@/web/price-check/filters/create-stat-filters'
import { removableSide, removeMod } from '@/web/woke/price-insight/remove-mod'

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

const TEXT = `Item Class: Body Armours
Rarity: Rare
Grim Shell
Astral Plate
--------
Armour: 1000
--------
Requires: Level 62, 180 Str
--------
Item Level: 84
--------
{ Implicit Modifier — Elemental, Resistance }
+12% to all Elemental Resistances
--------
{ Prefix Modifier "Beetle's" (Tier: 3) — Defences }
30(27-32)% increased Armour
11(10-11)% increased Stun and Block Recovery
{ Prefix Modifier "Prime" (Tier: 3) — Life }
+100(100-109) to maximum Life
{ Suffix Modifier "of the Furnace" (Tier: 2) — Elemental, Fire, Resistance }
+44(42-45)% to Fire Resistance
{ Suffix Modifier "of the Ice" (Tier: 3) — Elemental, Cold, Resistance }
+40(36-41)% to Cold Resistance
{ Suffix Modifier "of the Lightning" (Tier: 3) — Elemental, Lightning, Resistance }
+30(29-35)% to Lightning Resistance
{ Master Crafted Prefix Modifier "Upgraded" (Rank: 1) — Mana }
+30(25-34) to maximum Mana
--------
`

function load (text: string) {
  const item = parseItem(text)
  const out = createPresets(item, OPTS)
  const active = out.presets.find(p => p.id === out.active)!
  const rows = active.stats.filter((f): f is StatFilter => !f.group)
  return { item, active, rows }
}

describe('poe1', () => {
  beforeAll(loadGameData)
  it('dump', () => {
    const { item, active, rows } = load(TEXT)
    console.log('slots', JSON.stringify(affixSlots(item)))
    for (const r of rows) console.log(JSON.stringify(r.text), r.tradeId[0], 'side', sideOf(r), 'removable', removableSide(r, item), 'srcs', r.sources.length, r.disabled, r.hidden ?? '')
    // remove crafted suffix row
    const crafted = rows.find(r => r.sources.length === 1 && r.sources[0].modifier.info.type === 'crafted')
    console.log('crafted row', crafted?.text)
    if (crafted) { removeMod(crafted, active.stats, item); const e = active.stats.find(s => isEmptyRow(s) && sideOf(s as StatFilter) === 'prefix') as StatFilter; console.log('after crafted remove empty prefix', e && JSON.stringify({ d: e.disabled, roll: e.roll })) }
    const pseudo = rows.find(r => r.tradeId[0].startsWith('pseudo.') && r.sources.length > 1 && removableSide(r, item))
    console.log('removable multi-source pseudo:', pseudo?.text, pseudo?.sources.length)
    const hy = rows.filter(r => r.sources.length === 1 && r.sources[0].modifier.info.name === "Beetle's")
    console.log('hybrid rows', hy.map(h => [h.text, removableSide(h, item)]))
  })
})
