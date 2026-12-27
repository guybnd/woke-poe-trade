// node --test tools/check.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { both, changedPictures, errors, failures, inTurn, programs, there } from './check.mjs'
import { madeFrom, outOfDate } from './dock-data.mjs'

test('only test programs are run, and the module they belong to is known', () => {
  const a = (test, executable, kind) => JSON.stringify({ reason: 'compiler-artifact', profile: { test }, executable, manifest_path: path.join('crates', 'panel', 'Cargo.toml'), target: { name: 'woke_panel', kind: [kind] } })
  const got = programs([a(false, null, 'lib'), a(true, 'x.exe', 'lib'), a(true, 'y.exe', 'test'), '   Compiling woke-panel', JSON.stringify({ reason: 'build-finished' })])
  assert.deepEqual(got.map(p => [p.file, p.lib, p.dir]), [['x.exe', true, path.join('crates', 'panel')], ['y.exe', false, path.join('crates', 'panel')]])
})
test('no more programs at once than allowed, and the answers in the order asked', async () => {
  let now = 0, most = 0
  const got = await inTurn([30, 5, 20, 1, 10], 2, async ms => { most = Math.max(most, ++now); await new Promise(resolve => setTimeout(resolve, ms)); now--; return ms * 2 })
  assert.deepEqual([got, most], [[60, 10, 40, 2, 20], 2])
})
test('two machines at once: both have to pass, a failure on the devbox ends the other, and without the devbox GitHub does it all', async () => {
  const go = async (codes, need = ['app', 'web']) => { const said = []; const code = await both(async (...a) => { said.push(a.join(' ')); return codes[a.join(' ')] }, () => said.push('stop'), need); return [code, said.slice(2)] }
  assert.deepEqual(await go({ '--devbox --linux': 0, '--github --windows=app,web': 0 }), [0, []])
  assert.deepEqual(await go({ '--devbox --linux': 0, '--github --windows=app,web': 1 }), [1, []])
  assert.deepEqual(await go({ '--devbox --linux': 1, '--github --windows=app,web': 3 }), [1, ['stop']])
  assert.deepEqual(await go({ '--devbox --linux': 3, '--github --windows=app,web': 3, '--github': 0 }), [0, ['stop', '--github']])
  assert.deepEqual(await go({ '--devbox': 1 }, []), [1, []])
})
test('on GitHub it compares with the commit it was sent for, not with what the workflow says', () => {
  assert.deepEqual(there(['--base', 'abc'], 'Check of x\n\nCheck: --joined --windows=signin'), ['--base', 'HEAD^', '--joined', '--windows=signin'])
  assert.deepEqual(there(['--base', 'abc'], 'A feature'), ['--base', 'abc'])
})
test('the tests that failed are named', () => {
  assert.deepEqual(failures(['failures:', '', '---- a::b stdout ----', 'why', '', 'failures:', '    a::b', '    c', '', 'test result: FAILED. 1 passed; 2 failed']), ['a::b', 'c'])
  assert.deepEqual(failures(['killed']), [])
})
test('of a failed build only the errors are shown', () => {
  const said = ['   Compiling a', 'warning: unused', ' --> a.rs', '', 'error[E0308]: mismatched types', ' --> b.rs:3:1', '  | long', '', 'error: could not compile', '']
  assert.deepEqual(errors(said), ['error[E0308]: mismatched types\n --> b.rs:3:1\n  | long', 'error: could not compile'])
})
test('a picture is named when it is new or looks different', t => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'check-')); t.after(() => fs.rmSync(dir, { recursive: true, force: true }))
  const at = (d, n, text) => { fs.mkdirSync(path.join(dir, d), { recursive: true }); fs.writeFileSync(path.join(dir, d, n + '.png'), text) }
  at('was', 'same', '1'); at('now', 'same', '1'); at('was', 'other', '1'); at('now', 'other', '2'); at('now', 'new', '1')
  assert.deepEqual(changedPictures(['same', 'other', 'new', 'not drawn'], path.join(dir, 'was'), path.join(dir, 'now')), ['other', 'new'])
})
test('the toolbar\'s data is compared when what it is made from changes', async () => {
  assert.ok(madeFrom(['renderer/src/web/woke/tab-bar/news/x.ts'])); assert.ok(madeFrom(['spike/native/crates/dock/data/poe2.json'])); assert.ok(!madeFrom(['renderer/public/data/x.json', 'spike/native/crates/dock/src/lib.rs']))
  assert.equal(await outOfDate(async () => ({ code: 0, out: [] })), '')
  assert.match(await outOfDate(async (_, args, how) => { assert.equal(how.env.WOKE_CHECK, '1'); return { code: 1, out: ['x', 'poe2.json is out of date'] } }), /poe2\.json is out of date\nFrom renderer/)
})
