// 3.30 Wickerman module: the Viscera table, which version a copied item holds,
// the palette search, and the build script's literal reader.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'

vi.mock('@/web/woke/app/live-data', () => ({ dataFileUrl: (f: string) => f, onSharedDataChange: () => () => {} }))

/* eslint-disable import-x/first */
import { heldTier, otherTierText, pickPriceRow, searchViscera, tierItemName, visceraByName, visceraHere, visceraInZone, visceraItemText, wickermanIconShows } from '@/web/woke/wickerman/viscera'
import type { Viscera, VisceraTable } from '@/web/woke/wickerman/viscera'
import { visceraLookup } from '@/web/woke/search/lookups/viscera'
import type { LookupContext } from '@/web/woke/search/lookups/types'
import { ModifierType } from '@/parser/modifiers'
import { createExactStatFilters } from '@/web/price-check/filters/create-stat-filters'
import { readViscera } from '../../scripts/build-viscera-data.mjs'
/* eslint-enable import-x/first */

const FILE = path.resolve(__dirname, '../../public/data/league/viscera.json')
const raw = JSON.parse(fs.readFileSync(FILE, 'utf8')) as Omit<VisceraTable, 'byName'>
const TABLE: VisceraTable = { ...raw, byName: new Map(raw.viscera.map(v => [v.name.toLowerCase(), v])) }
const get = (name: string) => TABLE.byName.get(name.toLowerCase())!

const lines = (text: string) => text.split('\n').map(l => l.trim()).filter(l => l && l !== '--------')
const label = (v: Viscera, i: number | null) => i == null ? null : v.tiers[i].label

describe('Viscera table', () => {
  beforeAll(loadGameData)

  it('has every Viscera with slots the item text uses, and no best-in-slot picks', () => {
    expect(raw.viscera.length).toBeGreaterThan(150)
    for (const v of raw.viscera) {
      expect(['Head', 'Torso', 'Upper Limb', 'Lower Limb']).toContain(v.slot)
      expect(v.tiers.length).toBeGreaterThan(0)
    }
    expect(JSON.stringify(raw)).not.toMatch(/"DPS"|"TANK"|picks/)
  })

  it('names the game knows', () => {
    const items = fs.readFileSync(path.resolve(__dirname, '../../public/data/en/items.ndjson'), 'utf8')
      .split('\n').filter(l => l.includes('"category":"Viscera"')).map(l => (JSON.parse(l) as { name: string }).name)
    const known = items.filter(n => TABLE.byName.has(n.toLowerCase()))
    expect(known.length).toBeGreaterThan(items.length - 5)
  })
})

describe('heldTier', () => {
  beforeAll(loadGameData)

  it('reads Greater, Lesser and plain versions from the copied item', () => {
    const leg = get("Skeletal Warrior's Leg")
    const greater = fixture('items/viscera-greater-skeletal-leg.txt')
    expect(parseItem(greater).info.refName).toBe("Skeletal Warrior's Leg")
    expect(label(leg, heldTier(leg, "Greater Skeletal Warrior's Leg", lines(greater)))).toBe('High')
    const lesser = fixture('items/viscera-lesser-skeletal-leg.txt')
    expect(label(leg, heldTier(leg, "Lesser Skeletal Warrior's Leg", lines(lesser)))).toBe('Low')
  })

  it('reads an advanced copy with the roll range after the value', () => {
    const claw = get('Ghostly Claw')
    expect(label(claw, heldTier(claw, 'Ghostly Claw', lines(fixture('items/viscera-ghostly-claw.txt'))))).toBe('Med')
  })

  it('tells same-worded versions apart by their ranges', () => {
    const arm = get('Scorched Arm')
    expect(label(arm, heldTier(arm, 'Scorched Arm', ['12% chance to Ignite']))).toBe('Low')
    expect(label(arm, heldTier(arm, 'Scorched Arm', ['25% chance to Ignite']))).toBe('Med')
    expect(heldTier(arm, 'Scorched Arm', ['40% chance to Ignite'])).toBeNull()
  })

  it('takes the middle version for a plain name when two ranges overlap', () => {
    // Low is (3-4)%, Med (4-5)% on both lines: 4% fits both.
    const claw = get("King Crab's Claw")
    const four = claw.tiers[0].text.replace(/\(\d+-\d+\)/g, '4').split('\n')
    expect(label(claw, heldTier(claw, "King Crab's Claw", four))).toBe('Med')
    expect(label(claw, heldTier(claw, "Lesser King Crab's Claw", four))).toBe('Low')
  })

  it("knows a line the game words apart from the table by its stat (Maven's Orrery)", () => {
    const orrery = get("Maven's Orrery")
    const copy = fixture('items/viscera-mavens-orrery.txt')
    expect(label(orrery, heldTier(orrery, "Maven's Orrery", lines(copy)))).toBe('Grim Fate')
    // Uber's lines swap in for the copy's own line, and that copy reads as Uber.
    const uber = otherTierText(orrery, copy, 0, 1)!
    expect(uber).toContain('+1 to maximum number of Sacred Wisps')
    expect(uber).not.toContain('Scorched')
    expect(label(orrery, heldTier(orrery, "Maven's Orrery", lines(uber)))).toBe('Uber')
    // Two lines the stat list reads as different stats never match.
    expect(heldTier(orrery, "Maven's Orrery", ['Nearby Enemies are Blinded'])).toBeNull()
  })

  it('falls back to the name word when no line fits', () => {
    const arm = get('Scorched Arm')
    expect(label(arm, heldTier(arm, 'Greater Scorched Arm', ['A line the table lacks']))).toBe('High')
    expect(heldTier(arm, 'Scorched Arm', ['A line the table lacks'])).toBeNull()
  })

  it('breaks a tie between same-text versions by the name word', () => {
    const claw = get("Crustacean's Claw")
    const line = ['11% more Maximum Physical Attack Damage']
    expect(label(claw, heldTier(claw, "Greater Crustacean's Claw", line))).toBe('High')
  })
})

