import { vi } from 'vitest'
import { writeGoldens } from './upgrade-golden'
vi.mock('electron', () => ({ app: { getPath: () => process.env.WOKE_FAKE_USER_DATA } }))

it('writes what PoE 2 makes of old settings', async () => { await writeGoldens('poe2') })
