// The Timeless jewel seed finder's own calculation (megalo/timeless). Expected
// results are Path of Building's published tables; the whole tables were
// compared by hand when the data was built (scratch/seed-finder/full.mjs).
import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { JEWEL_IDS, Timeless } from '@/web/woke/megalo/timeless/engine'
import type { JewelId, TimelessFile } from '@/web/woke/megalo/timeless/engine'
import { rank, rollPart, rolledLines, scan, seededTypes, statOptions } from '@/web/woke/megalo/timeless/find'
import { ABYSS, TIMELESS } from '@/web/woke/related-family/conquest'
import { pricesFrom, readSeed, seedQuery, seedsPerSearch } from '@/web/woke/megalo/timeless/query'

const data = join(__dirname, '../../public/data')
const t = new Timeless(JSON.parse(readFileSync(join(data, 'tree/timeless.json'), 'utf8')) as TimelessFile)
const tree = JSON.parse(readFileSync(join(data, 'tree/passive-tree.json'), 'utf8')) as { nodes: Array<[number, number, number, string, string]> }
const idOf = (name: string) => tree.nodes.find(n => n[4] === name)![0]

const DEFLECTION = idOf('Deflection')
const SAVAGERY = idOf('Savagery')
const SOCKET = 26725
const [, sx, sy] = tree.nodes.find(n => n[0] === SOCKET)!
const ring = tree.nodes.filter(n => n[0] < 0x10000 && Math.hypot(n[1] - sx, n[2] - sy) < 1800).map(n => n[0])

const said = (jewel: JewelId, node: number, seed: number) => {
  const r = t.result(jewel, node, seed)!
  return [...(r.skill ? [r.skill, ...r.adds] : r.adds)].flatMap(rolledLines)
}
const option = (jewel: JewelId, line: RegExp) => statOptions(t, jewel).find(o => o.lines.some(l => line.test(l)))!

describe('what a seed does to a passive', () => {
  it('is what Path of Building has for it', () => {
    expect(said('karui', DEFLECTION, 15191)).toEqual(['20% increased Armour'])
    expect(said('karui', SAVAGERY, 15191)).toEqual(['5% chance to deal Double Damage'])
    expect(said('vaal', DEFLECTION, 4321)).toEqual(['8% Chance to Block Spell Damage', '22% increased Defences from Equipped Shield'])
    expect(said('templar', SAVAGERY, 5000)).toEqual(['+1 to Minimum Endurance Charges while you have at least 150 Devotion'])
    // Elegant Hubris counts in twenties: the number on the jewel is the seed asked for.
    expect(said('eternal', SAVAGERY, 100000)).toEqual(['+50% to Lightning Resistance'])
    expect(said('kalguur', SAVAGERY, 777)).toEqual(['30% increased Damage while you have Unbroken Ward', '15% faster Restoration of Ward'])
  })

  it('an Abyss seed picks its own passives, the same ones for each of the four jewels', () => {
    expect(t.spread(54127, 100).slice(0, 5)).toEqual([11859, 4833, 37584, 49971, 23066])
    expect(t.spread(54127, 101)).not.toEqual(t.spread(54127, 100))
  })
})

