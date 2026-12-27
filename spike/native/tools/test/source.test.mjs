// What the source itself must hold to, where only Windows could show the fault.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { Player } from './player.mjs'
import { SWITCHES } from './run.mjs'
import { doubled, says, waited, ways } from './waited.mjs'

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
  assert.ok(asked > 50, `only ${asked} calls read`)
  assert.deepEqual([...new Set(missing)], [])
})

// ACTS_KEYS=off never reached acts.exe: such a run looked like proof and was played as always.
test('each switch that acts.exe asks for gets through the run', () => {
  const asked = new Set([...[path.join(NATIVE, 'crates/app/examples/acts.rs'), ...code('crates/app/examples/acts')].map(f => fs.readFileSync(f, 'utf8')).join('\n').matchAll(/env::var(?:_os)?\("(ACTS_\w+)"\)/g)].map(m => m[1]))
  // The first is the run's own --game-moves, the second for a start by hand (tools/stand-in.md).
  for (const own of ['ACTS_GAME_MOVES', 'ACTS_ALL']) assert.ok(asked.delete(own), own)
  assert.ok(asked.has('ACTS_KEYS') && asked.has('ACTS_LATE_ESC'), [...asked].join())
  assert.deepEqual([...asked].filter(k => !SWITCHES.test(k)), [])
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
  // `made-up`, `testing.rs` and a `testing` folder serve tests; `layout.rs` locks a file, not a value.
  const odd = code('crates').filter(f => /[\\/]src[\\/]/.test(f) && !/[\\/](?:made-up|testing(?:\.rs|[\\/])|layout\.rs)/.test(f)).flatMap(f => {
    const text = fs.readFileSync(f, 'utf8').split(/^#\[cfg\((?:all\()?test\b.*\]\s*\n(?:.*\n)?(?:pub(?:\([a-z]+\))? )?mod \w+ \{/m)[0].replace(/\/\/.*/g, '')
    return [...text.matchAll(lock)].map(m => `${path.relative(NATIVE, f)}: ${m[0].slice(0, 80)}`)
  })
  assert.deepEqual(odd, [])
})

// "not opened, this start calls no real site" went to the app's file alone after it was moved to the log, and Item
// info's and Labyrinth's parts waited for it in vain. A part hears the app by its console, and counts what it hears.
/** With Linux's line ends: on Windows a file can have the other ones, and a pattern's `.` stops before them. */
const lined = f => fs.readFileSync(f, 'utf8').replaceAll('\r\n', '\n')
const own = () => code('crates').filter(f => /[\\/]src[\\/]/.test(f) && !/tests?\.rs$|testing/.test(f)).map(f => lined(f).split(/^#\[cfg\((?:all\()?test\b.*\]\s*\n(?:.*\n)?(?:pub(?:\([a-z]+\))? )?mod \w+ \{/m)[0])
/** Made in one file and said in another, and how: `drawn` is a note's words, which the script has from `overlay where`. */
const ELSEWHERE = [
  // Whole, to its full stop: the start of it alone once let a part wait for an end that was reworded.
  ['Took over the settings of the app you had.', 'setup/src/takeover.rs', 'app/src/host.rs', 'Word::Log(said)'],
  ['Brought over only some of your old settings. ', 'setup/src/takeover.rs', 'app/src/host.rs', 'Word::Log(said)'],
  ["Couldn't take over the settings of the app you had: ", 'setup/src/takeover.rs', 'app/src/host.rs', 'Word::Log(said)'],
  ['wakes in ', 'app/src/wakes.rs', 'app/src/wakes.rs', 'crate::faults::note(&line('],
  ['its browser is up', 'web/src/window.rs', 'app/src/tools.rs', 'cx.emit(ToolsEvent::Log(format!("tools: {e}")))'],
  ['again and again: it is closed', 'web/src/window.rs', 'app/src/tools.rs', 'cx.emit(ToolsEvent::Log(format!("tools: {e}")))'],
  ['note: ', 'app/src/overlay.rs', 'app/src/overlay.rs', 'if self.log { println!("note: {text}") }'],
  ['Loot filter: ', 'filter-ui/src/model.rs', 'drawn'], ['Click into the game first', 'app/src/overlay/loot_filter.rs', 'drawn'],
  ['Open the passive tree first', 'on-tree/src/feature.rs', 'drawn'], ['Watching ', 'panel/src/item_menu.rs', 'drawn']
]
test('each line that a part waits for is one the app prints with --log, once', () => {
  const read = f => lined(path.join(NATIVE, 'crates', f)), all = says(own())
  assert.ok(all.noted.length > 200 && all.printed.length > 10, `${all.noted.length} noted, ${all.printed.length} printed`)
  const parts = path.join(NATIVE, 'tools/test/parts'), lines = waited(Object.fromEntries(fs.readdirSync(parts).map(f => [f, lined(path.join(parts, f))])))
  assert.ok(lines.length > 5, `only ${lines.length} lines read`)
  const odd = lines.flatMap(({ file, line }) => {
    const far = ELSEWHERE.find(e => line.startsWith(e[0]))
    if (far) return read(far[1]).includes(far[0]) && (far[2] === 'drawn' || read(far[2]).includes(far[3])) ? [] : [`${file}: ${line}: no longer said as this test has it`]
    const by = ways(all, line)
    return by.includes('noted') !== by.includes('printed') ? [] : [`${file}: ${line}: ${by.length > 1 && by.includes('noted') ? 'comes twice' : by.length ? 'only in the file' : 'nobody says it'}`]
  })
  assert.deepEqual(odd, [])
  // One place prints what is noted, from the start on.
  assert.deepEqual(own().flatMap(doubled), [])
  assert.match(read('app/src/faults.rs'), /pub fn note\(line: &str\) \{[^}]*\}\n    log\(\)\.write\(&format!\("info \[app\] \{line\}"\)\)/)
  assert.match(read('app/src/main.rs'), /if args\.iter\(\)\.any\(\|a\| a == "--log"\) \{ faults::print\(\) \}\n    performance/)
})
test('the check of those lines finds one that is only in the file, one that comes twice, and one nobody says', () => {
  const all = says(['self.say("ready".into()); crate::faults::log().write("info [pages] a file"); crate::faults::log().write("error [app] broken")', 'log().key(&format!("info [app] key {k}"));', 'println!("asked: {}", x);\nself.say(format!("league: {l}")); println!("league: {l}");', 'let line = format!("not opened: {url}");\n    note(&line);\n\n\n\n'])
  const by = line => ways(all, line).join(' ')
  assert.deepEqual(['ready', 'error [app] broken', 'not opened: https', 'asked: a', 'info [pages] a file', 'info [app] key F5', 'league: ', 'gone'].map(by), ['noted', 'noted', 'noted', 'printed', 'kept', 'kept', 'noted printed', ''])
  assert.deepEqual(doubled('fn say(&self, line: String) {\n    crate::faults::note(&line);\n    if self.log { println!("{line}") }\n}'), ['if self.log { println!("{line}") }'])
  assert.deepEqual(doubled('faults::log().key(&format!("info [app] {line}"));\nif self.log { println!("{line}") }'), [])
  // Two of a job each once put it right, and joined it came twice.
  assert.equal(doubled('noted_by(|line| { note(line); println!("{line}") });').length, 1)
  assert.deepEqual(doubled('match NOTE.get() { Some(note) => note(&line), None => eprintln!("{line}") }'), [])
  assert.deepEqual(waited({ 'a.mjs': "const TOOK = 'Took over.', B = 1\n// p.said('no')\np.said(TOOK); p.said(`game: ${title}`); /app: leagues: /.test(l); l.includes('app: wakes in ')" }).map(w => w.line), ['Took over.', 'game: ', 'wakes in ', 'leagues: '])
})

// A menu that shut by itself at a press beside it left the overlay too when that press was on empty screen: the
// game took the front, and a player had lost the window he was in. The helper tells the ground.
test('whatever shuts when something beside it is pressed does it through woke_ui::beside', () => {
  const files = code('crates').filter(f => /[\\/]src[\\/]/.test(f)), helper = 'crates/ui/src/beside.rs'
  const uses = files.filter(f => fs.readFileSync(f, 'utf8').split('\n').some(l => /\bon_mouse_down_out\b/.test(l.replace(/\/\/.*/, '')))).map(f => path.relative(NATIVE, f).replaceAll('\\', '/'))
  assert.deepEqual(uses, [helper], 'use .shuts_beside(cx, |this, cx| ...) of woke_ui::beside::Beside in its place')
  // The press starts anew under all else, and the ground asks before it leaves.
  const app = fs.readFileSync(path.join(NATIVE, 'crates/app/src/overlay/drawn.rs'), 'utf8')
  const starts = app.indexOf('.child(woke_ui::beside::starts())'), root = app.lastIndexOf('.key_context("Overlay")', starts)
  assert.ok(root > 0 && starts > root && !/\.child(ren)?\(/.test(app.slice(root, starts)), 'the first thing in the overlay is woke_ui::beside::starts()')
  assert.match(app, /if !woke_ui::beside::shut_one\(cx\) \{ this\.leave\(cx\) \}/)
})
