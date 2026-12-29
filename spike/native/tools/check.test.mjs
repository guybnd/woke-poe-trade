// node --test tools/check.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { both, changedPictures, errors, failures, inTurn, left, passing, there, testRun } from './check.mjs'
import { programs } from './built.mjs'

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
  const go = async (codes, need = ['app', 'web'], nothing) => { const said = []; const code = await both(async (...a) => { said.push(a.join(' ')); return codes[a.join(' ')] }, () => said.push('stop'), need, nothing, need => kept.push(need.join())); return [code, said.slice(2)] }, kept = []
  assert.deepEqual(await go({ '--devbox --linux': 0, '--github --windows=app,web': 0 }), [0, []])
  assert.deepEqual(kept, ['app,web'])
  assert.deepEqual(await go({ '--devbox --linux': 0, '--github --windows=app,web': 1 }), [1, []])
  assert.deepEqual(await go({ '--devbox --linux': 1, '--github --windows=app,web': 3 }), [1, ['stop']])
  assert.deepEqual(await go({ '--devbox --linux': 3, '--github --windows=app,web': 3, '--github': 0 }), [0, ['stop', '--github']]); assert.equal(kept.length, 1)
  // What passed on GitHub counts, whatever the devbox says.
  assert.deepEqual(await go({ '--devbox --linux': 1, '--github --windows=app,web': 0 }), [1, ['stop']]); assert.equal(kept.length, 2)
  assert.deepEqual(await go({ '--devbox': 1 }, []), [1, []]); assert.deepEqual(await go({ '--devbox --compile': 0 }, [], true), [0, []])
})
test('on GitHub it compares with the commit it was sent for, not with what the workflow says', () => {
  assert.deepEqual(there(['--base', 'abc'], 'Check of x\n\nCheck: --joined --windows=signin'), ['--base', 'HEAD^', '--joined', '--windows=signin'])
  assert.deepEqual(there(['--base', 'abc'], 'A feature'), ['--base', 'abc'])
})
test('what passed counts, also when another module failed', () => assert.deepEqual(passing(['panel', 'price', 'ui'], [{ dir: '/x/crates/price' }]), ['panel', 'ui']))
test('the tests that failed are named', () => {
  assert.deepEqual(failures(['failures:', '', '---- a::b stdout ----', 'why', '', 'failures:', '    a::b', '    c', '', 'test result: FAILED. 1 passed; 2 failed']), ['a::b', 'c'])
  assert.deepEqual(failures(['killed']), [])
})
test('a test that hangs is stopped with all it started, and named; a slow one that goes on is not', async t => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hangs-')), pid = path.join(dir, 'pid'), alive = p => { try { process.kill(p, 0); return true } catch { return false } }
  t.after(() => fs.rmSync(dir, { recursive: true, force: true, maxRetries: 9, retryDelay: 200 }))
  // Made to look like a test program: it takes no arguments, so node gets its code from the environment.
  const go = (code, quiet) => { fs.writeFileSync(path.join(dir, 'x.cjs'), code); process.env.NODE_OPTIONS = `--require ${path.join(dir, 'x.cjs').replaceAll('\\', '/')}`; try { return testRun(process.execPath, dir, quiet) } finally { delete process.env.NODE_OPTIONS } }
  const from = Date.now(), r = await go(`if (!process.env.INNER) { console.log('test a::quick ... ok'); for (const n of ['a::late', 'a::stuck']) console.log('test ' + n + ' has been running for over 60 seconds'); console.log('test a::late ... ok')
    const c = require('child_process').spawn(process.execPath, ['-e', 'setInterval(() => {}, 1e3)'], { env: { ...process.env, INNER: '1' }, stdio: 'inherit' }); require('fs').writeFileSync(${JSON.stringify(pid)}, String(c.pid)) } setInterval(() => {}, 1e3)`, 2500)
  assert.ok(r.hung && r.code); assert.deepEqual(r.going, ['a::stuck']); assert.match(r.out[0], /IT HANGS.*a::stuck/); assert.ok(Date.now() - from < 20_000)
  for (let i = 0; i < 50 && alive(Number(fs.readFileSync(pid, 'utf8'))); i++) await new Promise(resolve => setTimeout(resolve, 100))
  assert.ok(!alive(Number(fs.readFileSync(pid, 'utf8'))), 'what it started is still there')
  const slow = await go("let n = 0; const i = setInterval(() => { process.stdout.write('.'); if (++n === 8) { clearInterval(i); console.log('\\ntest result: ok. 8 passed; 0 failed') } }, 500)", 2500)
  assert.ok(!slow.hung && !slow.code); assert.match(slow.out.join('\n'), /8 passed/)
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
test('somebody else merged in between: only what theirs reaches of ours is tested again', t => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'left-')); t.after(() => { delete process.env.WOKE_PASSED; fs.rmSync(dir, { recursive: true, force: true }) })
  process.env.WOKE_PASSED = path.join(dir, 'passed')
  const git = (args, more) => execFileSync('git', args, { cwd: top, encoding: 'utf8', env: { ...process.env, GIT_INDEX_FILE: path.join(dir, 'index') }, ...more }).trim(), top = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim()
  /** The files of this commit with a line more in these: a commit on top of `onto`. */
  const commit = (onto, ...files) => {
    git(['read-tree', onto])
    for (const f of files) git(['update-index', '--cacheinfo', `100644,${git(['hash-object', '-w', '--stdin'], { input: git(['cat-file', 'blob', `${onto}:spike/native/${f}`]) + '\n// more\n' })},spike/native/${f}`])
    return git(['-c', 'user.name=t', '-c', 'user.email=t@t', 'commit-tree', git(['write-tree']), '-p', onto, '-m', 'x'])
  }
  const tree = c => git(['rev-parse', c + '^{tree}']), ours = ['crates/price/src/lib.rs', 'crates/app/src/main.rs'], first = tree(commit('HEAD', ...ours)), after = (...theirs) => { const c = commit(commit('HEAD', ...theirs), ...ours); const { base, ...got } = left(['--commit', c], tree(c)); return got }
  const { base: _, ...all } = left(['--commit', commit('HEAD', ...ours)], first); assert.deepEqual(all, { need: ['app'], skip: [], nothing: false })
  fs.writeFileSync(process.env.WOKE_PASSED, first + '\n')
  const apart = after('tools/join.mjs'); assert.ok(apart.skip.includes('price') && apart.skip.includes('panel') && apart.skip.includes('app')); assert.deepEqual([apart.need, apart.nothing], [[], true])
  // Their change of core has price tested, which shows what it gives. panel and app are built on it too: they have to compile.
  const overlap = after('crates/core/src/lib.rs'); assert.ok(!overlap.skip.includes('price') && ['panel', 'app'].every(m => overlap.skip.includes(m)), String(overlap.skip)); assert.deepEqual([overlap.need, overlap.nothing], [[], false])
  // Both changed one file, each in its own place: what this branch did there is as before, when it is known what that was built on.
  const top2 = f => { git(['read-tree', 'HEAD']); git(['update-index', '--cacheinfo', `100644,${git(['hash-object', '-w', '--stdin'], { input: '// theirs\n' + git(['cat-file', 'blob', `HEAD:spike/native/${f}`]) + '\n' })},spike/native/${f}`]); return git(['-c', 'user.name=t', '-c', 'user.email=t@t', 'commit-tree', git(['write-tree']), '-p', 'HEAD', '-m', 'x']) }
  const shared = commit(top2(ours[0]), ...ours); assert.ok(left(['--commit', shared], tree(shared)).need.includes('app'))
  fs.writeFileSync(process.env.WOKE_PASSED, `${first} - ${git(['rev-parse', 'HEAD'])}\n`); const known = left(['--commit', shared], tree(shared)); assert.ok(known.skip.includes('app') && !known.skip.includes('price'), String(known.skip))
  // Once it changed something of its own since, all that is built on that is tested again.
  const more = commit('HEAD', ...ours, 'crates/net/src/lib.rs'), own2 = left(['--commit', more], tree(more)); assert.ok(own2.need.includes('app') && !own2.skip.includes('panel'), String(own2.skip))
  // panel is built from price, not the other way round.
  const half = after('crates/panel/src/lib.rs'); assert.ok(half.skip.includes('price') && !half.skip.includes('panel') && !half.need.length, String(half.skip))
  // A test file alters nothing but its own module.
  const test = after(git(['ls-tree', '-r', '--name-only', 'HEAD', 'spike/native/crates/core/tests']).split('\n').find(f => f.endsWith('.rs')).slice('spike/native/'.length)); assert.ok(test.skip.includes('price') && test.skip.includes('app'), String(test.skip))
  // Only the Windows half passed: app has no other. screen has, so here it is still to be tested.
  const own = ['crates/screen/src/lib.rs', 'crates/app/src/main.rs'], c = commit('HEAD', ...own); fs.writeFileSync(process.env.WOKE_PASSED, tree(c) + ' app@windows,screen@windows\n')
  const windows = left(['--commit', c], tree(c)); assert.ok(windows.skip.includes('app') && !windows.skip.includes('screen') && !windows.nothing); assert.ok(!windows.need.some(m => ['app', 'screen'].includes(m)), String(windows.need))
  const d = commit(commit('HEAD', 'crates/screen/tests/today.rs'), ...own), again = left(['--commit', d], tree(d)); assert.ok(again.need.includes('screen') && !again.need.includes('app'), String(again.need))
  fs.writeFileSync(process.env.WOKE_PASSED, first + '\n')
  // How everything is compiled.
  assert.deepEqual(after('Cargo.toml').skip, [])
})
test('no tool gives a name it takes in to something of its own: used before that, it stops there', () => {
  const at = path.dirname(fileURLToPath(import.meta.url))
  for (const f of fs.readdirSync(at).filter(f => f.endsWith('.mjs') && !f.endsWith('.test.mjs'))) {
    const text = fs.readFileSync(path.join(at, f), 'utf8'), names = [...text.matchAll(/^import (?:\w+, )?\{([^}]+)\}/gm)].flatMap(m => m[1].split(',').map(n => n.trim().split(' as ').at(-1)).filter(Boolean))
    for (const n of names) assert.doesNotMatch(text, new RegExp(`^\\s*(const|let|var)\\s([^;]*?,\\s)?${n}\\s=[^=]|^(export )?(async )?function ${n}\\b`, 'm'), `${n} in ${f}`)
  }
})
