// The PoE 2 data build (scripts/refresh-poe2-data.mjs): items and stats from
// RePoE and the trade site's lists. Whole-file parity with the data before it
// is in poe2-data-parity.test.ts; these are the build's parts.
import fs from 'fs'
import path from 'path'
import { describe, it, expect } from 'vitest'
import { addNewItems, diffData, finishSources, KNOWN_STRATS, lineKey, lostStats, lostTradeItems, rebuiltItems, setSource } from '../../scripts/refresh-poe2-data.mjs'
import { buildStats, describe as describeStat, statHash } from '../../scripts/poe2-stat-build.mjs'
import { buildItems } from '../../scripts/poe2-item-build.mjs'
import { readSnapshot, STATIC_SKIPPED } from '../../../scripts/poe2-trade-sync.mjs'

const POE2 = path.join(__dirname, '../../public/data/poe2')
const lines = (file: string) => fs.readFileSync(path.join(POE2, file), 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l) as Record<string, unknown>)

const desc = (e: unknown) => describeStat(e) as unknown as { matchers: Array<{ string: string }>, dp?: true }
const entry = (ids: string[], string: string, handlers: string[] = []) =>
  ({ ids, English: [{ condition: [{}], format: ['#'], index_handlers: [handlers], string }] })

describe('PoE 2 data build', () => {
  it('ships only stat groups our reader can resolve', () => {
    const strats = new Set(lines('en/stats.ndjson').filter(o => 'stats' in o).map(o => (o.resolve as { strat: string }).strat))
    expect([...strats].filter(s => !KNOWN_STRATS.includes(s))).toEqual([])
  })

  it('works out the trade site\'s stat number from the game\'s stat ids', () => {
    // explicit.stat_3872306017 on trade2: "#% increased Power Charge Duration".
    expect(statHash(['power_charge_duration_+%'])).toBe(3872306017)
  })

  it('words a matcher the way the reader reads a copy: no tags, sign in the number', () => {
    const d = desc(entry(['map_expedition_remnants_surpassing_chance_%'],
      '[ContainsExpedition|Expeditions] have +{0}% [SurpassChance|Surpassing] chance to contain an additional [ContainsExpedition2|Verisium Remnant]'))
    expect(d.matchers).toEqual([{ string: 'Expeditions have #% Surpassing chance to contain an additional Verisium Remnant' }])
    // A fixed "+1" is no placeholder: the reader keeps it.
    expect(desc(entry(['x'], '+1 to Armour per {0} Strength')).matchers[0].string).toBe('+1 to Armour per # Strength')
  })

  it("never takes a gem's quality wording as a matcher", () => {
    const e = { ids: ['skill_effect_duration'], English: [
      { condition: [{}], format: ['+#'], index_handlers: [['milliseconds_to_seconds_2dp']], string: '{0:+d} seconds to Base duration', gem_quality: true },
      { condition: [{}], format: ['#'], index_handlers: [[]], string: '{0}% increased Skill Effect Duration' }
    ] }
    expect(desc(e).matchers.map(m => m.string)).toEqual(['#% increased Skill Effect Duration'])
  })

  it('keeps the plain reading when a negated wording prints the same text', () => {
    // 1.0's Stone of Lazhwar line: the "max -1" branch is negated but shows the
    // same "+5%" text, so it took the line and read +5 as -5.
    const e = { ids: ['additional_block_%_per_10%_current_mana'], English: [
      { condition: [{ min: 1 }], format: ['+#'], index_handlers: [[]], string: '{0}% to [Block] chance per 10% of maximum Mana you have' },
      { condition: [{ max: -1 }], format: ['+#'], index_handlers: [['negate']], string: '{0}% to [Block] chance per 10% of maximum Mana you have' }
    ] }
    expect(desc(e).matchers).toEqual([{ string: '#% to Block chance per 10% of maximum Mana you have' }])
    // Different texts still keep both: "Lose" reads negated.
    const mana = { ids: ['mana_%_gained_on_block'], English: [
      { condition: [{ min: 1 }], format: ['#'], index_handlers: [[]], string: 'Recover {0}% of your maximum Mana when you [Block]' },
      { condition: [{ max: -1 }], format: ['#'], index_handlers: [['negate']], string: 'Lose {0}% of your maximum Mana when you [Block]' }
    ] }
    expect(desc(mana).matchers).toEqual([
      { string: 'Recover #% of your maximum Mana when you Block' },
      { string: 'Lose #% of your maximum Mana when you Block', negate: true }
    ])
  })

  it('marks a stat shown in hundredths as decimal', () => {
    expect(desc(entry(['life_regeneration_rate_per_minute'], 'Regenerate {0} Life per second', ['per_minute_to_per_second'])).dp).toBe(true)
    expect(desc(entry(['y'], '{0}% increased Damage')).dp).toBeUndefined()
  })

  it('words a number that stands for a name once per name, also without the game\'s tables', () => {
    const handler = 'headhunter_indexable_monster_mod_name'
    const d = describeStat(entry(['steal_x'], 'When stealing {0}, instead gain a [Shrine] buff', [handler]))
    const trade = [[`enchant.stat_${statHash(['steal_x'])}`, 'When stealing #, instead gain a Shrine buff']]
    const build = (opts: object) => buildStats(trade, [d], opts) as unknown as Array<{ better: number, matchers: unknown[] }>
    const first = build({ namedNumbers: { [handler]: { 1: 'Hasted', 2: '[Shroud|Shroud Walker]', 3: '[Shroud2|Shroud Walker]' } } })
    expect(first[0]).toMatchObject({ better: 0, matchers: [
      { string: 'When stealing Hasted, instead gain a Shrine buff', value: 1 },
      { string: 'When stealing Shroud Walker, instead gain a Shrine buff', value: 2 },
      { string: 'When stealing Shroud Walker, instead gain a Shrine buff', value: 3 }
    ] })
    expect(build({ prevStats: first })).toEqual(first)
  })

  it('writes a stat the trade site can\'t search with empty ids, not null', () => {
    const stats = buildStats([], [], { grantedSkills: [{ name: 'Parry', id: 'parry' }] }) as Array<{ ref: string, trade: { ids: unknown } }>
    expect(stats.find(s => s.ref === 'Grants Skill: Parry')?.trade.ids).toEqual({})
    for (const s of lines('en/stats.ndjson')) expect((s.trade as { ids: unknown }).ids, String(s.ref)).not.toBeNull()
  })

  it('gives a unique one line per base name, with the tags of every base of that name', () => {
    const base = (tag: string) => ({ name: 'Shrine Sceptre', item_class: 'Sceptre', tags: [tag, 'sceptre', 'default'], inventory_width: 2, inventory_height: 3, release_state: 'released', properties: {} })
    const items = buildItems({
      tradeItems: [['weapon', 'Guiding Palm', 'Shrine Sceptre', null], ['weapon', null, 'Shrine Sceptre', null]],
      tradeStatic: [],
      baseItems: { a: base('fire_implicit_skill'), b: base('cold_implicit_skill') },
      itemClasses: { Sceptre: { category_id: 'Sceptre' } },
      augments: {},
      stats: [],
      prev: []
    }) as unknown as Array<{ namespace: string, tags: string[], craftable?: { category: string } }>
    const uniques = items.filter(i => i.namespace === 'UNIQUE')
    expect(uniques).toHaveLength(1)
    expect(uniques[0].tags).toEqual(['fire_implicit_skill', 'sceptre', 'cold_implicit_skill'])
    // The plain base: one line for each base of that name, as the game has them.
    expect(items.filter(i => i.namespace === 'ITEM').map(i => i.craftable?.category)).toEqual(['Sceptre', 'Sceptre'])
  })

  it('gives an item only the exchange list has yet a line, once', () => {
    const base = (name: string, item_class: string) => ({ name, item_class, tags: ['currency', 'default'], inventory_width: 1, inventory_height: 1, release_state: 'released', properties: {} })
    const items = buildItems({
      tradeItems: [['currency', null, 'Bat Idol', null], ['gem', null, 'Toxic Residue', null]],
      tradeStatic: [
        ['Essences', 'bloodbound-essence', 'Bloodbound Essence', '/gen/image/x/y/BloodboundEssence.png'],
        ['Idols', 'bat-idol', 'Bat Idol'],
        ['Gems', 'toxic-residue', 'Toxic Residue'],
        ['Waystones', 'waystone-1', 'Waystone (Tier 1)'],
        ['Misc', 'not-in-the-game', 'Not In The Game']
      ],
      baseItems: { a: base('Bloodbound Essence', 'StackableCurrency'), b: base('Bat Idol', 'SoulCore'), c: base('Toxic Residue', 'Support Skill Gem'), d: base('Waystone (Tier 1)', 'Map') },
      itemClasses: { StackableCurrency: { category_id: 'Currency' }, SoulCore: { category_id: 'SoulCore' }, 'Support Skill Gem': { category_id: 'Support Skill Gem' }, Map: { category_id: 'Map' } },
      augments: {},
      stats: [],
      prev: []
    }) as unknown as Array<{ namespace: string, name: string, tradeTag?: string }>
    expect(items.map(i => `${i.namespace} ${i.name}`)).toEqual(['GEM Toxic Residue', 'ITEM Bat Idol', 'ITEM Bloodbound Essence'])
    expect(items.find(i => i.name === 'Bloodbound Essence')?.tradeTag).toBe('bloodbound-essence')
  })

  it('reports items added, dropped and changed by key', () => {
    const key = (o: { name: string }) => [o.name]
    const d = diffData('{"name":"A","w":1}\n{"name":"B"}\n', '{"name":"A","w":2}\n{"name":"C"}\n', key)
    expect(d).toEqual({ added: ['C'], dropped: ['B'], changed: ['A'] })
  })

  it('can update the source line of the shipped README', () => {
    const readme = fs.readFileSync(path.join(POE2, 'README.md'), 'utf8')
    expect(setSource(readme, 'RePoE and the trade site\'s lists, 2026-12-11.')).toContain('Built from: RePoE and the trade site\'s lists, 2026-12-11.')
    expect(() => setSource('no source here', 'x')).toThrow()
  })
})

