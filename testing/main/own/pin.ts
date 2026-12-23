// Pinned behaviour of main/src's oldest files, so they can be rewritten and
// shown to do the same. pin() compares a value with its JSON fixture in
// testing/fixtures/own-main. WOKE_PIN=1 writes the fixture instead: only for a
// change of behaviour that is meant.
import { afterEach, beforeEach, expect } from 'vitest'
import fs from 'fs'
import path from 'path'

const DIR = path.resolve(__dirname, '../../fixtures/own-main')
const plain = (value: unknown): unknown => JSON.parse(JSON.stringify(value, (_k, v) => v === undefined ? '(undefined)' : v))

export function pin (name: string, value: unknown) {
  const file = path.join(DIR, `${name}.json`)
  const now = plain(value)
  if (process.env.WOKE_PIN === '1') fs.writeFileSync(file, JSON.stringify(now, null, 1) + '\n')
  expect(now).toEqual(JSON.parse(fs.readFileSync(file, 'utf8')))
}

// Runs `fn` as if on another system.
export async function on<T> (platform: string, fn: () => T | Promise<T>): Promise<T> {
  const real = Object.getOwnPropertyDescriptor(process, 'platform')!
  Object.defineProperty(process, 'platform', { ...real, value: platform })
  try { return await fn() } finally { Object.defineProperty(process, 'platform', real) }
}

// For a file whose pins were made on Windows, so they hold on Linux too.
export function asOnWindows () {
  const real = Object.getOwnPropertyDescriptor(process, 'platform')!
  beforeEach(() => { Object.defineProperty(process, 'platform', { ...real, value: 'win32' }) })
  afterEach(() => { Object.defineProperty(process, 'platform', real) })
}

export const nextTick = () => new Promise<void>(resolve => { process.nextTick(resolve) })
