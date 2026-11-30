// Trades in PoE 2 (web/woke/trade/poe2/trade-lines.ts). The whispers are
// trade2's own, copied from its whisper button on live listings (2026-12-01,
// names changed). PoE 1's reader is guarded by trade.test.ts.
import { afterEach, describe, it, expect } from 'vitest'
import { POE2_TRADE_READER, parsePoe2Offer, parsePoe2TradeLine, poe2Unit } from '@/web/woke/trade/poe2/trade-lines'
import { parseTradeLine, priceLabel, useTradeReader } from '@/web/woke/trade/whispers'
import { applyEvent, newBook } from '@/web/woke/trade/book'

const at = (body: string) => `2026/12/01 10:00:00 100000 3ef2336f [INFO Client 1] ${body}`
const area = '2026/12/01 10:00:00 100000 2caa1afc [DEBUG Client 1] Generating level 79 area "HideoutFelled" with seed 1'

describe('PoE 2 trade whispers', () => {
  it('reads an item whisper from trade2', () => {
    expect(parsePoe2Offer('Hi, I would like to buy your Bristleboar Leather Vest listed for 1 regal in Runes of Aldur (stash tab "20"; position: left 7, top 1)')).toEqual({
      item: 'Bristleboar Leather Vest', qty: 1, price: { amount: 1, currency: 'Regal Orb' }, league: 'Runes of Aldur',
      tab: { name: '20', left: 7, top: 1 }, note: '', bulk: false
    })
  })

  it("names trade2's own currency tags", () => {
    const o = parsePoe2Offer('Hi, I would like to buy your Soul Mantle Sacrificial Mantle listed for 3 greater-exalted-orb in Runes of Aldur (stash tab "~price 1 exalted"; position: left 5, top 3)')
    expect(o?.price).toEqual({ amount: 3, currency: 'Greater Exalted Orb' })
    expect(parsePoe2Offer('Hi, I would like to buy your Ring listed for 2 artificers in Standard (stash tab "x"; position: left 1, top 1)')?.price?.currency).toBe("Artificer's Orb")
  })

  it('reads a bulk whisper without its full stop', () => {
    expect(parsePoe2Offer("Hi, I'd like to buy your 49 Exalted Orb for my 1 Chaos Orb in Runes of Aldur")).toEqual({
      item: 'Exalted Orb', qty: 49, price: { amount: 1, currency: 'Chaos Orb' }, league: 'Runes of Aldur', tab: null, note: '', bulk: true
    })
    // With one (PoE 1's form) it still reads, note and all.
    expect(parsePoe2Offer("Hi, I'd like to buy your 8 Exalted Orb for my 1 Regal Orb in Runes of Aldur. thanks")?.note).toBe('thanks')
  })

  it('reads whisper lines both ways', () => {
    const inn = parsePoe2TradeLine(at('@From <GLD> Buyer_one: Hi, I would like to buy your Tabula Rasa Simple Robe listed for 5 exalted in Standard (stash tab "~price"; position: left 1, top 2)'), 0, 'en')
    expect(inn).toMatchObject({ kind: 'whisper-in', who: 'Buyer_one', offer: { item: 'Tabula Rasa Simple Robe', price: { amount: 5, currency: 'Exalted Orb' } } })
    const out = parsePoe2TradeLine(at("@To Seller_one: Hi, I'd like to buy your 49 Exalted Orb for my 1 Chaos Orb in Runes of Aldur"), 0, 'en')
    expect(out).toMatchObject({ kind: 'whisper-out', who: 'Seller_one', offer: { item: 'Exalted Orb', qty: 49, bulk: true } })
    expect(parsePoe2TradeLine(at('@From Friend: you on?'), 0, 'en')).toMatchObject({ kind: 'whisper-in', offer: null })
  })

  it('reads the area, party, trade and AFK lines', () => {
    const kinds = [
      at(': Buyer_one has joined the area.'),
      at(': Buyer_one has left the area.'),
      at(': Trade accepted.'),
      at(': Trade cancelled.'),
      at(': That character is not online.'),
      at(': AFK mode is now ON. Autoreply "This player is AFK."'),
      at(': AFK mode is now OFF.'),
      area
    ].map(l => parsePoe2TradeLine(l, 0, 'en')?.kind)
    expect(kinds).toEqual(['joined', 'left', 'trade-accepted', 'trade-cancelled', 'offline', 'afk', 'afk', 'entered'])
    // DND isn't AFK (PoE 1 doesn't read it either), and chat is never an event.
    expect(parsePoe2TradeLine(at(': DND mode is now ON. Autoreply "busy"'), 0, 'en')).toBeNull()
    expect(parsePoe2TradeLine(at('#Faker: : Buyer_one has joined the area.'), 0, 'en')).toBeNull()
    expect(parsePoe2TradeLine(at('[SCENE] Set Source [The Grelwood]'), 0, 'en')).toBeNull()
  })

  it('reads "<name> is not online", and marks that buyer offline', () => {
    expect(parsePoe2TradeLine(at(': Buyer_one is not online.'), 0, 'en')).toMatchObject({ kind: 'offline', who: 'Buyer_one' })
    expect(parsePoe2TradeLine(at('#Faker: Buyer_one is not online.'), 0, 'en')).toBeNull()
    const book = newBook()
    applyEvent(book, parsePoe2TradeLine(at('@From Buyer_one: Hi, I would like to buy your Ring listed for 5 exalted in Standard (stash tab "x"; position: left 1, top 1)'), 0, 'en')!)
    applyEvent(book, parsePoe2TradeLine(at('@From Buyer_two: Hi, I would like to buy your Amulet listed for 5 exalted in Standard (stash tab "x"; position: left 2, top 1)'), 0, 'en')!)
    // No whisper sent first: PoE 2's line says who on its own.
    applyEvent(book, parsePoe2TradeLine(at(': Buyer_one is not online.'), 0, 'en')!)
    expect(book.offers.map(o => [o.who, o.offline])).toEqual([['Buyer_one', true], ['Buyer_two', false]])
  })

  it('takes the time from the line', () => {
    expect(parsePoe2TradeLine(at(': Trade accepted.'), 0, 'en')?.at).toBe(new Date(2026, 11, 1, 10, 0, 0).getTime())
  })
})

