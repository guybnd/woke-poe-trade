// ../no-real-input.ts: a test with no stand-in of its own presses keys on the
// fake game, never on the PC it runs on.
import { it, expect } from 'vitest'
import { uIOhook, UiohookKey } from '../../main/native/uiohook'
import { fakeHook } from '../fake-host/stubs/native-addon'
import { game } from '../fake-host/game'

it('keys pressed by the app go to the fake game', () => {
  uIOhook.keyTap(UiohookKey.F5)
  expect(game.keyTaps).toHaveLength(1)
})

it('the hook hears the fake game, not the keyboard', () => {
  const heard: number[] = []
  uIOhook.on('keydown', e => heard.push(e.keycode))
  uIOhook.start()
  fakeHook.emit({ type: 4, keycode: UiohookKey.F5 })
  uIOhook.stop()
  expect(heard).toEqual([UiohookKey.F5])
})
