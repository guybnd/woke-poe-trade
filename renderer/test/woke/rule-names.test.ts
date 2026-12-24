// Every rule both games' filters write has words of its own: Alt + F showed
// "Rule: Everything else › Plaingear.", the code's name for it (Guy's rule:
// a player reads a reason, never a tag).
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { computed, reactive, shallowRef } from 'vue'
import { parseClipboard } from '@/parser'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { CSTEP_NAMES } from '@/web/woke/loot-filter/currency-settings'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { useItemCard } from '@/web/woke/loot-filter/item-card'
import type { CardProps } from '@/web/woke/loot-filter/item-card'
import { matchItem } from '@/web/woke/loot-filter/match'
import { ownBaseText, OWN_REST_TYPE } from '@/web/woke/loot-filter/own-base'
import { ownBaseText2 } from '@/web/woke/loot-filter/own-base2'
import type { FilterBlock } from '@/web/woke/loot-filter/parse'
import { EDITOR_GROUPS, ruleLabel } from '@/web/woke/loot-filter/parse'
import { keptUniqueWhy, ownTierLabel, restWhy } from '@/web/woke/loot-filter/rule-names'
import { filterBases } from '@/web/woke/loot-filter/weights'
import type { Base } from '../helpers/loot-rows'
import { BASES, LEVEL_TEXT, rowsCase, setupRows, teardownRows } from '../helpers/loot-rows'

const LEVELS = [0, 1, 2, 3, 4, 5, 6]
// Bases worth chancing: one at the default line, the others under it.
const CHANCE = [{ base: 'Heavy Belt', avg: 1000, uniques: [] }, { base: 'Leather Belt', avg: 10, uniques: [] }, { base: 'Rawhide Belt', avg: 10, uniques: [] }]
const build = { buildName: 'Test', gems: ['Fireball'], uniqueBases: ['Glorious Plate'], rareBases: ['Glorious Plate'], linkColours: ['r', 'g', 'b'], weaponClasses: ['Bows'] }

type Settings = ReturnType<typeof rowsCase>['config']['presets']
function composed (base: Base, level: number, mapsFrom: number, all: boolean, tweak?: (p: Settings) => void) {
  const made = rowsCase(base, { level, tweak: c => { c.mapFrom = mapsFrom } })
  tweak?.(made.config.presets)
  const presets = JSON.parse(JSON.stringify(made.config.presets))
  if (all) {
    for (const p of Object.values(presets) as Array<{ on?: boolean }>) if (p && typeof p === 'object' && 'on' in p) p.on = true
  }
  const text = base === 'poe2' ? ownBaseText2(LEVEL_TEXT[level], null, mapsFrom) : ownBaseText(LEVEL_TEXT[level])
  return { made, ...composeFilter(text, { ...made.input, presets, edits: [], ...(all ? { build, prices: { ...made.input.prices, chance: CHANCE, divine: 200 } } : {}) } as typeof made.input) }
}

