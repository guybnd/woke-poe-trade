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
const build = { buildName: 'Test', gems: ['Fireball'], uniqueBases: ['Glorious Plate'], rareBases: ['Glorious Plate'], linkColours: ['r', 'g', 'b'], weaponClasses: ['Bows'] }

function composed (base: Base, level: number, mapsFrom: number, all: boolean) {
  const made = rowsCase(base, { level, tweak: c => { c.mapFrom = mapsFrom } })
  const presets = JSON.parse(JSON.stringify(made.config.presets))
  if (all) {
    for (const p of Object.values(presets) as Array<{ on?: boolean }>) if (p && typeof p === 'object' && 'on' in p) p.on = true
  }
  const text = base === 'poe2' ? ownBaseText2(LEVEL_TEXT[level], null, mapsFrom) : ownBaseText(LEVEL_TEXT[level])
  return { made, ...composeFilter(text, { ...made.input, presets, edits: [], ...(all ? { dustList: null, build } : {}) } as typeof made.input) }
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
          if (!name && !['woke->safety', 'woke->chancing', 'woke->look'].includes(type)) bare.add(`${type}|${tier}`)
          if (name) (names.get(`${type}: ${name}`) ?? names.set(`${type}: ${name}`, new Set()).get(`${type}: ${name}`)!).add(tier)
          if (type === OWN_REST_TYPE) {
            plain++
            if (!/^[A-Z].+\.$/.test(restWhy(b, b.visibility !== 'Hide') ?? '')) bare.add(`why ${tier}`)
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
  const card = (text: string, areaLevel: number) => {
    const level = 3
    const { made, doc } = strict ??= composed(base, level, 1, false)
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
})

it('a filter rule with no words here still reads by its tag', () => {
  expect(ownTierLabel('currency', 't1exalted')).toBeNull()
  expect(ownTierLabel('woke->rest', 'somethingnew')).toBeNull()
  expect(restWhy({ tier: 'somethingnew', conditions: [] } as unknown as FilterBlock, true)).toBeNull()
})
