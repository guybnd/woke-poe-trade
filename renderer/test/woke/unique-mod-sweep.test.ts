// Every unique mod line in the game's files, PoE 1 and PoE 2, read the way a
// price check reads it (The Wanderer showed four "Not recognized modifier"
// lines, found one unique at a time). A line the parser can't read is fine
// only when the trade site has no explicit stat for it: the price check then
// shows it as a plain "no trade filter" line (UnknownModifier.vue, plain on a
// unique). A line the trade site lists fails here.
//
// The lines come from the game's own tables (scripts/build-unique-mod-lines.mjs
// writes testing/fixtures/unique-mod-lines, with the trade site's explicit
// stats they were checked against). After a patch: rerun that script and the
// data refresh (refresh-poe2-data.mjs, refresh-poe1-stats.mjs), then this.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { parseClipboard } from '@/parser'
import { noTradeKey, type NoTradeFile } from '@/web/price-check/filters/unique-no-trade'

vi.mock('@/web/Config', () => ({ AppConfig: () => ({ leagueId: 'Mercenaries', woke: { poe2: { leagueId: 'Conquerors of Wraeclast' } } }) }))

const DIR = path.resolve(__dirname, '../../../testing/fixtures/unique-mod-lines')
const read = <T>(f: string): T => JSON.parse(fs.readFileSync(path.join(DIR, f), 'utf8'))
// The shipped lists of unique lines with no trade stat (unique-no-trade.ts):
// only these show plain. WRITE_UNIQUE_NO_TRADE=1 rewrites them from this sweep.
const NO_TRADE = {
  poe1: path.resolve(__dirname, '../../public/data/unique-no-trade.json'),
  poe2: path.resolve(__dirname, '../../public/data/poe2/unique-no-trade.json')
}
const STATS = {
  poe1: path.resolve(__dirname, '../../public/data/en/stats.ndjson'),
  poe2: path.resolve(__dirname, '../../public/data/poe2/en/stats.ndjson')
}

// A rolled line as the advanced copy (Ctrl+Alt+C) shows it: "(15-30)% x" -> "22(15-30)% x".
export function asCopied (line: string): string {
  return line.replace(/(\+?)\((-?[\d.]+)-(-?[\d.]+)\)/g, (_, sign: string, a: string, b: string) => {
    const dec = a.includes('.') || b.includes('.')
    const mid = (Number(a) + Number(b)) / 2
    const v = dec ? Math.round(mid * 10) / 10 : Math.round(mid)
    return `${v >= 0 ? sign : ''}${v}(${a}-${b})`
  })
}

// Bases of each kind of item a unique can be: a local stat ("Adds # to # Fire
// Damage" on a weapon) reads only on its own kind. A mod is read once per base
// until one reads it all.
const BASES = {
  poe2: ['Leather Vest', 'Crystal Focus', 'Stellar Amulet', 'Amethyst Ring', 'Fine Belt', 'Broadsword', 'Adherent Bow', 'Ashen Staff',
    'Emerald', 'Amethyst Charm', 'Colossal Life Flask', 'Aegis Buckler', 'Blunt Quiver', 'Acrid Wand', 'Aegis Quarterstaff',
    'Alloy Crossbow', 'Akoyan Spear', 'Alpha Talisman', 'Aged Tower Shield', 'Adorned Gloves', 'Ancient Visor', 'Ancient Leggings'],
  poe1: ['Vaal Regalia', 'Onyx Amulet', 'Iron Ring', 'Leather Belt', 'Rusted Sword', 'Short Bow', 'Gnarled Branch', 'Cobalt Jewel',
    'Large Cluster Jewel', 'Divine Life Flask', 'Granite Flask', 'Splintered Tower Shield', 'Serrated Arrow Quiver', 'Driftwood Wand',
    'Iron Hat', 'Iron Gauntlets', 'Iron Greaves', 'Murderous Eye Jewel', 'Driftwood Sceptre', 'Glass Shank', 'Rusted Hatchet',
    'Driftwood Club', 'Crude Bow', 'Stone Axe', 'Corroded Blade', 'Nailed Fist']
}

