// PoE 2 items with no art in the data ('%NOT_FOUND%': 1.0's new items, traps,
// gems) take the picture poe.ninja or a trade listing shows for them: in the
// data build (scripts/build-poe2-item-art.mjs) and while the app runs
// (web/woke/ui/poe2/listed-art.ts, fed by background/poe2/ninja.ts and the price
// check's listings). GGG's urls hold a hash only GGG makes, so only a listed
// url is ever used.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import * as Data from '@/assets/data'
import { ITEM_BY_REF } from '@/assets/data'
import { learnArt, learnListingArt, listedArt, poe2IconUrl, startListedArt } from '@/web/woke/ui/poe2/listed-art'
import { learnNinjaArt } from '@/web/background/poe2/ninja'
import { gameIcon } from '@/web/woke/ui/game-icons'
import { poe2ListingSeen, usePoe2ListingSeen } from '@/web/price-check/filters/poe2-hooks'
import { fillListedArt, listedArt as buildListedArt, poe2IconUrl as buildIconUrl } from '../../../scripts/poe2-item-build.mjs'

const ROOT = path.join(__dirname, '../../../..')
const P2_ITEMS = path.join(ROOT, 'renderer/public/data/poe2/en/items.ndjson')
const items = fs.readFileSync(P2_ITEMS, 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
const ninjaCurrency = JSON.parse(fs.readFileSync(path.join(ROOT, 'testing/fixtures/poe2-ninja/Currency.json'), 'utf8'))
const goldRings = JSON.parse(fs.readFileSync(path.join(ROOT, 'testing/fixtures/poe2-trade2/fetch-gold-rings.json'), 'utf8'))

// Real urls: a PoE 2 listing's Gold Ring (trade2 fetch fixture), poe.ninja's
// PoE 2 Orb of Alchemy path, a PoE 1 currency's.
const GOLD_RING = goldRings.result[0].item.icon as string
const ALCH_PATH = (ninjaCurrency.items as Array<{ name: string, image: string }>).find(i => i.name === 'Orb of Alchemy')!.image
const POE1_BESTIARY = 'https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQmVzdGlhcnlPcmJGdWxsIiwidyI6MSwiaCI6MSwic2NhbGUiOjF9XQ/3214b44360/BestiaryOrbFull.png'

// Items with no art in the shipped data right now (whichever they are when the test runs).
const noArt = (ns: string) => items.find(i => i.namespace === ns && i.icon === '%NOT_FOUND%' && items.filter(j => j.namespace === ns && j.refName === i.refName).every(j => j.icon === '%NOT_FOUND%'))
const BASE = noArt('ITEM')
const GEM = noArt('GEM')
const UNIQUE = noArt('UNIQUE')
const row = (name: string, extra: Record<string, unknown> = {}) => ({ name, refName: name, namespace: 'ITEM', icon: '%NOT_FOUND%', tags: [], w: 1, h: 1, ...extra })

describe('PoE 2 picture urls', () => {
  it('takes PoE 2 urls (a path gets the host) and nothing else, in the build and the app alike', () => {
    for (const read of [poe2IconUrl, buildIconUrl]) {
      expect(read(GOLD_RING)).toBe(GOLD_RING)
      expect(read(ALCH_PATH)).toBe('https://web.poecdn.com' + ALCH_PATH)
      expect(read(POE1_BESTIARY)).toBeNull()
      expect(read('https://example.com/gen/image/x/abc/a.png')).toBeNull()
      expect(read('%NOT_FOUND%')).toBeNull()
      expect(read(undefined)).toBeNull()
    }
  })
})

describe('PoE 2 item art build (build-poe2-item-art.mjs)', () => {
  it('reads poe.ninja exchange images, unique row icons and the trade exchange list', () => {
    const art = buildListedArt({
      exchange: [ninjaCurrency],
      items: [{ lines: [{ name: 'Temporalis', baseType: 'Silk Robe', icon: GOLD_RING }, { name: 'Junk', icon: POE1_BESTIARY }] }],
      tradeStatic: [['Currency', 'alch', 'Orb of Alchemy', ALCH_PATH], ['Currency', 'x', 'No Picture']]
    })
    expect(art).toContainEqual({ name: 'Orb of Alchemy', unique: false, url: 'https://web.poecdn.com' + ALCH_PATH })
    expect(art).toContainEqual({ name: 'Temporalis', base: 'Silk Robe', unique: true, url: GOLD_RING })
    expect(art.some(a => a.name === 'Junk' || a.name === 'No Picture')).toBe(false)
  })

  it('fills lines with no art, by name (a unique by name and base), never replacing art', () => {
    const { lines, filled } = fillListedArt([
      row('Archon Crown'),
      row('Cluster Trap', { namespace: 'GEM' }),
      row("Kaom's Roots", { namespace: 'UNIQUE', unique: { base: 'Monument Greaves' } }),
      row('Gold Ring', { icon: 'own.png' }),
      row('Twice Listed'),
      row('Never Listed')
    ], [
      { name: 'Archon Crown', unique: false, url: GOLD_RING },
      { name: 'Cluster Trap', unique: false, url: GOLD_RING },
      { name: "Kaom's Roots", base: 'Monument Greaves', unique: true, url: GOLD_RING },
      { name: 'Gold Ring', unique: false, url: GOLD_RING },
      // Two different pictures for one name: none.
      { name: 'Twice Listed', unique: false, url: GOLD_RING },
      { name: 'Twice Listed', unique: false, url: 'https://web.poecdn.com' + ALCH_PATH }
    ])
    expect(lines.map((i: { icon: string }) => i.icon)).toEqual([GOLD_RING, GOLD_RING, GOLD_RING, 'own.png', '%NOT_FOUND%', '%NOT_FOUND%'])
    expect(filled).toEqual(['ITEM|Archon Crown', 'GEM|Cluster Trap', "UNIQUE|Kaom's Roots"])
  })

  it('the shipped list\'s urls are all PoE 2 pictures, and 1.0 items the trade site lists have theirs', () => {
    expect(items.filter(i => i.icon !== '%NOT_FOUND%' && !buildIconUrl(i.icon)).map(i => i.name)).toEqual([])
    const icon = (n: string) => items.find(i => i.namespace === 'ITEM' && i.name === n)?.icon
    for (const n of ['Ancient Rune of Blades', 'Auric Gold', "Sevira's First Signet", 'Undying Hide']) expect(icon(n)).toMatch(/^https:\/\/web\.poecdn\.com\/gen\/image\//)
  })
})

describe('PoE 2 art learned while the app runs', () => {
  const saved = new Map<string, string>()
  const ALCH = 'https://web.poecdn.com' + ALCH_PATH
  // Another item with no art, kept from an earlier start.
  const KEPT = items.find(i => i.namespace === 'ITEM' && i.icon === '%NOT_FOUND%' && i.refName !== BASE.refName && items.filter(j => j.namespace === 'ITEM' && j.refName === i.refName).every(j => j.icon === '%NOT_FOUND%'))!
  beforeAll(async () => {
    // From an earlier start: an item the data now has art for, and one it still lacks.
    saved.set('woke.poe2.listedArt', JSON.stringify({ 'ITEM|Orb of Alchemy': GOLD_RING, [`ITEM|${KEPT.refName}`]: ALCH }))
    vi.stubGlobal('localStorage', { getItem: (k: string) => saved.get(k) ?? null, setItem: (k: string, v: string) => saved.set(k, v) })
    // The data as a patch's new items have it before the game's art is built
    // in (scripts/build-poe2-game-art.mjs): no localArt. (Renamed, not cut, so
    // the line offsets the name indexes hold stay right.)
    const fetch0 = globalThis.fetch
    vi.stubGlobal('fetch', async (input: string, init?: RequestInit) => {
      const res = await fetch0(input, init)
      if (!String(input).includes('poe2/en/items.ndjson')) return res
      return new Response((await res.text()).replace(/"localArt":/g, '"noLocArt":'), { status: 200 })
    })
    Data.useGameData('poe2')
    await Data.init('en')
    startListedArt()
  })
  afterAll(() => {
    Data.useArtFallback(null)
    usePoe2ListingSeen(null)
    vi.unstubAllGlobals()
  })

  it('drops a kept picture once the data has art for that item, keeps the others', () => {
    expect(ITEM_BY_REF('ITEM', 'Orb of Alchemy')![0].icon).not.toBe(GOLD_RING)
    expect(ITEM_BY_REF('ITEM', KEPT.refName)![0].icon).toBe(ALCH)
    expect(Object.keys(JSON.parse(saved.get('woke.poe2.listedArt')!))).toEqual([`ITEM|${KEPT.refName}`])
  })

  it('a price check listing teaches a picture (poe2ListingSeen hook): every lookup and item row shows it, and it is kept', () => {
    expect(BASE && GEM && UNIQUE).toBeTruthy()
    expect(gameIcon(BASE.refName)).toBeNull()
    poe2ListingSeen()!({ frameType: 2, name: 'Doom Grasp', baseType: BASE.refName, typeLine: BASE.refName, icon: GOLD_RING, identified: true })
    expect(ITEM_BY_REF('ITEM', BASE.refName)!.every(l => l.icon === GOLD_RING)).toBe(true)
    expect(gameIcon(BASE.refName)).toBe(GOLD_RING)
    expect(JSON.parse(saved.get('woke.poe2.listedArt')!)[`ITEM|${BASE.refName}`]).toBe(GOLD_RING)

    learnListingArt({ frameType: 4, baseType: GEM.refName, typeLine: GEM.refName, icon: GOLD_RING })
    expect(ITEM_BY_REF('GEM', GEM.refName)![0].icon).toBe(GOLD_RING)
    // An unidentified unique has no name to file it under.
    learnListingArt({ frameType: 3, name: '', baseType: UNIQUE.unique.base, icon: GOLD_RING, identified: false })
    expect(listedArt('UNIQUE', UNIQUE.refName)).toBeUndefined()
  })

  it('never flips between two pictures: a second one marks the name, and it gets none', () => {
    expect(listedArt('GEM', GEM.refName)).toBe(GOLD_RING)
    learnArt('GEM', GEM.refName, GOLD_RING)
    expect(listedArt('GEM', GEM.refName)).toBe(GOLD_RING)
    learnArt('GEM', GEM.refName, ALCH)
    expect(listedArt('GEM', GEM.refName)).toBeUndefined()
    expect(ITEM_BY_REF('GEM', GEM.refName)![0].icon).toBe('%NOT_FOUND%')
    // Neither picture is taken again.
    learnArt('GEM', GEM.refName, GOLD_RING)
    learnArt('GEM', GEM.refName, ALCH)
    expect(listedArt('GEM', GEM.refName)).toBeUndefined()
  })

  it('poe.ninja rows teach unique art; real art and PoE 1 urls are never taken', () => {
    learnNinjaArt('item', { lines: [{ name: UNIQUE.refName, baseType: UNIQUE.unique.base, icon: GOLD_RING }] })
    expect(ITEM_BY_REF('UNIQUE', UNIQUE.refName)![0].icon).toBe(GOLD_RING)
    // The Orb of Alchemy has art: a listing never stands in for it.
    learnNinjaArt('exchange', { items: [{ name: 'Orb of Alchemy', image: GOLD_RING }] })
    expect(listedArt('ITEM', 'Orb of Alchemy')).toBeUndefined()
    expect(ITEM_BY_REF('ITEM', 'Orb of Alchemy')![0].icon).not.toBe(GOLD_RING)
    const other = items.find(i => i.namespace === 'ITEM' && i.icon === '%NOT_FOUND%' && i.refName !== BASE.refName && i.refName !== KEPT.refName)!
    learnArt('ITEM', other.refName, POE1_BESTIARY)
    expect(listedArt('ITEM', other.refName)).toBeUndefined()
  })

  it('PoE 1: with the hooks in place, lookups on its real data are unchanged and nothing is learned', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    expect(poe2ListingSeen()).toBeNull()
    const p1 = fs.readFileSync(path.join(ROOT, 'renderer/public/data/en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean)
    const noArt1 = p1.map(l => JSON.parse(l)).filter(i => i.icon === '%NOT_FOUND%')
    expect(noArt1.length).toBeGreaterThan(0)
    // Every PoE 1 item with no art still reads exactly as its line, and every 50th item too.
    for (const line of [...noArt1.map(i => JSON.stringify(i)), ...p1.filter((_, n) => n % 50 === 0)]) {
      const i = JSON.parse(line)
      const found = ITEM_BY_REF(i.namespace, i.refName)!.find(r => JSON.stringify(r) === JSON.stringify(i))
      expect(found, i.refName).toBeTruthy()
    }
    const name = noArt1.find(i => i.namespace === 'ITEM')!.refName
    learnArt('ITEM', name, GOLD_RING)
    learnListingArt({ frameType: 0, baseType: name, icon: GOLD_RING })
    expect(listedArt('ITEM', name)).toBeUndefined()
    expect(ITEM_BY_REF('ITEM', name)![0].icon).toBe('%NOT_FOUND%')
    expect(gameIcon(name)).toBeNull()
    // A PoE 2 picture learned before isn't shown in PoE 1 either.
    expect(listedArt('ITEM', BASE.refName)).toBeUndefined()
  })
})
