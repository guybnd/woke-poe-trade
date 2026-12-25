import { write } from './shared'

vi.mock('@/web/background/IPC', async () => (await import('../price/mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('../price/mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('../price/mocks')).ui)

it('writes the PoE 1 Item info goldens', () => write('poe1', ['items', 'items-new-league', 'quest-items']))
