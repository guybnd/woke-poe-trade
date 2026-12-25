import '../../../../renderer/test/helpers/mini-dom'
import { loadGameData } from '../../../../renderer/test/helpers/game-data'

it('writes the PoE 2 pages of Settings', async () => {
  await loadGameData()
  await (await import('./options-golden')).writeGoldens('poe2')
})
