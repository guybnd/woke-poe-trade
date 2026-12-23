// Currency weights (currency-weights.ts): off writes nothing; on, every pile
// of endgame currency gets the step its worth says, on NeverSink's real
// filter, and levelling and other items stay NeverSink's.
import { describe, it, expect } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { CURRENCY_TYPE, defaultCurrency, normalizeCurrency, normalizeItemEdit } from '@/web/woke/loot-filter/currency-settings'
import { ALL_CATEGORIES, categoryOf, subgroupOf, kindOf } from '@/web/woke/loot-filter/loot-sections'
import { applyCurrency } from '@/web/woke/loot-filter/currency-weights'
import { currencyItems, tierGuess } from '@/web/woke/loot-filter/priced-rows'
import { minStack, offSteps, pileWorth, stacksFor, stepOfPile, stepStarts } from '@/web/woke/loot-filter/loot-steps'
import { currencyLook, currencyFullLook } from '@/web/woke/loot-filter/loot-looks'
import { levelOf, strictMult, scaled } from '@/web/woke/loot-filter/loot-strictness'
import { withEdit } from '@/web/woke/loot-filter/loot-item'
import type { CurrencySettings } from '@/web/woke/loot-filter/currency-settings'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { fullStack } from '@/web/woke/loot-filter/stack-sizes'
import { neverSink } from '../helpers/neversink'

const SEMI = neverSink('2-SEMI-STRICT')

// Example prices; anything else has none (a guess from NeverSink's tier).
const PRICES: Record<string, number> = {
  'Divine Orb': 160,
  'Mirror of Kalandra': 60000,
  'Exalted Orb': 15,
  'Chaos Orb': 1,
  'Orb of Alchemy': 0.3,
  'Orb of Scouring': 0.4,
  'Orb of Transmutation': 0.05,
  'Scroll of Wisdom': 0.02,
  'Orb of Augmentation': 0.03
}
const lookup: PriceLookup = (_g, base) => PRICES[base] != null ? { chaos: PRICES[base], thin: false } : null

const on = (f?: (c: CurrencySettings) => void): CurrencySettings => {
  const c = defaultCurrency()
  c.on = true
  // Price rules alone: no keep-every-currency floor (strictness test picks).
  c.keep = -1
  f?.(c)
  return c
}

const pile = (name: string, stackSize: number, areaLevel = 83): ItemFacts => ({
  name, baseType: name, itemClass: 'Stackable Currency', stackSize, areaLevel, influences: [], explicitModNames: []
})

