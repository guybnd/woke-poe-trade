// The one Alt+F card (item-card.ts), in both games: what it says of an item is
// what the written filter does with it, and a number key puts it on that step
// in the filter, wherever the item is decided (its Loot row, its base's rank,
// or a rule of its own).
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { reactive, shallowRef, computed } from 'vue'
import { parseClipboard } from '@/parser'
import { addEdit } from '@/web/woke/loot-filter/edits'
import type { FilterEdit } from '@/web/woke/loot-filter/edits'
import { canNameBase, composeFilter } from '@/web/woke/loot-filter/compose'
import { LV_GEAR_TYPE } from '@/web/woke/loot-filter/levelling-gear'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { useItemCard } from '@/web/woke/loot-filter/item-card'
import type { CardProps } from '@/web/woke/loot-filter/item-card'
import { lootPlaceOf, pricesIn } from '@/web/woke/loot-filter/loot-place'
import type { LootFilterStore } from '@/web/woke/loot-filter/store'
import { matchItem } from '@/web/woke/loot-filter/match'
import { filterBases } from '@/web/woke/loot-filter/weights'
import { chipLabel } from '@/web/woke/loot-filter/weight-samples'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { ownBaseText2 } from '@/web/woke/loot-filter/own-base2'
import type { RowsCase, Base } from '../helpers/loot-rows'
import { NAMES } from '../helpers/poe2/poe2-filter'
import { keepsBase } from '@/web/woke/loot-filter/poe2/filter-names'
import { LEVEL_TEXT, rowsCase, setupRows, teardownRows } from '../helpers/loot-rows'

const lines = (...l: string[]) => l.join('\n')
const ORB = (name: string, n = 1, full = 20) => lines('Item Class: Stackable Currency', 'Rarity: Currency', name, '--------', `Stack Size: ${n}/${full}`)
const RARE = (cls: string, base: string) => lines(`Item Class: ${cls}`, 'Rarity: Rare', base, '--------', 'Item Level: 84', '--------', 'Unidentified')

// A card over the real composed filter; `again` composes it with what the card wrote.
function open (base: Base, text: string, c: RowsCase & { area?: number } = {}) {
  const areaLevel = c.area ?? 80
  const made = rowsCase(base, c)
  const config = made.config
  config.edits = []
  const store = made.store as any // eslint-disable-line @typescript-eslint/no-explicit-any
  store.weightBases = computed(() => filterBases(store.doc.value, config.presets.weights.ranks, config.presets.weights.extra))
  store.lineLevel = shallowRef(c.level ?? 3)
  store.edit = (e: FilterEdit) => { config.edits = addEdit(config.edits, { ...e, id: config.edits.length + 1 }) }
  store.removeEdit = (id: number) => { config.edits = config.edits.filter(e => e.id !== id) }
  store.canName = (b: string) => canNameBase(b, made.input.own ?? null, base === 'poe2', base === 'poe2' ? n => keepsBase(n, NAMES) : null)
  const facts = { ...itemFacts(text, parseClipboard(text).unwrapOr(null)), areaLevel }
  const props = reactive({ store: shallowRef(store), config, facts, match: matchItem(store.doc.value, facts), areaLevel }) as unknown as CardProps
  return {
    config,
    store: store as LootFilterStore,
    facts,
    match: () => props.match,
    card: useItemCard(props),
    compose (edits: FilterEdit[] = config.edits) {
      const level = LEVEL_TEXT[c.level ?? 3]
      return composeFilter(base === 'poe2' ? ownBaseText2(level) : ownBaseText(level), { ...made.input, presets: JSON.parse(JSON.stringify(config.presets)), edits: JSON.parse(JSON.stringify(edits)) })
    },
    again () {
      const out = this.compose()
      store.doc.value = out.doc
      props.match = matchItem(out.doc, facts)
      return props.match
    }
  }
}
const press = (c: ReturnType<typeof open>, key: string) => {
  const k = [c.card.hide.value, ...c.card.steps.value].find(x => x.key === key)!
  expect(k.disabled, key).toBe(false)
  k.run()
  return c.again()
}

const GAMES = [
  { base: 'poe1' as const, orb: 'Chaos Orb', rare: RARE('Boots', 'Two-Toned Boots'), rareBase: 'Two-Toned Boots' },
  { base: 'poe2' as const, orb: 'Exalted Orb', rare: RARE('Boots', 'Sandsworn Sandals'), rareBase: 'Sandsworn Sandals' }
]

