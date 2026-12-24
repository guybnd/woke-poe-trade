// Lines typed into the game's chat and stash search: two different ones asked
// for close together both arrive, in order; a double click sends once; one that
// can't go out in time is dropped and said so. The real Shortcuts and clipboard
// guard, over a game that notes what was pasted into it.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'

const OWN = 'my own text'

async function start () {
  let clip = OWN
  const typed: string[] = []
  const hotkeys = new Map<string, () => void>()
  const electron = {
    globalShortcut: {
      register: (key: string, run: () => void) => { hotkeys.set(key, run); return true },
      unregisterAll: () => { hotkeys.clear() },
      isRegistered: (key: string) => hotkeys.has(key)
    },
    clipboard: { readText: () => clip, writeText: (t: string) => { clip = t }, availableFormats: () => [] },
    screen: { getCursorScreenPoint: () => ({ x: 0, y: 0 }), dipToScreenPoint: (p: object) => p }
  }
  vi.doMock('electron', () => ({ ...electron, default: electron }))
  vi.doMock('../../main/native/addon', () => ({
    loadAddon: () => ({
      start () {},
      stop () {},
      keyToggle () {},
      // V: the game pastes what's on the clipboard.
      keyTap: (key: number) => { if (key === 0x2F) typed.push(clip) }
    })
  }))
  const { Shortcuts } = await import('../../main/src/shortcuts/Shortcuts')
  const poeWindow = { hasFocus: true, isActive: true, on () {}, onBlur () {} }
  const overlay = { isInteractable: false, isFocused: false, assertGameActive () { overlay.isInteractable = false } }
  let action: (e: object) => void = () => {}
  const dropped: Array<{ what: string, text: string, id?: string }> = []
  const server = {
    onEventAnyClient: (name: string, cb: (e: object) => void) => { if (name === 'CLIENT->MAIN::user-action') action = cb },
    sendEventTo: (_to: string, e: { payload: { topic?: string, data: typeof dropped[number] } }) => {
      if (e.payload.topic === 'chat-dropped') dropped.push(e.payload.data)
    }
  }
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const shortcuts = await Shortcuts.create({ write () {} } as any, overlay as any, poeWindow as any, { showModsKey: 'Alt' } as any, server as any)
  shortcuts.updateActions([
    { shortcut: 'F5', action: { type: 'paste-in-chat', text: '/hideout', send: true } },
    { shortcut: 'F6', action: { type: 'stash-search', text: 'maps' } },
    { shortcut: 'F7', action: { type: 'copy-item', target: 'price-check' } }
  ], false, false, true)
  return {
    typed,
    dropped,
    poeWindow,
    overlay,
    clip: () => clip,
    copyInGame: (t: string) => { clip = t },
    chat: (text: string, id?: string, version?: string) => { action({ action: 'paste-in-chat', text, immediate: true, id, version }) },
    stash: (text: string) => { action({ action: 'stash-search', text }) },
    press: (key: string) => { hotkeys.get(key)!() }
  }
}

beforeEach(() => { vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'Date', 'performance'] }); vi.resetModules() })
afterEach(() => {
  vi.useRealTimers()
  vi.doUnmock('electron')
  vi.doUnmock('../../main/native/addon')
})

