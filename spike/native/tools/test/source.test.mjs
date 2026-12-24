// What the source itself must hold to, where only Windows could show the fault.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { Player } from './player.mjs'

const NATIVE = fileURLToPath(new URL('../../', import.meta.url))
const code = dir => fs.readdirSync(path.join(NATIVE, dir), { recursive: true, withFileTypes: true })
  .filter(f => f.isFile() && f.name.endsWith('.rs') && !/[\\/]target[\\/]/.test(f.parentPath))
  .map(f => path.join(f.parentPath, f.name))

// The mouse handed over in play once wrote the overlay's record of the keys back as it was. A Space let go in
// the game stayed down in it, and the next Shift + Space did nothing, in either game.
test("nothing writes the overlay's record of which keys are down", () => {
  const files = [...code('crates'), ...code('vendor/gpui_platform_windows')]
  assert.ok(files.length > 100, `only ${files.length} files read`)
  const said = files.filter(f => fs.readFileSync(f, 'utf8').split('\n').some(line => /SetKeyboardState\w*\s*\(/.test(line.replace(/\/\/.*/, ''))))
  assert.deepEqual(said.map(f => path.relative(NATIVE, f)), [])
})

// `p.since` was called in five parts and the player had none: each of them ended there, first seen on Windows.
test('the player has all that the parts ask of it', () => {
  const made = new Player({ log: [], over: false, until: () => {} }, 0, '', {})
  const parts = path.join(NATIVE, 'tools/test/parts'), missing = []
  // Other things that are called `p` there: a pinned essence, a page of the browser, a request.
  const others = { 'price-check.mjs': ['query'], 'tool-windows.mjs': ['url'], 'reads.mjs': ['rows', 'total', 'verdict'], 'tab.mjs': ['type'] }
  let asked = 0
  for (const file of fs.readdirSync(parts)) {
    // The comments and the words between plain quotes ask nothing.
    const text = fs.readFileSync(path.join(parts, file), 'utf8').replace(/^\s*(\/\/|\*|\/\*).*$/gm, '')
    for (const [, name] of text.matchAll(/(?<![\w.$])(?:p2?|q|player)\.([a-zA-Z_]\w*)/g)) {
      asked++
      if (name !== 'mjs' && !(name in made) && !others[file]?.includes(name)) missing.push(`${file}: p.${name}`)
    }
  }
  assert.ok(asked > 1500, `only ${asked} calls read`)
  assert.deepEqual([...new Set(missing)], [])
})
