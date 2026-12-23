// The Timeless jewel seed finder's own calculation (megalo/timeless). Expected
// results are Path of Building's published tables; the whole tables were
// compared by hand when the data was built (scratch/seed-finder/full.mjs).
import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { JEWELS, JEWEL_IDS, Timeless } from '@/web/woke/megalo/timeless/engine'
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
        for (const type of [1, 2, 3, 5] as const) {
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

describe("Zorath's jewel", () => {
  const file = JSON.parse(readFileSync(join(data, 'tree/timeless.json'), 'utf8')) as TimelessFile
  const links = new Map(file.nodes.map(n => [n[0], n[3]]))
  const full = JSON.parse(readFileSync(join(data, 'tree/passive-tree.json'), 'utf8')) as { nodes: Array<[number, number, number, string, string, string[], number[]]> }
  const starts = new Map(full.nodes.filter(n => n[3] === 'start').map(n => [n[0], new Set(n[6])]))
  for (const n of full.nodes) for (const to of n[6]) starts.get(to)?.add(n[0])
  const [, shadow, , notables] = file.asc!.find(a => a[0] === 'Assassin')!
  const OPPORTUNISTIC = idOf('Opportunistic')
  // The shortest way over the whole tree from a socket to the Shadow's start.
  const from = new Map([[SOCKET, 0]])
  const ascendancy = new Set(full.nodes.filter(n => t.ascendancy([n[0]])).map(n => n[0]))
  for (const id of from.keys()) for (const n of links.get(id)!) if (!from.has(n) && !ascendancy.has(n)) from.set(n, id)
  const way = [...starts.get(shadow)!].filter(id => from.has(id)).map(id => {
    const out = [id]
    while (out[out.length - 1] !== SOCKET) out.push(from.get(out[out.length - 1])!)
    return out
  }).sort((a, b) => a.length - b.length)[0].slice(0, -1)

  it('changes one ascendancy notable, picked as the game does', () => {
    // Seen in game: Path of Building's issue 10584.
    expect(t.ascendancyPick('Assassin', 6696)).toBe(OPPORTUNISTIC)
    expect(t.result('zorath', OPPORTUNISTIC, 6696)!.skill!.row.name).toBe('From Below')
    // Path of Building's table.
    const names = (asc: string) => [100, 101, 8000].map(seed => tree.nodes.find(n => n[0] === t.ascendancyPick(asc, seed))![4])
    expect(names('Juggernaut')).toEqual(['Unbreakable', 'Unbreakable', 'Unbreakable'])
    expect(names('Deadeye')).toEqual(['Occupying Force', 'Focal Point', 'Gathering Winds'])
    expect(names('Saboteur')).toEqual(['Chain Reaction', 'Born in the Shadows', 'Born in the Shadows'])
    expect(names('Luminary')).toEqual(['Noble Blood', 'Noble Blood', 'Noble Blood'])
    // Its notables all give a choice or a point.
    expect(t.ascendancyPick('Ascendant', 100)).toBeNull()
  })

  it('leaves ascendancy notables alone on every other jewel', () => {
    for (const jewel of JEWEL_IDS) if (jewel !== 'zorath') expect(t.result(jewel, OPPORTUNISTIC, JEWELS[jewel].min), jewel).toBeNull()
  })

  it("follows the build's own passives to its class's start", () => {
    const taken = new Set([SOCKET, ...way, notables[0], DEFLECTION])
    expect(t.ascendancy(taken)).toBe('Assassin')
    expect(t.ascendancy([...way, SOCKET, DEFLECTION])).toBeNull()
    const got = t.path(SOCKET, taken, starts)!
    expect(got.way).toHaveLength(way.length)
    expect(got.way.every(id => taken.has(id))).toBe(true)
    expect(got.tie).toBe(false)
    // Every passive taken: the same length, and it says when there's more than one such way.
    const all = t.path(SOCKET, new Set([...full.nodes.map(n => n[0]).filter(id => !ascendancy.has(id)), notables[0]]), starts)!
    expect(all.way).toHaveLength(way.length)
    expect(all.tie).toBe(true)
  })

  // A tree of its own: socket 1, start 9 beside 4 and 5, start 8 beside 2.
  const small = (links: Array<[number, number]>, asc: TimelessFile['asc'] = []) => {
    const ids = [...new Set(links.flat())]
    return new Timeless({ ...file, asc, nodes: ids.map(id => [id, id === 6 || id === 7 ? 0 : 2, 5, links.flatMap(([a, b]) => a === id ? [b] : b === id ? [a] : [])]) } as TimelessFile)
  }
  const near = new Map([[9, new Set([4, 5])], [8, new Set([2])]])

  it('says when two ways are as short, whether they meet again or not', () => {
    const go = (links: Array<[number, number]>) => small(links).path(1, new Set([1, 2, 3, 4, 5, 9]), near)
    expect(go([[1, 2], [2, 4]])).toEqual({ way: [4, 2], tie: false })
    expect(go([[1, 2], [1, 3], [2, 4], [3, 4]])).toMatchObject({ tie: true })
    expect(go([[1, 2], [2, 4], [2, 5]])).toMatchObject({ tie: true })
  })

  it("goes to the build's own class, not the nearest start", () => {
    const t = small([[1, 2], [2, 3], [3, 4]])
    expect(t.path(1, new Set([1, 2, 3, 4, 9]), near)!.way).toEqual([4, 3, 2])
    // A character's passives leave the start out: its class says which.
    expect(t.path(1, new Set([1, 2, 3, 4]), near, 9)!.way).toEqual([4, 3, 2])
    expect(t.path(1, new Set([1, 2, 3, 4]), near)!.way).toEqual([2])
  })

  it("never goes through the ascendancy, as an Ascendant's Path of the… would", () => {
    const t = small([[1, 2], [2, 3], [3, 4], [6, 7], [7, 1], [7, 4]], [['X', 9, 6, []]])
    expect(t.ascendancy([7])).toBe('X')
    expect(t.hasPicks('X')).toBe(false)
    expect(t.path(1, new Set([1, 2, 3, 4, 6, 7]), near)!.way).toEqual([4, 3, 2])
  })

  it('counts the ascendancy notable only when the build takes it', async () => {
    const below = statOptions(t, 'zorath').find(o => o.name === 'From Below')!
    expect(below.types).toEqual([5])
    const ask = { jewel: 'zorath' as const, socket: SOCKET, keys: [below.key], ascendancy: 'Assassin' }
    const got = (await scan(t, { ...ask, nodes: [...way, OPPORTUNISTIC] }))!
    expect(got.get(6696 - 100)!.map(h => h.node)).toEqual([OPPORTUNISTIC])
    expect((await scan(t, { ...ask, nodes: way }))!.size).toBe(0)
    // Seeds that leave it alone: none of them gives the stat.
    expect(rank('zorath', got, [{ weight: 100 }], 6696, seed => t.ascendancyPick('Assassin', seed) !== OPPORTUNISTIC)).toMatchObject({ seeds: [], mine: { rank: null, seed: { score: 100 } } })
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

  it('counts a small passive\'s roll for less than a notable\'s bigger one', async () => {
    const life = statOptions(t, 'zorath').find(o => /to maximum Life$/.test(o.lines[0]) && o.types.length > 1)!
    expect(life.lines).toEqual(['+(9-30) to maximum Life'])
    const got = (await scan(t, { jewel: 'zorath', socket: SOCKET, nodes: ring, keys: [life.key] }))!
    const hits = [...got.values()].flat().filter(h => h.lines.length === 1)
    expect(hits.length).toBeGreaterThan(0)
    for (const h of hits) expect(h.part).toBeCloseTo(Number(/\d+/.exec(h.lines[0])![0]) / 30, 5)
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
    expect(readSeed(['Binding 6696 souls to phylacteries to sustain Zorath'], 'zorath')).toBe(6696)
    expect(seedQuery({ jewel: 'zorath', conquerors: ['zorath'], seeds: [6696] })).toMatchObject({ name: 'Reclaimed Malevolence', type: 'Assembled Eye Jewel', stats: [{ filters: [{ id: 'explicit.pseudo_timeless_jewel_zorath' }] }] })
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
  it('every ascendancy notable a seed can change has its own', () => {
    for (const [name, , , ids, art] of file.asc!) {
      expect(art, name).toHaveLength(ids.length)
      for (const n of art!) expect(existsSync(picture(n)), name).toBe(true)
    }
    const [, , , ids, art] = file.asc!.find(a => a[0] === 'Assassin')!
    expect(file.art![art![ids.indexOf(idOf('Opportunistic'))]]).toBe('assassinate')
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
