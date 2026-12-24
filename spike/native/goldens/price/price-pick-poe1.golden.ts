import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { writePicks } from './pick-golden'

vi.mock('@/web/background/IPC', async () => (await import('./mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('./mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('./mocks')).ui)

it('writes the PoE 1 picker lists', async () => {
  await loadGameData()
  await writePicks('poe1')
})
