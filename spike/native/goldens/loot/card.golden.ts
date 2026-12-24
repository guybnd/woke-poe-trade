// What the whole Alt + F card says of an item: its verdict, reason, price, keys
// and rule, for gear and the rest, under presets, build rules, rules and edits
// of your own, and what an older version of the filter does with it
// (SampleCard.vue, item-card.ts).
import { it, vi } from 'vitest'
import { computed, reactive, ref, shallowRef } from 'vue'
import { parseClipboard } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { useItemCard } from '@/web/woke/loot-filter/item-card'
import { matchItem, sameOutcome, sameRule } from '@/web/woke/loot-filter/match'
import { canNameBase } from '@/web/woke/loot-filter/compose'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { filterBases } from '@/web/woke/loot-filter/weights'
import { ownTables } from '@/web/woke/loot-filter/own-lists'
import { cardFacts } from '@/web/woke/loot-filter/card-facts'
import { clusterPrices } from '@/web/woke/loot-filter/cluster-ninja'
import { affixTable } from '@/web/woke/loot-filter/id-mods'
import { shownLevel } from '@/web/woke/loot-filter/loot-strictness'
import { flaskSets } from '@/web/woke/loot-filter/flask-weights'
import { maybeLabel } from '@/web/woke/loot-filter/rule-conds'
import { setDivineRate, setExaltRate, setSmallUnitPick } from '@/web/woke/ui/small-unit'
import { random, useGame, type Game, type Random } from './setup'
import { items1, lookups, type PriceSet } from './prices'
import { composer, randomBuild, randomEdits, randomPresets, randomRules, type Input } from './whole'
import { saveJson } from './save'
import { savedCurrency, savedWeights } from './saved'

// Screens want a window; nothing here draws.
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))

