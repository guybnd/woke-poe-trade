import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { writeNames } from './names-golden'

vi.mock('@/web/background/IPC', async () => (await import('./mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('./mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('./mocks')).ui)

it('writes the names of PoE 1 searches', async () => {
  await loadGameData()
  await writeNames('poe1')
})