describe.each(GAMES)('the Alt+F card, $base', ({ base, orb, rare, rareBase }) => {
  beforeAll(() => setupRows(base))
  afterAll(() => teardownRows(base))

  it('a Loot row: its step, its price, and each key 1 to 5 in the filter', () => {
    const c = open(base, ORB(orb))
    expect(c.card.onRow.value).toBe(true)
    expect(c.card.verdict.value).toBe(`Shows · ${c.card.steps.value.find(s => s.on)!.label}`)
    expect(c.card.why.value).toMatch(/^Counts .+ → .+\. Set by All loot\.$/)
    expect(c.card.price.value).toMatch(/^~.+ \(.+\)$/)
    expect(c.card.auto.value).toMatchObject({ label: 'By price', on: true })
    for (const n of ['5', '3', '1', '2', '4']) {
      expect(press(c, n).final?.block.tier).toBe(`s${n}`)
      expect(c.card.steps.value.filter(s => s.on).map(s => s.key)).toEqual([n])
      expect(c.card.auto.value.on).toBe(false)
    }
    expect(press(c, '0').visibility).toBe('Hide')
    expect(c.card.verdict.value).toBe('Hidden')
    expect(c.card.why.value).toContain('Always hide')
    c.card.auto.value.run()
    expect(c.again().visibility).toBe('Show')
    expect(c.config.presets.currency.items).toEqual({})
  })

  // Gear a levelling rule decides said only "Shows" and the rule's tag.
  it('levelling gear: its step, and which levelling rule shows or hides it', () => {
    const at = (cls: string, rarity: string, item: string) => open(base, lines(`Item Class: ${cls}`, `Rarity: ${rarity}`, item, '--------', 'Item Level: 10'), { area: 10 })
    const ring = at('Rings', 'Normal', 'Ruby Ring')
    expect(ring.match().final!.block.type).toBe(LV_GEAR_TYPE)
    expect(ring.card.verdict.value).toBe('Shows · Normal')
    expect(ring.card.why.value).toBe('The levelling rules show it: jewellery until Act 2.')
    expect(ring.card.steps.value.filter(s => s.on).map(s => s.label)).toEqual(['Normal'])
    // A key gives it a rule of its own, as before.
    press(ring, '4')
    expect(ring.card.why.value).toBe('Your own rule for this item.')
    const flask = at('Life Flasks', 'Normal', base === 'poe2' ? 'Lesser Life Flask' : 'Small Life Flask')
    expect(flask.match().visibility).toBe('Hide')
    expect(flask.card.verdict.value).toBe('Hidden')
    expect(flask.card.why.value).toMatch(/^The levelling rules hide it: .+ once two newer sizes drop\.$/)
  })

  // Below maps the levelling rules can show it louder than its price does, or
  // at all: the card goes by the rule that catches it there.
  it.each([10, 80])('the levelling rules: the rule that catches it decides, area %i', area => {
    let other = 0
    for (const level of [0, 3, 6]) {
      for (const [name, n] of [['Scroll of Wisdom', 1], ['Orb of Transmutation', 10], ['Orb of Augmentation', 1], ["Blacksmith's Whetstone", 10], [orb, 1]] as const) {
        const c = open(base, ORB(name, n), { level, area })
        const m = c.match()
        const tier = /^s([1-5])$/.exec(m.final?.block.tier ?? '')?.[1]
        const at = `${name} x${n}, strictness ${level}`
        expect(c.card.visible.value, at).toBe(m.visibility !== 'Hide')
        expect(c.card.steps.value.filter(s => s.on).map(s => s.key), at).toEqual(tier ? [tier] : [])
        if (tier) expect(c.card.verdict.value, at).toBe(`Shows · ${c.card.steps.value.find(s => s.on)!.label}`)
        if (!/^The levelling rules/.test(c.card.why.value)) continue
        other++
        expect(m.final!.block.comment, at).toContain('levelling: ')
        expect(c.card.why.value, at).toBe(`The levelling rules show it at ${c.card.steps.value.find(s => s.on)!.label} below maps.`)
      }
    }
    // In maps they have no say (PoE 2's waystones start at 65).
    if (area > (base === 'poe2' ? 64 : 67)) expect(other).toBe(0)
    else expect(other).toBeGreaterThan(0)
  })

  it('a whole rule hidden in an older version: Hidden, and says so', () => {
    for (const text of [ORB(orb), rare]) {
      const c = open(base, text)
      const b = c.again().final!.block
      c.config.edits = [{ id: 1, kind: 'visibility', type: b.type!, tier: b.tier!, visibility: 'Hide' }]
      const m = c.again()
      expect(m.visibility).toBe('Hide')
      expect(c.card.visible.value).toBe(false)
      // A rule above might still show it, when the copy doesn't say enough.
      expect(c.card.verdict.value).toBe(m.uncertain.some(u => u.block.visibility !== 'Hide') ? 'Probably shows' : 'Hidden')
      expect(c.card.why.value).toMatch(/^An older change of yours hides this whole rule \(.+\)\. Drop it in the editor, on History\.$/)
      expect(c.card.steps.value.some(s => s.on)).toBe(false)
      c.config.edits = []
      c.again()
      expect(c.card.verdict.value).toMatch(/^Shows · /)
      expect(c.card.why.value).not.toContain('older change')
    }
  })

  it('a pile counts as a pile', () => {
    const c = open(base, ORB(orb, 7))
    expect(c.card.price.value).toMatch(/ each, 7 of them /)
  })

  it('keeps the rest of the row: its price, bias and look', () => {
    const kept = { price: 3, mult: 1.5, look: { fontSize: 40 } }
    const c = open(base, ORB(orb), { items: { [orb]: { ...kept } } })
    expect(c.card.price.value).toContain('(yours)')
    press(c, '4')
    expect(c.config.presets.currency.items[orb]).toEqual({ ...kept, step: 4 })
    c.card.auto.value.run()
    expect(c.config.presets.currency.items[orb]).toEqual(kept)
  })

  it('a rare: scored, and a key ranks its base for that step', () => {
    const c = open(base, rare)
    expect(c.card.byScore.value).toBe(true)
    expect(c.card.price.value).toBe('No price: scored by its base and mods')
    expect(c.card.why.value).toMatch(/points, shows from/)
    const can = c.card.steps.value.filter(s => !s.disabled)
    expect(can.length).toBeGreaterThan(0)
    expect(c.card.steps.value.map(s => s.key)).toEqual(['1', '2', '3', '4'])
    for (const s of can) {
      expect(press(c, s.key).final?.block.tier, s.title).toBe(`s${s.key}`)
      expect(c.card.steps.value.find(x => x.on)?.key).toBe(s.key)
    }
    expect(press(c, '0').visibility).toBe('Hide')
    expect(c.config.presets.weights.bases).toEqual({ [rareBase]: 'off' })
    c.card.auto.value.run()
    expect(c.config.presets.weights.bases).toEqual({})
  })

  // A rare, a white one and (PoE 1) a flask: a number key sets the rank of its base.
  it('a base in Never on Base ranks: hidden in every rarity, and By score takes it back', () => {
    for (const text of [rare, lines('Item Class: Boots', 'Rarity: Magic', rareBase, '--------', 'Item Level: 84', '--------', 'Unidentified')]) {
      const c = open(base, text, { level: 1 })
      c.config.presets.weights.bases = { [rareBase]: 'never' }
      c.again()
      expect(c.card.verdict.value).toBe('Hidden')
      expect(c.card.hide.value.on).toBe(true)
      expect(c.card.why.value).toContain(`${rareBase}: Always hide.`)
      c.card.auto.value.run()
      expect(c.config.presets.weights.bases).toEqual({})
    }
  })

  it('By score takes back the rank a number key set', () => {
    const white = lines('Item Class: Boots', 'Rarity: Normal', rareBase, '--------', 'Item Level: 84')
    const flask = lines('Item Class: Utility Flasks', 'Rarity: Normal', 'Quicksilver Flask', '--------', 'Item Level: 84')
    for (const text of base === 'poe1' ? [rare, white, flask] : [rare, white]) {
      const c = open(base, text)
      const was = c.again().final?.block.tier
      if (!c.card.byScore.value) continue
      expect(c.card.auto.value, text).toMatchObject({ label: 'By score', on: true })
      const other = c.card.steps.value.find(s => !s.disabled && !s.on)!
      press(c, other.key)
      expect(Object.keys(c.config.presets.weights.ranks), text).toHaveLength(1)
      expect(c.card.auto.value.on, text).toBe(false)
      c.card.auto.value.run()
      expect(c.config.presets.weights.ranks, text).toEqual({})
      expect(c.again().final?.block.tier, text).toBe(was)
      expect(c.card.auto.value.on, text).toBe(true)
    }
    // Hidden after a rank: one press takes back both.
    const c = open(base, rare)
    press(c, c.card.steps.value.find(s => !s.disabled && !s.on)!.key)
    press(c, '0')
    c.card.auto.value.run()
    expect(c.config.presets.weights).toMatchObject({ ranks: {}, bases: {} })
  })

  it('anything else: a rule of its own, and back', () => {
    // With the Loot tab off, the skeleton's own rules decide.
    const c = open(base, ORB(orb), { tweak: s => { s.on = false } })
    c.again()
    expect(c.card.byLoot.value).toBe(false)
    expect(press(c, '3')).toMatchObject({ visibility: 'Show', final: { block: { type: 'woke->own' } } })
    expect(c.card.steps.value.filter(s => s.on).map(s => s.key)).toEqual(['3'])
    expect(c.card.why.value).toBe('Your own rule for this item.')
    expect(press(c, '0').visibility).toBe('Hide')
    expect(c.config.edits).toHaveLength(1)
    c.card.auto.value.run()
    expect(c.config.edits).toEqual([])
    expect(c.again().final?.block.type).not.toBe('woke->own')
  })

  it("an item the filter can't name has no rule of its own to set, and one made before says it's left out", () => {
    const c = open(base, ORB('Golden Nothing'), { tweak: s => { s.on = false } })
    expect([c.card.hide.value, ...c.card.steps.value].every(s => s.disabled && /can't name this item/.test(s.title))).toBe(true)
    const known = open(base, ORB(orb), { tweak: s => { s.on = false } })
    known.again()
    press(known, '3')
    const edit = { ...known.config.edits[0], id: 9, base: 'Golden Nothing' } as FilterEdit
    const { results, doc } = known.compose([known.config.edits[0], edit])
    expect(results.get(9)).toMatchObject({ ok: false, unnamed: true })
    expect(results.get(known.config.edits[0].id)!.ok).toBe(true)
    expect(doc.blocks.filter(b => b.editId != null && !b.disabled).map(b => b.editId)).toEqual([known.config.edits[0].id])
  })

  it('Go to rule opens the row on the Loot tab, or Gear', () => {
    expect(open(base, ORB(orb)).card.goTo.value?.at.tier).toMatch(new RegExp(`^cat:[a-z0-9]+:${orb}$`))
    expect(open(base, rare).card.goTo.value?.at).toEqual({ type: 'woke->weights', tier: 'weights' })
  })

  it('Go to rule on one of the filter\'s plain rules opens the item\'s row too, as the price check\'s does', () => {
    const c = open(base, ORB(orb), { tweak: x => { x.on = false } })
    const block = c.match().final!.block
    expect(block.type).toBe('woke->rest')
    expect(c.card.goTo.value?.at.tier).toMatch(new RegExp(`^cat:[a-z0-9]+:${orb}$`))
    expect(lootPlaceOf(c.store, c.facts, block)).toMatchObject({ name: orb, label: c.card.placeOf(block) })
    // Before prices are in a priced item is on one of these: the jump waits here too.
    expect(c.card.goToWaits.value).toBe(false)
    const lookup = c.store.prices.lootLookup as { value: unknown }
    lookup.value = null
    expect(c.card.goToWaits.value).toBe(true)
  })

  it('a jump made before prices are in waits for them and finds the row', async () => {
    const c = open(base, ORB(orb))
    const block = c.match().final!.block
    const lookup = c.store.prices.lootLookup as { value: unknown }
    const now = lookup.value
    lookup.value = null
    expect(lootPlaceOf(c.store, c.facts, block)).toBeNull()
    // Alt+F's Go to rule waits the same way (SampleCard.vue).
    expect(c.card.goToWaits.value).toBe(true)
    const waits = pricesIn(c.store, 60_000)
    lookup.value = now
    await waits
    expect(lootPlaceOf(c.store, c.facts, block)?.name).toBe(orb)
    expect(c.card.goToWaits.value).toBe(false)
    expect(c.card.goTo.value?.at.tier).toMatch(new RegExp(`:${orb}$`))
    // They never come: it gives up, and the next jump doesn't wait again.
    lookup.value = null
    await pricesIn(c.store, 5)
    await pricesIn(c.store, 60_000)
    lookup.value = now
  })
})

describe('the Alt+F card on a gem', () => {
  beforeAll(() => setupRows('poe1'))
  afterAll(() => teardownRows('poe1'))
  const GEM = (cls: string, name: string, level: number) => lines(`Item Class: ${cls}`, 'Rarity: Gem', name, '--------', 'Spell, Cold', `Level: ${level}`, '--------', 'Requirements:', `Level: ${level}`)

  it('a number key and Hide take the band it is on, not its cheaper one', () => {
    for (const [key, verdict] of [['1', 'Shows · Small'], ['0', 'Hidden']]) {
      const c = open('poe1', GEM('Support Gems', 'Enlighten Support', 3))
      expect(c.card.onRow.value).toBe(true)
      press(c, key)
      expect(c.card.verdict.value).toBe(verdict)
    }
  })

  it('a transfigured gem whose other version decides says so', () => {
    const c = open('poe1', GEM('Skill Gems', 'Ice Nova of Frostbolts', 1))
    press(c, '0')
    expect(c.card.verdict.value).not.toBe('Hidden')
    expect(c.card.why.value).toBe("The filter can't tell the versions of Ice Nova apart, so the loudest one's step decides.")
  })
})

describe('the Alt+F card on a special item', () => {
  beforeAll(() => setupRows('poe1'))
  afterAll(() => teardownRows('poe1'))
  const ITEMS = [
    ['Trinket', lines('Item Class: Trinkets', 'Rarity: Rare', "Thief's Trinket", '--------', 'Item Level: 80', '--------', 'Unidentified')],
    ['Relic, the good kinds', lines('Item Class: Relics', 'Rarity: Magic', 'Urn Relic', '--------', 'Item Level: 80', '--------', 'Unidentified')],
    ['Rare or white idol', lines('Item Class: Idols', 'Rarity: Rare', 'Minor Idol', '--------', 'Item Level: 80', '--------', 'Unidentified')]
  ]

  it.each(ITEMS)('%s: every key is the step in the filter, and Hide hides it', (name, text) => {
    const c = open('poe1', text)
    expect(c.card.onRow.value).toBe(true)
    // Points typed on Gear give way to a key.
    c.config.presets.weights.cases = { [name]: 80 }
    c.config.presets.weights.caseAlways = [name]
    for (const [key, verdict] of [['3', 'Shows · Decent'], ['1', 'Shows · Small'], ['5', 'Shows · Tink'], ['0', 'Hidden']]) {
      press(c, key)
      expect(c.config.presets.currency.items[name].step).toBe(Number(key))
      expect(c.card.verdict.value, key).toBe(verdict)
    }
  })
})

describe('the Alt+F card names the right mark', () => {
  describe('a base called Imbued', () => {
    beforeAll(() => setupRows('poe1'))
    afterAll(() => teardownRows('poe1'))

    it.each(['Normal', 'Magic'])('Imbued Wand, %s: a plain wand, not an imbued gem', rarity => {
      const wand = (name: string) => lines('Item Class: Wands', `Rarity: ${rarity}`, name, '--------', 'Item Level: 60', ...(rarity === 'Magic' ? ['--------', 'Unidentified'] : []))
      const c = open('poe1', wand('Imbued Wand'), { level: 4 })
      expect(c.facts.imbued).toBe(false)
      // As another wand no better than it.
      const other = open('poe1', wand('Prophecy Wand'), { level: 4 })
      expect(c.card.goTo.value?.label).toBe(other.card.goTo.value?.label)
      expect(c.match().final?.block.conditions.some(x => x.key === 'Imbued')).toBe(false)
    })

    it('an imbued gem still is one, parsed or not', () => {
      const gem = lines('Item Class: Skill Gems', 'Rarity: Gem', 'Arc', '--------', 'Imbued', '--------', 'Level: 20')
      expect(itemFacts(gem, null).imbued).toBe(true)
      expect(itemFacts(lines('Item Class: Stackable Currency', 'Rarity: Currency', 'Imbued Catalyst'), null).imbued).toBe(false)
    })
  })

  describe.each([['poe1' as const, 86, 'Boots', 'Iron Greaves'], ['poe2' as const, 82, 'Boots', 'Rough Greaves']])('white or magic at the top item level, %s', (base, ilvl, cls, name) => {
    beforeAll(() => setupRows(base))
    afterAll(() => teardownRows(base))

    it(`says ${ilvl}, as the rule in the filter does`, () => {
      const c = open(base, lines(`Item Class: ${cls}`, 'Rarity: Normal', name, '--------', `Item Level: ${ilvl}`), { level: 4 })
      c.config.presets.weights.always = ['w86']
      const rule = c.again().final!.block
      expect(rule.conditions.filter(x => x.key === 'ItemLevel').map(x => `${x.op} ${x.values}`)).toContain(`>= ${ilvl}`)
      expect(rule.comment).toContain(`always: white or magic, ilvl ${ilvl}`)
      expect(c.card.why.value).toMatch(new RegExp(`^Always shows: White or magic, ilvl ${ilvl}\\. `))
      expect(chipLabel('i86')).toBe(`ilvl ${ilvl}`)
    })
  })
})