describe('price check by name', () => {
  beforeAll(loadGameData)

  it('finds the version a name or poe.ninja row says', () => {
    const leg = get("Skeletal Warrior's Leg")
    expect(visceraByName(TABLE, "Greater Skeletal Warrior's Leg")).toEqual({ v: leg, tier: 2 })
    expect(visceraByName(TABLE, "lesser skeletal warrior's leg")).toEqual({ v: leg, tier: 0 })
    expect(visceraByName(TABLE, "Skeletal Warrior's Leg", leg.tiers[0].text)).toEqual({ v: leg, tier: 1 })
    const eater = get("Eater of Worlds' Head")
    expect(visceraByName(TABLE, "Eater of Worlds' Head", '#% to Quality of all Skill Gems')?.tier).toBe(1)
    expect(visceraByName(TABLE, "Eater of Worlds' Head")?.tier).toBe(0)
    expect(visceraByName(TABLE, "Greater Eater of Worlds' Head")?.v).toBe(eater)
    // poe.ninja's row for the Uber version (Guy's screenshot, 2026-11-19).
    expect(visceraByName(TABLE, "Greater Eater of Worlds' Head", '+#% to Quality of all Skill Gems')?.tier).toBe(1)
    const uber = visceraItemText(eater, 1, "Greater Eater of Worlds' Head")
    expect(parseItem(uber).info.refName).toBe("Eater of Worlds' Head")
    expect(label(eater, heldTier(eater, "Greater Eater of Worlds' Head", lines(uber)))).toBe('Uber')
    expect(visceraByName(TABLE, 'Divine Orb')).toBeNull()
    // A Queen row among Low / Med / High is the Queen version.
    const crab = get("Crustacean's Claw")
    const queen = crab.tiers.findIndex(t => t.label === 'Queen')
    // (or a version with the very same text, which searches the same)
    const got = visceraByName(TABLE, "Crustacean's Claw", crab.tiers[queen].text)!.tier
    expect(crab.tiers[got].text).toBe(crab.tiers[queen].text)
    expect(crab.tiers[got].label).not.toBe('Med')
  })

  it('writes a copy the price check reads as that version', () => {
    const leg = get("Skeletal Warrior's Leg")
    const text = visceraItemText(leg, 2)
    const item = parseItem(text)
    expect(item.info.refName).toBe("Skeletal Warrior's Leg")
    expect(item.visceraSlot).toBe('Lower Limb')
    expect(item.statsByType.map(s => s.type)).toEqual([ModifierType.Implicit])
    expect(label(leg, heldTier(leg, "Greater Skeletal Warrior's Leg", lines(text)))).toBe('High')
    const arm = get('Scorched Arm')
    expect(visceraItemText(arm, 0)).toContain('10(10-15)% chance to Ignite')
    // Every version of every Viscera reads back as itself, negative ranges too.
    for (const v of TABLE.viscera) {
      v.tiers.forEach((_t, i) => {
        const copy = visceraItemText(v, i)
        const held = heldTier(v, tierItemName(v, i), lines(copy))
        expect(held == null ? null : v.tiers[held].text, `${v.name} ${v.tiers[i].label}`).toBe(v.tiers[i].text)
      })
    }
  })

  it('a negative range is written as the game writes it', () => {
    const skull = get('Hollowed Skull')
    const med = skull.tiers.findIndex(t => t.label === 'Med')
    expect(skull.tiers[med].text).toContain('-(30-20) ')
    expect(visceraItemText(skull, med)).toContain('-20(-30--20) ')
  })

  it('a search from it finds the whole range of every version', () => {
    let ranges = 0
    for (const v of TABLE.viscera) {
      v.tiers.forEach((t, i) => {
        const item = parseItem(visceraItemText(v, i))
        for (const { roll } of createExactStatFilters(item, item.statsByType, { searchStatRange: 0, mode: 'props' })) {
          if (!roll?.bounds) continue
          ranges += 1
          const where = `${v.name} ${t.label}: ${t.text}`
          if (typeof roll.min === 'number') expect(roll.min, where).toBeLessThanOrEqual(roll.bounds.min)
          if (typeof roll.max === 'number') expect(roll.max, where).toBeGreaterThanOrEqual(roll.bounds.max)
        }
      })
    }
    expect(ranges).toBeGreaterThan(200)
  })
})