function deadLines (base: string, lines: string[]): string[] {
  const text = ['Item Class: Unique', 'Rarity: Rare', 'Sweep Thing', base, '--------', 'Item Level: 80', '--------',
    '{ Unique Modifier }', ...lines.map(asCopied)].join('\n')
  const res = parseClipboard(text)
  if (res.isErr()) return [`PARSE ERROR ${res.error}`]
  return res.value.unknownModifiers.map(m => m.text)
}

// The trade site's explicit texts, as our matchers write them.
function tradeIndex (entries: Array<[string, string]>): Map<string, string> {
  const norm = (s: string) => s.replace(/ \((Local|Global|Shields|Staves|Maps|Jewel|Charms?|Flasks?|Implicit)\)$/, '').replace(/\+#/g, '#')
  return new Map(entries.map(([id, text]) => [norm(text), id]))
}

// The trade stat a line we couldn't read would have: its numbers as # in
// every combination, as the parser tries them.
function tradeStatFor (line: string, index: Map<string, string>): string | undefined {
  const nums = [...line.matchAll(/[+-]?\d+(?:\.\d+)?(?:\([^)]*\))?/g)]
  if (nums.length > 6) return undefined
  for (let mask = 0; mask < (1 << nums.length); mask++) {
    let i = 0
    const s = line.replace(/[+-]?\d+(?:\.\d+)?(?:\([^)]*\))?/g, m => ((mask >> i++) & 1) ? '#' : m.replace(/\(.*$/, ''))
    // Case kept: "50% chance to cause Bleeding" (a dagger's own stat) is not the
    // trade site's "#% chance to Cause Bleeding" (another stat, another id).
    const t = s.replace(/\+#/g, '#')
    // "1% reduced Experience gained per 5 Player levels" is the site's "#% increased ...".
    const hit = index.get(t) ?? index.get(t.replace(/ reduced /, ' increased ')) ?? index.get(t.replace(/ less /, ' more '))
    if (hit) return hit
    // The site's "-# seconds to ...": the minus stays outside the number.
    const minus = index.get(line.replace(/-\d+(?:\.\d+)?(?:\([^)]*\))?/, '-#'))
    if (minus) return minus
  }
  return undefined
}