describe('PoE 2 trade reader in the tool', () => {
  afterEach(() => useTradeReader(null))

  it('a new area clears who is in it, as "You have entered" does in PoE 1', () => {
    useTradeReader(POE2_TRADE_READER)
    const book = newBook()
    applyEvent(book, parseTradeLine(at('@From Buyer_one: Hi, I would like to buy your Ring listed for 5 exalted in Standard (stash tab "x"; position: left 1, top 1)'))!)
    applyEvent(book, parseTradeLine(at(': Buyer_one has joined the area.'))!)
    expect(book.offers[0].inArea).toBe(true)
    applyEvent(book, parseTradeLine(area)!)
    expect(book.offers[0].inArea).toBe(false)
  })

  it('labels prices with PoE 2 units, and PoE 1 keeps its own', () => {
    expect(poe2Unit('Exalted Orb')).toBe('ex')
    expect(poe2Unit('Greater Exalted Orb')).toBe('Greater Exalted Orb')
    expect(poe2Unit('Orb of Annulment')).toBe('annul')
    expect(priceLabel({ amount: 5, currency: 'Exalted Orb' })).toBe('5 exalted')
    useTradeReader(POE2_TRADE_READER)
    expect(priceLabel({ amount: 5, currency: 'Exalted Orb' })).toBe('5 ex')
    expect(priceLabel({ amount: 1.5, currency: 'Divine Orb' })).toBe('1.5 div')
    expect(priceLabel(null)).toBe('no price')
  })

  it("leaves PoE 1's lines to PoE 1's reader once switched back", () => {
    useTradeReader(POE2_TRADE_READER)
    useTradeReader(null)
    expect(parseTradeLine(area)).toBeNull()
    expect(parseTradeLine(at(': You have entered Lioneye\'s Watch.'))?.kind).toBe('entered')
    // PoE 2's named "not online" line is PoE 2's alone.
    expect(parseTradeLine(at(': Buyer_one is not online.'))).toBeNull()
  })
})
