// @vitest-environment jsdom
import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { writeGoldens } from './related-golden'

vi.mock('@/web/background/IPC', () => import('./net-mocks').then(m => m.ipc))
vi.mock('@/web/Config', () => import('./net-mocks').then(m => m.config))
vi.mock('@/web/background/Leagues', async original => ({ ...await original<object>(), ...(await import('./net-mocks')).leagues }))

it('writes the PoE 1 side list goldens', async () => {
  await loadGameData()
  await writeGoldens('poe1')
})
