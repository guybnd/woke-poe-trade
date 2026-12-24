import { loadGameData } from '../../../renderer/test/helpers/game-data'
import { writePasted } from './pasted'

it('writes what PoE 1 items pasted from outside become', async () => {
  await loadGameData()
  writePasted('poe1')
})
