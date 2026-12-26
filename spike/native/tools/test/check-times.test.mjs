import test from 'node:test'
import assert from 'node:assert/strict'
import { drawingOf } from './parts/price-check.mjs'

test("the app's own part of a check: its first picture and its drawing, without the wait for Windows", () => {
  const steps = "   3.14    app: steps: frame 14.0, render 14.0, painted 20.5, render 60.0, painted 62.0, frame 90.0"
  assert.deepEqual(drawingOf(['  3.0  app: ready', steps]), { first: 20.5, drawing: 8.5 })
  // The check before it doesn't count.
  assert.deepEqual(drawingOf([steps, '  9.1  app: steps: frame 1.0, render 2.0, painted 3.0']), { first: 3, drawing: 1 })
})
test('with nothing said there is no time, not a time of 0', () => {
  assert.equal(drawingOf([]), null)
  assert.equal(drawingOf(['  1.0  app: steps: frame 3.0']), null)
})
