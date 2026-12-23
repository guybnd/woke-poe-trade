import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { writePoe2 } from './maps-golden'

vi.mock('@/web/background/IPC', async () => (await import('./mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('./mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('./mocks')).ui)

it('writes the PoE 2 map strip goldens', async () => {
  await loadGameData()
  writePoe2()
})
