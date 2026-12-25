// Two copies of the settings put together (ipc/merge-settings.ts).
import { describe, it, expect } from 'vitest'
import { mergeSettings, mergeSettingsText } from '@ipc/merge-settings'

const tool = (wmId: number, wmType: string, more = {}) => ({ wmId, wmType, wmWants: 'hide', wmFlags: [], ...more })

describe('mergeSettings', () => {
  it('keeps what each side changed, also inside one tool', () => {
    const since = { a: 1, b: 1, widgets: [tool(1, 'x', { list: [1], n: { p: 1, q: 1 } })] }
    const mine = { a: 2, b: 1, widgets: [tool(1, 'x', { list: [1, 2], n: { p: 2, q: 1 } })] }
    const theirs = { a: 1, b: 3, c: 1, widgets: [tool(1, 'x', { list: [1], n: { p: 1, q: 2 }, wmWants: 'show' })] }
    expect(mergeSettings(since, mine, theirs)).toEqual({ a: 2, b: 3, c: 1, widgets: [tool(1, 'x', { list: [1, 2], n: { p: 2, q: 2 }, wmWants: 'show' })] })
  })
  it('mine counts where both changed the same', () => {
    expect(mergeSettings({ a: 1, l: [1] }, { a: 2, l: [2] }, { a: 3, l: [3] })).toEqual({ a: 2, l: [2] })
  })
  it('adds and takes out on both sides, but nothing that the other one changed', () => {
    const since = { k: 1, widgets: [tool(1, 'a'), tool(2, 'b'), tool(3, 'c'), tool(4, 'd')] }
    const mine = { widgets: [tool(1, 'a'), tool(4, 'd'), tool(5, 'e')] }
    const theirs = { k: 1, widgets: [tool(2, 'b'), tool(3, 'c', { n: 1 }), tool(4, 'd'), tool(6, 'f')] }
    expect(mergeSettings(since, mine, theirs)).toEqual({ widgets: [tool(3, 'c', { n: 1 }), tool(4, 'd'), tool(6, 'f'), tool(5, 'e')] })
  })
  it('keeps two tools that got the same number', () => {
    const out = mergeSettings({ widgets: [tool(1, 'a')] }, { widgets: [tool(1, 'a'), tool(2, 'b')] }, { widgets: [tool(1, 'a'), tool(2, 'c')] })
    expect(out).toEqual({ widgets: [tool(1, 'a'), tool(2, 'c'), tool(3, 'b')] })
  })
  it('a tool that one side has yet to fill in keeps its contents', () => {
    const bare = tool(2, 'b', { wmWants: 'show', wmFlags: ['uninitialized'] })
    const full = tool(2, 'b', { wmFlags: ['menu::skip'], list: [1] })
    for (const [mine, theirs] of [[bare, full], [full, bare]]) {
      expect(mergeSettings({ widgets: [] }, { widgets: [mine] }, { widgets: [theirs] })).toMatchObject({ widgets: [{ wmFlags: ['menu::skip'], list: [1] }] })
    }
  })
  it('puts lists of names together', () => {
    expect(mergeSettings({ off: ['a', 'b'] }, { off: ['a', 'b', 'mine'] }, { off: ['b', 'theirs'] })).toEqual({ off: ['b', 'theirs', 'mine'] })
    expect(mergeSettings({}, { off: ['mine'] }, { off: ['theirs'] })).toEqual({ off: ['theirs', 'mine'] })
    // Fresh on one side only.
    expect(mergeSettings({}, { l: [] }, { l: [{ id: 1 }] })).toEqual({ l: [{ id: 1 }] })
    // The same name twice is no list of names, and numbers can be a range.
    expect(mergeSettings({ l: ['a'] }, { l: ['b', 'b'] }, { l: ['c'] })).toEqual({ l: ['b', 'b'] })
    expect(mergeSettings({ l: [1, 2] }, { l: [1, 3] }, { l: [0, 2] })).toEqual({ l: [1, 3] })
  })
  it('keeps two new entries that got the same number', () => {
    const l = (...e: Array<[number, string]>) => e.map(([id, name]) => ({ id, name }))
    expect(mergeSettings(l([1, 'a']), l([1, 'a'], [2, 'b']), l([1, 'a'], [2, 'c']))).toEqual(l([1, 'a'], [2, 'c'], [3, 'b']))
    expect(mergeSettings(l([1, 'a']), l([1, 'a'], [2, '']), l([1, 'a'], [2, 'c'], [3, 'd']))).toEqual(l([1, 'a'], [2, 'c'], [3, 'd'], [4, '']))
    // One that a page sent twice, changed in between.
    expect(mergeSettings([], [{ id: 1, name: 'a', n: 2 }], [{ id: 1, name: 'a', n: 1 }])).toEqual([{ id: 1, name: 'a', n: 2 }])
  })
  it('a run that both pages timed is one run', () => {
    const at = 1766600000000
    const run = (ms: number) => [{ id: at, ms, segments: [ms] }]
    expect(mergeSettings([], run(6600003), run(6600000))).toEqual(run(6600003))
  })
  it("a tool's first window placed on both sides is one window", () => {
    const out = mergeSettings({ widgets: [] }, { widgets: [tool(1, 'y', { m: 1 })] }, { widgets: [tool(1, 'x'), tool(2, 'y', { t: 1 })] })
    expect(out).toEqual({ widgets: [tool(1, 'x'), tool(2, 'y', { m: 1, t: 1 })] })
    // A second one was asked for on each side: both stay.
    const two = mergeSettings({ widgets: [tool(1, 'y')] }, { widgets: [tool(1, 'y'), tool(2, 'y', { m: 1 })] }, { widgets: [tool(1, 'y'), tool(3, 'y', { t: 1 })] })
    expect((two as { widgets: unknown[] }).widgets).toHaveLength(3)
  })
  it('takes an order that one side changed', () => {
    const l = (...ids: number[]) => ids.map(id => ({ id }))
    expect(mergeSettings(l(1, 2, 3), l(3, 1, 2), l(1, 2, 3, 4))).toEqual(l(3, 1, 2, 4))
    expect(mergeSettings(l(1, 2, 3), l(1, 2, 3, 4), l(3, 1, 2))).toEqual(l(3, 1, 2, 4))
  })
})

describe('mergeSettingsText', () => {
  it('leaves the one that is saved alone when something in it is no settings', () => {
    const [a, b] = ['{"widgets":[],"a":1}', '{"widgets":[],"b":1}']
    for (const odd of ['', 'x', '1', '{}', 'null']) {
      expect(mergeSettingsText(odd, a, b)).toBe(a)
      expect(mergeSettingsText(a, b, odd)).toBe(b)
    }
    expect(JSON.parse(mergeSettingsText('{"widgets":[]}', a, b))).toEqual({ widgets: [], a: 1, b: 1 })
  })
})
