// Gear by weight and flasks, on the bare skeleton: our defaults at every
// Strictness, and saved settings changed at random.
import { it } from 'vitest'
import { setTuning, TUNING_IDS } from '@/web/woke/loot-filter/tuning'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { ownBaseText2 } from '@/web/woke/loot-filter/own-base2'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { applyWeights, filterBases, normalizeWeights, withLine } from '@/web/woke/loot-filter/weights'
import { applyFlasks } from '@/web/woke/loot-filter/flask-weights'
import { DEFAULT_SEED, idGroups } from '@/web/woke/loot-filter/id-mods'
import { allGearBases } from '@/web/woke/loot-filter/gear-bases'
import { HEADS, random, readJson, useGame, type Game } from './setup'
import { saveJson, saveTexts, type TextCase } from './save'
import { savedWeights } from './saved'

for (const game of ['poe1', 'poe2'] as Game[]) {
  it(game, async () => {
    await useGame(game)
    const affixes = readJson('public/data/affix-tiers.json')
    const bases = allGearBases()
    const build = (raw: any, level: number, ids: boolean, classic: boolean) => {
      const w = normalizeWeights(raw)
      const doc = parseFilter(game === 'poe2' ? ownBaseText2(HEADS[level]) : ownBaseText(HEADS[level]))
      applyWeights(doc, { ...withLine(w, level), level }, filterBases(doc, w.ranks), ids ? idGroups(affixes, DEFAULT_SEED, w.mult) : [])
      applyFlasks(doc, w, classic, level)
      return serializeFilter(doc)
    }
    const all = () => {
      const out: TextCase[] = []
      const add = (id: string, tuning: 'std' | 'woke', raw: any, level: number, ids: boolean, classic: boolean) => {
        setTuning(tuning)
        out.push({ id, input: { tuning, raw, level, ids, classic }, text: build(raw, level, ids, classic) })
      }
      for (const tuning of TUNING_IDS) for (let l = 0; l < 7; l++) add(`${tuning} ${l}`, tuning, { on: true, v: 11 }, l, game === 'poe1', true)
      for (let i = 0; i < 12; i++) {
        const r = random(1000 + i)
        add(`random ${i}`, r.pick(TUNING_IDS), savedWeights(i, bases), r.int(0, 6), game === 'poe1' && r.chance(0.5), r.chance(0.5))
      }
      setTuning('std')
      return out
    }
    saveTexts(`weights-${game}`, all(), all())
    saveJson(`weights-settings-${game}`, () => Array.from({ length: 60 }, (_, i) => {
      const raw = i === 0 ? null : savedWeights(i, bases)
      return [raw, normalizeWeights(raw ?? undefined), normalizeWeights(raw ?? undefined, { restored: true })]
    }))
  })
}