describe('currency weights', () => {
  it('reads full stack sizes from the game data', () => {
    expect(fullStack('Chaos Orb')).toBe(20)
    expect(fullStack('Deafening Essence of Greed')).toBe(10)
    expect(fullStack('Bestiary Scarab of Duplicating')).toBe(20)
    // The game no longer has it.
    expect(fullStack('Timeless Karui Emblem')).toBe(1)
    expect(fullStack('Orb of Transmutation')).toBe(40)
    expect(fullStack('Orb of Scouring')).toBe(30)
    expect(fullStack('Not an item')).toBe(10)
  })

  it('scores a pile at full value, cheap items discounted', () => {
    const chaos = { chaos: 1, full: 10 }
    // A full stack of Chaos (10c) reaches Decent at 10c: full value.
    expect(pileWorth(chaos, 10, 10)).toBe(10)
    expect(minStack(chaos, 5, 10)).toBe(5)
    // A full stack worth under Decent: price × stack^0.75.
    const shard = { chaos: 0.05, full: 20 }
    expect(pileWorth(shard, 16, 10)).toBeCloseTo(0.4)
    expect(minStack({ chaos: 0.02, full: 40 }, 1, 10)).toBeNull()
    for (const at of [0.1, 0.7, 1, 2.3, 5]) {
      const k = minStack({ chaos: 0.3, full: 20 }, at, 10)
      if (k == null) continue
      expect(pileWorth({ chaos: 0.3, full: 20 }, k, 10)).toBeGreaterThanOrEqual(at)
      if (k > 1) expect(pileWorth({ chaos: 0.3, full: 20 }, k - 1, 10)).toBeLessThan(at)
    }
  })

  it('multiplies every step by the strictness (settings saved before per slot)', () => {
    expect(levelOf('4-VERYSTRICT')).toBe(4)
    expect(levelOf(null)).toBe(2)
    expect(strictMult(2)).toBe(1)
    expect(strictMult(3)).toBe(1.25)
    expect(strictMult(4)).toBe(1.55)
    const c = { ...defaultCurrency(), slotV: 0 }
    expect(scaled(c, '2-SEMI-STRICT')).toBe(c)
    const s = scaled(c, '3-STRICT')
    expect(s.line).toBeCloseTo(0.25)
    expect(s.from[0]).toBeCloseTo(1.25)
    c.mult = 2
    expect(scaled(c, '4-VERYSTRICT').from[3]).toBe(120)
    expect(normalizeCurrency({ mult: 9 }).mult).toBe(null)
    expect(normalizeCurrency({ mult: 1.5 }).mult).toBe(1.5)
  })

  it('hides the piles of a step that is turned off', () => {
    const c = defaultCurrency()
    const it = { name: 'Chaos Orb', cat: 'orbs', chaos: 0.3, full: 20, est: false } as never
    const all = stacksFor(it, c)
    c.offBy = { currency: [1] }
    const s = stacksFor(it, c)
    // Where each step starts stays; the piles on a step turned off hide.
    expect(s).toEqual(all)
    expect(stepOfPile(s, 1, offSteps(it, c))).toBe(0)
    expect(stepOfPile(s, 10, offSteps(it, c))).toBe(stepOfPile(all, 10))
    expect(normalizeCurrency(JSON.parse('{"offBy":{"all":[],"currency":[1,1,5,"x",2]}}')).offBy).toEqual({ all: [], currency: [1, 2] })
  })

  it('a step turned off on one page or section stays there (Guy 2026-11-28)', () => {
    const c = defaultCurrency()
    const orb = { name: 'Chaos Orb', cat: 'orbs' } as never
    const ess = { name: 'Essence of Greed', cat: 'essences' } as never
    const uniq = { name: 'Leather Belt', cat: 'uniqplain' } as never
    c.offBy = { currency: [2] }
    expect(offSteps(orb, c)).toEqual([2])
    expect(offSteps(ess, c)).toEqual([2])
    expect(offSteps(uniq, c)).toEqual([])
    // A section's own steps win over its page's, both ways.
    c.offBy = { currency: [2], essences: [], uniqplain: [1] }
    expect(offSteps(orb, c)).toEqual([2])
    expect(offSteps(ess, c)).toEqual([])
    expect(offSteps(uniq, c)).toEqual([1])
    // Every page, then a page, then a section.
    c.offBy = { all: [1], uniques: [] }
    expect(offSteps(orb, c)).toEqual([1])
    expect(offSteps(uniq, c)).toEqual([])
    // The old one list was every page's; saved before 'all', it sat on Currency.
    expect(normalizeCurrency(JSON.parse('{"off":[2]}')).offBy).toEqual({ all: [2] })
    expect(normalizeCurrency(JSON.parse('{"offBy":{"currency":[2],"essences":[]}}')).offBy).toEqual({ all: [2], essences: [] })
    expect(normalizeCurrency({}).offBy).toEqual({ all: [] })
  })

  it('guesses a price from NeverSink tiers', () => {
    expect(tierGuess('t1exalted')).toBe(150)
    expect(tierGuess('t4chaos')).toBe(5)
    expect(tierGuess('exhide')).toBe(0.05)
    expect(tierGuess(null)).toBe(0.3)
  })

  it('finds NeverSink currency with prices, guesses marked', () => {
    const items = currencyItems(parseFilter(SEMI), lookup)
    const by = new Map(items.map(i => [i.name, i]))
    expect(by.get('Chaos Orb')).toMatchObject({ chaos: 1, est: false, full: 20 })
    expect(by.get('Orb of Annulment')?.est).toBe(true)
    expect(by.has('Deafening Essence of Greed')).toBe(true)
    // Splinters wait for the fragments step.
    expect(by.has('Splinter of Xoph')).toBe(false)
    expect(new Set(items.map(i => i.name)).size).toBe(items.length)
  })

  it('multiplies an item\'s worth by its own Worth ×', () => {
    const doc = parseFilter(SEMI)
    const plain = currencyItems(doc, lookup).find(i => i.name === 'Orb of Alchemy')!
    const twice = currencyItems(doc, lookup, { 'Orb of Alchemy': { mult: 2 } }).find(i => i.name === 'Orb of Alchemy')!
    expect(twice.chaos).toBeCloseTo(plain.chaos * 2)
    expect(withEdit(plain, { price: 1, mult: 0.5 })).toMatchObject({ chaos: 0.5, own: true })
    expect(withEdit(plain, undefined)).toBe(plain)
    expect(normalizeItemEdit({ mult: 9 })).toBeNull()
    expect(normalizeItemEdit({ mult: 1.5 })).toEqual({ mult: 1.5 })
  })

  it('caps a shard at a twentieth of its orb', () => {
    const items = currencyItems(parseFilter(SEMI), (g, base) => {
      if (base === 'Alchemy Shard') return { chaos: 1.12, thin: false }
      if (base === 'Orb of Alchemy') return { chaos: 0.6, thin: false }
      if (base === 'Alteration Shard') return { chaos: 0.002, thin: false }
      if (base === 'Orb of Alteration') return { chaos: 0.1, thin: false }
      return null
    })
    const by = new Map(items.map(i => [i.name, i]))
    expect(by.get('Alchemy Shard')).toMatchObject({ chaos: 0.03, est: false })
    expect(by.get('Alteration Shard')?.chaos).toBe(0.002)
  })

  it('prices chaos itself, asks for astrolabes and holds thin prices near the guess', () => {
    const asked = new Set<string>()
    const items = currencyItems(parseFilter(SEMI), (g, base) => {
      for (const n of g.ninja) asked.add(n)
      if (base === 'Chaos Orb') return null
      if (base === 'Orb of Annulment') return { chaos: 100_000, thin: true }
      if (base === 'Orb of Scouring') return { chaos: 0.4, thin: true }
      return null
    })
    const by = new Map(items.map(i => [i.name, i]))
    expect(by.get('Chaos Orb')).toMatchObject({ chaos: 1, est: false })
    expect(asked.has('Astrolabe')).toBe(true)
    const ann = by.get('Orb of Annulment')!
    expect(ann.est).toBe(true)
    expect(ann.chaos).toBe(tierGuess(ann.tier) * 10)
    const sc = by.get('Orb of Scouring')!
    expect(sc.chaos).toBe(Math.min(tierGuess(sc.tier) * 10, Math.max(tierGuess(sc.tier) / 10, 0.4)))
  })

  it('writes nothing when off or without prices', () => {
    const doc = parseFilter(SEMI)
    expect(applyCurrency(doc, defaultCurrency(), lookup)).toBeNull()
    expect(applyCurrency(doc, on(), null)).toBeNull()
    expect(serializeFilter(doc)).toBe(serializeFilter(parseFilter(SEMI)))
  })

  it('a section with its own ruler starts its steps there, Strictness on top, bias left out (Guy\'s A)', () => {
    const c = defaultCurrency()
    c.bias = { essences: 64 }
    c.rulers = { essences: [1, 2, 4, 8, 100] }
    expect(stepStarts(c, 'essences')).toEqual([1, 2, 4, 8, 100])
    expect(stepStarts(c, 'orbs')).toEqual([c.line, ...c.from.map(f => Math.max(c.line, f))])
    c.mult = 2
    expect(scaled({ ...c, slotV: 0 }, null).rulers.essences).toEqual([2, 4, 8, 16, 200])
    // Per slot only its Small follows Strictness (×2 is nearest Uber: 1.9c a slot).
    const r = scaled(c, null).rulers.essences
    expect(r[0]).toBeCloseTo(9.5)
    expect(r.slice(1)).toEqual([2, 4, 8, 100])
    expect(normalizeCurrency(JSON.parse('{"rulers":{"essences":[1,2,4,8,100],"oils":[5,1,2,3,4],"orbs":[1,2]}}')).rulers).toEqual({ essences: [1, 2, 4, 8, 100] })
  })

  it('a step turned off keeps its look on the hidden piles, quiet, for Alt (Guy 2026-11-28)', () => {
    const compiled = applyCurrency(parseFilter(SEMI), on(c => { c.line = 0.5; c.offBy = { currency: [2] } }), lookup)!
    const off = compiled.blocks.filter(b => b.comment.includes('Normal off'))
    expect(off.length).toBeGreaterThan(0)
    for (const b of off) {
      expect(b.visibility).toBe('Hide')
      const keys = b.actions.map(a => a.key)
      expect(keys).toEqual(expect.arrayContaining(['SetTextColor', 'SetBorderColor', 'SetBackgroundColor']))
      expect(b.actions.find(a => a.key === 'SetFontSize')?.args[0]).toBe('37')
      for (const k of ['PlayAlertSound', 'PlayEffect', 'MinimapIcon']) expect(keys).not.toContain(k)
    }
  })

  it('a step turned off in the middle hides its piles instead of showing them quieter (Guy 2026-11-28)', () => {
    for (const off of [[3], [2, 4], [1]]) {
      const cfg = on(c => { c.line = 0.5; c.offBy = Object.fromEntries(['currency', 'fragments', 'cards', 'uniques', 'gems', 'maps', 'jewels', 'league'].map(k => [k, off])) })
      const doc = parseFilter(SEMI)
      const compiled = applyCurrency(doc, cfg, lookup)!
      let hidden = 0
      // Map, gold, jewel and league rows are named for their kind, not a base: tested on their own.
      for (const it of compiled.items.filter(i => kindOf(i.cat) !== 'uniques' && kindOf(i.cat) !== 'maps' && i.type !== 'gold' && i.type !== 'jewels' && i.type !== 'league' && i.type !== 'special' && i.type !== 'flasks')) {
        const stacks = stacksFor(it, cfg)
        for (const n of [1, 2, 5, 10, 20, 40]) {
          if (n > it.full) continue
          const res = matchItem(doc, { ...pile(it.name, n), itemClass: it.cls.split('|')[0] })
          const raw = stepOfPile(stacks, n)
          const want = stepOfPile(stacks, n, offSteps(it, cfg))
          if (off.includes(raw)) hidden++
          expect(res.visibility === 'Hide', `${it.name} ×${n} off ${off}`).toBe(want === 0)
          if (want > 0) expect(res.final?.block.tier, `${it.name} ×${n} off ${off}`).toBe(`s${want}`)
        }
      }
      expect(hidden).toBeGreaterThan(0)
    }
  })

  it('gives every pile the step its worth says', () => {
    for (const line of [0.1, 0.5, 1, 3, 5]) {
      const cfg = on(c => { c.line = line })
      const doc = parseFilter(SEMI)
      const compiled = applyCurrency(doc, cfg, lookup)!
      // Uniques are matched by rarity (filter-loot-uniques.test.ts), maps by
      // their own conditions (filter-loot-special-maps.test.ts).
      for (const it of compiled.items.filter(i => kindOf(i.cat) !== 'uniques' && kindOf(i.cat) !== 'maps' && i.type !== 'gold' && i.type !== 'jewels' && i.type !== 'league' && i.type !== 'special' && i.type !== 'flasks')) {
        const stacks = stacksFor(it, cfg)
        for (const n of [1, 2, 3, 5, 10, 20, 40]) {
          if (n > it.full) continue
          const res = matchItem(doc, { ...pile(it.name, n), itemClass: it.cls.split('|')[0] })
          const want = stepOfPile(stacks, n)
          expect(res.final?.block.type, `${it.name} ×${n} at ${line}c`).toBe(CURRENCY_TYPE)
          expect(res.final?.block.tier, `${it.name} ×${n} at ${line}c`).toBe(`s${want}`)
          expect(res.visibility === 'Hide', `${it.name} ×${n}`).toBe(want === 0)
        }
      }
      // Levelling: the Loot rules apply there too, a leveller's supplies at
      // least Normal (levelling.ts).
      expect(matchItem(doc, pile('Orb of Transmutation', 1, 40)).final?.block).toMatchObject({ type: CURRENCY_TYPE, visibility: 'Show' })
      expect(Number(matchItem(doc, pile('Orb of Transmutation', 1, 40)).final?.block.tier?.slice(1))).toBeGreaterThanOrEqual(2)
      // Maps only: levelling is NeverSink's.
      const mapsOnly = parseFilter(SEMI)
      applyCurrency(mapsOnly, on(c => { c.line = line; c.catMode = { lvgate: 0 as unknown as 'auto' } }), lookup)
      expect(matchItem(mapsOnly, pile('Orb of Transmutation', 1, 40)).final?.block.type).not.toBe(CURRENCY_TYPE)
      // Other items too.
      expect(matchItem(doc, { ...pile('Splinter of Xoph', 1), itemClass: 'Stackable Currency' }).final?.block.type).not.toBe(CURRENCY_TYPE)
    }
  })

  it('shows supplies from their stack, and a step set by hand for every pile', () => {
    const doc = parseFilter(SEMI)
    applyCurrency(doc, on(c => { c.line = 2; c.items = { 'Orb of Transmutation': { supply: 10 }, 'Scroll of Wisdom': { step: 3 }, 'Divine Orb': { step: 0 } } }), lookup)
    expect(matchItem(doc, pile('Orb of Transmutation', 9)).visibility).toBe('Hide')
    expect(matchItem(doc, pile('Orb of Transmutation', 10)).final?.block.tier).toBe('s1')
    expect(matchItem(doc, pile('Scroll of Wisdom', 1)).final?.block.tier).toBe('s3')
    expect(matchItem(doc, pile('Scroll of Wisdom', 40)).final?.block.tier).toBe('s3')
    expect(matchItem(doc, pile('Divine Orb', 5)).visibility).toBe('Hide')
    expect(matchItem(doc, pile('Orb of Augmentation', 1)).visibility).toBe('Hide')
  })

  it('takes your own price and gives an item its own look', () => {
    const doc = parseFilter(SEMI)
    const res = applyCurrency(doc, on(c => { c.items = { 'Orb of Scouring': { price: 100, look: { text: [0, 255, 0, 255] } } } }), lookup)!
    expect(res.items.find(i => i.name === 'Orb of Scouring')).toMatchObject({ chaos: 100, est: false, own: true })
    const hit = matchItem(doc, pile('Orb of Scouring', 1)).final!.block
    expect(hit.tier).toBe('s5')
    expect(hit.actions.find(a => a.key === 'SetTextColor')?.args.join(' ')).toBe('0 255 0 255')
    expect(hit.actions.find(a => a.key === 'PlayEffect')?.args.join(' ')).toBe('Red')
    expect(validateFilter(parseFilter(serializeFilter(doc))).map(p => p.message)).toEqual([])
  })

  it('a section Price bias of 64% makes its items count at 64%: every step costs 1/0.64', () => {
    const base = on(c => { c.line = 1 })
    const less = on(c => { c.line = 1; c.bias = { orbs: 64 } })
    expect(stepStarts(less, 'orbs')).toEqual(stepStarts(base, 'orbs').map(v => v * 1.5625))
    expect(stepStarts(less, 'oils')).toEqual(stepStarts(base, 'oils'))
    const items = currencyItems(parseFilter(SEMI), lookup)
    const alch = items.find(i => i.name === 'Orb of Alchemy')!
    // 0.3c a piece: shows from 4 at a 1c line, from 6 at 1.5625c.
    expect(stacksFor(alch, base)[0]).toBe(4)
    expect(stacksFor(alch, less)[0]).toBe(6)
  })

  it('shows odd items poe.ninja has no price for, but not shards', () => {
    const items = currencyItems(parseFilter(SEMI), lookup)
    const free = items.filter(i => i.free).map(i => i.name)
    expect(free).toContain('Facetor\'s Lens')
    expect(free.some(n => /Shard$/.test(n))).toBe(false)
    const doc = parseFilter(SEMI)
    applyCurrency(doc, on(), lookup)
    expect(matchItem(doc, pile('Facetor\'s Lens', 1)).visibility).toBe('Show')
    expect(categoryOf('Divine Vessel', 'mapenchantments')).toBe('fragother')
    expect(categoryOf('Blood-filled Vessel', 'fragments')).toBe('fragother')
    expect(categoryOf('Polaric Invitation', 'fragments')).toBe('invites')
    expect(categoryOf('Royal Visage', 'mapenchantments')).toBe('embers')
    expect(categoryOf('Allflame Ember of Kulemak', 'mapenchantments')).toBe('embers')
    // A thin price isn't a real one: still always shown.
    const thin: PriceLookup = (g, base) => base === 'Facetor\'s Lens' ? { chaos: 0.01, thin: true } : lookup(g, base)
    expect(currencyItems(parseFilter(SEMI), thin).find(i => i.name === 'Facetor\'s Lens')?.free).toBe(true)
  })

  it('covers every stackable NeverSink lists in maps, splinters, lifeforce, embers and runegrafts too', () => {
    const items = new Map(currencyItems(parseFilter(SEMI), lookup).map(i => [i.name, i.cat]))
    expect(items.get('Timeless Karui Splinter')).toBe('splinters')
    expect(items.get('Simulacrum Splinter')).toBe('splinters')
    expect(items.get('Vivid Crystallised Lifeforce')).toBe('harvest')
    expect(items.get('Allflame Ember of Kulemak')).toBe('embers')
    expect(items.get('Runegraft of Bellows')).toBe('runegrafts')
    expect(items.has('Dead Man\'s Sulphur')).toBe(true)
    expect(items.has('Rogue\'s Marker')).toBe(true)
    // League threads come from the fragment rules; the rest of those are the
    // Fragments class (fragment-classes.ts).
    expect(items.get('Breach Thread')).toBe('threads')
    expect(items.get('Divine Vessel')).toBe('fragother')
    const doc = parseFilter(SEMI)
    applyCurrency(doc, on(c => { c.items = { 'Breach Thread': { step: 4 } } }), lookup)
    const hit = matchItem(doc, { ...pile('Breach Thread', 1), itemClass: 'Misc Map Items' })
    expect(hit.final?.block.tier).toBe('s4')
  })

  it('fills in the category colour as value climbs, a step edit is loudness for all (Colourful)', () => {
    const c = on(x => { x.palette = 'vivid'; x.steps = { 4: { sound: { id: '7', volume: 250 }, fontSize: 44 } }; x.cats = { oils: { text: [10, 200, 20, 255] } } })
    expect(currencyLook(1, 'essences', c).text?.slice(0, 3)).toEqual([230, 140, 240])
    expect(currencyLook(2, 'essences', c).border?.slice(0, 3)).toEqual([251, 89, 255])
    const decent = currencyLook(3, 'essences', c)
    expect(decent.background?.slice(0, 3)).toEqual([255, 190, 0])
    expect(decent.border?.slice(0, 3)).toEqual([230, 140, 240])
    expect(decent.effect).toMatchObject({ color: 'Pink', temp: true })
    const big = currencyLook(4, 'essences', c)
    expect(big.background?.slice(0, 3)).toEqual([255, 93, 27])
    expect(big.border?.slice(0, 3)).toEqual([230, 140, 240])
    expect(big.sound).toEqual({ id: '7', volume: 250 })
    expect(big.icon).toMatchObject({ size: 0, color: 'Pink', shape: 'Circle' })
    expect(big.effect?.color).toBe('Pink')
    expect(currencyLook(3, 'oils', c).border?.slice(0, 3)).toEqual([10, 200, 20])
    const tink = currencyLook(5, 'essences', c)
    expect(tink.border?.slice(0, 3)).toEqual([230, 140, 240])
    expect(tink.effect?.color).toBe('Red')
    expect(tink.icon).toMatchObject({ color: 'Red', shape: 'Circle' })
    const doc = parseFilter(SEMI)
    applyCurrency(doc, c, lookup)
    expect(validateFilter(doc).map(p => p.message)).toEqual([])
  })

  it('Classic by default: one ladder and one map icon per class, the section on the edge', () => {
    const c = on(() => {})
    expect(c.palette).toBeUndefined()
    // Currency: NeverSink's tan, gold and orange boxes, black text.
    const orb = [1, 2, 3, 4].map(s => currencyLook(s as 1 | 2 | 3 | 4, 'orbs', c))
    expect(orb.map(l => l.background?.slice(0, 3))).toEqual([[20, 20, 0], [210, 178, 135], [213, 159, 0], [240, 90, 35]])
    expect(orb[0].text?.slice(0, 3)).toEqual([190, 178, 135])
    expect(orb.slice(1).map(l => l.text?.slice(0, 3))).toEqual([[0, 0, 0], [0, 0, 0], [0, 0, 0]])
    // Essences share the boxes; their colour is the edge.
    expect(currencyLook(3, 'essences', c).background).toEqual(orb[2].background)
    expect(currencyLook(1, 'essences', c).border?.slice(0, 3)).toEqual([230, 140, 240])
    expect(currencyLook(3, 'essences', c).border).not.toEqual(orb[2].border)
    // Each class its own ladder.
    expect(currencyLook(3, 'cardcur', c).background?.slice(0, 3)).toEqual([0, 220, 240])
    // Unique Big: light brown on deep brown, white stays Tink's (2026-12-18).
    expect(currencyLook(4, 'uniqplain', c).text?.slice(0, 3)).toEqual([255, 215, 170])
    expect(currencyLook(4, 'uniqplain', c).background?.slice(0, 3)).toEqual([125, 55, 15])
    // One map icon per class; red stays Tink's.
    const icon = (s: 3 | 4 | 5, cat: string) => currencyLook(s, cat, c).icon
    // Core currency keeps the yellow circle; a mechanic's section shows its own colour (Guy 2026-12-18).
    expect(icon(3, 'orbs')).toMatchObject({ color: 'Yellow', shape: 'Circle' })
    expect(icon(3, 'essences')).toMatchObject({ color: 'Pink', shape: 'Circle' })
    expect(icon(3, 'cardgem')).toMatchObject({ color: 'Blue', shape: 'Moon' })
    expect(icon(3, 'invites')).toMatchObject({ color: 'Purple', shape: 'UpsideDownHouse' })
    expect(icon(3, 'flasklife')).toMatchObject({ color: 'Pink', shape: 'Raindrop' })
    expect(icon(3, 'gold')).toMatchObject({ shape: 'Cross' })
    expect(icon(5, 'essences')).toMatchObject({ color: 'Red', shape: 'Circle' })
    // Own looks kept: chase uniques, 6-links, gold and special maps.
    for (const cat of ['uniqchase', 'uniqlinks', 'gold', 'mapblight']) {
      expect(currencyLook(3, cat, c)).toEqual(currencyLook(3, cat, { ...c, palette: 'vivid' }))
    }
    // Your own colour and icon for a section still win.
    const mine = { ...c, cats: { ...c.cats, oils: { text: [10, 200, 20, 255] as [number, number, number, number], icon: { size: 1, color: 'Green', shape: 'Star' } } } }
    expect(currencyLook(1, 'oils', mine).text?.slice(0, 3)).toEqual([10, 200, 20])
    expect(currencyLook(3, 'oils', mine).icon).toMatchObject({ color: 'Green', shape: 'Star' })
    // League: each section's own colour on a dark ground of it (Guy 2026-12-12,
    // relics had no colour of their own), jewels rose, special gear a white hexagon.
    expect(currencyLook(3, 'lgheist', c).background?.slice(0, 3)).toEqual([88, 57, 42])
    // A white section (Mercenaries) stays a dark grey under white or yellow rarity text.
    expect(Math.max(...currencyLook(4, 'lgmerc', c).background!.slice(0, 3))).toBeLessThanOrEqual(100)
    expect(currencyLook(3, 'jewplain', c).background?.slice(0, 3)).toEqual([90, 15, 65])
    expect(icon(3, 'sgveil')).toMatchObject({ color: 'White', shape: 'Hexagon' })
    expect(icon(3, 'lgheist')).toMatchObject({ color: 'Brown', shape: 'Pentagon' })
    // Previews show the text the game draws: the items' rarity colour (Legend, header strips, cards).
    expect(currencyFullLook(2, 'uniqplain', c).text?.slice(0, 3)).toEqual([175, 96, 37])
    expect(currencyFullLook(3, 'jewabyss', c).text?.slice(0, 3)).toEqual([255, 255, 119])
    expect(currencyFullLook(3, 'lgchron', c).text?.slice(0, 3)).toEqual([200, 200, 200])
    expect(currencyFullLook(3, 'jewabyss', c, { conds: [{ key: 'Rarity', op: '', count: null, values: ['Magic'] }] }).text?.slice(0, 3)).toEqual([136, 136, 255])
    expect(currencyFullLook(1, 'lgchron', c, { hidden: true }).text?.slice(0, 3)).toEqual([190, 200, 215])
    expect(currencyFullLook(5, 'uniqplain', c).text?.slice(0, 3)).toEqual([255, 0, 0])
    expect(normalizeCurrency({ palette: 'vivid' } as never).palette).toBe('vivid')
    expect(normalizeCurrency({ palette: 'bogus' } as never).palette).toBeUndefined()
    const doc = parseFilter(SEMI)
    applyCurrency(doc, c, lookup)
    // Text says the rarity (idea 11): shown unique rules set no text colour, so the game draws its own; orbs keep theirs.
    const shown = doc.blocks.filter(x => x.type === CURRENCY_TYPE && x.visibility === 'Show')
    const uniq = shown.filter(x => x.comment.includes('uniqplain') && x.tier !== 's5')
    const tink = shown.filter(x => x.comment.includes('uniqplain') && x.tier === 's5')
    expect(tink.length).toBeGreaterThan(0)
    expect(tink.every(x => x.actions.some(y => y.key === 'SetTextColor'))).toBe(true)
    expect(uniq.length).toBeGreaterThan(0)
    expect(uniq.every(x => !x.actions.some(y => y.key === 'SetTextColor'))).toBe(true)
    expect(shown.filter(x => x.comment.includes('orbs')).every(x => x.actions.some(y => y.key === 'SetTextColor'))).toBe(true)
    expect(validateFilter(doc).map(p => p.message)).toEqual([])
  })

  it('gives every class its own Decent and Big, red stays Tink (Colourful)', () => {
    const c = on(x => { x.palette = 'vivid' })
    const fills = (cat: string) => [3, 4].map(s => currencyLook(s as 3 | 4, cat, c).background?.slice(0, 3))
    const kinds = ['orbs', 'gemskill', 'uniqplain', 'cardcur', 'invites', 'mapblight']
    const all = kinds.filter(k => k !== 'mapblight').flatMap(fills).map(x => x!.join(','))
    // Special maps (pick A): a pale tint card on Decent, the full tint on Big
    // with a white edge, never a plain map's white.
    expect(fills('mapblight')).toEqual([[182, 227, 143], [150, 215, 95]])
    expect(currencyLook(4, 'mapblight', c).border?.slice(0, 3)).toEqual([255, 255, 255])
    expect(currencyLook(4, 'mapblight', c).background).not.toEqual(currencyLook(4, 'maporig', c).background)
    for (const cat of ['mapend', 'mapguard', 'maporig', 'mapmods', 'mapcorr', 'mapblight', 'mapravaged']) {
      for (const s of [2, 3, 4] as const) expect(currencyLook(s, cat, c).background?.slice(0, 3)).not.toEqual([255, 255, 255])
    }
    // A dark colour you pick for a section gets white text on Big.
    const dark = { ...c, cats: { ...c.cats, mapguard: { text: [60, 30, 90, 255] } } } as typeof c
    expect(currencyLook(4, 'mapguard', dark).text?.slice(0, 3)).toEqual([255, 255, 255])
    expect(currencyLook(4, 'mapguard', c).text?.slice(0, 3)).toEqual([0, 0, 0])
    // The Style picker: a dark card, or white with the tint on the edge.
    const dk = currencyLook(4, 'maporig', { ...c, mapLook: 'dark' })
    expect(dk.text?.slice(0, 3)).toEqual([255, 255, 255])
    expect(dk.border?.slice(0, 3)).toEqual([255, 225, 120])
    const wh = currencyLook(3, 'maporig', { ...c, mapLook: 'edge' })
    expect(wh.background?.slice(0, 3)).toEqual([255, 255, 255])
    expect(wh.border?.slice(0, 3)).toEqual([255, 225, 120])
    expect(normalizeCurrency({ mapLook: 'dark' } as never).mapLook).toBe('dark')
    expect(normalizeCurrency({ mapLook: 'bogus' } as never).mapLook).toBeUndefined()
    expect(new Set(all).size).toBe(all.length)
    expect(fills('gemsup')).toEqual(fills('gemskill'))
    expect(currencyLook(4, 'gemskill', c).text?.slice(0, 3)).toEqual([255, 255, 255])
    for (const cat of kinds) {
      for (const s of [1, 2, 3, 4] as const) {
        const l = currencyLook(s, cat, c)
        expect(l.effect?.color ?? '').not.toBe('Red')
        expect(l.icon?.color ?? '').not.toBe('Red')
      }
    }
  })

  it('sorts essences into their tiers', () => {
    expect(subgroupOf('Deafening Essence of Greed', 'essences')).toBe('Deafening')
    expect(subgroupOf('Whispering Essence of Hatred', 'essences')).toBe('Whispering')
    expect(subgroupOf('Essence of Horror', 'essences')).toBe('Special')
    expect(subgroupOf('Divine Orb', 'orbs')).toBeNull()
  })

  it('sorts every item into a category', () => {
    const items = currencyItems(parseFilter(SEMI), lookup)
    const ids = new Set(ALL_CATEGORIES.map(c => c.id))
    for (const it of items) expect(ids.has(it.cat), it.name).toBe(true)
    const of = (n: string) => items.find(i => i.name === n)?.cat
    expect(of('Orb of Alchemy')).toBe('orbs')
    expect(of('Mirror of Kalandra')).toBe('orbs')
    expect(of('Prismatic Catalyst')).toBe('catalysts')
    expect(of("Crusader's Exalted Orb")).toBe('influence')
    expect(of('Chaotic Astrolabe')).toBe('atlas')
    expect(of('Astragali')).toBe('expedition')
    expect(of('Tainted Chaos Orb')).toBe('tainted')
    expect(of('Deafening Essence of Greed')).toBe('essences')
    expect(categoryOf('Fractured Fossil', 'currency->fossil')).toBe('fossils')
    // "Other" stays small: a new item lands in a real category.
    expect(items.filter(i => i.cat === 'other').length).toBeLessThan(25)
  })

  it('makes a chase drop red on white with a beam', () => {
    const doc = parseFilter(SEMI)
    applyCurrency(doc, on(), lookup)
    const hit = matchItem(doc, pile('Mirror of Kalandra', 1)).final!.block
    expect(hit.tier).toBe('s5')
    const act = (k: string) => hit.actions.find(a => a.key === k)?.args.join(' ')
    expect(act('SetBackgroundColor')).toBe('255 255 255 255')
    expect(act('SetTextColor')).toBe('255 0 0 255')
    expect(act('PlayEffect')).toBe('Red')
  })

  it('writes a small filter the game takes', () => {
    for (const line of [0.1, 1, 5]) {
      const doc = parseFilter(SEMI)
      const compiled = applyCurrency(doc, on(c => { c.line = line }), lookup)!
      // Jewel, league, special gear, cluster base and flask rows are a
      // compile each (they overlap), so a few more.
      expect(compiled.blocks.length).toBeLessThan(400)
      const text = serializeFilter(doc)
      // About 100k for currency, fragments and cards, 25k for uniques, 25k
      // for jewels and league items (Viscera's long base lists), 25k for
      // special gear (its rows name every gear class), 15k for replicas,
      // corpses, cluster bases and flasks.
      expect(text.length - SEMI.length).toBeLessThan(250_000)
      expect(validateFilter(parseFilter(text)).map(p => p.message)).toEqual([])
    }
  })

  it('normalizes saved settings', () => {
    // The first beta's normal/big/supplies/pins are no longer read (dropped
    // to keep startup JS in budget, 2026-11-27).
    expect(normalizeCurrency(undefined)).toEqual(defaultCurrency())
    expect(normalizeCurrency({ on: true, line: 99 } as never)).toMatchObject({ on: true, line: 0.2 })
    expect(normalizeCurrency({ items: { 'The Doctor': { min: 2 }, 'Rain of Chaos': { min: 9 } } } as never).items).toEqual({ 'The Doctor': { min: 2 } })
    const c = normalizeCurrency({ from: [5, 2, 40, 90], nudge: { orbs: 2, oils: 9, Bad: 1, ess: 0 }, items: { 'Divine Orb': { step: 9, price: -1 }, 'Golden Oil': { step: 4, look: { fontSize: 40 } }, 'x"y': { step: 1 } } } as never)
    expect(c.from).toEqual([5, 5, 40, 90])
    // Old notches become a %: one notch up counted its items at 80%.
    expect(c.bias).toEqual({ orbs: 64 })
    expect(normalizeCurrency({ bias: { orbs: 150, oils: 500, gems: 100, essences: 20.5 } } as never).bias).toEqual({ orbs: 150 })
    expect(c.items).toEqual({ 'Golden Oil': { step: 4, look: { fontSize: 40 } } })
  })
})
