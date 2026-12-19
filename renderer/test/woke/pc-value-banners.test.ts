// The price check's stack value row and its messages in the game look (Guy's
// picks 4 A and 6 A, 2026-12-20). The stack value draws its coin in the
// player's unit, chaos in PoE 1 and exalts in PoE 2, with a real stackable
// item from each game. The league messages and the related list's failure are
// one-line banners that keep their texts and buttons.
import fs from 'node:fs'
import path from 'node:path'
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h, shallowRef } from 'vue'
import type { Component } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { createI18n } from 'vue-i18n'

const ninja = { chaos: 0.4, exalt: undefined as number | undefined }
vi.mock('@/web/background/Prices', async (orig) => ({
  ...await orig<object>(),
  usePoeninja: () => ({
    findPriceByQuery: () => ({ chaos: ninja.chaos }),
    // The player's unit: exalts in PoE 2 once its rate is known, chaos in PoE 1.
    autoCurrency: (v: number) => ninja.exalt
      ? { min: v / ninja.exalt, max: v / ninja.exalt, currency: 'ex' }
      : { min: v, max: v, currency: 'chaos' },
    exaltRate: { get value () { return ninja.exalt } }
  })
}))
const leagues = {
  selectedId: shallowRef('Standard'),
  isLoading: shallowRef(false),
  list: shallowRef<Array<{ id: string }>>([{ id: 'Standard' }]),
  error: shallowRef<string | null>('HTTP 503'),
  offer: shallowRef<string | null>(null),
  load: () => {},
  settleOffer: () => {}
}
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => leagues }))
vi.mock('@/web/background/IPC', () => ({ Host: { updateInfo: { value: { state: 'none' } } } }))
vi.mock('@/web/Config', () => ({ poeWebApi: () => 'www.pathofexile.com', AppConfig: () => ({}) }))

const Data = await import('@/assets/data')
const { fixture, parseItem } = await import('../helpers/game-data')
const { useGameReader } = await import('@/parser/Parser')
const { POE2_READER } = await import('@/parser/poe2/steps')
const { default: StackValue } = await import('@/web/price-check/expected-value/StackValue.vue')
const { default: BackgroundInfo } = await import('@/web/price-check/BackgroundInfo.vue')
const { default: RelatedError } = await import('@/web/price-check/related-items/RelatedError.vue')
type Item = ReturnType<typeof parseItem>

const MESSAGES = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/en/app_i18n.json'), 'utf8'))

async function render (c: Component, props: Record<string, unknown> = {}) {
  const app = createSSRApp({ render: () => h(c, props) })
  app.use(createI18n({ legacy: false, locale: 'en', messages: { en: MESSAGES }, missingWarn: false, fallbackWarn: false }))
  app.provide('builtin-browser', () => {})
  return (await renderToString(app)).replace(/<!--[\s\S]*?-->/g, '')
}
// The visible words, one space between elements; a coin's unit word is for screen readers.
const text = (html: string) => html
  .replace(/<span class="sr-only">[^<]*<\/span>/g, '')
  .replace(/<[^>]+>/g, ' ').replace(/&#39;/g, '\'').replace(/&quot;/g, '"').replace(/&amp;/g, '&')
  .replace(/\s+/g, ' ').trim()
const filters = (have: number) => ({ trade: { league: 'Standard' }, stackSize: { value: have, disabled: false } })

let poe1: Item
let poe2: Item
let poe2Exalt: Item
beforeAll(async () => {
  await Data.init('en')
  poe1 = parseItem(fixture('items/currency-orb-of-intention.txt'))
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
  poe2 = parseItem(fixture('poe2/SanguarThread.txt'))
  poe2Exalt = parseItem('Item Class: Stackable Currency\nRarity: Currency\nExalted Orb\n--------\nStack Size: 6/5000\n--------\nAugments a Magic item with a new random modifier\n--------\nRight click this item then left click a magic item to apply it.')
})

describe('stack value row', () => {
  it('PoE 1: label, count and the price with a chaos coin', async () => {
    Data.useGameData('poe1')
    ninja.exalt = undefined
    const html = await render(StackValue, { item: poe1, filters: filters(37) })
    expect(text(html)).toBe('You have ×37 → 15 Stack ×20 → 8')
    expect(html).toContain('<span class="sr-only"> c</span>')
    expect(html).toContain('/images/chaos.png')
    expect(html).not.toContain('border-dashed')
  })

  it('PoE 2: the price in exalts with the exalt coin', async () => {
    Data.useGameData('poe2')
    ninja.exalt = 0.05
    const html = await render(StackValue, { item: poe2, filters: filters(3) })
    expect(text(html)).toBe('You have ×3 → 24 Stack ×20 → 160')
    expect(html).toContain('<span class="sr-only"> ex</span>')
    expect(html).toContain('/images/poe2/exa.png')
  })

  it('PoE 2: a few Exalted Orbs read as a fraction of a chaos, with the chaos coin', async () => {
    Data.useGameData('poe2')
    ninja.exalt = 0.03
    ninja.chaos = 1 / 36
    const html = await render(StackValue, { item: poe2Exalt, filters: filters(6) })
    // 6 × 1/36c = 1/6c: "1/6", never "0".
    expect(text(html)).toMatch(/^You have ×6 → 1 \/ 6 Stack/)
    expect(html).toContain('/images/poe2/chaos.png')
    ninja.chaos = 0.4
  })
})

describe('league messages', () => {
  it('the stale league list is a red banner with its text and both buttons', async () => {
    Data.useGameData('poe1')
    const html = await render(BackgroundInfo)
    expect(html).toContain('data-testid="league-list-stale"')
    expect(html).toContain('w-banner')
    expect(html).not.toContain('bg-gray-900')
    const t = text(html)
    expect(t).toContain('Couldn\'t read the league list. Using last launch\'s.')
    expect(t).toContain('Retry')
    expect(t).toContain('Browser')
    expect(html.match(/class="w-btn/g)).toHaveLength(2)
  })

  it('a new league is an amber banner with its two choices', async () => {
    leagues.error.value = null
    leagues.offer.value = 'Mirage'
    const html = await render(BackgroundInfo)
    expect(html).toContain('data-testid="new-league-offer"')
    expect(text(html)).toBe('Mirage is open. Price in Mirage Stay in Standard')
    expect(html.match(/class="w-btn/g)).toHaveLength(2)
    leagues.offer.value = null
  })
})

describe('related list failure', () => {
  it('is a red banner with a Try again button', async () => {
    const html = await render(RelatedError, { error: 'Can\'t find "ITEM::Nope".' })
    expect(html).toContain('w-banner')
    expect(html).toContain('data-related-retry')
    expect(text(html)).toBe('Can\'t find "ITEM::Nope". Try again')
  })
})