for (const game of ['poe2', 'poe1'] as const) {
  describe(`${game} unique mod lines`, () => {
    beforeAll(async () => {
      Data.useGameData(game)
      await Data.init()
    })
    afterAll(() => { Data.useGameData('poe1') })

    it('reads every line the trade site has a stat for', () => {
      const mods = read<Array<{ id: string, lines: string[] }>>(`${game}.json`)
      const index = tradeIndex(read(`trade-${game}.json`))
      for (const base of BASES[game]) expect(Data.ITEM_BY_REF('ITEM', base), base).toBeTruthy()

      const dead = new Map<string, string>()
      const missed: string[] = []
      let lines = 0
      for (const mod of mods) {
        lines += mod.lines.length
        let best: string[] | undefined
        for (const base of BASES[game]) {
          const d = deadLines(base, mod.lines)
          if (!best || d.length < best.length) best = d
          if (!d.length) break
        }
        // A stat worded over two lines (Andvarius's "#% increased Rarity of Items
        // found\nYour other Modifiers ... do not apply") must read as that stat:
        // one of its lines left over means its first line took another stat.
        for (const entry of mod.lines.filter(l => l.includes('\n'))) {
          const copied = entry.split('\n').map(l => asCopied(l).trimEnd())
          if (!copied.some(l => best!.includes(l))) continue
          const trade = tradeStatFor(copied.join('\n'), index)
          if (trade) missed.push(`${mod.id}: ${copied.join(' / ')}  (trade: ${trade}, read as separate lines)`)
        }
        for (const line of best!) {
          dead.set(line, mod.id)
          const trade = tradeStatFor(line, index)
          if (line.startsWith('PARSE ERROR') || trade) missed.push(`${mod.id}: ${line}${trade ? `  (trade: ${trade})` : ''}`)
        }
      }
      console.log(`${game}: ${mods.length} unique mods, ${lines} lines; ${dead.size} distinct lines have no trade stat (shown plain)`)
      expect(missed).toEqual([])
      // Bug hunt 13 Dec: only the lines found here show plain in the price
      // check, so the shipped list must be this sweep's.
      const keys = [...new Set([...dead.keys()].filter(l => !l.startsWith('PARSE ERROR')).map(noTradeKey))].sort()
      if (process.env.WRITE_UNIQUE_NO_TRADE) {
        const file: NoTradeFile = { built: 'test/woke/unique-mod-sweep.test.ts (WRITE_UNIQUE_NO_TRADE=1) from testing/fixtures/unique-mod-lines', lines: keys }
        fs.writeFileSync(NO_TRADE[game], '{\n  "built": ' + JSON.stringify(file.built) + ',\n  "lines": [\n' + keys.map(k => '    ' + JSON.stringify(k)).join(',\n') + '\n  ]\n}\n')
      }
      const shipped = (JSON.parse(fs.readFileSync(NO_TRADE[game], 'utf8')) as NoTradeFile).lines
      expect(keys.filter(k => !shipped.includes(k)), 'rerun with WRITE_UNIQUE_NO_TRADE=1').toEqual([])
      // One the trade site has listed since reads as its stat and never gets to
      // the list: harmless until the next rewrite. Only a stat of its very
      // words will do: read as another stat, it's a wrong match.
      const own = new Set(fs.readFileSync(STATS[game], 'utf8').split(/\r?\n/).filter(Boolean)
        .flatMap(l => (JSON.parse(l) as { matchers?: Array<{ string: string }> }).matchers ?? []).map(m => noTradeKey(m.string)))
      expect(shipped.filter(k => !keys.includes(k) && !own.has(k)), 'rerun with WRITE_UNIQUE_NO_TRADE=1').toEqual([])
      // The sweep reads the lines it should: a broken fixture or reader would
      // leave most of them unread and still list nothing above.
      expect(dead.size / lines).toBeLessThan(0.1)
    }, 300_000)
  })
}

// Guy's screenshot: The Wanderer's four lines read as "Not recognized
// modifier". Copied as the game copies it, " — Unscalable Value" and all.
const WANDERER = `Item Class: Body Armours
Rarity: Unique
The Wanderer
Leather Vest
--------
Quality: +20% (augmented)
Evasion Rating: 36 (augmented)
--------
Requires: Level 8
--------
Item Level: 80
--------
{ Unique Modifier }
+138(100-150) to Ailment Threshold
{ Unique Modifier }
1% reduced Experience gained per 5 Player levels
{ Unique Modifier }
Ignore all Movement Penalties from Armour — Unscalable Value
{ Unique Modifier }
You cannot increase the Rarity of Items found — Unscalable Value
{ Unique Modifier }
Wayfarer — Unscalable Value
--------
Some go to find themselves. Others, to lose themselves.`

const VIS_MORTIS = `Item Class: Body Armours
Rarity: Unique
Vis Mortis
Necromancer Silks
--------
Energy Shield: 300 (augmented)
--------
Item Level: 84
--------
{ Unique Modifier — Minion }
Minions gain Unholy Might for 10 seconds on Kill
--------
Necromancy demands sacrifice.`

const ANDVARIUS = `Item Class: Rings
Rarity: Unique
Andvarius
Gold Ring
--------
Item Level: 80
--------
{ Unique Modifier }
60(50-70)% increased Rarity of Items found
Your other Modifiers to Rarity of Items found do not apply
{ Unique Modifier }
-25(-30--20)% to all Elemental Resistances`

