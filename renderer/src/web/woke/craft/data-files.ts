// The data files Craft reads besides its mod lists (pool.ts), each on first use.
import { liveJson } from '@/web/woke/app/live-json'
import { poe1StatsOf, poe2StatsOf, type StatsOf } from './setup'
import type { EmotionFile } from './poe2/emotions'
import type { CraftGame } from './pool'
import type { ImplicitFile } from './implicits'
import type { ForgeData } from './sim'
import type { SpecialData } from './special'

const bases1 = liveJson<Parameters<typeof poe1StatsOf>[0]>('tips/bases.json')
const extras1 = liveJson<Parameters<typeof poe1StatsOf>[1]>('tips/base-extras.json')
const stats2 = liveJson('poe2/base-drops.json', poe2StatsOf)

/** Each base's level, weapon numbers and implicits (PoE 1: the tooltip files). */
export async function loadBaseStats (game: CraftGame): Promise<StatsOf> {
  if (game === 'poe2') return await stats2.load()
  return poe1StatsOf(...await Promise.all([bases1.load(), extras1.load()]))
}

/** PoE 1's corrupted implicits, by item class. */
export const loadImplicits = liveJson<ImplicitFile>('corrupted-implicits.json').load
export const loadCorruption = liveJson<{ enchants: Array<{ text: string, on: Record<string, string | null> }> }>('poe2/corruption.json').load
export const loadSpecial = liveJson<SpecialData>('poe2/corruption-special.json').load
export const loadForgemarks = liveJson<ForgeData>('poe2/forgemarks.json').load
export const loadEmotions = liveJson<EmotionFile>('poe2/emotions.json').load