// A full rebuild on 1.0 (CDN 1.0.0.2.8) wrote only what the trade site lists
// and the game's bases name: it dropped 124 gems (removed ones old copies
// still need, ascendancy and lineage gems the site doesn't list), quest items
// and keys (Sevira's First Signet), renamed bases (Stone Greatsword) and lines
// the trade sync and wiki had added.
describe('PoE 2 rebuild loses nothing', () => {
  type Line = { namespace: string, name: string, refName: string, unique?: { base: string }, gone?: true }
  const trade = readSnapshot() as { items: Array<[string, string | null, string, unknown]>, static: unknown[], stats: Array<[string, string]> }
  const shipped = lines('en/items.ndjson') as unknown as Line[]
  // The worst case: game files that name no base at all, so the build makes
  // only the trade site's uniques.
  const built = buildItems({ tradeItems: trade.items, tradeStatic: trade.static, baseItems: {}, itemClasses: {}, augments: {}, stats: [], statHashes: new Map(), prev: shipped }) as unknown as Line[]
  const items = rebuiltItems(built, shipped, finishSources()) as Line[]

  it('keeps every shipped item line, removed gems still marked gone', () => {
    const keys = new Set(items.map(lineKey))
    expect(shipped.map(lineKey).filter(k => !keys.has(k))).toEqual([])
    for (const name of ['Ambush', 'Accelerated Growth II']) expect(items.find(i => i.namespace === 'GEM' && i.name === name)?.gone, name).toBe(true)
    for (const [ns, name] of [['ITEM', "Sevira's First Signet"], ['ITEM', 'Stone Greatsword'], ['GEM', "Kelari's Judgement"]]) {
      expect(items.some(i => i.namespace === ns && i.name === name), name).toBe(true)
    }
  })

  it('has a line for every item the exchange lists', () => {
    const names = new Set(shipped.map(i => i.refName))
    const listed = (trade.static as Array<[string, string, string]>).filter(([group, , text]) => text && !STATIC_SKIPPED.has(group))
    expect(listed.map(([, , text]) => text).filter(n => !names.has(n))).toEqual([])
  })

  it('has a line for every item, gem and unique the trade site lists', () => {
    expect(lostTradeItems(items, trade.items)).toEqual([])
    expect(lostTradeItems(shipped, trade.items)).toEqual([])
  })

  it('names a trade-listed item or gem with no line, and a lost stat the site still lists', () => {
    const gem = shipped.find(i => i.namespace === 'GEM' && !i.gone && trade.items.some(t => t[2] === i.name))!
    const unique = shipped.find(i => i.namespace === 'UNIQUE' && trade.items.some(t => t[1] === i.name))!
    expect(lostTradeItems(shipped.filter(i => i !== gem && i !== unique), trade.items).sort())
      .toEqual([gem.name, `${unique.name} (${unique.unique!.base})`].sort())
    const stat = (ref: string, id: string) => ({ ref, matchers: [{ string: ref }], trade: { ids: { explicit: [id] } } })
    const before = [stat('Kept', 'explicit.stat_1'), stat('Listed', 'explicit.stat_2|3'), stat('Gone from the site', 'explicit.stat_9')]
    expect(lostStats(before, [before[0]], [['explicit.stat_1', 'Kept'], ['explicit.stat_2|3', 'Listed']])).toEqual(['Listed'])
    // A patch rewords a stat but keeps its id: not lost.
    expect(lostStats([stat('Old wording', 'explicit.stat_1')], [stat('New wording', 'explicit.stat_1')], [['explicit.stat_1', 'New wording']])).toEqual([])
  })

  it('takes the built line over the shipped one, and keeps a unique the build has on one base only', () => {
    const line = (name: string, base?: string, tags: string[] = []) => ({ namespace: base ? 'UNIQUE' : 'ITEM', name, refName: name, ...(base ? { unique: { base } } : {}), tags })
    const old = [line('Reverie', 'Shaman Mantle', ['old']), line('Reverie', 'Runemastered Shaman Mantle'), line('Cap', undefined, ['old'])]
    const made = [line('Reverie', 'Shaman Mantle', ['new']), line('Cap', undefined, ['new'])]
    expect(addNewItems(made, old)).toEqual([made[1], made[0], old[1]])
    // In the real rebuild: every line the build made is the one written.
    const byKey = new Map(items.map(i => [lineKey(i), i]))
    const changed = built.filter(b => { const i = byKey.get(lineKey(b)); return JSON.stringify({ ...i, gone: undefined }) !== JSON.stringify({ ...b, gone: undefined }) })
    expect(changed.map(lineKey).slice(0, 5)).toEqual([])
  })
})