// Guy's screenshot: Greentusk's Parried lines read as "Not recognized
// modifier". The game's wording breaks onto new lines with a space after each
// break, which the stat data kept; the guard also skipped its mod, named
// GreentuskUnique rather than Unique... . Read with and without that space.
const greentusk = (indent: string) => `Item Class: One Hand Swords
Rarity: Unique
Greentusk
Sanctuary Sword
--------
Item Level: 80
--------
{ Unique Modifier }
Engage applies Parried on Hit while in Off-hand
${indent}Hits do not remove the Parried Debuff while in your Main Hand
${indent}All Hits count as Consuming the Parried Debuff while in your Main Hand`

describe('real copies', () => {
  afterAll(() => { Data.useGameData('poe1') })

  it('PoE 2: The Wanderer reads all five lines, with their trade stats', async () => {
    Data.useGameData('poe2')
    await Data.init()
    const res = parseClipboard(WANDERER)
    if (res.isErr()) throw new Error(res.error)
    const item = res.value
    expect(item.unknownModifiers).toEqual([])
    const ids = item.statsByType.flatMap(s => s.stat.trade.ids.explicit ?? [])
    expect(ids).toEqual(expect.arrayContaining(['explicit.stat_1488650448', 'explicit.stat_1465017524', 'explicit.stat_1311723478',
      'explicit.stat_993866933', 'explicit.stat_2796170852']))
    // "1% reduced" is -1 of the site's "#% increased".
    expect(item.statsByType.find(s => s.stat.trade.ids.explicit?.includes('explicit.stat_1465017524'))!.sources[0].contributes!.value).toBe(-1)
  })

  it('PoE 2: Andvarius reads its two rarity lines as one stat, not plain rarity plus a leftover', async () => {
    Data.useGameData('poe2')
    await Data.init()
    const res = parseClipboard(ANDVARIUS)
    if (res.isErr()) throw new Error(res.error)
    expect(res.value.unknownModifiers).toEqual([])
    const ids = res.value.statsByType.flatMap(s => s.stat.trade.ids.explicit ?? [])
    expect(ids).toContain('explicit.stat_2261942307')
    expect(ids).not.toContain('explicit.stat_3917489142')
  })

  it.each([['as shown', ''], ['with the break\'s space', ' ']])('PoE 2: Greentusk reads its three Parried lines as one stat (%s)', async (_, indent) => {
    Data.useGameData('poe2')
    await Data.init()
    const res = parseClipboard(greentusk(indent))
    if (res.isErr()) throw new Error(res.error)
    expect(res.value.unknownModifiers).toEqual([])
    expect(res.value.statsByType.flatMap(s => s.stat.trade.ids.explicit ?? [])).toContain('explicit.stat_1811098987')
  })

  it('PoE 1: Vis Mortis reads its Unholy Might line', async () => {
    Data.useGameData('poe1')
    await Data.init()
    const res = parseClipboard(VIS_MORTIS)
    if (res.isErr()) throw new Error(res.error)
    expect(res.value.unknownModifiers).toEqual([])
    expect(res.value.statsByType.map(s => s.stat.trade.ids.explicit?.[0])).toContain('explicit.stat_3835570161')
  })
})

const SIEGEBREAKER = `Item Class: Belts
Rarity: Unique
Siegebreaker
Ornate Belt
--------
Item Level: 80
--------
{ Unique Modifier }
ROLL seconds to Minion Revival timer when you cast Bunkerbuster`

describe('a stat whose minus stays outside the number', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init()
  })
  afterAll(() => { Data.useGameData('poe1') })

  it.each([['-1.5', undefined], ['-1.5(-2--1)', { min: 1, max: 2 }]])('reads "%s seconds to Minion Revival timer"', (roll, bounds) => {
    const item = parseClipboard(SIEGEBREAKER.replace('ROLL', roll))._unsafeUnwrap()
    expect(item.unknownModifiers).toEqual([])
    const stat = item.statsByType.find(s => s.stat.trade.ids.explicit?.includes('explicit.stat_153446468'))
    expect(stat?.sources[0].contributes).toMatchObject({ value: 1.5, ...bounds })
  })
})