describe.each(BASES)('the filter\'s rules in words, %s', base => {
  beforeAll(() => setupRows(base), 90000)
  afterAll(() => teardownRows(base))

  it('every rule at every Strictness has a name and, on the plain rules, a reason', () => {
    const bare = new Set<string>()
    const names = new Map<string, Set<string>>()
    let plain = 0
    for (const level of LEVELS) {
      for (const [from, all] of [[1, false], [8, false], [1, true]] as const) {
        for (const b of composed(base, level, from, all).doc.blocks) {
          const { type, tier } = b
          if (!type?.startsWith('woke->') || !tier) { bare.add(`${type}|${tier}`); continue }
          if (!EDITOR_GROUPS[type]) bare.add(type)
          const name = ownTierLabel(type, tier)
          if (!name && !['woke->safety', 'woke->look'].includes(type)) bare.add(`${type}|${tier}`)
          if (name) (names.get(`${type}: ${name}`) ?? names.set(`${type}: ${name}`, new Set()).get(`${type}: ${name}`)!).add(tier)
          if (type === OWN_REST_TYPE) {
            plain++
            if (!/^[A-Z].+\.$/.test(restWhy(b, { visible: b.visibility !== 'Hide', loot: 'on', gear: true, newestFlasks: false }) ?? '')) bare.add(`why ${tier}`)
          }
          if (tier.startsWith('u-') && !/ always show, whatever their price\.$/.test(keptUniqueWhy(tier))) bare.add(`why ${tier}`)
        }
      }
    }
    expect([...bare]).toEqual([])
    expect(plain).toBeGreaterThan(100)
    // Two rules of a group never read the same.
    expect([...names].filter(([, tiers]) => tiers.size > 1).map(([n, t]) => `${n}: ${[...t].join()}`)).toEqual([])
  })

  it('names the steps as the Loot tab does', () => {
    CSTEP_NAMES.forEach((n, i) => {
      expect(ruleLabel('woke->currency', `s${i}`)).toBe(`Loot › ${n}`)
      expect(ruleLabel('woke->levelling', `s${i}`)).toBe(`Levelling › ${n}`)
    })
    expect(ruleLabel('woke->weights', 's4')).toBe('Gear › Beam')
  })

  const lines = (...l: string[]) => l.join('\n')
  let strict: ReturnType<typeof composed> | null = null
  type Case = { level?: number, mapsFrom?: number, all?: boolean, tweak?: (p: Settings) => void }
  const card = (text: string, areaLevel: number, c?: Case) => {
    const level = c?.level ?? 3
    const { made, doc } = c ? composed(base, level, c.mapsFrom ?? 1, c.all ?? false, c.tweak) : strict ??= composed(base, level, 1, false)
    const store = made.store as any // eslint-disable-line @typescript-eslint/no-explicit-any
    const config = made.config
    config.edits = []
    store.doc.value = doc
    store.weightBases = computed(() => filterBases(doc, config.presets.weights.ranks, config.presets.weights.extra))
    store.lineLevel = shallowRef(level)
    store.canName = () => true
    const facts = { ...itemFacts(text, parseClipboard(text).unwrapOr(null)), areaLevel }
    const match = matchItem(doc, facts)
    return { match, card: useItemCard(reactive({ store: shallowRef(store), config, facts, match, areaLevel }) as unknown as CardProps) }
  }

  it('Alt + F on one of each kind gives a reason, never a rule\'s name', () => {
    const kinds: Array<[string, string, string]> = base === 'poe1'
      ? [['Boots', 'Normal', 'Rawhide Boots'], ['Boots', 'Magic', 'Rawhide Boots'], ['Boots', 'Normal', 'Two-Toned Boots'], ['Wands', 'Normal', 'Driftwood Wand'], ['Rings', 'Normal', 'Iron Ring'], ['Rings', 'Magic', 'Iron Ring'], ['Body Armours', 'Normal', 'Plate Vest'], ['Life Flasks', 'Normal', 'Small Life Flask'], ['Life Flasks', 'Magic', 'Divine Life Flask'], ['Utility Flasks', 'Normal', 'Quicksilver Flask'], ['Jewels', 'Magic', 'Cobalt Jewel'], ['Jewels', 'Rare', 'Cobalt Jewel'], ['Abyss Jewels', 'Magic', 'Murderous Eye Jewel'], ['Rings', 'Rare', 'Iron Ring'], ['Stackable Currency', 'Currency', 'Transmutation Shard'], ['Stackable Currency', 'Currency', 'Odd New Orb'], ['Divination Cards', 'Divination Card', 'Rain of Chaos'], ['Maps', 'Normal', 'Map (Tier 3)'], ['Quest Items', 'Normal', 'Baleful Gem'], ['Heist Gear', 'Normal', 'Simple Lockpick'], ['Oddity', 'Normal', 'New Thing']]
      : [['Boots', 'Normal', 'Rawhide Boots'], ['Boots', 'Magic', 'Rawhide Boots'], ['Boots', 'Normal', 'Sandsworn Sandals'], ['Wands', 'Normal', 'Withered Wand'], ['Rings', 'Normal', 'Iron Ring'], ['Rings', 'Magic', 'Iron Ring'], ['Life Flasks', 'Normal', 'Lesser Life Flask'], ['Charms', 'Normal', 'Thawing Charm'], ['Charms', 'Magic', 'Thawing Charm'], ['Jewels', 'Magic', 'Ruby'], ['Jewels', 'Rare', 'Ruby'], ['Rings', 'Rare', 'Iron Ring'], ['Stackable Currency', 'Currency', 'Odd New Orb'], ['Quest Items', 'Normal', 'Kabala Clan Relic'], ['Waystones', 'Normal', 'Waystone (Tier 3)'], ['Oddity', 'Normal', 'New Thing']]
    for (const area of [30, 80]) {
      for (const [c, r, n] of kinds) {
        const x = card(lines(`Item Class: ${c}`, `Rarity: ${r}`, n, '--------', 'Item Level: 60', ...(r === 'Rare' ? ['--------', 'Unidentified'] : [])), area)
        expect(x.card.why.value, `${n}, area ${area}`).toMatch(/^[A-Z+-].+\.$/)
        expect(x.card.why.value, `${n}, area ${area}`).not.toMatch(/^Rule: |Everything else/)
      }
    }
  }, 200000)

  it('Alt + F on plain gear and a plain flask says why it hides', () => {
    const boots = card(lines('Item Class: Boots', 'Rarity: Normal', 'Rawhide Boots', '--------', 'Item Level: 60'), 80)
    expect(boots.match.final!.block.tier).toBe('plaingear')
    expect(boots.card.verdict.value).toBe('Hidden')
    expect(boots.card.why.value).toMatch(/^White and magic gear hides( in maps)?, except bases worth picking up\.$/)
    const flask = card(lines('Item Class: Life Flasks', 'Rarity: Normal', base === 'poe2' ? 'Lesser Life Flask' : 'Small Life Flask', '--------', 'Item Level: 60'), 80)
    expect(flask.match.visibility).toBe('Hide')
    expect(flask.card.why.value).not.toMatch(/Rule: |›|plainflasks/i)
  })

  const item = (cls: string, rarity: string, name: string, ...more: string[]) => lines(`Item Class: ${cls}`, `Rarity: ${rarity}`, name, '--------', ...more)

  it('a flask Gear would show says what hides it, not its score', () => {
    const name = base === 'poe2' ? ['Charms', 'Silver Charm', 'charms'] : ['Utility Flasks', 'Quicksilver Flask', 'flasks']
    const c = card(item(name[0], 'Normal', name[1], 'Item Level: 85'), 80)
    expect(c.match.visibility).toBe('Hide')
    expect(c.card.why.value).toBe(`From Strict up, white and magic ${name[2]} under 20% quality hide from area level 75, whatever their score.`)
  })

  it('with Loot or Gear off, or Loot in maps only, it says so', () => {
    const orb = item('Stackable Currency', 'Currency', base === 'poe2' ? 'Exalted Orb' : 'Chaos Orb', 'Stack Size: 1/20')
    expect(card(orb, 80, { tweak: p => { p.currency.on = false } }).card.why.value).toBe('Loot is off, so it shows in the plain currency look.')
    expect(card(orb, 30, { tweak: p => { p.currency.catMode = { ...p.currency.catMode, lvgate: 0 as unknown as 'auto' } } }).card.why.value).toBe('Loot\'s rules don\'t run in this area yet, so it shows in the plain currency look.')
    const rare = item('Boots', 'Rare', base === 'poe2' ? 'Rawhide Boots' : 'Two-Toned Boots', 'Item Level: 84', '--------', 'Unidentified')
    expect(card(rare, 80, { tweak: p => { p.weights.on = false } }).card.why.value).toBe('Gear is off, so this rare shows in the plain rare look.')
  })

  it('a base worth chancing says what it is worth, or that you added it', () => {
    const at = (name: string) => card(item('Belts', 'Normal', name, 'Item Level: 84'), 80, { all: true, level: 6, tweak: p => { p.chancing.extra = ['Leather Belt', 'Rawhide Belt'] } })
    expect(at('Heavy Belt').match.final!.block.type).toBe('woke->chancing')
    expect(at('Heavy Belt').card.why.value).toBe('Worth chancing: the uniques on this base average 2 div or more.')
    expect(at(base === 'poe2' ? 'Rawhide Belt' : 'Leather Belt').card.why.value).toBe('You added this base to the ones worth chancing.')
  })

  if (base === 'poe1') {
    it('a cheap 5-link unique says why it shows', () => {
      const c = card(item('Body Armours', 'Unique', 'Plate Vest', 'Sockets: R-R-R-R-R', '--------', 'Item Level: 84', '--------', 'Unidentified'), 80)
      expect(c.match.final!.block.tier).toBe('u-own5link')
      expect(c.card.why.value).toBe('5-link uniques always show, whatever their price.')
    })
    it('a map under the Maps slider says so, not a price', () => {
      expect(card(item('Maps', 'Normal', 'Map (Tier 3)', 'Map Tier: 3', '--------', 'Item Level: 70'), 80, { mapsFrom: 10 }).card.why.value).toMatch(/^Normal maps show from tier 10\. /)
      expect(ruleLabel('woke->rest', 'maps16')).toBe('Everything else › Maps, tier 16 and up')
    })
    it('a big cheap unique counts its size', () => {
      const why = card(item('Body Armours', 'Unique', 'Plate Vest', 'Item Level: 84', '--------', 'Unidentified'), 80).card.why.value
      const m = /^Counts ([\d.]+)c.*under Small(?: for its size)? \(([\d.]+)c\)/.exec(why)!
      expect(Number(m[1]), why).toBeLessThan(Number(m[2]))
    })
  } else {
    it('no waystone shows: every plain one hides', () => {
      expect(card(item('Waystones', 'Normal', 'Waystone (Tier 16)', 'Item Level: 80'), 80, { mapsFrom: 17 }).card.why.value).toContain('very plain waystone hides')
    })
  }
})

it('a filter rule with no words here still reads by its tag', () => {
  expect(ownTierLabel('currency', 't1exalted')).toBeNull()
  expect(ownTierLabel('woke->rest', 'somethingnew')).toBeNull()
  expect(restWhy({ tier: 'somethingnew', conditions: [] } as unknown as FilterBlock, { visible: true, loot: 'on', gear: true, newestFlasks: false })).toBeNull()
})
