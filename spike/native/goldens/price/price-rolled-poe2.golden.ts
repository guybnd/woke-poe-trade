import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { writeRolled } from './rolled-golden'

vi.mock('@/web/background/IPC', async () => (await import('./mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('./mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('./mocks')).ui)

it('writes the PoE 2 rolled unique goldens', async () => {
  Data.useGameData('poe2')
  await loadGameData()
  useGameReader(POE2_READER)
  usePoe2PriceRows(POE2_PRICE_ROWS)
  await writeRolled('poe2')
})
