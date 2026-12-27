import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { writePoe2 } from './maps-golden'

vi.mock('@/web/background/IPC', async () => (await import('./mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('./mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('./mocks')).ui)

it('writes the PoE 2 map strip goldens', async () => {
  Data.useGameData('poe2')
  await loadGameData()
  useGameReader(POE2_READER)
  writePoe2()
})
