// PoE 2 items with no art in the data ('%NOT_FOUND%': 1.0's new items, traps,
// gems) take the picture poe.ninja or a trade listing shows for them: in the
// data build (scripts/build-poe2-item-art.mjs) and while the app runs
// (web/woke/ui/listed-art.ts, fed by background/poe2/ninja.ts and the price
// check's listings). GGG's urls hold a hash only GGG makes, so only a listed
// url is ever used.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import * as Data from '@/assets/data'
import { ITEM_BY_REF } from '@/assets/data'
import { learnArt, learnListingArt, listedArt, poe2IconUrl, startListedArt } from '@/web/woke/ui/listed-art'
import { learnNinjaArt } from '@/web/background/poe2/ninja'
import { gameIcon } from '@/web/woke/ui/game-icons'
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
  beforeAll(async () => {
    vi.stubGlobal('localStorage', { getItem: (k: string) => saved.get(k) ?? null, setItem: (k: string, v: string) => saved.set(k, v) })
    Data.useGameData('poe2')
    await Data.init('en')
    startListedArt()
  })
  afterAll(() => {
    Data.useArtFallback(null)
    vi.unstubAllGlobals()
  })

  it('an item with no art takes a listing\'s picture: every lookup and item row shows it, and it is kept', () => {
    expect(BASE && GEM && UNIQUE).toBeTruthy()
    expect(gameIcon(BASE.refName)).toBe('%NOT_FOUND%')
    learnListingArt({ frameType: 2, name: 'Doom Grasp', baseType: BASE.refName, typeLine: BASE.refName, icon: GOLD_RING, identified: true })
    expect(ITEM_BY_REF('ITEM', BASE.refName)!.every(l => l.icon === GOLD_RING)).toBe(true)
    expect(gameIcon(BASE.refName)).toBe(GOLD_RING)
    expect(JSON.parse(saved.get('woke.poe2.listedArt')!)[`ITEM|${BASE.refName}`]).toBe(GOLD_RING)

    learnListingArt({ frameType: 4, baseType: GEM.refName, typeLine: GEM.refName, icon: GOLD_RING })
    expect(ITEM_BY_REF('GEM', GEM.refName)![0].icon).toBe(GOLD_RING)
    // An unidentified unique has no name to file it under.
    learnListingArt({ frameType: 3, name: '', baseType: UNIQUE.unique.base, icon: GOLD_RING, identified: false })
    expect(listedArt('UNIQUE', UNIQUE.refName)).toBeUndefined()
  })

  it('poe.ninja rows teach unique art; real art and PoE 1 urls are never taken', () => {
    learnNinjaArt('item', { lines: [{ name: UNIQUE.refName, baseType: UNIQUE.unique.base, icon: GOLD_RING }] })
    expect(ITEM_BY_REF('UNIQUE', UNIQUE.refName)![0].icon).toBe(GOLD_RING)
    // The Orb of Alchemy has art: a listing never stands in for it.
    learnNinjaArt('exchange', { items: [{ name: 'Orb of Alchemy', image: GOLD_RING }] })
    expect(listedArt('ITEM', 'Orb of Alchemy')).toBeUndefined()
    expect(ITEM_BY_REF('ITEM', 'Orb of Alchemy')![0].icon).not.toBe(GOLD_RING)
    const other = items.find(i => i.namespace === 'ITEM' && i.icon === '%NOT_FOUND%' && i.refName !== BASE.refName)!
    learnArt('ITEM', other.refName, POE1_BESTIARY)
    expect(listedArt('ITEM', other.refName)).toBeUndefined()
  })

  it('learns nothing in PoE 1', () => {
    Data.useGameData('poe1')
    try {
      const other = items.find(i => i.namespace === 'ITEM' && i.icon === '%NOT_FOUND%' && i.refName !== BASE.refName)!
      learnArt('ITEM', other.refName, GOLD_RING)
      learnListingArt({ frameType: 0, baseType: other.refName, icon: GOLD_RING })
      expect(listedArt('ITEM', other.refName)).toBeUndefined()
    } finally {
      Data.useGameData('poe2')
    }
  })
})
