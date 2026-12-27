// Today's skeleton texts, and the number and sorting ways the port copies.
import { it } from 'vitest'
import * as Data from '@/assets/data'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { setTuning, TUNING_IDS } from '@/web/woke/loot-filter/tuning'
import { ownBaseText, ownUniqueSpecials } from '@/web/woke/loot-filter/own-base'
import { ownBaseText2 } from '@/web/woke/loot-filter/own-base2'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { saveJson, saveTexts } from './save'

const HEADS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']

it('base texts', () => {
  const all = () => {
    const out: any[] = []
    for (const game of ['poe1', 'poe2'] as const) {
      lootGame.value = game
      for (const tuning of TUNING_IDS) {
        setTuning(tuning)
        for (const head of [...HEADS, null]) {
          for (const [cap, from] of head === '4-VERY-STRICT' ? [[null, 1], [2, 1], [null, 12]] as const : [[null, 1]] as const) {
            const text = game === 'poe2' ? ownBaseText2(head, cap, from) : ownBaseText(head, cap)
            out.push({ id: `${game} ${tuning} ${head} ${cap} ${from}`, input: { game, tuning, head, cap, from }, text })
          }
        }
      }
    }
    setTuning('std')
    lootGame.value = 'poe1'
    return out
  }
  saveTexts('base', all(), all())
})

it('round trips changed rules', () => {
  const doc = parseFilter(ownBaseText('2-SEMI-STRICT'))
  for (const b of doc.blocks) b.dirty = true
  lootGame.value = 'poe2'
  const doc2 = parseFilter(ownBaseText2('2-SEMI-STRICT'))
  for (const b of doc2.blocks) b.dirty = true
  const specials2 = ownUniqueSpecials()
  lootGame.value = 'poe1'
  const specials = ownUniqueSpecials()
  const cases = () => [{ id: 'poe1', text: serializeFilter(doc) }, { id: 'poe2', text: serializeFilter(doc2) },
    ...[specials, specials2].map((s, i) => ({ id: `specials${i + 1}`, text: s.map(b => b.raw.join('\n')).join('\n') }))]
  saveTexts('dirty', cases(), cases())
})

it('numbers and sorting', async () => {
  const names = async (game: 'poe1' | 'poe2') => {
    Data.useGameData(game)
    await Data.init('en')
    return [...new Set([...Data.ITEMS_ITERATOR('"namespace":"')].map(i => i.refName))]
  }
  const all = [...new Set([...await names('poe2'), ...await names('poe1')])]
  const once = () => {
    const nums: number[] = []
    for (let i = 0; i < 400; i++) nums.push(((i * 7919) % 1009) / 37, (i * 104729) % 977 / 1000, i * 0.125, i / 20 + 0.005)
    return {
      sorted: [...all].sort((a, b) => a.localeCompare(b)),
      nums: nums.map(n => [n, Math.round(n), Number(n.toFixed(1)), Number(n.toFixed(2)), Number(n.toPrecision(2)), Number(n.toPrecision(3)), Math.log2(n + 1), String(n * 1.1)]),
      pow2: Array.from({ length: 600 }, (_, i) => Math.pow(2, (i - 300) / 10)),
      // As the app uses them: rounded. (Unrounded, V8's last digit can differ for whole exponents.)
      pow125: Array.from({ length: 24 }, (_, i) => Math.round(1.25 ** (i - 4) * 20) / 20)
    }
  }
  saveJson('js', once)
})
