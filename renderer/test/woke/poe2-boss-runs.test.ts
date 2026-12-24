// Boss runs in PoE 2 (WOKEPOET-729 brief 20): the pinnacle table built from
// PoE 2's real wiki and area data, its prices, profit, and Ctrl+Space cards.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, it, expect } from 'vitest'
import { Poe2Uniques } from '@/assets/data/poe2/wiki'
import type { Poe2BossFile, Poe2ItemTextFile, Poe2UniqueFile } from '@/assets/data/poe2/wiki'
import type { Poe2AreaFile } from '@/assets/data/poe2/areas'
import { POE2_PINNACLES, buildPoe2Bosses, poe2ArenaIndex, poe2BossesHere, uniquesFrom } from '@/web/woke/boss-runs/poe2/bosses'
import { parseLogLine } from '@/web/woke/campaign/log-parse'
import { poe2Prices } from '@/web/woke/boss-runs/poe2/runtime'
import { poe2BossLookup, poe2EntryCost, poe2LootPerKill } from '@/web/woke/boss-runs/poe2/boss-cards'
import { evaluateBoss, UNKNOWN_ENTRY } from '@/web/woke/boss-runs/calc'
import { emptyBossPrefs, gamePrefs } from '@/web/woke/boss-runs/game-prefs'
import type { BossRunsWidget } from '@/web/woke/boss-runs/widget'
import { POE2_PROVIDERS } from '@/web/woke/search/poe2/registry'

