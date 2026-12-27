import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { stubPage } from '../../../../renderer/test/helpers/mount-setup'

it('writes the PoE 1 icon row goldens', async () => {
  await loadGameData()
  stubPage()
  await (await import('./dock-golden')).writeGoldens('poe1')
})
