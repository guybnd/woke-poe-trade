// The hovered item's text is read as soon as the game has copied it, and still
// found by looking when nobody says so.
import { it, expect, vi, beforeEach, afterEach } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { HostClipboard } from '../../main/src/shortcuts/HostClipboard'
import type { Logger } from '../../main/src/RemoteLogger'
import { game } from '../fake-host/game'
import { clipboard } from '../fake-host/stubs/electron'
import * as addon from '../../main/native/addon'

const item = (file: string) => fs.readFileSync(path.join(__dirname, '../fixtures', file), 'utf8')
const ITEMS = { 'PoE 1': item('items/rare-eldritch.txt'), 'PoE 2': item('poe2/HighDamageRareItem.txt') }

const log: string[] = []
const make = (restore = false) => {
  const clipboard = new HostClipboard({ write: (line: string) => { log.push(line) } } as unknown as Logger)
  clipboard.updateOptions(restore)
  return clipboard
}

beforeEach(() => {
  // Not setImmediate: the fake game's word of a copy comes on its own.
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
  log.length = 0
  game.clipboard = 'my own text'
})
afterEach(() => { vi.useRealTimers(); vi.restoreAllMocks(); game.onCopy = null })
const told = async () => { await new Promise(resolve => setImmediate(resolve)) }

it.each(Object.entries(ITEMS))('%s: read at the copy, before any timer', async (_, text) => {
  const read = make(true).readItemText()
  game.copied(text)
  await told()
  expect(await read).toBe(text)
  await vi.advanceTimersByTimeAsync(24)
  expect(game.clipboard).toBe('my own text')
  expect(vi.getTimerCount()).toBe(0)
})

it('another copy meanwhile is not the item, and the item after it is', async () => {
  const read = make().readItemText()
  game.copied('something else')
  await told()
  game.copied(ITEMS['PoE 1'])
  await told()
  expect(await read).toBe(ITEMS['PoE 1'])
})

it('an item from the check before is never taken for the new one', async () => {
  game.clipboard = ITEMS['PoE 1']
  const read = make().readItemText()
  await told()
  await vi.advanceTimersByTimeAsync(100)
  game.copied(ITEMS['PoE 2'])
  await told()
  expect(await read).toBe(ITEMS['PoE 2'])
})

it('without the addon it looks every 24 ms, and says so', async () => {
  vi.spyOn(addon, 'loadAddon').mockImplementation(() => { throw new Error('No clipboard-watch addon') })
  const read = make().readItemText()
  game.clipboard = ITEMS['PoE 1']
  await vi.advanceTimersByTimeAsync(24)
  expect(await read).toBe(ITEMS['PoE 1'])
  expect(log.join()).toContain('every 24 ms: No clipboard-watch addon')
})

it('the clipboard held by another program at the copy: the next look finds it', async () => {
  const read = make().readItemText()
  const held = vi.spyOn(clipboard, 'readText').mockReturnValue('')
  game.copied(ITEMS['PoE 2'])
  await told()
  held.mockRestore()
  await vi.advanceTimersByTimeAsync(24)
  expect(await read).toBe(ITEMS['PoE 2'])
})

it('two quick presses: one item for both, and your own text survives the second copy', async () => {
  const host = make(true)
  const reads = [host.readItemText(), host.readItemText()]
  game.copied(ITEMS['PoE 1'])
  await told()
  expect(await Promise.all(reads)).toEqual([ITEMS['PoE 1'], ITEMS['PoE 1']])
  game.copied(ITEMS['PoE 1'])
  await told()
  await vi.advanceTimersByTimeAsync(24)
  expect(game.clipboard).toBe('my own text')
})

it('a new check or a chat command right after puts your own text back first', async () => {
  const host = make(true)
  for (const text of Object.values(ITEMS)) {
    const read = host.readItemText()
    game.copied(text)
    await told()
    expect(await read).toBe(text)
  }
  host.restoreShortly(c => { c.writeText('/hideout') })
  expect(game.clipboard).toBe('/hideout')
  await vi.advanceTimersByTimeAsync(250)
  expect(game.clipboard).toBe('my own text')
})

it('nothing copied: gives up as before, and a late copy does nothing', async () => {
  const read = make(true).readItemText()
  const failed = expect(read).rejects.toThrow('timed out')
  await vi.advanceTimersByTimeAsync(600)
  await failed
  game.copied(ITEMS['PoE 1'])
  await told()
  expect(game.clipboard).toBe(ITEMS['PoE 1'])
  expect(vi.getTimerCount()).toBe(0)
})

it.each(Object.entries(ITEMS))('%s: copied in two steps, the 8-bit text first: the whole text is read', async (_, text) => {
  const whole = `${text}—`
  const read = make().readItemText()
  game.copied(whole.replace(/[\u0080-\uFFFF]/g, '\uFF97'))
  await told()
  game.clipboard = whole
  await vi.advanceTimersByTimeAsync(24)
  expect(await read).toBe(whole)
})
