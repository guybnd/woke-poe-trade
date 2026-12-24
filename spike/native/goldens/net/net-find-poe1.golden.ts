import { writeFindGoldens } from './find-golden'

vi.mock('@/web/background/IPC', () => import('./net-mocks').then(m => m.ipc))
vi.mock('@/web/Config', () => import('./net-mocks').then(m => m.config))
vi.mock('@/web/background/Leagues', async original => ({ ...await original<object>(), ...(await import('./net-mocks')).leagues }))

it('writes the PoE 1 find box goldens', () => { writeFindGoldens('poe1') })
