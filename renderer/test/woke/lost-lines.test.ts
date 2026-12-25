import { afterEach, beforeEach, describe, it, expect, vi } from 'vitest'

type Listener = (e: unknown) => void

async function start () {
  const listeners = new Map<string, Listener>()
  vi.doMock('@/web/background/IPC', () => ({
    MainProcess: { onEvent: (name: string, cb: Listener) => { listeners.set(name, cb); return { abort () {} } } }
  }))
  const notes: string[] = []
  vi.doMock('@/web/woke/ui/layer', () => ({ toast: (text: string) => notes.push(text), dismissToast () {} }))
  const lost = await import('@/web/woke/shared/lost-lines')
  lost.watchLostLines()
  return {
    notes,
    lineName: lost.lineName,
    lose: (text: string, more = {}) => { listeners.get('MAIN->CLIENT::woke-event')!({ topic: 'chat-dropped', data: { what: 'chat command', text, ...more } }) },
    front: (game: boolean, overlay = false) => { listeners.get('MAIN->OVERLAY::focus-change')!({ game, overlay }) }
  }
}

describe('the note about lines the game never got', () => {
  beforeEach(() => { vi.useFakeTimers(); vi.resetModules() })
  afterEach(() => {
    vi.useRealTimers()
    vi.doUnmock('@/web/background/IPC')
    vi.doUnmock('@/web/woke/ui/layer')
  })

  it('names the search, the buyer or the command', async () => {
    const { lineName } = await start()
    expect(lineName('stash search', '"!eflec"')).toBe('the stash search')
    expect(lineName('chat command', '@Kaltenhalt Hi, I\'d like your 200 Chaos Orb')).toBe('your whisper to Kaltenhalt')
    expect(lineName('chat command', '/hideout')).toBe('"/hideout"')
    expect(lineName('chat command', '@last thanks')).toBe('"@last thanks"')
  })

  it('says it once: a click on a dock card right after does not bring it back', async () => {
    const t = await start()
    t.lose('@Ann hi')
    vi.advanceTimersByTime(3000)
    t.front(false)
    t.front(true)
    expect(t.notes).toEqual(["Not sent: your whisper to Ann. The game wasn't in front, try again."])
  })

  it('waits until you are back, however long after an earlier note', async () => {
    const t = await start()
    t.lose('@Ann hi')
    vi.advanceTimersByTime(5000)
    t.front(false)
    t.lose('@Bob hi')
    vi.advanceTimersByTime(60_000)
    expect(t.notes).toHaveLength(1)
    t.front(true)
    expect(t.notes.at(-1)).toBe("Not sent: your whisper to Bob. The game wasn't in front, try again.")
  })

  it('two lost together are both named, with the right reason, and a tool that shows its own is left out', async () => {
    const t = await start()
    t.lose('@Ann hi', { busy: true })
    t.lose('@Bob hi', { busy: true })
    t.lose('/invite Cid', { id: 'trade' })
    expect(t.notes.at(-1)).toBe('Not sent: your whisper to Ann, your whisper to Bob. Too many at once, try again.')
    expect(t.notes).toHaveLength(2)
  })
})