describe('Viscera search', () => {
  it('finds by name, boss, zone, map and effect, names first', () => {
    expect(searchViscera(TABLE, 'scorched')[0].v.name).toBe('Scorched Arm')
    expect(searchViscera(TABLE, 'fire fury').map(h => h.v.name)).toContain('Scorched Arm')
    expect(searchViscera(TABLE, 'graveyard').map(h => h.v.name)).toContain("Skeletal Warrior's Leg")
    const ignite = searchViscera(TABLE, 'ignite', 20)
    expect(ignite.map(h => h.v.name)).toContain('Scorched Arm')
    expect(ignite.every(h => h.rank === 3)).toBe(true)
    expect(searchViscera(TABLE, 'ig')).toEqual([])
  })

  it('makes cards with every version and drop source', () => {
    const ctx = { price: () => 3, items: [], tools: new Set(), divine: null, now: 0, league: null } as unknown as LookupContext
    const [card] = visceraLookup(TABLE)('scorched arm', ctx)
    expect(card.group).toBe('Viscera')
    expect(card.sub).toBe('Upper Limb · Act 1')
    const rows = card.sections.flatMap(s => s.rows ?? [])
    expect(rows.find(r => r.label === 'High')?.value).toContain('Faster')
    expect(rows.find(r => r.label === 'Act 1')?.value).toBe('Fire Fury, The Coast')
    expect(rows.find(r => r.label === 'Slot')?.chaos).toBe(3)
    expect(visceraLookup(null)('scorched', ctx)).toEqual([])
  })
})

describe('campaign zone', () => {
  it("lists the zone's Viscera for its act only", () => {
    expect(visceraInZone(TABLE, 'The Lower Prison', 1).map(v => v.name)).toContain("Skeletal Warrior's Leg")
    expect(visceraInZone(TABLE, 'the lower prison ', 1).length).toBeGreaterThan(0)
    expect(visceraInZone(TABLE, 'The Lower Prison', 6).map(v => v.name)).not.toContain("Skeletal Warrior's Leg")
    expect(visceraInZone(TABLE, 'The Riverways', 6).length).toBe(3)
    expect(visceraInZone(TABLE, 'The Lower Prison', null)).toEqual([])
  })
})

describe('version prices', () => {
  it('names versions the way poe.ninja lists them', () => {
    const leg = get("Skeletal Warrior's Leg")
    expect([0, 1, 2].map(i => tierItemName(leg, i))).toEqual(["Lesser Skeletal Warrior's Leg", "Skeletal Warrior's Leg", "Greater Skeletal Warrior's Leg"])
    expect(tierItemName(get("Maven's Orrery"), 1)).toBe("Maven's Orrery")
  })

  it("picks the row whose effect reads like the version's", () => {
    const rows = [
      { variant: '#% chance to gain an Endurance Charge on Hit', chaos: 1 },
      { variant: '#% chance to gain a Power Charge on Hit', chaos: 9 }
    ]
    expect(pickPriceRow(rows, '(2-3)% chance to gain a Power Charge on Hit')?.chaos).toBe(9)
    expect(pickPriceRow(rows, 'Something else')).toBeNull()
    const one: Array<{ variant?: string, chaos: number }> = [{ chaos: 4 }]
    expect(pickPriceRow(one, 'anything')?.chaos).toBe(4)
    expect(pickPriceRow([], 'anything')).toBeNull()
  })
})

