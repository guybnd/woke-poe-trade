import { afterEach, describe, expect, it, vi } from 'vitest'
import { existsSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { findQuestItem, loadQuestItems, questCard, questItemLookup, questItemName, questTable, questView } from '@/web/woke/quest-items/quest-items'
import type { QuestItemsFile } from '@/web/woke/quest-items/quest-items'
import { actFromId, buildQuestItems, gameText, wikiText } from '../../scripts/build-quest-items.mjs'

const publicFile = (p: string) => fileURLToPath(new URL(`../../public/${p}`, import.meta.url))
const read = (p: string) => JSON.parse(readFileSync(publicFile(p), 'utf8')) as QuestItemsFile
const poe1 = questTable(read('data/quest-items.json'))
const poe2 = questTable(read('data/poe2/quest-items.json'))
const ctx = {} as Parameters<ReturnType<typeof questItemLookup>>[1]

// Item text as the game copies a quest item (Ctrl+C).
const COPY = (name: string, flavour: string) => `Item Class: Quest Items\nRarity: Quest\n${name}\n--------\n${flavour}\n--------\n`

describe('quest item data', () => {
  it('PoE 2: Sacrificial Heart says what it gives and where it drops, with its art', () => {
    const q = findQuestItem(poe2, 'Sacrificial Heart')!
    expect(q.use).toMatch(/two Weapon Set Passive Skill Points/)
    expect(q.ways?.[0]).toMatchObject({ act: 'Act 3', from: 'Drops randomly from Vaal Goliaths in Utzaal and Aggorat.' })
    expect(existsSync(publicFile(q.art!.slice(1)))).toBe(true)
  })

  it('PoE 1: Baleful Gem has its quest, act and quest log steps from the game', () => {
    const q = findQuestItem(poe1, 'Baleful Gem')!
    expect(q.ways?.[0]).toMatchObject({ act: 'Act 2', quest: 'The Root of the Problem' })
    expect(q.ways?.[0].log).toContain("Get the Baleful Gem from the Chamber of Sins and Maligaro's Spike from the Weaver's Chambers.")
  })

  it('every item has art that ships, and nothing unused or from the other game', () => {
    for (const [game, t] of [['poe1', poe1], ['poe2', poe2]] as const) {
      expect(t.items.length).toBeGreaterThan(100)
      for (const q of t.items) {
        expect(q.name).not.toMatch(/DNT|^\[/)
        if (q.art) expect(existsSync(publicFile(q.art.slice(1))), `${game} ${q.name}`).toBe(true)
        expect(q.flavour || q.does || q.use || q.ways?.length, `${game} ${q.name} has nothing to say`).toBeTruthy()
      }
    }
    // PoE 2's tables still hold PoE 1's Shaper's Orb and Memory Fragments.
    expect(findQuestItem(poe2, "Shaper's Orb (Tier 1)")).toBeNull()
    expect(findQuestItem(poe2, 'Memory Fragment I')).toBeNull()
    // and PoE 1's none of PoE 2's campaign.
    expect(findQuestItem(poe1, 'Sacrificial Heart')).toBeNull()
  })

  it('one card for a name many items share, a row per source', () => {
    const q = findQuestItem(poe2, 'Book of Specialisation')!
    expect(q.ways!.length).toBeGreaterThan(5)
    const where = questCard(q).sections.find(s => s.label === 'Where from')!
    expect(where.rows!.map(r => r.value)).toContain('Drops from The Crowbell.')
  })
})

describe('quest item acts', () => {
  // The game's Quest.Act numbers endgame quests too (Act 12 in PoE 1, Act 10 in PoE 2).
  it('no act past the game\'s last one: endgame quests say Endgame', () => {
    const acts = (t: typeof poe1, last: number) => [...new Set(t!.items.flatMap(i => (i.ways ?? []).map(w => w.act)))]
      .filter(a => a?.startsWith('Act ') && Number(a.slice(4)) > last)
    expect(acts(poe1, 10)).toEqual([])
    expect(acts(poe2, 6)).toEqual([])
    expect(findQuestItem(poe1, 'Incandescent Invitation')?.ways?.[0].act).toBe('Endgame')
    expect(findQuestItem(poe2, 'Breachstone')?.ways?.[0].act).toBe('Endgame')
  })

  it('PoE 1: an item found in several acts and nothing more gets one Acts row', () => {
    const card = questCard(findQuestItem(poe1, 'Book of Skill')!)
    const rows = (card.sections ?? []).flatMap(sec => sec.rows ?? [])
    const acts = rows.find(r => r.label === 'Acts')
    expect(acts?.value).toMatch(/^\d+(, \d+)+$/)
    expect(rows.some(r => r.value === '')).toBe(false)
  })
})

describe('quest item card and lookups', () => {
  it('reads the name of a copied quest item in both games', () => {
    expect(questItemName(COPY('Sacrificial Heart', 'A soul still clings to fading shreds of life.'))).toBe('Sacrificial Heart')
    expect(questItemName(COPY('Baleful Gem', 'The withering glare of corruption').replace(/\n/g, '\r\n'))).toBe('Baleful Gem')
    expect(questItemName('Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n--------\n')).toBeNull()
  })

  it('the card: the game tooltip, what it does, where from, act', () => {
    const card = questCard(findQuestItem(poe2, 'Sacrificial Heart')!)
    expect(card.group).toBe('Quest items')
    expect(card.sections[0].tip).toMatchObject({ name: 'Sacrificial Heart', frame: 'quest' })
    const rows = card.sections.flatMap(s => s.rows ?? [])
    expect(rows.find(r => r.label === 'Where from')?.value).toMatch(/Vaal Goliaths/)
    expect(rows.find(r => r.label === 'Act')?.value).toBe('Act 3')
    expect(card.tip?.content).toMatchObject({ kind: 'lookup' })
  })

  it('Ctrl+Space finds quest items by name in each game, "quest" lists more', () => {
    expect(questItemLookup(poe2)('sacrificial', ctx).map(c => c.name)).toEqual(expect.arrayContaining(['Sacrificial Heart', 'Sacrificial Dagger']))
    expect(questItemLookup(poe1)('baleful', ctx).map(c => c.name)).toEqual(['Baleful Gem'])
    expect(questItemLookup(poe1)('ba', ctx)).toEqual([])
    expect(questItemLookup(poe2)('quest book', ctx).length).toBeGreaterThan(4)
    expect(questItemLookup(null)('sacrificial heart', ctx)).toEqual([])
    // What's new's Show me sample, in both games.
    expect(questItemLookup(poe1)('quest book', ctx).length).toBeGreaterThan(0)
  })
})

describe('build-quest-items helpers', () => {
  it('game text keywords and wiki markup to plain text', () => {
    expect(gameText('Grants two [WeaponSetPassiveSkillPoints|Weapon Set Passive Skill Points]')).toBe('Grants two Weapon Set Passive Skill Points')
    expect(gameText('Grants 30% increased Global [Armour]\r\nline two')).toBe('Grants 30% increased Global Armour\nline two')
    expect(wikiText('Drops randomly from [[Vaal Goliath]]s in [[Utzaal]] and [[Aggorat]].')).toBe('Drops randomly from Vaal Goliaths in Utzaal and Aggorat.')
    expect(wikiText('Drops from [[Zicoatl]] in in [[Jiquani&#039;s Sanctum]].')).toBe("Drops from Zicoatl in Jiquani's Sanctum.")
  })

  it('act from a PoE 2 quest item folder', () => {
    expect(actFromId('Metadata/Items/QuestItems/Gallows/Act3/SacrificialHeart')).toBe('Act 3')
    expect(actFromId('Metadata/Items/QuestItems/Gallows/Interlude/IceTusks')).toBe('Interlude')
    expect(actFromId('Metadata/Items/QuestItems/ShaperKey')).toBeUndefined()
  })

  it('drops unused items and ones the wiki says are gone; merges a shared name', () => {
    const items = buildQuestItems({
      bases: [
        { _index: 0, Id: 'Q/Gallows/Act1/A', Name: 'Book', art: '/a.png' },
        { _index: 1, Id: 'Q/Gallows/Act2/B', Name: 'Book' },
        { _index: 2, Id: 'Q/Gallows/Act1/C', Name: '[DNT-UNUSED] Drop', flavour: 'x' },
        { _index: 3, Id: 'Q/Old', Name: 'Gone', flavour: 'x' }
      ],
      questItems: [{ base: 0, desc: 'Grants a point' }],
      states: [],
      wiki: new Map([['Q/Gallows/Act1/A', { from: 'Drops from X.', inGame: true }], ['Q/Gallows/Act2/B', { from: 'Drops from Y.', inGame: true }], ['Q/Old', { inGame: false }]]),
      keep: () => true
    })
    expect(items).toEqual([{ name: 'Book', does: 'Grants a point', art: '/a.png', ways: [{ act: 'Act 1', from: 'Drops from X.' }, { act: 'Act 2', from: 'Drops from Y.' }] }])
  })
})

// The price check on a quest item: grey lines while the file loads, a real
// error with Try again when the read fails, never "no notes" for a failed read.
describe('quest item price check view', () => {
  afterEach(() => { vi.unstubAllGlobals() })

  it('loading, then the card, in both games', () => {
    expect(questView(null, false, 'Baleful Gem')).toBe('loading')
    expect(questView(poe1, false, 'Baleful Gem')).toBe('card')
    expect(questView(null, false, 'Sacrificial Heart')).toBe('loading')
    expect(questView(poe2, false, 'Sacrificial Heart')).toBe('card')
  })
  it('a failed read is an error, not "no notes"', () => {
    expect(questView(null, true, 'Baleful Gem')).toBe('failed')
    expect(questView(null, true, 'Sacrificial Heart')).toBe('failed')
  })
  it('"No notes yet" only for a name the file (read fine) lacks', () => {
    // Each game's file lacks the other game's campaign items.
    expect(questView(poe1, false, 'Sacrificial Heart')).toBe('no-notes')
    expect(questView(poe2, false, 'Baleful Gem')).toBe('no-notes')
  })
  it('Try again reads the file again after a failed read', async () => {
    const body = readFileSync(publicFile('data/poe2/quest-items.json'), 'utf8')
    const fetchMock = vi.fn()
      .mockResolvedValueOnce(new Response('nope', { status: 500 }))
      .mockResolvedValueOnce(new Response(body, { status: 200 }))
    vi.stubGlobal('fetch', fetchMock)
    await expect(loadQuestItems('poe2')).rejects.toThrow(/HTTP 500/)
    const t = await loadQuestItems('poe2')
    expect(fetchMock).toHaveBeenCalledTimes(2)
    expect(questView(t, false, 'Sacrificial Heart')).toBe('card')
    // One read for every caller once it's in.
    await loadQuestItems('poe2')
    expect(fetchMock).toHaveBeenCalledTimes(2)
  })
  it('PoE 1 retries the same way', async () => {
    const body = readFileSync(publicFile('data/quest-items.json'), 'utf8')
    const fetchMock = vi.fn()
      .mockRejectedValueOnce(new Error('net::ERR_FAILED'))
      .mockResolvedValueOnce(new Response(body, { status: 200 }))
    vi.stubGlobal('fetch', fetchMock)
    await expect(loadQuestItems('poe1')).rejects.toThrow('net::ERR_FAILED')
    expect(questView(await loadQuestItems('poe1'), false, 'Baleful Gem')).toBe('card')
  })
})