describe('the stats to pick from', () => {
  it('lists each stat once, with its text, for every jewel', () => {
    for (const jewel of JEWEL_IDS) {
      const list = statOptions(t, jewel)
      expect(list.length, jewel).toBeGreaterThan(14)
      expect(new Set(list.map(o => o.key)).size, jewel).toBe(list.length)
      expect(list.every(o => o.lines.every(Boolean)), jewel).toBe(true)
    }
  })

  it("leaves out what a jewel gives whatever its seed: Lethal Pride's small passives", () => {
    expect(seededTypes(t, 'karui')).toEqual([3])
    expect(statOptions(t, 'karui').some(o => /^\+[24] to Strength$/.test(o.lines[0]))).toBe(false)
    expect(seededTypes(t, 'vaal')).toEqual([1, 2, 3])
  })

  it('fills in every roll, whichever way round or in what unit the text has it', () => {
    for (const jewel of JEWEL_IDS) {
      for (const which of ['skills', 'adds'] as const) {
        for (const type of [1, 2, 3] as const) {
          for (const row of t.pool(which, jewel, type).rows) {
            const lines = rolledLines({ row, rolls: row.stats.map(s => s[2]) })
            expect(lines.join(), row.id).not.toMatch(/\([\d.]+-/)
          }
        }
      }
    }
    const rowWith = (id: string) => JEWEL_IDS.flatMap(j => (['skills', 'adds'] as const).flatMap(which => ([1, 2, 3] as const).flatMap(type => t.pool(which, j, type).rows))).find(r => r.id === id)!
    // Held per minute, shown per second.
    const regen = rowWith('abyss_hypnotic_notable_8')
    expect(rolledLines({ row: regen, rolls: [120] })).toEqual(['Regenerate 2 Mana per second'])
    // Held as -20 to -15: the bigger one is the better roll.
    const blind = rowWith('abyss_searching_notable_26')
    expect(rolledLines({ row: blind, rolls: [-18] })).toEqual(['Enemies Blinded by you have 18% reduced Critical Strike Chance'])
    expect(rollPart({ row: blind, rolls: [-20] })).toBe(1)
    expect(rollPart({ row: blind, rolls: [-15] })).toBe(0.75)
  })
})

describe('ranking the seeds', () => {
  const double = option('karui', /Double Damage/).key
  const strength = option('karui', /\+20 to Strength/).key
  const found = scan(t, { jewel: 'karui', socket: SOCKET, nodes: ring, keys: [double, strength] })

  it('adds up what each passive is worth, best first', async () => {
    const r = rank('karui', (await found)!, [{ weight: 100 }, { weight: 50 }], 15191)
    expect(r.seeds.slice(0, 3).map(s => [s.seed, s.score])).toEqual([[16338, 650], [17960, 650], [10686, 600]])
    expect(r.seeds[0].hits.filter(h => h.want === 0)).toHaveLength(5)
    expect(r.seeds[0].hits.filter(h => h.want === 1)).toHaveLength(3)
    expect(r.mine!.seed).toMatchObject({ seed: 15191, score: 100 })
    // Seeds that score the same share a rank.
    expect(r.seeds.slice(0, r.mine!.rank! - 1).every(s => s.score > 100)).toBe(true)
    expect(r.seeds[r.mine!.rank! - 1].score).toBe(100)
  })

  it('a must leaves out seeds without the stat; yours keeps its own score, unranked', async () => {
    const r = rank('karui', (await found)!, [{ weight: 100, must: true }, { weight: 50 }], 15191)
    expect(r.seeds.length).toBeGreaterThan(0)
    expect(r.seeds.every(s => s.hits.some(h => h.want === 0))).toBe(true)
    expect(r.mine).toMatchObject({ rank: null, seed: { seed: 15191, score: 100 } })
    expect(r.mine!.seed.hits).toHaveLength(2)
  })

  it('counts a low roll for less', async () => {
    const fire = option('vaal', /increased Fire Damage/).key
    const got = (await scan(t, { jewel: 'vaal', socket: SOCKET, nodes: ring.slice(0, 40), keys: [fire] }))!
    const hits = [...got.values()].flat()
    expect(hits.length).toBeGreaterThan(0)
    for (const h of hits.filter(h => h.lines.length === 1)) expect(h.part).toBeCloseTo(Number(/\d+/.exec(h.lines[0])![0]) / 12, 5)
  })

  it('stops when the answer is no longer wanted', async () => {
    expect(await scan(t, { jewel: 'vaal', socket: SOCKET, nodes: ring, keys: [option('vaal', /Fire Damage/).key] }, () => false)).toBeNull()
  })
})

describe('the trade search', () => {
  it('asks for each seed under its conqueror, and takes 30 at once', () => {
    expect(seedsPerSearch(['kaom'])).toBe(30)
    expect(seedsPerSearch(['kaom', 'rakiata', 'akoya'])).toBe(10)
    expect(seedQuery({ jewel: 'karui', conquerors: ['kaom'], seeds: [16338, 17960], maxDiv: 5 })).toEqual({
      name: 'Lethal Pride',
      type: 'Timeless Jewel',
      stats: [{ type: 'count', value: { min: 1 }, filters: [16338, 17960].map(n => ({ id: 'explicit.pseudo_timeless_jewel_kaom', value: { min: n, max: n }, disabled: false })) }],
      filters: { trade_filters: { filters: { price: { max: 5, option: 'divine' } } } }
    })
    expect(seedQuery({ jewel: 'tecrod', conquerors: ['tecrod'], seeds: [300] }).type).toBe('Murderous Eye Jewel')
  })

  it("reads the seed off a jewel's own lines", () => {
    expect(readSeed(['Commanded leadership over 15191 warriors under Kaom', 'Historic'], 'karui')).toBe(15191)
    expect(readSeed(['Commissioned 41720 coins to commemorate Caspiro'], 'eternal')).toBe(41720)
    expect(readSeed(['Subjugating 300 souls in the thrall of Tecrod'], 'tecrod')).toBe(300)
    expect(readSeed(['Historic'], 'karui')).toBeNull()
  })

  it('a seed with no listing is not for sale only when every listing was read', () => {
    const read = [{ seed: 16338, amount: 40, currency: 'chaos' }, { seed: 16338, amount: 90, currency: 'chaos' }]
    expect(pricesFrom([16338, 17960], read, true)).toEqual(new Map<number, unknown>([[16338, { state: 'listed', amount: 40, currency: 'chaos' }], [17960, { state: 'none' }]]))
    expect(pricesFrom([17960], read, false).get(17960)).toEqual({ state: 'dear', over: { amount: 90, currency: 'chaos' } })
  })
})

describe('the pictures', () => {
  const file = JSON.parse(readFileSync(join(data, 'tree/timeless.json'), 'utf8')) as TimelessFile
  const picture = (n: number | undefined) => join(__dirname, '../../public/images/timeless', `${file.art![n!]}.png`)
  it('every stat you can pick and every conqueror\'s keystone has one', () => {
    for (const jewel of JEWEL_IDS) for (const o of statOptions(t, jewel)) expect(existsSync(picture(o.icon)), `${jewel}: ${o.lines.join()}`).toBe(true)
    for (const l of [...Object.values(TIMELESS).flat(), ...ABYSS]) if (l.keystone && l.name !== 'Zorath') expect(existsSync(picture(file.keystones![l.keystone.name])), l.keystone.name).toBe(true)
  })
  it('is the right one', () => {
    const stat = (id: string) => file.art![[...file.skills, ...file.adds].find(r => r.stats.length === 1 && file.stats[r.stats[0][0]] === id)!.icon!]
    expect(stat('base_strength')).toBe('plusstrength')
    expect(stat('maximum_life_+%')).toBe('life1')
    expect(stat('chance_to_deal_double_damage_%')).toBe('2handeddamage')
    // Most passives with these are about cast speed and mana too.
    expect(stat('base_poison_damage_+%')).toBe('poison')
    expect(stat('minions_chance_to_poison_on_hit_%')).toBe('poison')
    expect(stat('base_spell_block_%')).toMatch(/block/)
    expect(file.art![file.keystones!['Strength of Blood']]).toBe('strengthofblood')
    expect(file.art![file.keystones!['Divine Flesh']]).toBe('divineflesh')
  })
  it('none is left over', () => {
    expect(readdirSync(join(__dirname, '../../public/images/timeless')).sort()).toEqual(file.art!.map(a => `${a}.png`).sort())
  })
})
