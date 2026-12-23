// main/src/shortcuts/text-box.ts: the keys pressed to type a chat line or a
// stash search into the game, in order.
import { afterEach, beforeEach, describe, it, vi } from 'vitest'
import { on, pin } from './pin'
import { W } from './world'

vi.mock('electron', async (orig) => ({ ...await orig<object>(), ...(await import('./world')).electronParts }))
vi.mock('../../../main/node_modules/uiohook-napi/dist/index.js', async () => (await import('./world')).uiohookModule)
const { HostClipboard } = await import('../../../main/src/shortcuts/HostClipboard')
const { stashSearch, typeInChat } = await import('../../../main/src/shortcuts/text-box')

beforeEach(() => { vi.useFakeTimers() })
afterEach(() => { vi.useRealTimers() })

const LINES = [
  '/hideout', '#wtb', '%inv', '@Someone hi', '$wts', '&hello guild', 'local chat', '',
  '@last ty', '@last', '@lastly', '/invite @last', '/kick @last ', 'thanks @last', '@last @last', ' /hideout'
]

describe('typing into the game', () => {
  it.each(['win32', 'linux', 'darwin'])('chat lines on %s', async (platform) => {
    const all: Record<string, string[]> = {}
    await on(platform, async () => {
      for (const send of [true, false]) {
        for (const text of LINES) {
          W.start()
          // eslint-disable-next-line @typescript-eslint/no-explicit-any
          typeInChat(text, send, new HostClipboard(W.logger as any))
          all[`${JSON.stringify(text)}${send ? ' + send' : ''}`] = W.take()
        }
      }
    })
    pin(`chat-${platform}`, all)
  })

  it('a stash search, and one too soon after another', async () => {
    const all: Record<string, string[]> = {}
    for (const platform of ['win32', 'linux', 'darwin']) {
      await on(platform, async () => {
        W.start()
        W.clip.text = 'mine'
        // eslint-disable-next-line @typescript-eslint/no-explicit-any
        const c = new HostClipboard(W.logger as any)
        c.updateOptions(true)
        // eslint-disable-next-line @typescript-eslint/no-explicit-any
        const overlay = { assertGameActive () { W.rec('overlay to game') } } as any
        stashSearch('"tier: 1[4-6]"', c, overlay)
        stashSearch('"dropped"', c, overlay)
        typeInChat('/dropped', true, c)
        await vi.advanceTimersByTimeAsync(300)
        all[platform] = W.take()
      })
    }
    pin('stash-search', all)
  })
})
