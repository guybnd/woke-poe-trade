// A copy the reader fails on leaves its reason for the app log (PriceCheckWindow),
// and the next copy that reads clears it. Both games' readers go through the same catch.
import { afterEach, beforeAll, expect, it, vi } from 'vitest'
import fs from 'fs'
import path from 'path'
import { lastParseFailure, parseClipboard, POE1_STEPS, useGameReader } from '@/parser/Parser'
import { loadGameData } from '../helpers/game-data'

const text = fs.readFileSync(path.join(__dirname, '../../../testing/fixtures/items/unique-bubonic-trail.txt'), 'utf8')

beforeAll(loadGameData)
afterEach(() => { useGameReader(null) })

const failWith = (fail: () => void) => {
  vi.spyOn(console, 'log').mockImplementation(() => {})
  useGameReader({ prepare: () => {}, steps: [...POE1_STEPS, { virtual: fail }] })
  const failed = parseClipboard(text)
  expect(failed.isErr() && failed.error).toBe('item.parse_error')
  return lastParseFailure()
}

it('keeps the kind of error and its place until the next copy', () => {
  const missing = undefined as unknown as Record<string, { x: number }>
  expect(failWith(() => { void missing['Bubonic Trail'].x })).toMatch(/^Cannot read properties of undefined at parse-failure\.test\.ts:\d+:\d+/)

  useGameReader(null)
  expect(parseClipboard(text).isOk()).toBe(true)
  expect(lastParseFailure()).toBe('')
})

it("never holds the copy's own text", () => {
  for (const fail of [
    () => { throw new Error(text) },
    () => { JSON.parse(text) },
    () => { void new RegExp(`(${text}`) },
    () => { (undefined as unknown as Record<string, unknown>)[text] = 1 }
  ]) {
    const why = failWith(fail)
    expect(why).toMatch(/^\w+ at [\w.-]+:\d+:\d+/)
    for (const line of text.split('\n').filter(l => /\w{4}/.test(l))) expect(why).not.toContain(line.trim())
  }
})
