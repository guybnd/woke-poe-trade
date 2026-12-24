import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { asksAtMost, listingsFor, namesOfText, priceLabel, sameCopies, suggestions, targetOpen } from '@/web/woke/net-worth/listed-target'
import { checkFromAsks, withCheck, withTarget } from '@/web/woke/net-worth/cheapest'
import { mergeRead, soldIds } from '@/web/woke/net-worth/pending'
import { listedRead } from '@/web/woke/net-worth/poe2-stash'
import { saleChaos, saleName } from '@/web/woke/net-worth/sales'
import { asksOf } from '@/web/woke/price-insight/last-asks'
import { hashKey } from '@/web/woke/price-insight/price-log'
import { poe2Unit, POE2_CURRENCY_TAGS } from '@/web/woke/trade/poe2/trade-lines'

vi.mock('@/web/background/IPC', async () => (await import('./mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('./mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('./mocks')).ui)

// The price bar for an item you have for sale: made-up listings, sales and
// asks through today's own functions, for crates/panel/src/listed_rules.rs.
let seed = 7
const rnd = () => { seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff; return seed / 0x7fffffff }
const pick = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]
const maybe = <T>(v: T) => rnd() < 0.5 ? v : undefined
const T0 = 1_797_000_000_000

const COPIES = [
  { text: 'Item Class: Belts\r\nRarity: Unique\r\nHeadhunter\r\nLeather Belt\r\n--------\r\nRequirements:\r\nLevel: 40\r\n--------\r\n{ Unique Modifier }\r\n+45(40-55) to Strength\r\n+60(50-70) to maximum Life\r\n+30(-10--5)% to Fire Resistance (fractured)\r\nWhen you Kill a Rare monster — Unscalable Value\r\n', rarity: 'Unique' },
  { text: 'Item Class: Belts\nRarity: Rare\nDoom Clasp\nSuperior Leather Belt\n--------\n+45 to Strength', rarity: 'Rare' },
  { text: 'Item Class: Maps\nRarity: Normal\nSuperior Strand Map\n--------\nMap Tier: 16', rarity: 'Normal', mapTier: 16 },
  { text: 'Item Class: Skill Gems\nRarity: Gem\nFireball\n--------', rarity: 'Gem', gemLevel: 20 },
  { text: 'Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n--------', rarity: 'Currency' },
  { text: 'Rarity: Unique\nFoulborn Headhunter\nLeather Belt', rarity: 'Unique' },
  { text: 'no item', rarity: undefined }
]
const NAMES: Array<[string, string, string, number]> = [
  ['Headhunter', 'Leather Belt', 'Leather Belt', 3], ['Foulborn Headhunter', 'Leather Belt', 'Leather Belt', 3], ['Doom Clasp', 'Leather Belt', 'Leather Belt', 2],
  ['', 'Strand Map', 'Strand Map', 0], ['', 'Blighted Strand Map', 'Strand Map', 0], ['', 'Fireball', 'Fireball', 4], ['', 'Divine Orb', 'Divine Orb', 5], ['', 'Leather Belt', 'Leather Belt', 0]
]
const MODS = ['+45 to Strength', '+60 to maximum Life', '+30% to Fire Resistance', 'When you Kill a Rare monster', '+46 to Strength', '+45 to Strength\n+60 to maximum Life']
const PRICES = ['chaos', 'divine', 'exalted', 'greater-exalted-orb', 'vaal', 'mystery']
const price = () => ({ amount: pick([0.5, 1, 1.1, 2.7, 5, 10, 12, 20, 38, 150, 900]), currency: pick(PRICES) })

function listing (i: number) {
  const [name, typeLine, baseType, frameType] = pick(NAMES)
  const mods = maybe(Array.from({ length: Math.floor(rnd() * 3) }, () => rnd() < 0.3 ? { description: pick(MODS) } : pick(MODS)))
  return JSON.parse(JSON.stringify({
    id: `i${i}`, at: T0 + Math.floor(rnd() * 1e8), name, typeLine, baseType, frameType, icon: '', stack: pick([1, 1, 5, 20]), price: price(),
    mapTier: baseType === 'Strand Map' ? maybe(pick([15, 16])) : undefined, gemLevel: frameType === 4 ? pick([1, 20, 21]) : undefined, quality: maybe(20),
    tab: maybe({ name: 'Sell', x: 3, y: 4 }), tip: mods && { explicitMods: mods }
  }))
}

