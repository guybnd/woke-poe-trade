import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { writeTiers } from './tier-golden'

vi.mock('@/web/background/IPC', async () => (await import('./mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('./mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('./mocks')).ui)

it('writes the PoE 1 tier tables', async () => {
  await loadGameData()
  await writeTiers('poe1')
})
