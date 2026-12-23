// Every data file a live update can bring (main's SHARED_FILES for PoE 1,
// POE2_FILES for PoE 2) must be read again when one does: a module that keeps
// the old file shows last week's data until a restart. So a reader goes
// through liveJson (app/live-json.ts), or listens itself (onSharedDataChange).
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { POE2_FILES, SHARED_FILES } from '../../../main/src/woke/live-data'

const SRC = path.resolve(__dirname, '../../src')
const LIVE = new Set([...SHARED_FILES, ...POE2_FILES])

// Read the file once per window or menu and never again: to be moved over.
// Take a line out when its reader is.
const LATER: Record<string, string> = {
  'web/woke/craft/CraftWindow.vue': 'read each time the window opens on another item',
  'web/price-check/filters/pickers/options.ts': 'the price check, moved later'
}

const sources = fs.readdirSync(SRC, { recursive: true, encoding: 'utf8' })
  .filter(f => /\.(ts|vue)$/.test(f))
  .map(f => ({ file: f.replaceAll('\\', '/'), code: fs.readFileSync(path.join(SRC, f), 'utf8').replace(/^\s*(\/\/|\*|\/\*).*$/gm, '') }))
  .filter(s => !['web/woke/app/live-data.ts', 'web/woke/app/live-json.ts'].includes(s.file))

describe('files a live update brings', () => {
  it('are read where the download is, not straight from the app', () => {
    const direct = sources.flatMap(s => [...s.code.matchAll(/BASE_URL\}data\/([\w/.-]+)/g)].filter(m => LIVE.has(m[1])).map(m => `${s.file}: ${m[1]}`))
    expect(direct).toEqual([])
  })

  it('are read again after an update: through liveJson, or a reset of the reader\'s own', () => {
    const own = sources.filter(s => /\bdataFileUrl\(/.test(s.code))
    expect(own.length).toBeGreaterThan(5)
    const never = own.filter(s => !/\bonSharedDataChange\(/.test(s.code)).map(s => s.file)
    expect(never.sort()).toEqual(Object.keys(LATER).sort())
  })

  it('are never marked as files no update brings', () => {
    const kept = sources.flatMap(s => [...s.code.matchAll(/\bbundled: true\b/g)].map(m => {
      const calls = [...s.code.slice(0, m.index).matchAll(/\bliveJson(?:<[^(]*>)?\('([^']+)'/g)]
      return calls.at(-1)?.[1] ?? `${s.file}: no file name`
    }))
    expect(kept.length).toBeGreaterThan(3)
    expect(kept.filter(f => LIVE.has(f) || f.includes(': '))).toEqual([])
  })

  it('bundled as JS only by a module that also reads the live one', () => {
    const bundled = sources.flatMap(s => [...s.code.matchAll(/(?:from |import\()'[^']*public\/data\/([\w/.-]+)'/g)].filter(m => LIVE.has(m[1])).map(m => ({ ...s, name: m[1] })))
    expect(bundled.length).toBeGreaterThan(0)
    expect(bundled.filter(s => !s.code.includes(`dataFileUrl('${s.name}')`) && !s.code.includes(`liveJson('${s.name}'`)).map(s => `${s.file}: ${s.name}`)).toEqual([])
  })

  // liveJson listens for good: one per module, never one per open window.
  it('no component makes a liveJson of its own', () => {
    expect(sources.filter(s => s.file.endsWith('.vue') && /\bliveJson\b/.test(s.code)).map(s => s.file)).toEqual([])
  })
})
