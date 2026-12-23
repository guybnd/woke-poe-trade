/* eslint-disable @typescript-eslint/no-explicit-any -- the palette's own setup state */
// Every kind of result Ctrl+Space has in PoE 1, on real searches. The whole list, down
// to each card, row pane and key, goes to WOKE_PALETTE_DUMP=<folder> when set: run
// it before and after moving code and compare the two files.
import fs from 'fs'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { settle } from '../helpers/mount-setup'
import { NOW, checked, hostAnswers, openPalette, searchInFull, searchInShort } from '../helpers/palette'

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: hostAnswers }))
vi.mock('@/web/woke/ui/tooltip/item-price-check', async (original) => ({ ...await original<object>(), openPriceCheck: checked }))

const QUERIES = [
  '', '?', 'mageblood', 'headhunter', "kaom's heart", 'shagreen', 'leather belt', 'rustic sash', 'item rarity', 'spell suppression',
  'vestigial boots', 'mageblod', 'three step asault', 'zzzzqq', 'the doctor', 'house of mirrors', '1 mirror in div', '2 div + 30c', '50d / 7',
  '450c', 'dunes map', 'strand map', 'valdo headhunter', 'vault', 'sold', 'listed', 'net worth', 'worth selling', 'run', 'runs', 'last maps',
  'this session', 'awakened enlighten', 'maven', 'shaper', 'nightmare', 'uber elder', 'recipe', 'chaos recipe', 'herald of ash', 'vaal grace',
  'enlighten', 'transfigured', 'resolute technique', 'lord of drought', 'anoint life', 'ring anoint', 'tower', 'megalo', 'forbidden', 'watcher',
  'precision crit', 'the coast', 'act 5', 'soul of lunaris', 'pantheon', 'lab reset', 'league', 'market', 'keys', 'breach', 'breach farmer',
  'splinters', 'essence', 'harvest reforge life', 'craft life', 'quality map', 'map quantity', 'farrul', 'craicic', 'saqawal', 'betrayal',
  'aisling', 'viscera', 'flips', 'thread', 'unique boots', 'chase uniques', 'uniques lvl 30', 'boots under 1 div', 'crossbow bases', 'bow bases',
  'ring mods', 'crit bonus', 'onslaught', 'blind', 'bow skills', 'minion supports', 'trade ring 70 life 30 fire res', 'quality ring',
  'catalyst life', 'regex movement speed 25', 'dps 45-87 1.5', 'xp 92 t16', 'divine orb history', 'headhunter vs mageblood', 'quest book',
  'baleful gem', 'update', 'bigger', 'discord', 'bug', 'loot filter', 'map scan', 'hotkey', 'overlay', 'chaos', 'orb', 'exalted orb', 'ghazzy',
  'duelist passives', 'cluster', 'scarab', 'incubator', 'div', 'stacked deck', 'poe',
  "dictator's siege axe", 'dictators siege axe', 'dictator axe', 'dictator', 'hale sapphire ring of tzteosh', 'dictator siege axe max level 60',
  'trade ring 70 life max level 30', 'trade bow 300 dps 6 links'
]
// Those with only the web links to offer.
const NO_ANSWER = ['spell suppression', 'zzzzqq', 'transfigured', 'ring anoint', 'quality map', 'crossbow bases', 'ghazzy']

describe('Ctrl+Space in PoE 1', () => {
  let palette: Awaited<ReturnType<typeof openPalette>>
  beforeAll(async () => {
    vi.useFakeTimers({ toFake: ['Date'], now: NOW })
    palette = await openPalette('poe1')
    // Each asks for the files it needs; they are in for the second time.
    for (const q of QUERIES) await searchInShort(palette, q)
    await new Promise(resolve => setTimeout(resolve, 4000))
  }, 180_000)
  afterAll(() => { palette.unmount(); vi.useRealTimers() })

  it('opens on what was asked for before it had loaded', () => {
    expect(palette.tookRequest).toBe(true)
  })

  // Not which rows: the item data changes on its own, every few hours at most.
  it('finds something for every search that had an answer', async () => {
    const nothing: string[] = []
    for (const q of QUERIES) {
      const groups = (await searchInShort(palette, q)).split('\n').slice(1)
      if (groups.every(g => g.startsWith('  Search the web'))) nothing.push(q)
    }
    expect(nothing).toContain('zzzzqq')
    expect(nothing.filter(q => !NO_ANSWER.includes(q))).toEqual([])
  }, 120_000)

  it('keeps a card picked while its number box changes the search', async () => {
    const { state } = palette
    state.query = 'dictators siege axe'
    await settle(2)
    const card = state.entries.find((e: any) => e.card?.sections.some((s: any) => s.fields))
    state.selected = card
    const [field] = card.card.sections.find((s: any) => s.fields).fields
    state.act({ label: field.label, search: field.search(9), keep: true })
    await settle(2)
    expect(state.query).toBe('dictators siege axe max level 9')
    expect(state.selected.id).toBe(card.id)
  })

  it.runIf(process.env.WOKE_PALETTE_DUMP)('writes the whole list', async () => {
    const out: string[] = []
    for (const q of QUERIES) out.push(await searchInFull(palette, q))
    fs.writeFileSync(`${process.env.WOKE_PALETTE_DUMP}/poe1.txt`, out.join('\n\n'))
  }, 600_000)
})