describe('zone you stand in', () => {
  it('finds a map boss by the map name the log gives', () => {
    const here = visceraHere(TABLE, 'Graveyard', null)
    expect(here.map(h => h.v.name)).toContain("Skeletal Warrior's Leg")
    expect(here.find(h => h.v.name === "Skeletal Warrior's Leg")?.boss).toBe('Champion of Frost')
  })

  it('finds a campaign boss by act and zone, not a map of that name', () => {
    expect(visceraHere(TABLE, 'The Lower Prison', 1).map(h => h.boss)).toContain('Chatters')
    expect(visceraHere(TABLE, 'Graveyard', 1)).toEqual([])
  })

  it('finds unique maps by the name the log gives', () => {
    expect(visceraHere(TABLE, 'Mao Kun', null).length).toBeGreaterThan(0)
    expect(visceraHere(TABLE, 'Hallowed Ground', null).length).toBeGreaterThan(0)
  })

  it('finds pinnacle arenas', () => {
    expect(visceraHere(TABLE, "The Maven's Crucible", null).map(h => h.v.name)).toContain("Maven's Orrery")
  })

  it('finds nothing in a zone without a Viscera boss', () => {
    expect(visceraHere(TABLE, 'Tower', null)).toEqual([])
    expect(visceraHere(TABLE, '', null)).toEqual([])
  })

  it('shows the dock icon only where a boss drops a Viscera, not in every map', () => {
    expect(wickermanIconShows(visceraHere(TABLE, 'Tropical Island', null))).toBe(true)
    expect(wickermanIconShows(visceraHere(TABLE, 'The Lower Prison', 1))).toBe(true)
    // A map the drop list doesn't name: no icon (it used to show, saying none is known).
    expect(wickermanIconShows(visceraHere(TABLE, 'Scriptorium', null))).toBe(false)
    expect(wickermanIconShows(visceraHere(TABLE, '', null))).toBe(false)
  })
})

describe('build script', () => {
  it('reads the literals without running them', () => {
    const src = 'x=1,function(){const i=(s,x,g)=>[["Low",s],["Med",x],["High",g]],k=[];function t(){}const h="Zone not confirmed",w="Nightmare";' +
      't("Test Arm","Arm","fire",i("(1-2)% a","(3-4)% a",`b\nc`),[2,"Boss",h,!1],[["Map Boss","Strand"],["N","Abyss",w,!1]]),' +
      't("Test Head","Head","chaos",[["Fixed","+1 to x","minion"]],null,[]),window.VISCERA=k}()'
    const out = readViscera(src)
    expect(out).toEqual([
      {
        name: 'Test Arm',
        slot: 'Upper Limb',
        cat: 'fire',
        tiers: [{ label: 'Low', text: '(1-2)% a' }, { label: 'Med', text: '(3-4)% a' }, { label: 'High', text: 'b\nc' }],
        act: { n: 2, boss: 'Boss', unsure: true },
        maps: [{ boss: 'Map Boss', map: 'Strand', kind: 'Map boss' }, { boss: 'N', map: 'Abyss', kind: 'Nightmare', unsure: true }]
      },
      { name: 'Test Head', slot: 'Head', cat: 'chaos', tiers: [{ label: 'Fixed', text: '+1 to x', cat: 'minion' }], maps: [] }
    ])
  })

  it('refuses code it does not know', () => {
    const src = 'function(){const i=(s,x,g)=>0,k=[];const h=alert(1);t("A","Arm","x",[],null,[]),window.VISCERA=k}()'
    expect(() => readViscera(src)).toThrow(/Unknown call alert/)
  })

  it('decodes unicode escapes', () => {
    const src = 'function(){const i=(s,x,g)=>0,k=[];const h=1;t("Caf\\u00e9 Arm","Arm","x",[],null,[]),window.VISCERA=k}()'
    expect(readViscera(src)[0].name).toBe('Café Arm')
  })
})

