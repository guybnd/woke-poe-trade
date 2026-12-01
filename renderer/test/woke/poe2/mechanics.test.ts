// League mechanics in PoE 2 (mechanics/poe2/mechanics.ts): its zones and NPCs
// from a real PoE 2 Client.txt, its price groups on poe.ninja's PoE 2 names.
import { describe, expect, it, vi } from 'vitest'
import { POE2_GUIDE, POE2_MECHANICS, POE2_NPC_MECHANIC } from '@/web/woke/mechanics/poe2/mechanics'
import { mechanicCard } from '@/web/woke/mechanics/poe2/search'
import { MECHANICS, gameMechanics, mechanicForZone, priceGroup } from '@/web/woke/mechanics/data'
import { NPC_MECHANIC, mechanicForSpeaker, setNpcMechanics, zoneTracker } from '@/web/woke/mechanics/zone'
import type { PriceItem } from '@/web/woke/market/types'
import type { LookupContext } from '@/web/woke/search/lookups/types'
import { slugForType, typeForSlug } from '@/web/woke/market/types'

vi.mock('@/web/Config', () => ({ AppConfig: () => undefined }))
vi.mock('@/web/background/IPC', () => ({ Host: { onEvent: () => {} }, MainProcess: { onEvent: () => {} } }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({ updatedAt: { value: null } }) }))
vi.mock('@/assets/data', async (orig) => ({ ...await orig<object>(), isPoe2Data: () => true }))

// Each row filed the way the Market reads it back: poe.ninja's PoE 2 category
// (background/poe2/ninja.ts) through its slug, so "Fragments" lands in Fragment.
const item = (ninjaType: string, name: string, chaos: number): PriceItem => ({ type: typeForSlug(slugForType(ninjaType)) ?? ninjaType, name, variant: '', chaos })
// Names as poe.ninja's PoE 2 lists had them (2026-12-01).
const ITEMS: PriceItem[] = [
  item('Breach', 'Refined Sibilant Catalyst', 2000), item('Breach', 'Xoph\'s Catalyst', 20), item('Breach', 'Breach Splinter', 1), item('Breach', 'Breachstone', 600),
  item('Delirium', 'Ancient Potent Liquid Contempt', 2100), item('Fragments', 'Simulacrum', 380), item('Fragments', 'Simulacrum Splinter', 1.4),
  item('Ritual', 'Omen of Chance', 4300), item('Ritual', 'An Audience with the King', 5), item('Ritual', 'Head of the King', 300),
  item('Expedition', 'Perfect Flux', 6100), item('Expedition', 'Expedition Logbook', 35), item('Expedition', 'Uhtred\'s Saga', 250), item('Fragments', 'Olroth\'s Reliquary Key', 13700),
  item('Abyss', 'Preserved Cranium', 2600), item('Abyss', 'Kurgal\'s Gaze', 3000), item('Fragments', 'Kulemak\'s Invitation', 400),
  item('Fragments', 'Victorious Fate', 1150), item('Fragments', 'Faded Crisis Fragment', 1440), item('Fragments', 'The Trialmaster\'s Reliquary Key', 40000)
]

describe('PoE 2 league mechanics', () => {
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
        Sanctum_1_Foyer_1: 'ultimatum'
      }
      for (const [area, id] of Object.entries(byArea)) expect(mechanicForZone(area)?.id, area).toBe(id)
      expect(mechanicForZone('MapHideoutFelled_Claimable')).toBeUndefined()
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
      for (const g of m.groups) expect(priceGroup(g, ITEMS).length, `${m.id}: ${g.label}`).toBeGreaterThan(0)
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
})
