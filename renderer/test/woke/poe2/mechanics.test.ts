// League mechanics in PoE 2 (mechanics/poe2/mechanics.ts): its zones and NPCs
// from a real PoE 2 Client.txt, its price groups on poe.ninja's PoE 2 names.
import fs from 'fs'
import path from 'path'
import { describe, expect, it, vi } from 'vitest'
import { ABYSS_OMENS, POE2_GUIDE, POE2_MECHANICS, POE2_NPC_MECHANIC } from '@/web/woke/mechanics/poe2/mechanics'
import { mechanicCard } from '@/web/woke/mechanics/poe2/search'
import { MECHANICS, gameMechanics, mechanicForZone, priceGroup, verdict } from '@/web/woke/mechanics/data'
import { NPC_MECHANIC, mechanicForSpeaker, setNpcMechanics, zoneTracker } from '@/web/woke/mechanics/zone'
import type { PriceItem } from '@/web/woke/market/types'
import type { LookupContext } from '@/web/woke/search/lookups/types'
import { slugForType, typeForSlug } from '@/web/woke/market/types'
import { emitWokePricesLoaded, setWokeStandIns } from '@/web/woke/market/hook'
import { poe2PriceItems } from '@/web/woke/mechanics/poe2-set'
import { denseBlock } from '@/web/background/poe2/ninja'
import { splitJsonBlob } from '@/web/background/price-blob'

vi.mock('@/web/Config', () => ({ AppConfig: () => undefined }))
vi.mock('@/web/background/IPC', () => ({ Host: { onEvent: () => {} }, MainProcess: { onEvent: () => {} } }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({ updatedAt: { value: null } }) }))
vi.mock('@/assets/data', async (orig) => ({ ...await orig<object>(), isPoe2Data: () => true }))

// Each row filed the way the Market reads it back: poe.ninja's PoE 2 category
// (background/poe2/ninja.ts) through its slug, so "Fragments" lands in Fragment.
const item = (ninjaType: string, name: string, chaos: number): PriceItem => ({ type: typeForSlug(slugForType(ninjaType)) ?? ninjaType, name, variant: '', chaos })
// Names as poe.ninja's PoE 2 lists had them (2026-12-01).
const ITEMS: PriceItem[] = [
  item('Breach', 'Refined Sibilant Catalyst', 2000), item('Breach', 'Xoph\'s Catalyst', 20), item('Breach', 'Breach Splinter', 1), item('Breach', 'Breachstone', 600), item('Breach', 'Revelatory Wombgift', 30),
  item('Delirium', 'Ancient Potent Liquid Contempt', 2100), item('Fragments', 'Simulacrum', 380), item('Fragments', 'Simulacrum Splinter', 1.4),
  item('Ritual', 'Omen of Chance', 4300), item('Ritual', 'Omen of Light', 1700), item('Ritual', 'An Audience with the King', 5), item('Ritual', 'Head of the King', 300),
  item('Expedition', 'Perfect Flux', 6100), item('Expedition', 'Expedition Logbook', 35), item('Expedition', 'Uhtred\'s Saga', 250), item('Fragments', 'Olroth\'s Reliquary Key', 13700),
  item('Fragments', 'Origin Core', 900), item('Fragments', "The Arbiter's Reliquary Key", 5000),
  item('Verisium', 'Exceptional Verisium', 90), item('Expedition', 'Exotic Coinage', 4),
  item('Abyss', 'Preserved Cranium', 2600), item('Abyss', 'Kurgal\'s Gaze', 3000), item('Fragments', 'Kulemak\'s Invitation', 400),
  item('Fragments', 'Victorious Fate', 1150), item('Fragments', 'Faded Crisis Fragment', 1440), item('Fragments', 'The Trialmaster\'s Reliquary Key', 40000), item('Fragments', 'Djinn Barya', 60)
]

