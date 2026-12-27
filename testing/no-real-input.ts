// The code over the old app's addons (main/native) gets the fake game's stand-in:
// the real ones are gone.
import { vi } from 'vitest'
import type * as Addon from '../main/native/addon'

vi.mock('../main/native/addon', async (original) => {
  const { loadAddon } = await import('./fake-host/stubs/native-addon')
  return { ...await original<typeof Addon>(), loadAddon }
})
