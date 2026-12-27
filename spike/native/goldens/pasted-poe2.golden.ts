import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { loadGameData } from '../../../renderer/test/helpers/game-data'
import { writePasted } from './pasted'

it('writes what PoE 2 items pasted from outside become', async () => {
  Data.useGameData('poe2')
  await loadGameData()
  useGameReader(POE2_READER)
  writePasted('poe2')
})
