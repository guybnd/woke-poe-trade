// @vitest-environment jsdom
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { writeGoldens } from './related-golden'

vi.mock('@/web/background/IPC', () => import('./net-mocks').then(m => m.ipc))
vi.mock('@/web/Config', () => import('./net-mocks').then(m => m.config))
vi.mock('@/web/background/Leagues', async original => ({ ...await original<object>(), ...(await import('./net-mocks')).leagues }))

it('writes the PoE 2 side list goldens', async () => {
  Data.useGameData('poe2')
  await loadGameData()
  useGameReader(POE2_READER)
  await writeGoldens('poe2')
})
