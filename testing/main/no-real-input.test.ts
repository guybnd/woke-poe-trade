// ../no-real-input.ts: a test that forgets its stand-in fails instead of
// hooking, or typing on, the PC it runs on.
import { it, expect } from 'vitest'

it('a test cannot load the real addons', async () => {
  await expect(import('../../main/native/uiohook')).rejects.toThrow('real uiohook addon')
  await expect(import('../../main/native/overlay-window')).rejects.toThrow('real overlay-window addon')
})
