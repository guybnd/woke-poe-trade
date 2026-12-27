// What the goldens share: the game's data as today's app has it, and a
// repeatable random.
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { setBaseFacts2 } from '@/web/woke/loot-filter/base-facts'
import { loadBaseRanks, ranks2, setBaseRanks2 } from '@/web/woke/loot-filter/base-ranks'
import { setTuning } from '@/web/woke/loot-filter/tuning'

export const RENDERER = path.resolve(__dirname, '../../../../renderer')
export const readJson = (rel: string): any => JSON.parse(fs.readFileSync(path.join(RENDERER, rel), 'utf8'))
const SRC = 'src/web/woke/loot-filter/'
export const HEADS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']

export type Game = 'poe1' | 'poe2'
export async function useGame (game: Game) {
  Data.useGameData(game)
  await Data.init('en')
  lootGame.value = game
  setTuning('std')
  if (game === 'poe2') {
    setBaseFacts2(readJson(`${SRC}poe2/base-facts2.json`))
    setBaseRanks2(ranks2(readJson(`${SRC}poe2/shadow/base-ranks2.json`), readJson(`${SRC}poe2/shadow/new-bases10.json`).bases))
  } else await loadBaseRanks()
}

export function random (seed: number) {
  const next = () => {
    seed = (seed + 0x6D2B79F5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  const pick = <T>(list: readonly T[]): T => list[Math.floor(next() * list.length)]
  return {
    next,
    pick,
    chance: (p: number) => next() < p,
    int: (lo: number, hi: number) => lo + Math.floor(next() * (hi - lo + 1)),
    some: <T>(list: readonly T[], p: number) => list.filter(() => next() < p)
  }
}
export type Random = ReturnType<typeof random>
