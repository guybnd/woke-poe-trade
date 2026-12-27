import { describe, expect, it } from 'vitest'
import { fillHalfSaved } from '@/web/woke/shared/fill-defaults'

const init = (w: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
  w.wmFlags = ['invisible-on-blur']
  w.wmTitle = 'Tool'
  w.anchor = { pos: 'tl', x: 10, y: 12 }
  Object.assign(w, { entries: [], hotkey: 'Alt + J', topN: 5, hide: true, note: '' })
}
const saved = (own: object) => ({ wmId: 3, wmType: 'woke-tool', wmTitle: 'Mine', wmWants: 'show', wmZorder: 4, wmFlags: ['x'], ...own }) as any // eslint-disable-line @typescript-eslint/no-explicit-any

describe('a tool saved without some of its settings', () => {
  it('with none of them, gets all, and keeps its place, name and state', () => {
    const w = saved({ anchor: { pos: 'tr', x: 1, y: 2 } })
    fillHalfSaved(w, init)
    expect(w).toEqual(saved({ anchor: { pos: 'tr', x: 1, y: 2 }, entries: [], hotkey: 'Alt + J', topN: 5, hide: true, note: '' }))
  })
  it('keeps what the player set, a cleared key too', () => {
    const w = saved({ entries: ['a'], hotkey: null, topN: 9 })
    fillHalfSaved(w, init)
    expect(w).toMatchObject({ entries: ['a'], hotkey: null, topN: 9, note: '', anchor: { x: 10 } })
  })
  it('leaves a switch it never had off', () => {
    const w = saved({ entries: ['a'] })
    fillHalfSaved(w, init)
    expect('hide' in w).toBe(false)
  })
  it('changes nothing when nothing is missing', () => {
    const w = Object.freeze(saved({ anchor: {}, entries: [], hotkey: null, topN: 0, hide: false, note: '' }))
    expect(() => { fillHalfSaved(w, init) }).not.toThrow()
  })
})
