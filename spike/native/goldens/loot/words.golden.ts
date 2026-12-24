// Every kind of rule both games' filters write, in words: its name, and why it
// shows or hides an item (rule-names.ts). Same settings as today's own test.
import { it } from 'vitest'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { ownBaseText2 } from '@/web/woke/loot-filter/own-base2'
import { ruleLabel, type FilterBlock } from '@/web/woke/loot-filter/parse'
import { keyWord } from '@/web/woke/loot-filter/rule-conds'
import { chancingWhy, keptUniqueWhy, plainFlaskWhy, restWhy, ruleNote, type PlainContext } from '@/web/woke/loot-filter/rule-names'
import { BASES, LEVEL_TEXT, rowsCase, setupRows, teardownRows } from '../../../../renderer/test/helpers/loot-rows'
import { saveJson } from './save'

const CHANCE = [{ base: 'Heavy Belt', avg: 1000, uniques: [] }, { base: 'Leather Belt', avg: 10, uniques: [] }]
const build = { buildName: 'Test', gems: ['Fireball'], uniqueBases: ['Glorious Plate'], rareBases: ['Glorious Plate'], linkColours: ['r', 'g', 'b'], weaponClasses: ['Bows'] }
const PLAIN: PlainContext[] = [
  { visible: true, loot: 'on', gear: true, newestFlasks: false, inMaps: false }, { visible: false, loot: 'on', gear: true, newestFlasks: true, inMaps: true },
  { visible: true, loot: 'off', gear: false, newestFlasks: false, inMaps: false }, { visible: true, loot: 'later', gear: false, newestFlasks: false, inMaps: false }
]

it.each(BASES)('%s', async base => {
  await setupRows(base)
  saveJson(`words-${base}`, () => {
    const seen = new Map<string, unknown>()
    const keys = new Set<string>()
    for (const [level, head] of LEVEL_TEXT.entries()) {
      for (const [from, all] of [[1, false], [8, false], [17, false], [1, true]] as const) {
        const made = rowsCase(base, { level, tweak: c => { c.mapFrom = from } })
        const presets = JSON.parse(JSON.stringify(made.config.presets))
        if (all) for (const p of Object.values(presets) as Array<{ on?: boolean }>) if (p && typeof p === 'object' && 'on' in p) p.on = true
        const input = { ...made.input, presets, edits: [], ...(all ? { build, prices: { ...made.input.prices, chance: CHANCE, divine: 200 } } : {}) } as typeof made.input
        for (const b of composeFilter(base === 'poe2' ? ownBaseText2(head, null, from) : ownBaseText(head), input).doc.blocks as FilterBlock[]) {
          b.conditions.forEach(c => keys.add(c.key))
          const { type, tier, comment } = b
          const conds = b.conditions.filter(c => ['AreaLevel', 'Quality', 'Rarity', 'WaystoneTier'].includes(c.key)).map(c => ({ key: c.key, op: c.op, values: c.values }))
          const id = JSON.stringify([type, tier, comment, conds])
          if (seen.has(id)) continue
          seen.set(id, {
            type, tier, comment, conds,
            label: ruleLabel(type, tier),
            rest: type === 'woke->rest' ? PLAIN.map(p => restWhy(b, p)) : [],
            kept: tier?.startsWith('u-') ? keptUniqueWhy(tier) : null,
            flask: plainFlaskWhy(comment),
            chancing: type === 'woke->chancing' ? [chancingWhy(comment, false), chancingWhy(comment, true)] : [],
            note: ruleNote(comment)
          })
        }
      }
    }
    return { rules: [...seen.values()], keys: [...keys].sort().map(k => [k, keyWord(k)]) }
  })
  teardownRows(base)
})
