// main/src/host-files/other-devices.ts: a page on another device shows and
// keeps what the tools do, and leaves this PC's files and programs alone.
import { describe, it, expect } from 'vitest'
import type { IpcEvent } from '../../ipc/types'
import { mayAskFromAfar, refusedFromAfar } from '../../main/src/host-files/other-devices'

const settings = {
  clientLog: 'C:\\PoE\\logs\\Client.txt',
  gameConfig: null,
  widgets: [
    { wmType: 'woke-pob', buildsDir: 'D:\\Builds', pobExe: 'D:\\PoB\\Path of Building.exe' },
    { wmType: 'woke-atlas', strategies: [{ name: 'Farm', folder: 'Mine' }] },
    { wmType: 'woke-loot-filter', folder: 'D:\\Filters', byGame: { poe2: { folder: 'D:\\Filters 2' } } },
    { wmType: 'stash-search', entries: [{ text: '"m q.*0%"' }] }
  ]
}
const saved = JSON.stringify(settings)
const save = (change: (s: typeof settings) => void) => {
  const s = structuredClone(settings)
  change(s)
  return { name: 'CLIENT->MAIN::save-config', payload: { contents: JSON.stringify(s), isTemporary: false } } as unknown as IpcEvent
}
const ask = (op: string, args: unknown = null) => ({ name: 'CLIENT->MAIN::woke-request', payload: { id: 1, op, args } }) as unknown as IpcEvent

describe('another device', () => {
  it('asks for what the tools show', () => {
    for (const op of ['game', 'pob-list', 'doc-get', 'trades-list', 'live-data-cached']) expect(mayAskFromAfar(op), op).toBe(true)
  })

  it('not for programs, files, sign-in or setup', () => {
    for (const op of ['pob-open', 'filter-write', 'setup-finish', 'stash-auth-login', 'open-folder', 'made-up', '', null, undefined, 'constructor', 'market-import', 'doc-', 'atlas-shot-pick']) {
      expect(mayAskFromAfar(op), String(op)).toBe(false)
    }
    expect(refusedFromAfar(ask('pob-open'), saved)).toBe('not-here')
    expect(refusedFromAfar({ name: 'OVERLAY->MAIN::focus-game' } as unknown as IpcEvent, saved)).toBe('not-here')
    expect(refusedFromAfar({ name: 'CLIENT->MAIN::user-action', payload: { action: 'quit' } } as unknown as IpcEvent, saved)).toBe('not-here')
  })

  it('reads builds from the folder in the settings only', () => {
    expect(refusedFromAfar(ask('pob-list', { dir: 'D:\\Builds' }), saved)).toBeNull()
    expect(refusedFromAfar(ask('pob-list', { dir: 'C:\\Users' }), saved)).toBe('path')
    expect(refusedFromAfar(ask('pob-list', { dir: '/home' }), saved)).toBe('path')
    expect(refusedFromAfar(ask('pob-list', { dir: 'C:\\Users' }), null)).toBe('path')
  })

  it('saves settings, but names no new file or program', () => {
    expect(refusedFromAfar(save(() => {}), saved)).toBeNull()
    expect(refusedFromAfar(save(s => { s.widgets[1].strategies![0].folder = 'Another' }), saved)).toBeNull()
    expect(refusedFromAfar(save(s => { s.widgets[3].entries![0].text = '/hideout' }), saved)).toBeNull()
    expect(refusedFromAfar(save(s => { s.clientLog = 'notes.txt' }), saved)).toBe('path')
    expect(refusedFromAfar(save(s => { s.widgets[0].pobExe = 'C:\\x\\y.exe' }), saved)).toBe('path')
    // Another setting's path isn't this one's.
    expect(refusedFromAfar(save(s => { s.widgets[0].buildsDir = 'D:\\Filters' }), saved)).toBe('path')
    for (const folder of ['/home/x', '..\\..', 'C:Downloads', '\\run.bat', 'D:\\Filters 3']) {
      expect(refusedFromAfar(save(s => { s.widgets[2].folder = folder }), saved), folder).toBe('path')
      expect(refusedFromAfar(save(s => { s.widgets[2].byGame!.poe2.folder = folder }), saved), folder).toBe('path')
    }
    expect(refusedFromAfar(save(s => { s.widgets[0].buildsDir = '\\\\box\\share' }), saved)).toBe('path')
  })

  it("a path that changed here since is no change of a page that wasn't told", () => {
    const now = JSON.stringify({ ...settings, clientLog: 'E:\\New\\Client.txt' })
    const far = (change: (s: typeof settings) => void, had: string | null = saved) => {
      const e = save(change)
      return { ...e, payload: { ...e.payload as object, had } } as unknown as IpcEvent
    }
    expect(refusedFromAfar(far(s => { s.widgets[1].strategies![0].name = 'Mine' }), now)).toBeNull()
    expect(refusedFromAfar(far(s => { s.clientLog = 'notes.txt' }), now)).toBe('path')
    // Made up: what would be saved counts, whatever it says it had.
    for (const had of [null, '', '{}', 'junk', now]) expect(refusedFromAfar(far(s => { s.widgets[0].pobExe = 'C:\\x\\y.exe' }, had), now)).toBe('path')
  })

  it('saves whole settings, and never a temporary copy', () => {
    const saving = (payload: object) => ({ name: 'CLIENT->MAIN::save-config', payload: { contents: saved, isTemporary: false, ...payload } }) as unknown as IpcEvent
    expect(refusedFromAfar(saving({}), saved)).toBeNull()
    for (const contents of ['junk', '{}', 'null', '[]', undefined]) expect(refusedFromAfar(saving({ contents }), saved)).toBe('not-here')
    expect(refusedFromAfar(saving({ isTemporary: true }), saved)).toBe('not-here')
  })
})
