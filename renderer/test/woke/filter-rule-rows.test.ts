// The Rules tab's words and picks, apart from the screen (rule-rows.ts,
// rule-numbers.ts, rule-select.ts), on both games' filters.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { beforeAll, describe, expect, it } from 'vitest'
import { effectScope, nextTick, shallowRef } from 'vue'
import { applyEdits } from '@/web/woke/loot-filter/edits'
import type { FilterEdit } from '@/web/woke/loot-filter/edits'
import { buildTree } from '@/web/woke/loot-filter/groups'
import type { TierNode } from '@/web/woke/loot-filter/groups'
import { buildLadder } from '@/web/woke/loot-filter/ladder'
import { numberChecks } from '@/web/woke/loot-filter/numbers'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { insideRange } from '@/web/woke/loot-filter/rule-numbers'
import { catchAllText, classBasesOf, emptied, firstLive, offWhy, placeText, rangeTwins, touchesTier } from '@/web/woke/loot-filter/rule-rows'
import { useRuleSelect } from '@/web/woke/loot-filter/rule-select'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { FIXTURES, loadGameData } from '../helpers/game-data'
import { neverSink } from '../helpers/neversink'

beforeAll(loadGameData)

const text1 = neverSink('1-REGULAR')
const text2 = zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink2-1.0/1-REGULAR.filter.gz'))).toString('utf8')
const edited = (text: string, edits: FilterEdit[]) => {
  const doc = parseFilter(text)
  applyEdits(doc, edits)
  return doc
}
const groupOf = (doc: FilterDoc, type: string) => buildTree(doc).flatMap(s => s.groups).find(g => g.type === type)!
const tierOf = (doc: FilterDoc, type: string, tier: string) => groupOf(doc, type).tiers.find(t => t.tier === tier)!
const config = (edits: unknown[] = []) => ({ edits, ownBase: false, neversink: { level: 1 } }) as unknown as LootFilterWidget

describe.each([
  { game: 'PoE 1', text: text1, top: 't1exalted', next: 't2divine', range: ['socketslinks', '5linksleveling', 'AreaLevel'], byClass: ['rareblendid', 'wringsblend'] },
  { game: 'PoE 2', text: text2, top: 's', next: 'a', range: ['rr', 't1_other', 'ItemLevel'], byClass: ['endgame->salvagable', 'quality2flask'] }
])('a tier in words, $game', ({ text, top, next, range, byClass }) => {
  const doc = parseFilter(text)

  it('says where the rule sits', () => {
    expect(placeText(doc, 'currency', tierOf(doc, 'currency', top))).toMatch(/^Rule \d+ of \d+ · /)
    expect(placeText(null, 'currency', tierOf(doc, 'currency', top))).toBe('')
    const [type, tier] = byClass
    expect(placeText(doc, type, tierOf(doc, type, tier))).toMatch(/checked top to bottom, first match wins$/)
  })

  it('says why a rule is off', () => {
    const t = tierOf(doc, 'currency', top)
    expect(offWhy(config(), 'currency', t)).toBe('Off in the filter file')
    expect(offWhy(config([{ kind: 'visibility', type: 'currency', tier: top, on: false }]), 'currency', t)).toBe('You turned this off')
    // Every item moved to the next tier: nothing left to turn on.
    const moves = t.bases.map((base, i) => ({ id: i + 1, kind: 'move', type: 'currency', base, from: top, to: next })) as FilterEdit[]
    const empty = tierOf(edited(text, moves), 'currency', top)
    expect(emptied(empty)).toBe(true)
    expect(offWhy(config(), 'currency', empty)).toBe('Every item was moved out of it')
  })

  it('keeps a number inside the rule\'s range', () => {
    const [type, tier, key] = range
    const checks = numberChecks(firstLive(tierOf(doc, type, tier)).conditions)
    const at = (b: string) => checks.find(c => c.key === key && c.bound === b)!.value
    expect(insideRange(checks, key, 'min', at('max') + 5)).toMatchObject({ value: at('max'), why: expect.stringContaining('can\'t start above') })
    expect(insideRange(checks, key, 'max', at('min') - 1)).toMatchObject({ value: at('min'), why: expect.stringContaining('can\'t stop below') })
    expect(insideRange(checks, key, 'min', at('min') + 1)).toEqual({ value: at('min') + 1 })
  })

  it('lists the bases of a rule by class, none for a rule that names its items or is off', () => {
    const t = tierOf(doc, byClass[0], byClass[1])
    expect(classBasesOf(t)!.length).toBeGreaterThan(1)
    expect(classBasesOf({ ...t, disabled: true })).toEqual([])
    expect(classBasesOf(tierOf(doc, 'currency', top))).toEqual([])
    expect(classBasesOf(null)).toEqual([])
  })

  it('a jump waits for the tab to scroll to it; the first group opens by itself', async () => {
    const loaded = shallowRef<FilterDoc | null>(null)
    const scope = effectScope()
    const sel = scope.run(() => useRuleSelect(() => loaded.value))!
    loaded.value = doc
    await nextTick()
    expect(sel.selType.value).toBe('currency')
    expect(sel.selTier.value).toBe(sel.lad.value.rows[0].tiers[0].tier)
    expect(sel.reveal.value).toBeNull()
    const [base] = tierOf(doc, 'currency', next).bases
    sel.goToTier('currency', next, base)
    expect([sel.selTier.value, sel.picked.value, sel.reveal.value]).toEqual([next, [base], next])
    // An undo takes the picked item off the tier.
    loaded.value = edited(text, [{ id: 1, kind: 'move', type: 'currency', base, from: next, to: top } as unknown as FilterEdit])
    await nextTick()
    expect(sel.picked.value).toEqual([])
    scope.stop()
  })
})

it('rows with the same range are told apart, and a rule with no numbers takes the rest', () => {
  const doc = parseFilter([
    'Show # $type->a $tier->x', '\tItemLevel >= 82', '\tClass == "Rings"',
    'Show # $type->a $tier->y', '\tItemLevel >= 82', '\tClass == "Belts"',
    'Show # $type->a $tier->z', '\tItemLevel >= 60', ''
  ].join('\n'))
  const tiers = groupOf(doc, 'a').tiers
  const row = (t: TierNode) => ({ tiers: [t], range: { lo: 82, hi: Infinity }, section: null })
  const lad = { ...buildLadder(tiers), axis: 'ItemLevel', rows: tiers.map((t, i) => ({ ...row(t), range: { lo: i < 2 ? 82 : 60, hi: Infinity } })) } as unknown as ReturnType<typeof buildLadder>
  expect(rangeTwins(lad).size).toBe(1)
  expect(catchAllText(lad, lad.rows[0])).toBe('Everything else')
  expect(catchAllText({ ...lad, rows: [lad.rows[0]] }, lad.rows[0])).not.toBe('Everything else')
})

it('a move touches both its tiers, a group change none', () => {
  const move = { id: 1, kind: 'move', type: 'currency', base: 'Divine Orb', from: 'a', to: 'b' } as FilterEdit
  expect(['a', 'b', 'c'].map(t => touchesTier(move, t))).toEqual([true, true, false])
  expect(touchesTier({ id: 2, kind: 'group', type: 'currency', hidden: true } as FilterEdit, 'a')).toBe(false)
})
