// node --test tools/ready.test.mjs
// The first half reads what a release reads, and runs at every join: a name in it that is gone stops a release at once,
// notes that don't fit only when everything is built.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { modules } from './affected.mjs'
import { LOOKS, looks, unread, wrong } from './ready.mjs'

const root = fileURLToPath(new URL('../../../', import.meta.url)), read = f => fs.readFileSync(path.join(root, f), 'utf8'), there = f => fs.existsSync(path.join(root, f))
const RELEASE = '.github/workflows/native-release.yml', NOTES = 'spike/native/packaging/release/notes.md'

test('the release\'s test groups name modules and scripts that are there', () => {
  const yml = read(RELEASE), all = modules()
  const named = [...yml.matchAll(/^ +[A-Z]+: ([a-z][a-z-]*(?: [a-z][a-z-]*)*)\r?$/gm)].flatMap(m => m[1].split(' ')).filter(m => m !== 'read' && m !== 'write')
  assert.deepEqual(named.filter(m => !all[m]), [], `${RELEASE} tests modules that are gone`)
  assert.deepEqual([...yml.matchAll(/(?:spike\/native\/)?((?:tools|packaging)\/[\w./-]+\.(?:mjs|sh))/g)].map(m => m[1]).filter(f => !there(`spike/native/${f}`)), [], `${RELEASE} runs scripts that are gone`)
})
test('the folders that go into the app are there', () => {
  const asked = [...read('spike/native/packaging/build.sh').matchAll(/"\$data\/([\w./-]+)"/g)].map(m => m[1])
  assert.ok(asked.length > 5); assert.deepEqual(asked.filter(f => !there(`renderer/public/${f}`)), [], 'build.sh copies these from renderer/public')
})
test('the release\'s notes begin with a version of ours and today\'s leagues', () => {
  const l = JSON.parse(read('renderer/src/web/woke/shared/leagues.json')), { newest, skip } = JSON.parse(read('spike/native/packaging/real.json')).over
  const line = read(NOTES).split('\n')[0].trim(), v = line.match(/^\*\*Version (\d+\.\d+\.\d+), /)?.[1], n = x => x.split('.').reduce((a, b) => a * 1e4 + Number(b), 0)
  assert.equal(line, `**Version ${v}, made for PoE 1: ${l.poe1} · PoE 2: ${l.poe2}**`, `the first line of ${NOTES}`)
  assert.ok(n(v) > n(newest) && n(v) < n(skip), `${v} isn't between ${newest} and ${skip}`)
})
// Windows has a bash of its own that isn't one.
test('the release\'s scripts can be read', { skip: process.platform === 'win32' && !process.env.MSYSTEM }, () => {
  const dirs = ['packaging', 'packaging/release', 'tools'], files = dirs.flatMap(d => fs.readdirSync(path.join(root, 'spike/native', d)).filter(f => f.endsWith('.sh')).map(f => `${d}/${f}`))
  assert.ok(files.length > 4)
  const r = spawnSync('bash', ['-c', 'for f; do bash -n "$f" || exit 1; done', 'x', ...files], { cwd: path.join(root, 'spike/native'), encoding: 'utf8' })
  assert.equal(r.status, 0, r.stderr)
})

test('what a change can put wrong is looked at, and nothing else', () => {
  const of = (...f) => looks(f).map(l => l.name.split(' ').at(-1)), [toolbar, licences, pages, workflows] = ['data', 'Cargo.lock', 'pages', 'workflows']
  assert.deepEqual(of('renderer/src/web/woke/tab-bar/news/x.ts'), [toolbar]); assert.deepEqual(of('spike/native/crates/dock/data/poe2.json'), [toolbar])
  assert.deepEqual(of('spike/native/Cargo.lock'), [licences]); assert.deepEqual(of('spike/native/crates/panel/Cargo.toml'), [licences])
  assert.deepEqual(of('renderer/package-lock.json'), [licences, pages]); assert.deepEqual(of('renderer/src/web/App.vue'), [toolbar, pages])
  assert.deepEqual(of('.github/workflows/native-check.yml'), [workflows]); assert.deepEqual(of('.github/workflows/website.yml', 'renderer/public/data/x.json', 'spike/native/crates/dock/src/lib.rs', 'spike/native/tools/shaders/Cargo.toml', 'renderer/specs/x.spec.ts'), [])
  assert.equal(looks(['renderer/src/web/App.vue', 'spike/native/Cargo.lock'], false).length, 1, 'the others only for joining')
})
test('a workflow that GitHub can\'t read', { skip: !there('renderer/node_modules/yaml') }, () => {
  const of = (on, needs = 'a') => unread(`jobs:\n  a:\n    runs-on: ${on}\n  b:\n    needs: [${needs}]\n`)
  assert.equal(of('"${{ x(\'A: b\') }}"'), ''); assert.match(of('${{ x(\'A: b\') }}'), /mapping/i); assert.equal(of('x', 'a, gone'), 'b needs gone, which isn\'t there'); assert.match(unread('on: push\n'), /no jobs/)
})
test('it says what is wrong and how it is put right', async t => {
  if (!there('renderer/node_modules/vitest')) return assert.match(await wrong(LOOKS, () => assert.fail('ran')), /--devbox does it/)
  assert.equal(await wrong(LOOKS, async () => ({ code: 0, out: [] })), '')
  const said = await wrong(LOOKS, async (_, args, how) => { if (args.includes('--config')) assert.equal(how.env.WOKE_CHECK, '1'); return { code: 1, out: ['x', args.includes('--config') ? 'poe2.json is out of date' : 'error: no licence found for y'] } })
  assert.match(said, /poe2\.json is out of date\nFrom renderer/); assert.match(said, /no licence found for y\nIs it Cargo\.lock/); assert.match(said, /pages don't build/)
})
