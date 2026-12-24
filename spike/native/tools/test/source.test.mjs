// What the source itself must hold to, where only Windows could show the fault.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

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
