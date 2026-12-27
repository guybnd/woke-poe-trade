// What the filter makes of every area id: a town or hub, and whether its level
// counts for auto strictness (store.ts's log handler, strictness.ts).
import fs from 'fs'
import path from 'path'
import { it } from 'vitest'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import { isTownLike } from '@/web/woke/campaign/log-parse'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { ladderZone } from '@/web/woke/loot-filter/strictness'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { saveJson } from './save'

const root = path.resolve(__dirname, '../../../..')
const read = (f: string) => fs.readFileSync(path.join(root, f), 'utf8')
// Ids no table has: shapes, and near misses.
const ODD = ['MapWorldsStrand', 'MapWorldsNewThing', 'MapHideoutFelled_Claimable', 'maphideoutfelled_claimable', 'MapHideoutFelled', 'HideoutAlpine', 'G1_4', 'P2_1', 'G1_town', 'g1_4', 'G12', 'GX_1', '1_1_town', '2_10_1', '1_12_3', '1_0_2', '1_5_', '12', 'HeistHub', 'Menagerie_Hub', 'SanctumFoyer_1', 'KalguuranSettlersLeague', 'KalguuranSettlersLeague2', 'Abyss_Hub', 'Abyss_Depths9', 'MapSideArea1_1', 'MapAtlasEncounterX', 'MapUberBoss_X', 'MapLeaguePortal_2', 'MapVoidReliquary2', 'MapWorldsMemoryBoss2_Uber', 'MapAtziri1', 'Delve_Main', 'EndGame_Labyrinth_boss_1', 'ExpeditionSubArea_Boss', 'Sanctum_1', 'Conquerors_Castle', '', '_', 'é_1']

function ids (): string[] {
  const all = new Set(ODD)
  const add = (text: string) => { for (const m of text.matchAll(/(?<![\w])((?:Map|Hideout|Heist|Delve|Settlers|EndGame|Abyss|Synthesis|Atlas)\w+|\d+_\d+_\w+)/g)) all.add(m[1]) }
  add(read('renderer/src/web/woke/campaign/route/data.json'))
  add(read('renderer/src/web/woke/shared/boss-areas.ts'))
  for (const f of fs.readdirSync(path.join(root, 'testing/fixtures/client-logs'))) add(fs.statSync(path.join(root, 'testing/fixtures/client-logs', f)).isFile() ? read(`testing/fixtures/client-logs/${f}`) : '')
  for (const id of Object.keys(JSON.parse(read('renderer/public/data/poe2/areas.json')).areas)) all.add(id)
  return [...all].sort()
}

it.each(['poe1', 'poe2'] as const)('%s', game => {
  lootGame.value = game
  const areas = new Poe2Areas(JSON.parse(read('renderer/public/data/poe2/areas.json')))
  const answers = (table: boolean) => {
    useAreaRules(game === 'poe2' ? poe2AreaRules(table ? areas : null) : null)
    return ids().map(id => [id, /town/i.test(id) || isTownLike(id), ladderZone(id)])
  }
  saveJson(`areas-${game}`, () => ({ table: answers(true), shapes: answers(false) }))
  useAreaRules(null)
})
