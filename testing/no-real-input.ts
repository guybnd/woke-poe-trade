// Tests never get the real addons: the hook's would listen to, and press keys
// on, the PC the tests run on. They get the fake game's instead, so a test that
// forgets its own stand-in is harmless. native-files.test.ts, which only checks
// that the real ones load, opts out.
import { vi } from 'vitest'
import type * as Addon from '../main/native/addon'

vi.mock('../main/native/addon', async (original) => {
  const { loadAddon } = await import('./fake-host/stubs/native-addon')
  return { ...await original<typeof Addon>(), loadAddon }
})
