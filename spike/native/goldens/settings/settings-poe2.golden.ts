import * as Data from '@/assets/data'
import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { stubPage } from '../../../../renderer/test/helpers/mount-setup'

it('writes the PoE 2 settings goldens', async () => {
  Data.useGameData('poe2')
  await loadGameData()
  stubPage()
  await (await import('./settings-golden')).writeGoldens('poe2')
})
