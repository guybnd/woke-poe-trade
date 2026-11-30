// The PoE 2 data refresh (scripts/refresh-poe2-data.mjs, WOKEPOET-736 reruns it for 1.0).
import fs from 'fs'
import path from 'path'
import { describe, it, expect } from 'vitest'
import { compactNdjson, diffData, setSource } from '../../scripts/refresh-poe2-data.mjs'

describe('PoE 2 data refresh', () => {
  it('re-saves Exiled Exchange 2\'s lines compact, LF, one per line', () => {
    expect(compactNdjson('{"a": 1, "b": [1, 2]}\r\n\r\n{"c": "x"}\r\n')).toBe('{"a":1,"b":[1,2]}\n{"c":"x"}\n')
    expect(() => compactNdjson('{"a": 1}\n{oops\n')).toThrow(/line 2/)
  })

  it('reports items added, dropped and changed by key', () => {
    const key = (o: { name: string }) => [o.name]
    const d = diffData('{"name":"A","w":1}\n{"name":"B"}\n', '{"name":"A","w":2}\n{"name":"C"}\n', key)
    expect(d).toEqual({ added: ['C'], dropped: ['B'], changed: ['A'] })
  })

  it('can update the source line of the shipped README', () => {
    const readme = fs.readFileSync(path.join(__dirname, '../../public/data/poe2/README.md'), 'utf8')
    const out = setSource(readme, 'abc1234', '2026-12-11')
    expect(out).toContain('MIT, commit abc1234, 2026-12-11)')
    expect(() => setSource('no source here', 'x', 'y')).toThrow()
  })
})
