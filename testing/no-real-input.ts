// A test never loads the real addons by accident: the hook's would listen to,
// and press keys on, the PC the tests run on. A test that forgets its stand-in
// fails here. native-files.test.ts, which only checks that they load, opts out.
import { vi } from 'vitest'
import type * as Addon from '../main/native/addon'

vi.mock('../main/native/addon', async (original) => ({
  ...await original<typeof Addon>(),
  loadAddon: (name: string) => {
    throw new Error(`A test loaded the real ${name} addon. Mock main/native/${name} instead.`)
  }
}))