// A click on a version in the price check prices that version: the item text
// is rewritten to hold it, then parsed like any copy.
describe('Viscera: price another version', () => {
  beforeAll(loadGameData)

  const CORE = () => fixture('items/viscera-molten-core.txt')
  const implicit = (text: string) => {
    const item = parseItem(text)
    expect(item.info.refName).toBe('Molten Core')
    expect(item.unknownModifiers).toEqual([])
    return item.statsByType.find(s => s.type === ModifierType.Implicit)!
  }

  it("swaps Guy's Molten Core to the other versions", () => {
    const v = get('Molten Core')
    const held = heldTier(v, 'Molten Core', lines(CORE()))
    expect(label(v, held)).toBe('Med')

    const low = otherTierText(v, CORE(), held!, v.tiers.findIndex(t => t.label === 'Low'))!
    expect(low).toContain('Lesser Molten Core')
    expect(low).toContain('+14(14-18)% to Fire Resistance')
    expect(implicit(low).stat.ref).toBe('+#% to Fire Resistance')
    expect(implicit(low).sources[0].contributes?.value).toBe(14)
    expect(label(v, heldTier(v, 'Lesser Molten Core', lines(low)))).toBe('Low')

    const high = otherTierText(v, CORE(), held!, v.tiers.findIndex(t => t.label === 'High'))!
    expect(high).toContain('Greater Molten Core')
    expect(high).not.toContain('to Fire Resistance\n')
    expect(implicit(high).stat.ref).toBe('+#% to maximum Fire Resistance')
    expect(label(v, heldTier(v, 'Greater Molten Core', lines(high)))).toBe('High')
  })

  it('writes a plain copy without ranges', () => {
    const v = get("Skeletal Warrior's Leg")
    const text = fixture('items/viscera-lesser-skeletal-leg.txt')
    const held = heldTier(v, "Lesser Skeletal Warrior's Leg", lines(text))!
    const med = v.tiers.findIndex(t => t.label === 'Med')
    const out = otherTierText(v, text, held, med)!
    expect(out).toContain(`\n${v.name}\n`)
    expect(out).not.toMatch(/\d\(/)
    expect(label(v, heldTier(v, v.name, lines(out)))).toBe('Med')
  })

  it("gives up when the item's lines don't show its version", () => {
    const v = get('Molten Core')
    expect(otherTierText(v, CORE().replace('Fire', 'Cold'), 1, 2)).toBeNull()
  })
})

// Coven Queen's Crown (the Coven Queen's own drop) was missing from the table:
// no versions, no "dropped by" and no price in the Wickerman window or the
// Ctrl+Space card. poe.ninja (Covens, 2026-12-20) prices it by version.
describe("Coven Queen's Crown", () => {
  const ROWS = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../testing/fixtures/ninja-mod-keyed/covens-rows.json'), 'utf8'))
    .blocks.flatMap((b: { lines: Array<{ name: string, variant?: string, chaos: number }> }) => b.lines)
    .filter((r: { name: string }) => r.name === "Coven Queen's Crown")

  it('is in the table, with its four versions and the Coven Queen', () => {
    const v = TABLE.byName.get("coven queen's crown")
    expect(v?.slot).toBe('Head')
    expect(v?.tiers.map(t => t.label)).toEqual(['Dweller', 'Kuduku', 'Brutus', 'Rhys'])
    expect(v?.maps[0].boss).toBe('The Coven Queen, Tenebria')
  })

  it('each version takes its own poe.ninja row', () => {
    const v = TABLE.byName.get("coven queen's crown")!
    const price = (i: number) => (pickPriceRow(ROWS, v.tiers[i].text) as { chaos?: number } | null)?.chaos ?? null
    expect([0, 1, 2, 3].map(price)).toEqual([234.4, 7032, 5860, 34.8])
  })
})

describe('build script, renamed helpers', () => {
  it('reads the block when the minifier renames its helpers', () => {
    const src = 'function(){const n=(x,p,m)=>[["Low",x],["Med",p],["High",m]],v=[];function q(x,p,m,f,C,A){v.push({})}const b="Zone not confirmed",k="Pinnacle";' +
      'q("Test Arm","Arm","fire",n("a","b","c"),[2,"Boss",b],[]),' +
      'q("Test Crown","Head","life",[["Dweller","x","attack"],["Brutus","y"]],null,[["Queen","Coven Queen encounter",k]]),window.VISCERA=v}()'
    const out = readViscera(src)
    expect(out.map(v => v.name)).toEqual(['Test Arm', 'Test Crown'])
    expect(out[0].tiers.map((t: { label: string }) => t.label)).toEqual(['Low', 'Med', 'High'])
    expect(out[1].maps).toEqual([{ boss: 'Queen', map: 'Coven Queen encounter', kind: 'Pinnacle' }])
  })
})