describe('PoE 2 league mechanics', () => {
  it('knows every Conquerors area of the game table, and its items by their game names', () => {
    const areas = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/areas.json'), 'utf8')).areas as Record<string, unknown>
    const ids = Object.keys(areas).filter(id => id.startsWith('Conquerors_'))
    expect(ids.length).toBeGreaterThan(50)
    const conq = POE2_MECHANICS.find(m => m.id === 'conquerors')!
    try {
      gameMechanics.value = POE2_MECHANICS
      for (const id of ids) expect(mechanicForZone(id)?.id, id).toBe('conquerors')
      // A real 1.0 line's area, not the league's.
      expect(mechanicForZone('G5_1')).toBeUndefined()
    } finally {
      gameMechanics.value = MECHANICS
    }
    // Every row a group can show is a real item of the game's own text.
    const text = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/item-text.json'), 'utf8')).stackables as Record<string, unknown>
    const names = Object.keys(text)
    for (const g of conq.groups) {
      const hits = names.filter(n => g.match!.test(n))
      expect(hits.length, g.label).toBeGreaterThan(0)
    }
    expect(names.filter(n => conq.groups[0].match!.test(n))).toHaveLength(13)
    expect(names.filter(n => conq.groups[1].match!.test(n))).toHaveLength(4)
    // No poe.ninja rows yet: nothing to show. Once listed, in any category, they price.
    expect(priceGroup(conq.groups[0], ITEMS)).toEqual([])
    const later = [...ITEMS, item('Currency', 'Sovereign Iron', 90), item('Currency', 'Crimson Iron', 2)]
    expect(priceGroup(conq.groups[0], later).map(r => r.item.name)).toEqual(['Sovereign Iron', 'Crimson Iron'])
  })

  it('knows each mechanic by the area ids PoE 2 logs', () => {
    try {
      gameMechanics.value = POE2_MECHANICS
      const byArea: Record<string, string> = {
        BreachDomain_01: 'breach',
        Delirium_Act1Town: 'delirium',
        MapUberBoss_Delirium: 'delirium',
        RitualLeagueBoss: 'ritual',
        ExpeditionLogBook_Tundra: 'expedition',
        Abyss_Hub: 'abyss',
        MapAbyss_NoBoss: 'abyss',
        Sanctum_1_Foyer_1: 'ultimatum',
        // Atlas citadels and the Tower of Origins (Guy, 12 Dec).
        MapUberBoss_CopperCitadel: 'citadels',
        MapUberBoss_StoneCitadel: 'citadels',
        MapUberBoss_Divinity: 'citadels',
        // The Burning Monolith, where the Crisis fragments go (Guy, 17 Dec).
        MapUberBoss_Monolith: 'citadels',
        // Conquerors of Wraeclast (1.0): acts, Atlas castles, and the two
        // with "Ritual" in their id.
        Conquerors_ForestCamp: 'conquerors',
        Conquerors_Castle_Ezomyte: 'conquerors',
        Conquerors_LostMen_Ritual: 'conquerors',
        Conquerors_Picts_Ritual_Endgame: 'conquerors'
      }
      for (const [area, id] of Object.entries(byArea)) expect(mechanicForZone(area)?.id, area).toBe(id)
      expect(mechanicForZone('MapHideoutFelled_Claimable')).toBeUndefined()
      // A hideout with Abyss in its id isn't an Abyss area.
      expect(mechanicForZone('HideoutBlankAbyss')).toBeUndefined()
      expect(mechanicForZone('Infinite Abyss Hideout')).toBeUndefined()
      expect(mechanicForZone('Abyss_Depths1')?.id).toBe('abyss')
      // The Ritualist's Hideout, and every other hideout in the area table.
      expect(mechanicForZone("Ritualist's Hideout")).toBeUndefined()
      const hideouts = [...new Set([...fs.readFileSync('public/data/poe2/areas.json', 'utf8').matchAll(/"(Hideout\w+)"/g)].map(m => m[1]))]
      expect(hideouts).toContain('HideoutRitualLeague')
      expect(hideouts.filter(id => mechanicForZone(id))).toEqual([])
    } finally {
      gameMechanics.value = MECHANICS
    }
  })

  it('reads the NPCs PoE 2 logs, by their bare names', () => {
    try {
      setNpcMechanics(POE2_NPC_MECHANIC)
      expect(mechanicForSpeaker('2026/09/10 15:50:16 128961421 3ef23348 [INFO Client 5896] Rog: We\'d better go.')).toBe('expedition')
      expect(mechanicForSpeaker('2026/09/16 22:34:44 31276390 3ef23348 [INFO Client 32156] The Trialmaster: Are you aware of the concept of strategy?')).toBe('ultimatum')
      expect(mechanicForSpeaker('2025/12/23 03:05:51 504192781 3ef232c2 [INFO Client 49364] Strange Voice: You are just another stumbling corpse.')).toBe('delirium')
      // PoE 1's speakers don't count in PoE 2.
      expect(mechanicForSpeaker('2026/11/04 20:04:10 1 2 [INFO Client 1] Einhar, Beastmaster: Exile!')).toBeUndefined()
      const seen: Array<string | null> = []
      const feed = zoneTracker(id => seen.push(id), () => {})
      feed('x [INFO Client 1] Dannig: Make haste!', null)
      expect(seen).toEqual(['expedition'])
    } finally {
      setNpcMechanics(NPC_MECHANIC)
    }
  })

  it('prices every group from poe.ninja\'s PoE 2 names', () => {
    for (const m of POE2_MECHANICS) {
      // Conquerors' items weren't on poe.ninja at launch: their own test below.
      if (m.id !== 'conquerors') for (const g of m.groups) expect(priceGroup(g, ITEMS).length, `${m.id}: ${g.label}`).toBeGreaterThan(0)
      expect(POE2_GUIDE[m.id], m.id).toBeDefined()
    }
    expect(item('Fragments', 'Simulacrum', 1).type).toBe('Fragment')
    const breach = POE2_MECHANICS.find(m => m.id === 'breach')!
    expect(priceGroup(breach.groups[0], ITEMS).map(r => r.item.name)).toEqual(['Refined Sibilant Catalyst', 'Xoph\'s Catalyst'])
  })

  it('answers Ctrl+Space with a mechanic\'s prices', () => {
    const ctx = { price: () => null, items: ITEMS, tools: new Set(['woke-mechanics']), divine: null, now: 0, league: null } as unknown as LookupContext
    const card = mechanicCard(POE2_MECHANICS.find(m => m.id === 'delirium')!, ctx)
    expect(card.name).toBe('Delirium prices')
    expect(card.sections[0].rows?.[0]).toMatchObject({ label: 'Ancient Potent Liquid Contempt', chaos: 2100 })
    expect(card.actions[0]).toMatchObject({ tool: 'woke-mechanics' })
  })

  // Guy, 12 Dec: the Abyss card listed only bones. poe.ninja's real 1.0 replies
  // file the Abyss omens under Ritual, which the card never read.
  it("Abyss lists the Abyss omens, from poe.ninja's Ritual category, ahead of the bones", () => {
    const fixture = (t: string) => JSON.parse(fs.readFileSync(path.join(__dirname, `../../../../testing/fixtures/http/poe.ninja/poe2/1.0-${t}.json`), 'utf8')) as { items: Array<{ id: string, name: string }>, lines: Array<{ id: string, primaryValue: number }> }
    const rows = (t: string) => {
      const reply = fixture(t.toLowerCase())
      const names = new Map(reply.items.map(i => [i.id, i.name]))
      return reply.lines.map(l => item(t, names.get(l.id)!, l.primaryValue))
    }
    const live = [...rows('Abyss'), ...rows('Ritual')]
    const abyss = POE2_MECHANICS.find(m => m.id === 'abyss')!
    expect(abyss.groups.map(g => g.label)).toEqual(['Omens', 'Bones', 'Gazes', 'Kulemak'])
    expect(abyss.glanceAll).toBe(true)
    expect(priceGroup(abyss.groups[0], live).map(r => r.item.name)).toEqual([
      'Omen of Light', 'Omen of Abyssal Echoes', 'Omen of Sinistral Necromancy', 'Omen of Putrefaction', 'Omen of the Sovereign'
    ])
    expect(priceGroup(abyss.groups[1], live).map(r => r.item.name)).toHaveLength(7)
    expect(verdict(abyss, live)?.best.item.name).toBe('Omen of Light')
    // The game's eight Abyss omens, and no other omen.
    const text = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/item-text.json'), 'utf8')).stackables as Record<string, unknown>
    expect(Object.keys(text).filter(n => ABYSS_OMENS.test(n)).sort()).toEqual([
      'Omen of Abyssal Echoes', 'Omen of Dextral Necromancy', 'Omen of Light', 'Omen of Putrefaction',
      'Omen of Sinistral Necromancy', 'Omen of the Blackblooded', 'Omen of the Liege', 'Omen of the Sovereign'
    ])
    // Every bone the game has, the 1.0 waystone one included.
    const bones = Object.keys(text).filter(n => abyss.groups[1].match!.test(n))
    expect(bones).toContain('Ancient Jawbone')
    expect(bones).toContain('Preserved Vertebrae')
  })

  // Guy, 12 Dec: Delirium showed 5 emotions. Groups match by the game's own
  // names, whatever poe.ninja category a row is in.
  it('matches the 1.0 game names, in any poe.ninja category', () => {
    const text = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/item-text.json'), 'utf8')).stackables as Record<string, unknown>
    const names = Object.keys(text)
    const group = (id: string, label: string) => POE2_MECHANICS.find(m => m.id === id)!.groups.find(g => g.label === label)!
    const hits = (id: string, label: string) => names.filter(n => group(id, label).match!.test(n))
    // Every group names at least one real item.
    for (const m of POE2_MECHANICS) for (const g of m.groups) expect(names.filter(n => g.match!.test(n)).length, `${m.id}: ${g.label}`).toBeGreaterThan(0)
    expect(hits('delirium', 'Liquid emotions')).toEqual(expect.arrayContaining(['Diluted Liquid Ire', 'Liquid Paranoia', 'Concentrated Liquid Suffering', 'Potent Liquid Contempt']))
    expect(hits('delirium', 'Liquid emotions').length).toBeGreaterThan(20)
    expect(hits('breach', 'Catalysts')).toEqual(expect.arrayContaining(['Refined Sibilant Catalyst', "Xoph's Catalyst"]))
    expect(hits('breach', 'Wombgifts')).toContain('Revelatory Wombgift')
    expect(hits('expedition', 'Verisium and crests')).toEqual(expect.arrayContaining(['Liquid Verisium', 'Exceptional Verisium']))
    expect(hits('expedition', 'Logbooks and sagas')).toContain("Aldur's Saga")
    expect(hits('citadels', 'Origin fragments').sort()).toEqual(['Origin Core', 'Origin Cradle', 'Origin Spark'])
    // The Trials card no longer claims the Azmeri or Twilight keys.
    expect(hits('ultimatum', 'Trial of the Sekhemas').some(n => /Azmeri|Twilight/.test(n))).toBe(false)
    // Guy, 17 Dec: Crisis and Calamity fragments open the Burning Monolith
    // (their game text), a citadel drop, not a Trial of the Sekhemas one.
    const monolith = ['Ancient Crisis Fragment', 'Faded Crisis Fragment', 'Primary Calamity Fragment', 'Secondary Calamity Fragment', 'Tertiary Calamity Fragment', 'Weathered Crisis Fragment']
    expect(hits('citadels', 'Burning Monolith').sort()).toEqual(monolith)
    for (const n of monolith) expect((text[n] as { help: string }).help).toMatch(/Burning Monolith/)
    expect(hits('ultimatum', 'Trial of the Sekhemas').filter(n => /Crisis|Calamity/.test(n))).toEqual([])
    expect(priceGroup(group('citadels', 'Burning Monolith'), ITEMS).map(r => r.item.name)).toEqual(['Faded Crisis Fragment'])
    expect(priceGroup(group('ultimatum', 'Trial of the Sekhemas'), ITEMS).map(r => r.item.name)).toEqual(['Djinn Barya'])
    // Aldur's Saga filed under Ritual on poe.ninja still lands on Expedition, not on Ritual's omens.
    const saga = [item('Ritual', "Aldur's Saga", 80)]
    expect(priceGroup(group('expedition', 'Logbooks and sagas'), saga)).toHaveLength(1)
    expect(priceGroup(group('ritual', 'Omens'), saga)).toHaveLength(0)
    // Real 1.0 poe.ninja replies: every row each one has lands in a group.
    for (const t of ['breach', 'delirium', 'expedition', 'verisium']) {
      const reply = JSON.parse(fs.readFileSync(path.join(__dirname, `../../../../testing/fixtures/http/poe.ninja/poe2/1.0-${t}.json`), 'utf8')) as { items: Array<{ name: string }> }
      for (const { name } of reply.items) expect(POE2_MECHANICS.some(m => m.groups.some(g => g.match!.test(name))), `${t}: ${name}`).toBe(true)
    }
  })

  // A new league's first week: poe.ninja prices few items, the day-one stand-ins
  // (lookup-only, "est":1) fill the rest, marked day1.
  it('lists the day-one stand-ins poe.ninja lacks, marked as estimates', () => {
    const blob = `{"overviews":[${[
      denseBlock('Delirium', [{ name: 'Liquid Paranoia', chaos: 50 }]),
      denseBlock('Delirium', [{ name: 'Liquid Paranoia', chaos: 900, est: 'day1' }, { name: 'Ancient Potent Liquid Contempt', chaos: 4000, est: 'tier' }], () => [], true),
      denseBlock('Fragments', [{ name: 'Simulacrum', chaos: 400, est: 'day1' }], () => [], true)
    ].join(',')}]}`
    const db = splitJsonBlob(blob)
    try {
      setWokeStandIns(db)
      emitWokePricesLoaded('Conquerors of Wraeclast', db.filter(c => !c.lookupOnly))
      const items = poe2PriceItems()
      // The live Paranoia wins over its stand-in; the rest are estimates.
      expect(items.filter(i => i.name === 'Liquid Paranoia')).toEqual([expect.objectContaining({ chaos: 50 })])
      expect(items.find(i => i.name === 'Liquid Paranoia')?.day1).toBeUndefined()
      expect(items.find(i => i.name === 'Ancient Potent Liquid Contempt')).toMatchObject({ chaos: 4000, day1: true })
      expect(items.find(i => i.name === 'Simulacrum')).toMatchObject({ day1: true })
      const delirium = POE2_MECHANICS.find(m => m.id === 'delirium')!
      expect(priceGroup(delirium.groups[0], items).map(r => r.item.name)).toEqual(['Liquid Paranoia', 'Ancient Potent Liquid Contempt'])
      expect(priceGroup(delirium.groups[1], items).map(r => r.item.name)).toEqual(['Simulacrum'])
      // Live prices first, estimates under them, however high (Guy, 12 Dec).
      expect(priceGroup(delirium.groups[0], items).map(r => r.item.day1 ?? false)).toEqual([false, true])
      // Ctrl+Space tags them too.
      const ctx = { price: () => null, items: [], tools: new Set(), divine: null, now: 0, league: null } as unknown as LookupContext
      const card = mechanicCard(delirium, ctx, items)
      expect(card.sections[0].rows?.map(r => [r.label, r.note])).toEqual([['Liquid Paranoia', undefined], ['Ancient Potent Liquid Contempt', 'est.']])
      // A stand-ins-only load of a new league: the last live load is another
      // league's, so its rows don't count as live here.
      setWokeStandIns(db, 'Next League')
      expect(poe2PriceItems().find(i => i.name === 'Liquid Paranoia')).toMatchObject({ chaos: 900, day1: true })
      const est = mechanicCard(delirium, ctx, poe2PriceItems())
      expect(est.sections[0].text?.[0]).toMatch(/No poe.ninja prices for it yet: est\./)
      // A load with no stand-ins (PoE 1, or after the first week): nothing extra.
      setWokeStandIns(db.filter(c => !c.lookupOnly), 'Conquerors of Wraeclast')
      expect(poe2PriceItems().some(i => i.day1)).toBe(false)
    } finally {
      setWokeStandIns([])
    }
  })

  it("only PoE 2's Abyss card shows every group; PoE 1's cards keep the first", () => {
    expect(POE2_MECHANICS.filter(m => m.glanceAll).map(m => m.id)).toEqual(['abyss'])
    expect(MECHANICS.filter(m => m.glanceAll)).toEqual([])
  })
})
