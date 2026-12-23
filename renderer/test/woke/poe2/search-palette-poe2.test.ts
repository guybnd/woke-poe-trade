/* eslint-disable @typescript-eslint/no-explicit-any -- the palette's own setup state */
// Every kind of result Ctrl+Space has in PoE 2, on real searches. The whole list, down
// to each card, row pane and key, goes to WOKE_PALETTE_DUMP=<folder> when set: run
// it before and after moving code and compare the two files.
import fs from 'fs'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { settle } from '../../helpers/mount-setup'
import { NOW, checked, hostAnswers, openPalette, searchInFull, searchInShort } from '../../helpers/palette'

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: hostAnswers }))
vi.mock('@/web/woke/ui/tooltip/item-price-check', async (original) => ({ ...await original<object>(), openPriceCheck: checked }))

const QUERIES = [
  '', '?', 'headhunter', 'mageblood', 'morior', 'shagreen', 'gold ring', 'heavy belt', 'crossbow', 'life rune', 'item rarity', 'headhuntr',
  'zzzzqq', '1 div in ex', '2 div + 30 ex', '450 ex', 'exalted', 'exalted orb', 'divine', 'chaos', 'burial bog', 'unique maps',
  'waystone mods more rarity', 'dangerous waystone mods', 'waystone', 'tablet', 'juice', 'life boots', 'essence', 'greater essence',
  'vaal boots', 'vaal max res', 'unid gold ring', 'breach', 'delirium', 'ritual', 'expedition', 'abyss', 'atlas', 'towers', 'death', 'league',
  'next league', 'recipe', 'keys', 'breach farmer', 'splinters', 'sold', 'this session', 'last maps', 'market', 'movers', 'exchange', 'flips',
  'session profit', 'trials', 'ultimatum', 'sekhema', 'chaos trial', 'lightning arrow', 'spark', 'crossbow skills', 'minion supports',
  'uncut skill gem', 'uncut', 'anoint life', 'instill', 'megalo', 'pale sovereign', 'resolute technique', 'unique boots', 'chase uniques',
  'boots under 1 div', 'crossbow bases', 'ring mods', 'crit bonus', 'onslaught', 'spirit', 'trade ring 70 life 30 fire res', 'quality ring',
  'catalyst life', 'regex movement speed 25', 'dps 45-87 1.5', 'xp 92 t15', 'divine orb history', 'headhunter vs mageblood', 'omen',
  'omen of whittling', 'charm', 'charms', 'soul core', 'farrul', 'defences', 'armour evasion', 'sacrificial heart', 'boss', 'arbiter',
  'run timer', 'campaign', 'build', 'update', 'bigger', 'discord', 'bug', 'loot filter', 'map scan', 'hotkey', 'overlay', 'orb', 'verisium',
  'unique', 'staff', 'poe',
  'dictator crossbow', 'dictator', 'dictator crossbow max level 60', 'trade ring 70 life max level 30', 'breach tablet', 'breach tablet 10 uses'
]
// Those with only the web links to offer.
const NO_ANSWER = ['shagreen', 'life rune', 'zzzzqq', 'session profit', 'chaos trial', 'boots under 1 div']

describe('Ctrl+Space in PoE 2', () => {
  let palette: Awaited<ReturnType<typeof openPalette>>
  beforeAll(async () => {
    vi.useFakeTimers({ toFake: ['Date'], now: NOW })
    palette = await openPalette('poe2')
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
    state.query = 'breach tablet'
    await settle(2)
    const card = state.entries.find((e: any) => e.card?.sections.some((s: any) => s.fields))
    state.selected = card
    const [field] = card.card.sections.find((s: any) => s.fields).fields
    state.act({ label: field.label, search: field.search(9), keep: true })
    await settle(2)
    expect(state.query).toBe('breach tablet 9 uses')
    expect(state.selected.id).toBe(card.id)
  })

  it.runIf(process.env.WOKE_PALETTE_DUMP)('writes the whole list', async () => {
    const out: string[] = []
    for (const q of QUERIES) out.push(await searchInFull(palette, q))
    fs.writeFileSync(`${process.env.WOKE_PALETTE_DUMP}/poe2.txt`, out.join('\n\n'))
  }, 600_000)
})
