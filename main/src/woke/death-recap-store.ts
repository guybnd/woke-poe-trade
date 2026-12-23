// Your deaths and the mods of your maps, for Sessions: one JSON file for all leagues, kept out of config.json
// so a long list of deaths doesn't slow down every settings save.
// <userData>/woke-death-recap/deaths.json (PoE 2: woke-death-recap-poe2).
import path from 'path'
import { gameDataDir, readJsonStrict, writeAtomic, writeQueue } from './data-files'
import type { WokeHandlers } from '../../../ipc/woke-ops'

const file = () => path.join(gameDataDir('woke-death-recap'), 'deaths.json')
const queued = writeQueue()

// Resolves once every deaths write asked for so far is on disk (quitting).
export async function deathWritesDone (): Promise<void> {
  await queued(async () => {})
}

export const deathRecapHandlers: Partial<WokeHandlers> = {
  // A locked or damaged file throws (see readJsonStrict), so the overlay never
  // takes it for an empty history and saves over it.
  'death-recap-read': async () => {
    const saved = await readJsonStrict<{ deaths?: unknown, runs?: unknown }>(file(), {})
    return {
      deaths: Array.isArray(saved?.deaths) ? saved.deaths : [],
      runs: Array.isArray(saved?.runs) ? saved.runs : []
    }
  },
  'death-recap-write': async ({ deaths, runs }) => {
    if (!Array.isArray(deaths) || !Array.isArray(runs)) throw new Error('Deaths history is malformed.')
    return await queued(async () => {
      await writeAtomic(file(), JSON.stringify({ deaths, runs }))
      return true
    })
  }
}
