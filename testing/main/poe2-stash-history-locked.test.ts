// PoE 2 Net worth's per-sync history: a file that can't be read for a moment
// (antivirus, a sync tool) must not be replaced by only the newest point.
import { describe, it, expect, vi, afterEach } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { Poe2StashSync } from '../../main/src/woke/personal/poe2-stash-sync'

const LEAGUE = 'Conquerors of Wraeclast'
const point = (at: number) => ({ at, chaos: 3900 + at, divine: 300, byKind: { Currency: 2850 } })
afterEach(() => { vi.restoreAllMocks() })

describe('Net worth (PoE 2) history', () => {
  it('a locked file keeps its saved points', async () => {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-hist-'))
    const file = path.join(dir, `${LEAGUE}.history.json`)
    const reply = async () => ({ status: 200, headers: {}, body: '' })
    const s = new Poe2StashSync({ get: reply, post: reply, now: () => 0, sleep: async () => {}, dir: () => dir })
    for (let i = 1; i <= 5; i++) await s.history(LEAGUE, point(i))
    expect(JSON.parse(fs.readFileSync(file, 'utf8')).points).toHaveLength(5)

    const real = fs.promises.readFile
    let locked = 0
    vi.spyOn(fs.promises, 'readFile').mockImplementation((async (f: string, ...a: unknown[]) => {
      if (f === file && locked++ === 0) throw Object.assign(new Error('EBUSY: resource busy or locked'), { code: 'EBUSY' })
      return await (real as (...x: unknown[]) => Promise<unknown>)(f, ...a)
    }) as never)
    // Saved or turned down, both are fine; losing the old points isn't.
    await s.history(LEAGUE, point(6)).catch(() => {})
    expect(locked).toBeGreaterThan(0)
    expect(JSON.parse(fs.readFileSync(file, 'utf8')).points.length).toBeGreaterThanOrEqual(5)
  })
})
