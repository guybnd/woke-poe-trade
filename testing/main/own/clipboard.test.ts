// main/src/shortcuts/HostClipboard.ts: waiting for the game to write an item,
// and lending the clipboard to a pasted command. When it reads, writes and
// gives the player's own clipboard back, step by step.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import fs from 'fs'
import path from 'path'
import { asOnWindows, on, pin } from './pin'
import { W } from './world'

vi.mock('electron', async (orig) => ({ ...await orig<object>(), ...(await import('./world')).electronParts }))
const { HostClipboard } = await import('../../../main/src/shortcuts/HostClipboard')

const fixture = (p: string) => fs.readFileSync(path.resolve(__dirname, '../../fixtures', p), 'utf8').replace(/\r\n/g, '\n')
const POE1 = fixture('items/currency-chaos.txt')
const POE2 = fixture('poe2/CharmQuality.txt')

asOnWindows()
beforeEach(() => { vi.useFakeTimers({ now: 1_700_000_000_000 }); W.start() })
afterEach(() => { vi.useRealTimers() })

function make (restore: boolean) {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const c = new HostClipboard(W.logger as any)
  c.updateOptions(restore)
  return c
}
const outcome = (p: Promise<string>) => {
  p.then(t => { W.rec(`got ${t.length} characters`) }, (e: Error) => { W.rec(`failed: ${e.message}`) })
}

describe('reading an item', () => {
  it.each(['win32', 'linux', 'darwin'])('on %s: what was there before, given back or not, item or none', async (platform) => {
    const all: Record<string, string[]> = {}
    const before: Record<string, () => void> = {
      empty: () => {},
      'own text': () => { W.clip.text = 'my password' },
      'an earlier item': () => { W.clip.text = POE1 },
      'a picture': () => { W.clip.image = 'screenshot' },
      'a picture that reads empty': () => { W.clip.image = ''; W.clip.formats = ['image/bmp'] }
    }
    await on(platform, async () => {
      for (const restore of [true, false]) {
        for (const [name, set] of Object.entries(before)) {
          for (const [what, item, at] of [['PoE 1 item after 60 ms', POE1, 60], ['PoE 2 item after 5 ms', POE2, 5], ['nothing', '', 0]] as const) {
            W.start()
            set()
            outcome(make(restore).readItemText())
            if (item) setTimeout(() => { W.rec('game writes the item'); W.clip.text = item; W.clip.image = null }, at)
            await vi.advanceTimersByTimeAsync(1000)
            all[`${name}, restore ${restore ? 'on' : 'off'}, ${what}`] = [...W.take(), `left: ${W.left()}`]
          }
        }
      }
    })
    pin(`clipboard-read-${platform}`, all)
  })

  it('knows an item in every language the game ships, by its first line', async () => {
    const firstLines = ['Item Class: ', 'Класс предмета: ', 'Classe d\'objet: ', 'Gegenstandsklasse: ', 'Classe do Item: ', 'Clase de objeto: ', 'ชนิดไอเทม: ', '아이템 종류: ', '物品種類: ', '物品类别: ']
    const read = async (text: string) => {
      W.start()
      const got = make(false).readItemText().then(() => true, () => false)
      W.clip.text = text
      await vi.advanceTimersByTimeAsync(1000)
      return await got
    }
    for (const line of firstLines) expect(await read(`${line}x\nmore`), line).toBe(true)
    for (const no of ['Rarity: Rare\n', ' Item Class: x', 'item class: x', 'Item Class:x', 'Text\nItem Class: x', '']) expect(await read(no), no).toBe(false)
  })

  it('a second read joins the one under way and starts its wait again', async () => {
    const c = make(true)
    W.clip.text = 'mine'
    outcome(c.readItemText())
    await vi.advanceTimersByTimeAsync(400)
    outcome(c.readItemText())
    await vi.advanceTimersByTimeAsync(400)
    W.clip.text = POE1
    await vi.advanceTimersByTimeAsync(100)
    const joined = W.take().filter(l => !l.includes('clipboard read'))
    outcome(c.readItemText())
    await vi.advanceTimersByTimeAsync(1000)
    pin('clipboard-read-joined', { joined, after: W.take() })
  })
})

describe('lending the clipboard', () => {
  it('gives it back later, and runs nothing else until then', async () => {
    const all: Record<string, string[]> = {}
    for (const restore of [true, false]) {
      for (const [name, set] of [['text', () => { W.clip.text = 'mine' }], ['picture', () => { W.clip.image = 'screenshot' }], ['empty', () => {}]] as const) {
        W.start()
        set()
        const c = make(restore)
        const use = (n: number) => { c.restoreShortly((cb) => { W.rec(`use ${n}`); cb.writeText(`command ${n}`) }) }
        use(1)
        await vi.advanceTimersByTimeAsync(249)
        use(2)
        await vi.advanceTimersByTimeAsync(1)
        use(3)
        await vi.advanceTimersByTimeAsync(1000)
        all[`${name}, restore ${restore ? 'on' : 'off'}`] = W.take()
      }
    }
    // The setting is read when giving back, not when lending.
    W.start()
    W.clip.text = 'mine'
    const c = make(false)
    c.restoreShortly((cb) => { cb.writeText('command') })
    c.updateOptions(true)
    await vi.advanceTimersByTimeAsync(300)
    all['turned on while lent'] = W.take()
    pin('clipboard-lend', all)
  })

  // The game reads the clipboard after the last key, so a slow PC must not eat
  // into its time: it would paste the player's own text and press Enter.
  it('counts from the end of the typing, however long that took', async () => {
    W.clip.text = 'my password'
    make(true).restoreShortly((cb) => {
      cb.writeText('/hideout')
      vi.advanceTimersByTime(300)
    })
    await vi.advanceTimersByTimeAsync(249)
    expect(W.clip.text).toBe('/hideout')
    await vi.advanceTimersByTimeAsync(1)
    expect(W.clip.text).toBe('my password')
  })

  it('is given back even when the typing fails', async () => {
    W.clip.text = 'mine'
    const c = make(true)
    expect(() => { c.restoreShortly(() => { throw new Error('no game window') }) }).toThrow('no game window')
    await vi.advanceTimersByTimeAsync(250)
    let lentAgain = false
    c.restoreShortly(() => { lentAgain = true })
    expect(lentAgain).toBe(true)
  })
})
