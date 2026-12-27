import { loadGameData } from '../../../renderer/test/helpers/game-data'
import { writeGoldens } from './parser-golden'

it('writes the PoE 1 parser goldens', async () => {
  await loadGameData()
  writeGoldens('poe1')
})
