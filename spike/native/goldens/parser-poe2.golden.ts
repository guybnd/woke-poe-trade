import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { loadGameData } from '../../../renderer/test/helpers/game-data'
import { writeGoldens } from './parser-golden'

it('writes the PoE 2 parser goldens', async () => {
  Data.useGameData('poe2')
  await loadGameData()
  useGameReader(POE2_READER)
  writeGoldens('poe2')
})
