import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { writeAdd } from './add-golden'

vi.mock('@/web/background/IPC', async () => (await import('./mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('./mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('./mocks')).ui)

it('writes the PoE 1 add-a-mod goldens', async () => {
  await loadGameData()
  writeAdd('poe1')
})
