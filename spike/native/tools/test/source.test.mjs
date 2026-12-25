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
// the game stayed down in it, and the next Shift + Space did nothing, in either game. The one place that may
// write it puts it right from the keyboard itself (`held.rs`).
test("one place writes the overlay's record of which keys are down, and from the keyboard itself", () => {
  const files = [...code('crates'), ...code('vendor/gpui_platform_windows')]
  assert.ok(files.length > 100, `only ${files.length} files read`)
  const said = files.flatMap(f => fs.readFileSync(f, 'utf8').split('\n').map(line => line.replace(/\/\/.*/, '')).filter(line => /SetKeyboardState\w*\s*\(/.test(line)).map(() => path.relative(NATIVE, f)))
  const right = 'vendor/gpui_platform_windows/src/events.rs'
  assert.deepEqual(said.map(f => f.replaceAll('\\', '/')), [right])
  assert.match(fs.readFileSync(path.join(NATIVE, right), 'utf8'), /let stale = crate::held::let_go\(&mut record, waits, down\);\s*if stale\.is_empty\(\) \|\| unsafe \{ SetKeyboardState\(&record\) \}/)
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

// The window's thread keeps its state behind one borrow. Windows calls the mouse hook from within calls of its own
// (a title asked of a window of ours, for one): with the state borrowed around such a call the app ended, about
// every other time the overlay opened under a moving mouse.
test("nothing is asked of Windows, and nothing sent, while the platform's state is borrowed", () => {
  const files = [path.join(NATIVE, 'crates/app/src/platform.rs'), ...code('crates/app/src/platform')]
  const text = files.map(f => fs.readFileSync(f, 'utf8')).join('\n').replace(/\/\/.*/g, '').replace('S.with(|s| f(&mut s.borrow_mut()))', '')
  const pure = ['clock', 'gone', 'ticks', 'parse_keys', 'if', 'match', 'while', 'move'], odd = []
  let seen = 0
  for (let at = 0; (at = text.indexOf('with(|s| ', at)) >= 0; at++) {
    let deep = 0, end = at + 4
    for (; end < text.length; end++) { if (text[end] === '(') deep++; else if (text[end] === ')' && !--deep) break }
    const body = text.slice(at + 9, end)
    seen++
    // A call by its bare name: a method of the state's own has a dot before it, a maker of a value starts big and is one word.
    const calls = [...body.matchAll(/(?<![.\w:])([a-z_]\w*|(?:[A-Z][a-z]+){2,}\w*)\(/g)].map(m => m[1]).filter(n => !pure.includes(n))
    if (calls.length || /\bunsafe\b/.test(body)) odd.push(`${calls.join(', ')} in: ${body.replace(/\s+/g, ' ').slice(0, 120)}`)
  }
  assert.ok(seen > 100, `only ${seen} read`)
  assert.deepEqual(odd, [])
})

// Windows does these on the window's own thread, and the asker waits for it. With the overlay hung, the input
// thread would hold every hotkey with it, also the one that gives the game back (WOKEPOET-1181).
test("only one thread asks for what waits for the overlay's window", () => {
  const waits = /\b(?:SetWindowLongPtrW|SetLayeredWindowAttributes|BringWindowToTop|ShowWindow|SendMessageW)\s*\(|\bSetWindowPos\((?!.*SWP_ASYNCWINDOWPOS)/
  const files = [path.join(NATIVE, 'crates/app/src/platform.rs'), ...code('crates/app/src/platform')].filter(f => !f.endsWith('overlay_window.rs'))
  // The catcher's window belongs to the input thread itself.
  const odd = files.flatMap(f => fs.readFileSync(f, 'utf8').split('\n').map(l => l.replace(/\/\/.*/, '')).filter(l => waits.test(l) && !(f.endsWith('catcher.rs') && /hwnd\(window\)|Attributes\(w,/.test(l))))
  assert.deepEqual(odd, [])
})

// A panic costs the part it was in. With `unwrap` every later user of the same lock would fall over it too
// (WOKEPOET-1184): `woke_base::lock(&m)`, or `.anyway()` on what a lock or a wait gives.
test('no lock stays broken after a panic', () => {
  const lock = /\.(?:lock|read|write)\(\)\s*\.(?:unwrap|expect)\(|\.lock\(\)\s*\.(?:is_ok_and|ok|map)\(|\bOk\([^)]*\) = [\w.]+\.(?:lock|read|write)\(\)|\.wait(?:_\w+)?\(.*\)\.(?:unwrap|expect)\(/g
  // `made-up` and `testing.rs` serve tests; `layout.rs` locks a file, not a value.
  const odd = code('crates').filter(f => /[\\/]src[\\/]/.test(f) && !/[\\/](?:made-up|testing\.rs|layout\.rs)/.test(f)).flatMap(f => {
    const text = fs.readFileSync(f, 'utf8').split(/^#\[cfg\((?:all\()?test\b.*\]\s*\n(?:.*\n)?(?:pub(?:\([a-z]+\))? )?mod \w+ \{/m)[0].replace(/\/\/.*/g, '')
    return [...text.matchAll(lock)].map(m => `${path.relative(NATIVE, f)}: ${m[0].slice(0, 80)}`)
  })
  assert.deepEqual(odd, [])
})
