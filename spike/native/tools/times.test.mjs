// node --test tools/times.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import { add, lines } from './times.mjs'

const s = n => n * 1000, e = (what, from, to, waited) => ({ what, from: s(from), to: s(to), ...(waited === undefined ? {} : { waited: s(waited) }) })
test('each second counts once, and the waiting is told apart from the building', () => {
  const t = add([e('build', 100, 160, 20), e('designed', 60, 60), e('check', 200, 260), e('build', 201, 240, 10), e('join', 270, 300), e('build', 272, 292, 5)], 0, s(300))
  assert.deepEqual(Object.fromEntries(Object.entries(t).map(([k, v]) => [k, v / 1000])), { start: 0, total: 300, waiting: 35, checking: 65, joining: 10, building: 40, design: 60, writing: 90 })
})
test('the next feature from the same worktree starts at zero', () => {
  const t = add([e('build', 10, 500, 400), e('joined', 600, 600)], 0, s(660))
  assert.deepEqual([t.total, t.waiting, t.design], [s(60), 0, null])
})
test('Guy hears of it in the first line, and only when there is a reason', () => {
  const t = { total: s(300), waiting: 0, checking: s(50), joining: s(10), building: 0, design: null, writing: s(240) }
  assert.equal(lines(t)[0], '5 min from start to here')
  assert.match(lines({ ...t, total: s(3480), waiting: s(2700), checking: s(420) })[0], /^TELL GUY: over 10 minutes, its checks took over a minute, it waited longer than it was worked on\. 58 min/)
})