const CHANCE = ['Heavy Belt', 'Leather Belt', 'Rawhide Belt', 'Occultist\'s Vestment', 'Prophet Crown', 'Glorious Plate']
type Base = { name: string, cls: string | null }
/** Its copy: head lines, then a block each. */
const copy = (cls: string, rarity: string, name: string[], ...blocks: string[][]) => [[`Item Class: ${cls}`, `Rarity: ${rarity}`, ...name], ...blocks.filter(b => b.length)].map(b => b.join('\n')).join('\n--------\n') + '\n'
function gear (r: Random, b: Base, game: Game, names: string[]): string {
  const rarity = r.pick(['Normal', 'Magic', 'Rare', 'Rare', 'Rare'])
  const known = rarity !== 'Normal' && r.chance(0.5)
  const weapon = /Axes|Swords|Maces|Bows|Claws|Daggers|Wands|Staves|Sceptres|Warstaves|Body|Shields|Helm|Glove|Boots/.test(b.cls ?? '')
  const quality = weapon && r.chance(0.35) ? r.pick([5, 20, 21, 26, 30]) : 0
  const links = r.pick([0, 0, 2, 3, 4, 5, 6])
  const sockets = game === 'poe2' ? Array.from({ length: r.int(1, 3) }, () => 'S').join(' ') : links ? Array.from({ length: links }, () => r.pick(['R', 'G', 'B'])).join(r.chance(0.8) ? '-' : ' ') : ''
  const mod = (kind: string) => [`{ ${kind} Modifier "${r.pick(names)}" (Tier: ${r.int(1, 9)}) }`, `+${r.int(5, 120)} to maximum Life`]
  const magic = known ? `${r.pick(names)} ${b.name}` : b.name
  return copy(b.cls!, rarity, rarity === 'Rare' && known ? ['Dusk Pace', b.name] : [rarity === 'Magic' ? magic : quality ? `Superior ${b.name}` : b.name],
    quality ? [`Quality: +${quality}% (augmented)`] : [],
    sockets && weapon ? [`Sockets: ${sockets}`] : [],
    r.chance(0.1) ? [`Memory Strands: ${r.int(5, 100)}`] : [],
    [`Item Level: ${r.pick([12, 40, 60, 68, 75, 80, 82, 83, 84, 86, 86, 100])}`],
    r.chance(0.1) && game === 'poe1' ? ['{ Searing Exarch Implicit Modifier (Greater) }', '20% increased Fire Damage'] : [],
    known ? Array.from({ length: rarity === 'Magic' ? r.int(1, 2) : r.int(3, 6) }, () => mod(r.pick(['Prefix', 'Suffix']))).flat() : [],
    rarity !== 'Normal' && !known ? ['Unidentified'] : [],
    r.chance(0.1) ? ['Corrupted'] : [], r.chance(0.05) ? ['Mirrored'] : [],
    r.chance(0.08) && game === 'poe1' ? [r.pick(['Shaper Item', 'Elder Item', 'Hunter Item'])] : [], r.chance(0.05) ? ['Fractured Item'] : [])
}
function flask (r: Random, name: string, cls: string): string {
  const q = r.pick([0, 0, 10, 20, 24, 27])
  const rarity = r.pick(['Normal', 'Magic'])
  return copy(cls, rarity, [q ? `Superior ${name}` : name], q ? [`Quality: +${q}% (augmented)`] : [], [`Item Level: ${r.pick([20, 60, 75, 83, 85, 86])}`], rarity === 'Magic' ? ['Unidentified'] : [])
}
const plain1: Array<[string, string, string, string?]> = [['Stackable Currency', 'Currency', 'Chaos Orb'], ['Stackable Currency', 'Currency', 'Transmutation Shard'], ['Stackable Currency', 'Currency', 'Odd New Orb'], ['Divination Cards', 'Divination Card', 'Rain of Chaos'], ['Divination Cards', 'Divination Card', 'The Doctor'], ['Maps', 'Normal', 'Map (Tier 3)', 'Map Tier: 3'], ['Maps', 'Rare', 'Map (Tier 16)', 'Map Tier: 16'], ['Quest Items', 'Normal', 'Baleful Gem'], ['Heist Gear', 'Normal', 'Simple Lockpick'], ['Oddity', 'Normal', 'New Thing'], ['Jewels', 'Magic', 'Cobalt Jewel'], ['Jewels', 'Rare', 'Cobalt Jewel'], ['Abyss Jewels', 'Rare', 'Murderous Eye Jewel'], ['Skill Gems', 'Gem', 'Arc', 'Level: 20 (Max)\nQuality: +20% (augmented)'], ['Support Gems', 'Gem', 'Empower Support', 'Level: 3'], ['Belts', 'Unique', 'Heavy Belt'], ['Body Armours', 'Unique', 'Plate Vest', 'Sockets: R-R-R-R-R'], ['Body Armours', 'Unique', 'Glorious Plate'], ['Life Flasks', 'Magic', 'Divine Life Flask'], ['Jewels', 'Rare', 'Large Cluster Jewel'], ['Map Fragments', 'Normal', 'Sacrifice at Dusk']]
const plain2: typeof plain1 = [['Stackable Currency', 'Currency', 'Exalted Orb'], ['Stackable Currency', 'Currency', 'Orb of Transmutation'], ['Stackable Currency', 'Currency', 'Odd New Orb'], ['Quest Items', 'Normal', 'Kabala Clan Relic'], ['Waystones', 'Normal', 'Waystone (Tier 3)'], ['Waystones', 'Rare', 'Waystone (Tier 15)'], ['Oddity', 'Normal', 'New Thing'], ['Jewels', 'Magic', 'Ruby'], ['Jewels', 'Rare', 'Ruby'], ['Skill Gems', 'Gem', 'Uncut Skill Gem', 'Level: 19'], ['Belts', 'Unique', 'Heavy Belt'], ['Life Flasks', 'Normal', 'Lesser Life Flask'], ['Life Flasks', 'Magic', 'Ultimate Life Flask'], ['Tablet', 'Magic', 'Breach Tablet'], ['Relics', 'Magic', 'Urn Relic'], ['Socketable', 'Currency', 'Iron Rune']]