const data = (f: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2', f), 'utf8'))
const uniques = new Poe2Uniques(data('uniques.json') as Poe2UniqueFile)
const bossFile = data('bosses.json') as Poe2BossFile
const areaFile = data('areas.json') as Poe2AreaFile
const itemText = data('item-text.json') as Poe2ItemTextFile
const BOSSES = buildPoe2Bosses(uniques)
const byId = (id: string) => BOSSES.find(b => b.id === id)!

describe('PoE 2 pinnacle table', () => {
  it('names every boss as the wiki does, in a boss arena of the area table', () => {
    for (const spec of POE2_PINNACLES) {
      if (spec.wikiBoss !== false) expect(bossFile.bosses[spec.name], spec.name).toBeDefined()
      for (const a of spec.areas) {
        const kind = areaFile.areas[a]?.kind
        // A campaign or league area is an arena from its level only, or where
        // the wiki places the boss (Olroth's Obscure Island).
        if (spec.minLevel == null && !bossFile.areas[a]?.bosses?.includes(spec.name)) expect(['boss', 'pinnacle'], `${spec.name} ${a}`).toContain(kind)
        else expect(kind, `${spec.name} ${a}`).toBeDefined()
        if (spec.wikiArena !== false) expect(bossFile.areas[a]?.bosses ?? [], a).toContain(spec.name)
      }
    }
  })
  it('enters with items PoE 2 has', () => {
    for (const spec of POE2_PINNACLES) {
      for (const e of spec.entry ?? []) expect(itemText.stackables[e.name], e.name).toBeDefined()
      for (const x of spec.extra ?? []) expect(itemText.stackables[x], x).toBeDefined()
    }
  })
  it('lists each boss its wiki uniques, one unique a kill spread evenly as the estimate', () => {
    const ash = byId('poe2-arbiter-of-ash')
    const names = uniquesFrom(uniques, 'The Arbiter of Ash')
    expect(names).toContain('Morior Invictus')
    expect(ash.drops.map(d => d.name)).toEqual([...names, "The Arbiter's Reliquary Key"])
    const total = Object.values(ash.estimates!).reduce((a, b) => a + b, 0)
    expect(total).toBeCloseTo(100)
    expect(ash.estimates!["The Arbiter's Reliquary Key"]).toBeUndefined()
    expect(ash.drops.every(d => d.chance == null)).toBe(true)
    // Every boss has a drop list, but the citadel and Abyss bosses: the wiki
    // lists no uniques from them yet (logged kills fill theirs).
    expect(BOSSES.filter(b => !b.drops.length).map(b => b.id).sort()).toEqual(
      ['poe2-doryani', 'poe2-geonor', 'poe2-jamanra', 'poe2-manoki', 'poe2-tasgul', 'poe2-vandroth'])
    expect(byId('poe2-atziri').drops.map(d => d.name)).toContain("Atziri's Splendour")
    expect(byId('poe2-sevira').drops.map(d => d.name)).toContain("Belmund's Bane")
    expect(byId('poe2-zarokh').drops.map(d => d.name)).toContain("Zaida's Longevity")
    expect(byId('poe2-olroth').drops.map(d => d.name)).toEqual([...uniquesFrom(uniques, 'Olroth, Origin of the Fall'), "Olroth's Reliquary Key"])
    expect(byId('poe2-trialmaster').drops.map(d => d.name)).toContain('Hateforge')
  })
  it('indexes bosses by arena id', () => {
    const idx = poe2ArenaIndex()
    expect(idx.get('BreachDomain_01')).toEqual(['poe2-xesht'])
    expect(idx.get('G1_12')).toBeUndefined()
    expect(idx.get('MapUberBoss_Delirium')).toEqual(['poe2-raven-trickster'])
    expect(idx.get('Conquerors_Castle_Vampire_Arena')).toEqual(['poe2-sevira'])
    expect(idx.get('Abyss_Boss1')).toEqual(['poe2-tasgul'])
    expect(idx.get('MapUberBoss_CopperCitadel')).toEqual(['poe2-jamanra'])
  })
  // Lines from Guy's PoE 2 Client.txt (Dec 2024 - Sep 2026).
  const here = (line: string) => {
    const ev = parseLogLine(line)
    if (ev?.kind !== 'area') throw new Error(line)
    return poe2BossesHere(ev.areaId, ev.areaLevel)
  }
  it('shows a boss in its arena, and none in the same area id in the campaign', () => {
    expect(here('2024/12/08 12:44:28 253754578 2caa1679 [DEBUG Client 41492] Generating level 38 area "G3_10" with seed 3493468134')).toEqual([])
    expect(here('2024/12/27 16:43:21 1249924015 2caa1679 [DEBUG Client 40736] Generating level 78 area "G3_10" with seed 313563772')).toEqual(['poe2-trialmaster'])
    expect(here('2025/12/13 15:44:28 467001562 2caa22da [DEBUG Client 35424] Generating level 44 area "IncursionTemple" with seed 2845182958')).toEqual([])
    // Temple runs log the same id at map level: no Atziri card until her fight can be told apart.
    expect(here('2025/12/20 17:18:55 296186640 2caa22d9 [DEBUG Client 18596] Generating level 80 area "IncursionTemple" with seed 3120712601')).toEqual([])
    // The citadels' Atlas quest versions.
    expect(here('2026/09/06 23:02:37 302790078 2caa229f [DEBUG Client 22752] Generating level 74 area "MapUberBoss_IronCitadel_Quest" with seed 2212284565')).toEqual(['poe2-geonor'])
    expect(here('2026/09/07 01:18:55 310967796 2caa229f [DEBUG Client 22752] Generating level 74 area "MapUberBoss_StoneCitadel_Quest" with seed 3954519449')).toEqual(['poe2-doryani'])
    expect(poe2BossesHere('MapUberBoss_CopperCitadel_Quest', 74)).toEqual(['poe2-jamanra'])
    expect(here('2026/09/11 14:01:40 172837703 2caa229f [DEBUG Client 41208] Generating level 79 area "ExpeditionSubArea_OlrothBoss" with seed 2543668342')).toEqual(['poe2-olroth'])
    expect(here('2025/09/20 18:36:40 430486656 2caa1afc [DEBUG Client 66208] Generating level 81 area "Abyss_Boss1" with seed 288577910')).toEqual(['poe2-tasgul'])
    expect(here('2025/09/20 13:15:06 411193125 2caa1afc [DEBUG Client 66208] Generating level 81 area "Abyss_Boss2" with seed 3749603660')).toEqual(['poe2-vandroth'])
    expect(here('2025/01/18 00:50:35 60853593 2caa1679 [DEBUG Client 33472] Generating level 79 area "MapUberBoss_CopperCitadel" with seed 1362250616')).toEqual(['poe2-jamanra'])
    expect(here('2025/09/19 02:22:27 285639796 2caa1afc [DEBUG Client 39824] Generating level 80 area "MapUberBoss_JadeCitadel" with seed 1188703178')).toEqual(['poe2-manoki'])
    expect(here('2024/12/22 23:10:17 841161750 2caa1679 [DEBUG Client 7964] Generating level 79 area "MapUberBoss_StoneCitadel" with seed 1390261008')).toEqual(['poe2-doryani'])
    // Kalguuran Tomb names no boss of its own.
    expect(here('2025/09/18 20:00:21 262715906 2caa1afc [DEBUG Client 39824] Generating level 78 area "ExpeditionLeagueBoss" with seed 1306292732')).toEqual([])
  })
  it('says where the arena is unknown, in Ctrl+Space too', () => {
    expect(byId('poe2-atziri').arenaUnknown).toBe(true)
    expect(byId('poe2-zarokh').arenaUnknown).toBe(true)
    expect(byId('poe2-xesht').arenaUnknown).toBeUndefined()
    const card = poe2BossLookup(BOSSES, () => null)('atziri', { tools: new Set<string>() } as never)[0]
    expect(card.name).toBe('Atziri, the Red Queen')
    expect(card.sections.flatMap(s => s.text ?? []).join(' ')).toMatch(/Arena unknown/)
  })
  it('enters the four once-unknown pinnacles with the item the game names', () => {
    expect(byId('poe2-arbiter-of-divinity').entry).toEqual([{ name: 'Origin Core', qty: 1 }])
    expect(byId('poe2-aberration').entry).toEqual([{ name: 'The Triskelion Reforged', qty: 1 }])
    expect(byId('poe2-bodach').entry).toEqual([{ name: 'Call of the Shadows', qty: 5 }])
    expect(byId('poe2-raven-trickster').entry).toEqual([{ name: "Raven's Reflection", qty: 1 }])
    expect(byId('poe2-sevira').entry!.map(e => e.name)).toEqual(["Sevira's First Signet", "Sevira's Second Signet", "Sevira's Third Signet"])
    // What's new's Show me types this in Ctrl+Space.
    expect(poe2BossLookup(BOSSES, () => null)('sevira', { tools: new Set<string>() } as never)[0].name).toBe('Sevira, Sovereign of Silas')
    expect(itemText.stackables['Call of the Shadows'].help).toMatch(/five/)
    for (const id of ['poe2-arbiter-of-divinity', 'poe2-aberration', 'poe2-bodach', 'poe2-raven-trickster']) expect(byId(id).entryUnknown, id).toBeUndefined()
  })
})

const PRICES: Record<string, Record<string, number>> = {
  ITEM: { 'Breachstone': 50, 'Ancient Crisis Fragment': 10, 'Faded Crisis Fragment': 20, 'Weathered Crisis Fragment': 30 },
  UNIQUE: { 'Morior Invictus': 600, 'Xoph\'s Blood': 400 }
}
// Uniques come by base (the uniques PR's rows): the cheapest counts.
const px = poe2Prices({
  findPriceByQuery: q => q.ns === 'ITEM' && PRICES.ITEM[q.name] != null ? { chaos: PRICES.ITEM[q.name] } : null,
  findPricesByName: (ns, name) => ns === 'UNIQUE' && PRICES.UNIQUE[name] != null ? [{ chaos: PRICES.UNIQUE[name] * 3 }, { chaos: PRICES.UNIQUE[name] }] : []
})

describe('PoE 2 prices and profit', () => {
  it('prices from exchange rows, then uniques', () => {
    expect(px.price('Breachstone')).toBe(50)
    expect(px.price('Morior Invictus')).toBe(600)
    expect(px.price('Chaos Orb')).toBe(1)
    expect(px.price('Nothing')).toBeNull()
    expect(px.thin('Breachstone')).toBeNull()
  })
  it('works out entry, estimated loot and profit a kill', () => {
    const prefs = emptyBossPrefs()
    const r = evaluateBoss(byId('poe2-arbiter-of-ash'), prefs, px)
    expect(r.entry).toBe(60)
    expect(r.estimated).toBeGreaterThan(0)
    const n = uniquesFrom(uniques, 'The Arbiter of Ash').length
    expect(r.loot).toBeCloseTo(600 / n)
    expect(r.ready).toBe(true)
    expect(r.profit).toBeCloseTo(600 / n - 60)
  })
  it('hides profit while the entry is unknown, until it counts as free', () => {
    const boss = byId('poe2-atziri')
    expect(boss.entryUnknown).toBe(true)
    const prefs = emptyBossPrefs()
    expect(evaluateBoss(boss, prefs, px).entryMissing).toEqual([UNKNOWN_ENTRY])
    prefs.ownEntry = true
    expect(evaluateBoss(boss, prefs, px).entryMissing).toEqual([])
  })
})

describe('PoE 2 settings stay apart from PoE 1', () => {
  const widget = () => ({ ...emptyBossPrefs(), selected: 'uber-maven', kills: { 'uber-maven': [] } }) as unknown as BossRunsWidget
  it('PoE 1 reads the widget itself', () => {
    const w = widget()
    expect(gamePrefs(w, false)).toBe(w)
    expect(w.poe2).toBeUndefined()
  })
  it('PoE 2 gets its own, made once', () => {
    const w = widget()
    const p = gamePrefs(w, true)
    expect(p).not.toBe(w)
    expect(p.kills).toEqual({})
    p.kills['poe2-xesht'] = [{ ts: 1, drops: [] }]
    expect(gamePrefs(w, true).kills['poe2-xesht']).toHaveLength(1)
    expect(w.kills).toEqual({ 'uber-maven': [] })
  })
  it('fills fields an older PoE 2 copy lacks', () => {
    const w = widget()
    w.poe2 = { selected: 'poe2-xesht', kills: {} } as never
    const p = gamePrefs(w, true)
    expect(p.selected).toBe('poe2-xesht')
    expect(p.dropToggles).toEqual({})
    expect(p.plannedRuns).toBe(0)
  })
})

describe('Ctrl+Space in PoE 2', () => {
  const look = poe2BossLookup(BOSSES, px.price)
  const ctx = { tools: new Set<string>() } as never
  it('finds a boss by name or its entry, with entry and profit', () => {
    const [card] = look('xesht', ctx)
    expect(card.name).toBe('Xesht, We That Are One')
    expect(card.sections[0].rows![0]).toMatchObject({ label: '1 × Breachstone', chaos: 50 })
    expect(look('breachstone', ctx)[0].name).toBe('Xesht, We That Are One')
    expect(poe2EntryCost(byId('poe2-xesht'), px.price)).toBe(50)
    expect(poe2LootPerKill(byId('poe2-xesht'), px.price)).toBeGreaterThan(0)
  })
  it('says where a unique drops', () => {
    const card = look('morior invictus', ctx).find(c => c.group === 'Where it drops')!
    expect(card.name).toBe('Morior Invictus drops from The Arbiter of Ash')
  })
  it('is a registered provider', () => {
    expect(POE2_PROVIDERS.length).toBeGreaterThanOrEqual(3)
  })
})
