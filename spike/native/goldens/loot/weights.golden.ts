// Gear by weight and flasks, on the bare skeleton: our defaults at every
// Strictness, and saved settings changed at random.
import { it } from 'vitest'
import { setTuning, TUNING_IDS } from '@/web/woke/loot-filter/tuning'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { ownBaseText2 } from '@/web/woke/loot-filter/own-base2'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { applyWeights, filterBases, normalizeWeights, withLine, WEIGHT_ROWS, LOOK_KEYS, LOOK_CHANNELS } from '@/web/woke/loot-filter/weights'
import { applyFlasks } from '@/web/woke/loot-filter/flask-weights'
import { DEFAULT_SEED, idGroups } from '@/web/woke/loot-filter/id-mods'
import { allGearBases } from '@/web/woke/loot-filter/gear-bases'
import { HEADS, random, readJson, useGame, type Game } from './setup'
import { saveJson, saveTexts, type TextCase } from './save'

const KEYS = WEIGHT_ROWS.map(r => r.key)
function saved (seed: number, bases: string[]): any {
  const r = random(seed)
  const mults = [0, 0.05, 0.1, 0.25, 0.5, 0.7, 0.85, 1, 1.2, 1.4, 1.5, 2, 3, 4, 6, 8, 12, 16, 24, 32, 64, 128]
  const w: any = { on: true, v: r.pick([undefined, 1, 3, 4, 6, 7, 9, 10, 11, 11, 11, 11]) }
  if (r.chance(0.8)) w.mult = Object.fromEntries(r.some(KEYS, r.pick([0.1, 0.3, 1])).map(k => [k, r.chance(0.02) ? 'x' : r.pick(mults)]))
  if (w.mult && r.chance(0.2)) w.mult.qual = r.pick([4, 8, 12])
  if (r.chance(0.5)) w.need = r.pick([4, 38, 13.93, 27.86, 111.4, 500])
  if (r.chance(0.4)) w.loud = r.pick([[16, 64, 256], [32, 73.52, 256], [10, 5, 3], [40, 40, 900]])
  if (r.chance(0.5)) w.lineV = 1
  if (r.chance(0.5)) w.always = [...r.some(KEYS, 0.2), ...(r.chance(0.2) ? ['qual', 'nope'] : [])]
  if (r.chance(0.4)) w.look = Object.fromEntries(LOOK_CHANNELS.map(c => [c.key, r.some([...LOOK_KEYS, 'nope'], c.key === 'border' ? 0.6 : 0.3)]))
  if (r.chance(0.4)) w.off = r.some(KEYS, 0.15)
  if (r.chance(0.4)) w.ranks = Object.fromEntries(Array.from({ length: 12 }, () => [r.pick(bases), r.pick(['x1', 'x2', 'r1', 'r2', 'r3', 'r0', 'rj'])]))
  if (r.chance(0.4)) w.bases = Object.fromEntries(Array.from({ length: 5 }, () => [r.pick(bases), r.pick(['always', 'off', 'what'])]))
  if (r.chance(0.3)) w.flaskLine = r.pick([2, 4, 8, 16])
  if (r.chance(0.4)) {
    w.flasks = Object.fromEntries(['flasks', 'tinctures', 'charms', 'lifemana'].filter(() => r.chance(0.6)).map(k => [k, {
      rank: { r1: r.pick(mults), rj: r.pick(mults) }, q: [1, 2, 1, 3], i85: r.pick([1, 2, 4]), need: r.pick([2, 4, 8]), loud: r.pick([[2, 4, 8], [1, 2, 3], [3, 2, 1]]), off: r.some(['r1', 'q21', 'q30', 'i85', 'zz'], 0.3)
    }]))
  }
  if (r.chance(0.3)) w.cases = { 'a case': r.int(-120, 320), other: 5 }
  if (r.chance(0.3)) { w.caseOff = ['x', 'x', 3]; w.caseAlways = ['y'] }
  return JSON.parse(JSON.stringify(w))
}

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
        add(`random ${i}`, r.pick(TUNING_IDS), saved(i, bases), r.int(0, 6), game === 'poe1' && r.chance(0.5), r.chance(0.5))
      }
      setTuning('std')
      return out
    }
    saveTexts(`weights-${game}`, all(), all())
    saveJson(`weights-settings-${game}`, () => Array.from({ length: 60 }, (_, i) => {
      const raw = i === 0 ? null : saved(i, bases)
      return [raw, normalizeWeights(raw ?? undefined), normalizeWeights(raw ?? undefined, { restored: true })]
    }))
  })
}
