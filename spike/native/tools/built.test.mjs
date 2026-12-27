// node --test tools/built.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { PACKET, packing, together, unfit, unpack } from './built.mjs'
import { ON_WINDOWS } from './affected.mjs'

const root = '/home/x/native-checks-2', from = `${root}/spike/native`
const said = (m, name, kind, test = true) => JSON.stringify({ reason: 'compiler-artifact', profile: { test }, manifest_path: `${from}/crates/${m}/Cargo.toml`, target: { name, kind: [kind] }, executable: `${from}/target/w/${name}.exe` })
const lines = ['   Compiling woke-app', said('app', 'woke_app', 'lib'), said('screen', 'all', 'test'), said('screen', 'woke-reader', 'bin', false), said('web', 'woke_web', 'lib'), said('app', 'woke-app', 'bin', false), '{"reason":"build-finished","success":true}']

test('only what was asked for goes along, with the programs its tests start, but not the app itself', () => {
  const { list, files } = packing(lines, ['app', 'screen'], root)
  assert.deepEqual(list.programs.map(p => [p.name, p.dir, p.lib]), [['woke_app', 'crates/app', true], ['all', 'crates/screen', false]])
  assert.deepEqual(files, ['target/w/woke_app.exe', 'target/w/all.exe', 'target/w/woke-reader.exe'])
  // Nothing of the devbox but where it was compiled, which the programs say too.
  assert.ok(!JSON.stringify(list.programs).includes('/home/'))
})
test('all with tests on Windows are compiled together, and one more that is asked for', () => {
  assert.deepEqual(together(['app']), ON_WINDOWS); assert.deepEqual(together(['app', 'net']), [...ON_WINDOWS, 'net'])
})
test('a program that tests start and that is not on the list does not go along unseen', () => {
  assert.throws(() => packing(lines, ['app'], root, ['woke-app']), /woke-app/)
})
test('a packet stays here with anything in it but test programs, or with who built it or where', t => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'unfit-')); t.after(() => fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }))
  const who = { users: ['kim'], words: ['kims-pc'], addresses: ['192.0.2.14'] }, deps = 'target/x86_64-pc-windows-gnullvm/quick/build/woke-app/0123456789abcdef/out', test = `${deps}/woke_app-0123456789abcdef.exe`, reader = 'target/w/quick/woke-reader.exe'
  const of = files => {
    const at = fs.mkdtempSync(path.join(dir, 'p-')); for (const [f, text] of Object.entries(files)) { fs.mkdirSync(path.dirname(path.join(at, f)), { recursive: true }); fs.writeFileSync(path.join(at, f), text) }
    execFileSync('tar', ['--format=ustar', '--owner=0', '--group=0', '--numeric-owner', '-czf', 'p.tgz', ...Object.keys(files)], { cwd: at }); return unfit(path.join(at, 'p.tgz'), who)
  }
  const good = { 'windows-tests.json': '{"root":"/var/tmp/woke/1"}', [test]: 'MZ made in /var/tmp/woke/1/spike/native', [`${deps}/all-0123456789abcdef.exe`]: 'x'.repeat(1300), [reader]: 'MZ', [`${deps}/woke_reader-0123456789abcdef.exe`]: 'MZ' }
  assert.deepEqual(of(good), [])
  for (const [files, why] of [[{ [test]: 'at /srv/kim/work/a.rs' }, /user's folder is in .*woke_app/], [{ [reader]: Buffer.from('on KIMS-PC', 'utf16le') }, /private word is in .*reader/], [{ 'windows-tests.json': 'http://192.0.2.14/' }, /address is in windows-tests/],
    [{ 'target/w/quick/woke-app.exe': 'MZ' }, /woke-app.exe is no test program/], [{ [`${deps}/other-0123456789abcdef.exe`]: 'MZ' }, /other.* is no test program/], [{ 'notes.txt': 'x' }, /notes.txt is no test program/]]) assert.match(of({ ...good, ...files }).join(), why)
  fs.writeFileSync(path.join(dir, 'broken.tgz'), 'x'); assert.match(unfit(path.join(dir, 'broken.tgz'), who).join(), /can't be read/)
})
test('there the programs find their files where they were compiled', t => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'built-')), native = path.join(dir, 'here/spike/native'), there = path.join(dir, 'there/native-checks-2')
  t.after(() => fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }))
  assert.equal(unpack(native), null)
  fs.mkdirSync(path.join(native, 'crates/app'), { recursive: true }); fs.mkdirSync(path.join(native, 'target/w'), { recursive: true }); fs.writeFileSync(path.join(native, 'crates/app/a.txt'), 'mine'); fs.writeFileSync(path.join(native, 'target/w/woke_app.exe'), 'program')
  const { list, files } = packing(lines, ['app'], root); fs.writeFileSync(path.join(native, 'windows-tests.json'), JSON.stringify({ ...list, root: there }))
  execFileSync('tar', ['-czf', path.basename(PACKET), 'windows-tests.json', ...files], { cwd: native })
  fs.rmSync(path.join(native, 'target'), { recursive: true }); fs.rmSync(path.join(native, 'windows-tests.json'))
  const [app] = unpack(native)
  assert.equal(fs.readFileSync(app.file, 'utf8'), 'program'); assert.equal(app.dir, path.join(native, 'crates/app'))
  assert.equal(fs.readFileSync(path.join(there, 'spike/native/crates/app/a.txt'), 'utf8'), 'mine')
})