for (const game of ['poe1', 'poe2'] as Game[]) {
  it(game, async () => {
    await useGame(game)
    const { run, own, cards, names, uniqueBase, classes, affixes, divine, exalt } = await composer(game)
    ownTables.value = own as any
    cardFacts.value = cards as any
    affixTable.value = game === 'poe1' ? { texts: affixes.texts, classes: affixes.classes } : null
    useGameReader(game === 'poe2' ? POE2_READER : null)
    const fresh = { config: { presets: { currency: { on: true, slotV: 1 }, weights: { on: true, v: 11, lineV: 1 } } }, set: 'live' as PriceSet, level: 0, start: null, build: null }
    const first = run(fresh, null)
    const bases: Base[] = filterBases(first.doc as any).filter(b => b.cls)
    const byClass = [...new Set(bases.map(b => b.cls))].map(c => bases.filter(b => b.cls === c))
    const sections = [...new Set(first.currencyItems.map(i => i.cat))] as string[]
    const flasks: Array<[string, string]> = flaskSets().flatMap(s => s.bases.map((b): [string, string] => [b, s.classes.find(c => b.includes(c.split(' ')[0])) ?? s.classes[0]]))
    const modNames = Object.values<any>(affixes.classes).flat().map((m: any) => m[0]) as string[]

    const items = (seed: number): string[] => {
      const r = random(seed)
      return [
        ...Array.from({ length: 34 }, () => gear(r, r.pick(r.pick(byClass)), game, modNames)),
        ...CHANCE.map(n => bases.find(b => b.name === n)).filter(b => b).map(b => copy(b!.cls!, 'Normal', [b!.name], ['Item Level: 84'])),
        ...Array.from({ length: 5 }, () => flask(r, ...r.pick(flasks))),
        ...(game === 'poe2' ? plain2 : plain1).filter(() => r.chance(0.6)).map(([c, y, n, more]) => copy(c, y, [n], more ? more.split('\n') : [], c === 'Stackable Currency' ? [`Stack Size: ${r.pick([1, 1, 7, 35])}/40`] : ['Item Level: 80'], (y === 'Rare' || y === 'Unique' || y === 'Magic') ? ['Unidentified'] : []))
      ]
    }
    let before: any = null
    const add = (id: string, x: Input, seed: number) => {
      // Prices in every unit a player can pick, their own first.
      const unit = seed % 5 === 3 ? 'chaos' : seed % 5 === 4 ? 'div' : 'ex'
      const made = run(x, null) as any
      const w = reactive(made.w) as any
      const c = w.presets.currency
      const l = lookups(game, x.set, own, c.notAvg ?? [], c.bossIn ?? [])
      const priced = x.set !== 'none'
      setSmallUnitPick(unit)
      setDivineRate(priced ? divine : undefined)
      setExaltRate(priced ? exalt : undefined)
      clusterPrices.value = l.clusters ? { league: 'Test', ts: Date.now() + 1e12, prices: l.clusters } as any : null
      const doc = made.doc
      const store = {
        doc: shallowRef(doc), stepHold: shallowRef(null), liveCurrency: computed(() => c), lineLevel: computed(() => shownLevel(c, doc.strictness ?? null)), weightBases: shallowRef(made.weightBases),
        prices: { lootLookup: shallowRef(l.loot), items: shallowRef(game === 'poe1' ? items1(x.set).filter((i: any) => !i.day1) : []), currentLeague: ref('Test'), doubt: () => false, breakdown: shallowRef(null), divine: ref(priced ? divine : null) },
        canName: (b: string) => canNameBase(b, c.on ? own as any : null, game === 'poe2', null)
      } as any
      const old = before
      before = parseFilter(serializeFilter(doc))
      const rows = items(seed).flatMap((text, i) => [30, 80].filter(a => a === 80 || i % 3 === 0).map(areaLevel => {
        const facts = { ...itemFacts(text, parseClipboard(text).unwrapOr(null)), areaLevel }
        // Today reads the base Imbued Wand as a gem's Imbued mark; the game doesn't.
        if (facts.itemClass === 'Wands') facts.imbued = false
        const match = matchItem(doc, facts)
        const card = useItemCard(reactive({ store: shallowRef(store), config: w, facts, match, areaLevel }) as any)
        const key = (k: any) => [k.label, k.title, !!k.on, k.disabled ? 0 : 1]
        const g = old && matchItem(old, facts)
        // `why`: today PoE 2 names that mark by PoE 1's item level; its own score line says 82.
        const at = () => g.final ? card.placeOf(g.final.block) : 'no rule, the game default'
        const older = !g || sameOutcome(g, match) ? null : g.visibility === 'Hide' ? `is hidden: ${at()}` : match.visibility !== 'Hide' && sameRule(g, match) ? `shows with that version's look or sound: ${at()}` : `shows: ${at()}`
        return {
          text, area: areaLevel, name: card.name.value, verdict: card.verdict.value, why: card.why.value.replace('Always shows: White or magic, ilvl 86.', game === 'poe2' ? 'Always shows: White or magic, ilvl 82.' : '$&'), price: card.price.value, keys: card.steps.value.map(key), hide: key(card.hide.value), auto: [card.auto.value.label, card.auto.value.title, card.auto.value.on],
          go: card.goTo.value?.label ?? null, own: !!card.look.value, maybe: match.uncertain.length ? maybeLabel(match.uncertain) : null, older, tier: `${match.final?.block.type} ${match.final?.block.tier}`
        }
      }))
      return { id, unit, input: x, rows }
    }
    saveJson(`card-${game}`, () => {
      before = null
      const out: unknown[] = []
      let seed = 0
      const go = (id: string, x: Input) => { out.push(JSON.parse(JSON.stringify(add(id, JSON.parse(JSON.stringify(x)), ++seed)))) }
      const presets = (extra = {}) => ({ presets: { currency: { on: true, slotV: 1 }, weights: { on: true, v: 11, lineV: 1 }, ...extra } })
      for (let level = 0; level < 7; level++) go(`fresh ${level}`, { ...fresh, level })
      go('no prices', { ...fresh, level: 3, set: 'none' })
      go('gear off', { ...fresh, level: 3, config: { presets: { currency: { on: true, slotV: 1 }, weights: { on: false, v: 11, lineV: 1 } } } })
      go('loot off', { ...fresh, level: 3, config: { presets: { currency: { on: false, slotV: 1 }, weights: { on: true, v: 11, lineV: 1 } } } })
      // Every preset at once, and one at a time.
      const on = { chaosRecipe: { on: true, slots: [] }, quiet: { on: true, keepTiers: 2 }, bigger: { on: true, size: 40 }, sixSockets: { on: true }, dust: { on: true, fromPrices: true, line: 5000 }, hideGear: { on: true }, lowMaps: { on: true, tier: 8 }, hideFlasks: { on: true }, chancing: { on: true, div: 0.3, off: ['Leather Belt'], extra: ['Occultist\'s Vestment', 'Glorious Plate', 'Rawhide Belt'] }, msBoots: { on: true }, hideRgb: { on: true }, vendorQuality: { on: true }, weapons: { on: true, archetype: 'attack', classes: ['Bows'] }, lowTiers: { on: true, tier: 3 } }
      const build = { buildName: 'My build', gems: ['Arc', 'Spell Echo Support'], linkColours: ['B', 'B', 'G'], uniqueBases: uniqueBase.slice(0, 40), rareBases: byClass.map(b => b[b.length - 1].name), weaponClasses: ['Wands', 'Bows'] }
      const rules = { gems: true, links: true, uniques: true, bases: true, hideWeapons: true }
      for (const level of [0, 3, 6]) go(`all presets ${level}`, { ...fresh, level, config: { ...presets(on), buildRules: rules }, build })
      for (const [k, v] of Object.entries(on)) go(`preset ${k}`, { ...fresh, level: 2, config: presets({ [k]: v }) })
      for (const level of [1, 5]) go(`build ${level}`, { ...fresh, level, config: { ...presets(), buildRules: rules }, build })
      for (let i = 0; i < 40; i++) {
        const r = random(9000 + i)
        const currency = { ...(r.chance(0.5) ? savedCurrency(i, names, sections) : { on: true }), on: r.chance(0.95), slotV: 1, ...(r.chance(0.5) ? { tuning: 'woke' } : {}) }
        const weights: any = { ...(r.chance(0.5) ? savedWeights(i, names) : { v: 11 }), on: r.chance(0.95), lineV: 1 }
        // Always shown, never shown and ranked bases that the items have.
        const mine = items(seed + 1).map(t => t.split('\n').find(l => bases.some(b => b.name === l))).filter(b => b) as string[]
        if (r.chance(0.6)) weights.bases = Object.fromEntries(r.some(mine, 0.4).map(b => [b, r.pick(['always', 'off', 'never'])]))
        if (r.chance(0.5)) weights.ranks = Object.fromEntries(r.some(mine, 0.4).map(b => [b, r.pick(['r1', 'r2', 'r3', 'r0', 'rj'])]))
        if (r.chance(0.4)) weights.extra = Object.fromEntries(r.some(mine, 0.4).map(b => [b, r.pick([-20, -5, 5, 12, 40])]))
        const cfg: any = { presets: { ...(r.chance(0.7) ? randomPresets(r) : {}), currency, weights } }
        if (r.chance(0.4)) cfg.rules = randomRules(r, game, names, classes)
        if (r.chance(0.6)) cfg.buildRules = { gems: r.chance(0.8), links: r.chance(0.8), uniques: r.chance(0.8), bases: r.chance(0.7), hideWeapons: r.chance(0.5) }
        if (r.chance(0.5)) cfg.safetyNet = { on: r.chance(0.85), minChaos: r.pick([5, 20, 100]) }
        const x: Input = { config: cfg, set: r.pick(['live', 'live', 'live', 'none']) as PriceSet, level: r.int(0, 6), start: null, build: r.chance(0.6) ? randomBuild(r, game, [...names, ...mine, ...mine], uniqueBase) : null }
        if (r.chance(0.5)) {
          // Edits on the rules these items meet, not only on any.
          const doc = run(JSON.parse(JSON.stringify(x)), null).doc
          const hit = items(seed + 1).map(t => matchItem(doc, itemFacts(t, parseClipboard(t).unwrapOr(null))).final?.block).filter(b => b)
          cfg.edits = randomEdits(r, r.chance(0.6) ? { blocks: [...hit, ...doc.blocks.filter((b: any) => b.type === 'woke->rest')] } : doc)
        }
        go(`random ${i}`, x)
      }
      return out
    })
  })
}
