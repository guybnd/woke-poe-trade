// What the window parts wait for in the app's log is written there as they look for it.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'

const here = p => fs.readFileSync(new URL(p, import.meta.url), 'utf8')
test('each line of the tools that a part looks for is one the app writes', () => {
  const says = here('../../crates/app/src/tools.rs')
  const looks = [...here('./parts/windows.mjs').matchAll(/\.said\((['"])(.+?)\1\)/g)].map(m => m[2])
  assert.ok(looks.filter(l => l.startsWith('tools: ')).length >= 2)
  // `said` finds a line by its start: one without its "tools: " is never found.
  for (const l of looks.filter(l => /page|browser window/.test(l))) assert.ok(says.includes(`"${l}`), l)
})