describe('lines typed into the game', () => {
  it('two whispers right after each other both arrive, in order', async () => {
    const g = await start()
    g.chat('@Ann hi')
    vi.advanceTimersByTime(100)
    g.chat('@Bob hi')
    vi.advanceTimersByTime(1000)
    expect(g.typed).toEqual(['@Ann hi', '@Bob hi'])
    expect(g.dropped).toEqual([])
    expect(g.clip()).toBe(OWN)
  })

  it('a whisper, a stash search, the filter reload and two hotkeys: nothing is swallowed', async () => {
    const g = await start()
    const ask = [() => g.chat('@Ann hi'), () => g.stash('jewel'), () => g.chat('/itemfilter woke', 'filter-reload'), () => g.press('F5'), () => g.press('F6')]
    for (const a of ask) { a(); vi.advanceTimersByTime(130) }
    vi.advanceTimersByTime(2000)
    expect(g.typed).toEqual(['@Ann hi', 'jewel', '/itemfilter woke', '/hideout', 'maps'])
    expect(g.clip()).toBe(OWN)
  })

  it.each(['chat', 'stash', 'F5', 'F6'])('a double click sends once (%s)', async (how) => {
    const g = await start()
    const ask = () => { if (how === 'chat') g.chat('@Ann hi'); else if (how === 'stash') g.stash('jewel'); else g.press(how) }
    for (const gap of [100, 400]) {
      ask()
      vi.advanceTimersByTime(gap)
      ask()
      vi.advanceTimersByTime(2000)
    }
    expect(g.typed).toHaveLength(2)
    expect(g.dropped).toEqual([])
  })

  it('a double click while the line still waits for the game sends once; both names hear it was lost', async () => {
    const g = await start()
    g.overlay.isInteractable = true
    g.overlay.isFocused = true
    g.poeWindow.hasFocus = false
    g.chat('/invite Ann', 'a')
    vi.advanceTimersByTime(550)
    g.chat('/invite Ann', 'b')
    vi.advanceTimersByTime(2000)
    expect(g.typed).toEqual([])
    expect(g.dropped.map(d => d.id)).toEqual(['a', 'b'])
    // Asked again once the game is back: not taken for a double click.
    g.poeWindow.hasFocus = true
    g.chat('/invite Ann', 'c')
    expect(g.typed).toEqual(['/invite Ann'])
  })

  it('the filter saved again right after a reload is reloaded again; a double click on one save is not', async () => {
    const g = await start()
    const reload = (version: string) => { g.chat('/itemfilter woke', 'filter-reload', version) }
    reload('strict')
    vi.advanceTimersByTime(350)
    reload('stricter')
    reload('stricter')
    vi.advanceTimersByTime(1000)
    expect(g.typed).toHaveLength(2)
    expect(g.dropped).toEqual([])
  })

  it('the same search again after another one is a search of its own', async () => {
    const g = await start()
    for (const t of ['a', 'b', 'a']) { g.stash(t); vi.advanceTimersByTime(150) }
    vi.advanceTimersByTime(1000)
    expect(g.typed).toEqual(['a', 'b', 'a'])
  })

  it('never later than the wait for the game: what is left by then is dropped and said', async () => {
    const g = await start()
    for (const t of ['a', 'b', 'c', 'd', 'e']) g.stash(t)
    vi.advanceTimersByTime(765)
    const inTime = [...g.typed]
    vi.advanceTimersByTime(60_000)
    expect(g.typed).toEqual(inTime)
    expect([...g.typed, ...g.dropped.map(d => d.text)]).toEqual(['a', 'b', 'c', 'd', 'e'])
    expect(g.typed.length).toBeGreaterThanOrEqual(3)
    // The game was in front: that isn't what went wrong.
    expect(g.dropped[0]).toMatchObject({ what: 'stash search', busy: true })
  })

  it('a line waiting its turn goes to nobody else when another program comes to the front', async () => {
    const g = await start()
    g.stash('a')
    g.stash('b')
    vi.advanceTimersByTime(100)
    g.poeWindow.hasFocus = false
    g.poeWindow.isActive = false
    vi.advanceTimersByTime(5000)
    g.poeWindow.hasFocus = true
    vi.advanceTimersByTime(5000)
    expect(g.typed).toEqual(['a'])
    expect(g.dropped.map(d => d.text)).toEqual(['b'])
  })

  it('an item copy and a line at once keep your own clipboard', async () => {
    const g = await start()
    // A line during the copy waits for it.
    g.press('F7')
    vi.advanceTimersByTime(100)
    g.stash('a')
    expect(g.typed).toEqual([])
    vi.advanceTimersByTime(2000)
    expect(g.typed).toEqual(['a'])
    expect(g.clip()).toBe(OWN)
    // A copy during a line, read only after the line is through.
    g.stash('b')
    vi.advanceTimersByTime(200)
    g.press('F7')
    vi.advanceTimersByTime(80)
    g.copyInGame('Item Class: Rings\nx')
    vi.advanceTimersByTime(2000)
    expect(g.clip()).toBe(OWN)
  })
})
