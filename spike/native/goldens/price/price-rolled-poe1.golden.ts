import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { writeRolled } from './rolled-golden'

vi.mock('@/web/background/IPC', async () => (await import('./mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('./mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('./mocks')).ui)

it('writes the PoE 1 rolled unique goldens', async () => {
  await loadGameData()
  await writeRolled('poe1')
})
