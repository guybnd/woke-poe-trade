import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { stubPage } from '../../../../renderer/test/helpers/mount-setup'

it('writes the PoE 1 settings goldens', async () => {
  await loadGameData()
  stubPage()
  await (await import('./settings-golden')).writeGoldens('poe1')
})