it('writes the price bar cases', () => {
  const lines: string[] = []
  const add = (kind: string, args: unknown, out: unknown) => lines.push(JSON.stringify({ kind, args, out: out ?? null }))
  for (let n = 0; n < 400; n++) {
    const c = pick(COPIES)
    const listings = Array.from({ length: 1 + Math.floor(rnd() * 12) }, (_, i) => listing(i))
    const names = namesOfText(c.text)
    const found = names ? sameCopies(c.text, listingsFor({ ...names, rarity: c.rarity, mapTier: c.mapTier, gemLevel: c.gemLevel }, listings)) : []
    add('copies', { ...c, listings }, found.map(l => [l.id, saleName(l)]))
    const was = rnd() < 0.7 ? mergeRead(null, 'L', { at: T0 + 2e8, listings }) : null
    const sales = Array.from({ length: 4 }, (_, i) => ({ id: `i${i}`, at: T0 + Math.floor(rnd() * 1e8) }))
    const items = listings.map(l => ({ ...l, price: undefined, ask: rnd() < 0.8 ? l.price : null, indexed: rnd() < 0.8 ? l.at + Math.floor((rnd() - 0.5) * 1e7) : 0, readAt: T0 + 5, tab: 'Public', x: 1, y: 2, at: undefined }))
    const stash = JSON.parse(JSON.stringify({ items, readAt: rnd() < 0.1 ? null : T0 + (rnd() < 0.5 ? 1e8 : 3e8), running: rnd() < 0.1 }))
    const read = rnd() < 0.5 ? listedRead(stash) : null
    const doc = read ? mergeRead(was, 'L', read) : was
    const sold = doc ? soldIds(doc, sales as never) : new Set()
    add('unsold', { doc: was, stash: read ? stash : null, sales }, doc?.listings.filter(l => !sold.has(l.id)).map(l => l.id) ?? null)
  }
  for (let n = 0; n < 2000; n++) {
    const poe2 = rnd() < 0.5
    const divine = rnd() < 0.05 ? null : pick([180, 200, 233.7, 12.5])
    const exalt = poe2 ? pick([0.4, 1.7, 0.03]) : null
    // The player shows chaos in PoE 2: rates stay, the small unit doesn't.
    const small = rnd() < 0.8 ? exalt : null
    const other = { 'greater-exalted-orb': 3.5, vaal: 0.6 }
    const list = Array.from({ length: Math.floor(rnd() * 8) }, (_, i) => {
      const p = price()
      return { id: `a${i}`, priceAmount: p.amount, priceCurrency: p.currency, stackSize: maybe(pick([1, 5, 10])), isMine: rnd() < 0.15 }
    })
    const total = rnd() < 0.1 ? null : list.length + Math.floor(rnd() * 3)
    const asks = asksOf(list, divine, 0, total, total != null && list.length >= total, list.length, undefined, exalt ?? undefined)
    const l = { ...listing(0), price: price() }
    const s = asks.chaos.length ? suggestions(asks.chaos[0] * Math.max(1, l.stack), divine, asks.cheapest, l.stack, small) : null
    const rates = { ...other, ...(divine ? { divine } : {}), ...(exalt ? { exalted: exalt } : {}) }
    const label = (p: { amount: number, currency: string }) => priceLabel(p, poe2 ? c => poe2Unit(POE2_CURRENCY_TAGS[c] ?? c) : undefined)
    const mine = saleChaos({ price: l.price }, poe2 ? rates : divine ? { divine } : {})
    const ranked = (asks.total == null && !asks.all) || (!asks.loaded && !asks.all) || mine == null ? null
      : checkFromAsks(l, mine / Math.max(1, l.stack), asks.chaos, asks.mine, asks.total, asks.all, T0)
    add('price', { poe2, divine, exalt, small, other, list, total, listing: l }, {
      suggest: s && [s.under, s.match], words: s && [label(s.under), label(s.match)], own: label(l.price),
      shown: s && [s.under, s.match].map(p => !asksAtMost(l, p, divine, exalt, rates)), rank: ranked
    })
  }
  let doc = null as Parameters<typeof withTarget>[0]
  for (let n = 0; n < 700; n++) {
    const id = `i${Math.floor(rnd() * 400)}`
    const t = rnd() < 0.1 ? null : { ...price(), at: T0 + n } as never
    const check = { at: T0 + n, price: price(), cheaper: 1, asks: [1], total: 2 }
    const target = rnd() < 0.5
    doc = target ? withTarget(doc, 'L', id, t) : withCheck(doc, 'L', id, check)
    add('edit', { id, ...(target ? { target: t } : { check }) }, n % 100 === 99 ? doc : null)
  }
  expect(targetOpen(undefined, listing(0))).toBe(false)
  for (const text of ['', 'Mirage\u0000{"query":{"stats":[]}}', 'é — 漢字 😀']) add('hash', text, hashKey(text))
  fs.writeFileSync(path.join(__dirname, 'listed.ndjson.gz'), gzipSync(lines.join('\n') + '\n', { level: 9 }))
})
