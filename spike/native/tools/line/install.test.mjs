// Putting the build line in and taking it out, whatever is broken.
import test, { after, before } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { at, bin, cleanUp, events, go, here, install, original, real, setUp, tickets, until } from './testing.mjs'

before(setUp)
after(cleanUp)

const isOff = why => { assert.deepEqual(fs.readdirSync(bin), ['cargo.exe', 'rustup.exe'], why); assert.ok(fs.readFileSync(path.join(bin, 'cargo.exe')).equals(original), why); assert.match(install('status'), /^Off/, why) }
test('on wants a turn; off needs none, also while one builds and others wait, and they get there', real, async () => {
  const a = go('cargo', ['build', '--ms=9000']); await until('it builds', () => events().some(e => e.args === 'build --ms=9000'))
  const b = go('cargo', ['build', 'waits']), c = go('bash', ['-c', 'cargo build waits-too']); await until('they wait', () => fs.readdirSync(tickets).length === 4)
  assert.throws(() => install('on'), e => e.status === 3)
  install('off'); isOff('while they run')
  for (const x of [a, b, c]) assert.equal((await x.ended).code, 0)
  assert.match(install('off'), /already/); isOff('twice')
  const on = await go(process.execPath, [path.join(here, '..', 'turn.mjs'), process.execPath, path.join(here, 'install.mjs'), 'on']).ended
  assert.equal(on.code, 0, on.err); assert.match(install('status'), /^On/)
})
test('whatever is broken or was cut off, off and on put it right', real, async () => {
  const broken = {
    'cargo.exe missing': d => d.gone('bin', 'cargo.exe'),
    'only cargo.com there yet': d => { d.gone('bin', 'cargo'); fs.writeFileSync(d.at('bin', 'cargo.exe'), original) },
    'the folder of the line gone': d => d.gone('line'),
    'the real one gone': d => d.gone('real'),
    'the real one damaged': d => fs.writeFileSync(d.at('real', 'cargo.exe'), original.subarray(0, 5000)),
    'ours in the place of the real one': d => fs.copyFileSync(d.at('bin', 'cargo.com'), d.at('real', 'cargo.exe'))
  }
  // Each in a folder of its own, at the same time.
  await Promise.all(Object.entries(broken).map(async ([why, breaks], i) => {
    const d = { at: (...p) => at(`broken-${i}`, ...p), gone: (...p) => fs.rmSync(d.at(...p), { recursive: true, force: true, maxRetries: 9, retryDelay: 200 }) }
    const more = { WOKE_CARGO_BIN: d.at('bin'), WOKE_LINE: d.at('line'), WOKE_BUILD_LINE: d.at('tickets'), PATH: `${d.at('bin')};${process.env.PATH}` }
    const does = async what => { const r = await go(process.execPath, [path.join(here, 'install.mjs'), what], more).ended; assert.equal(r.code, 0, `${why}: ${r.err}`); return r.out }
    fs.mkdirSync(d.at('bin'), { recursive: true }); for (const n of ['cargo.exe', 'rustup.exe']) fs.writeFileSync(d.at('bin', n), original)
    await does('on')
    breaks(d)
    // Whatever it is, cargo says so or works. It never hangs, or starts itself for ever.
    const from = Date.now(); await go('bash', ['-c', 'cargo --version'], more).ended; assert.ok(Date.now() - from < 15_000, why)
    await does('off')
    assert.deepEqual(fs.readdirSync(d.at('bin')), ['cargo.exe', 'rustup.exe'], why); assert.ok(fs.readFileSync(d.at('bin', 'cargo.exe')).equals(original), why)
    assert.match(await does('status'), /^Off/, why)
    await does('on'); breaks(d); await does('on')
    assert.match(await does('status'), /^On/, why); assert.ok(fs.readFileSync(d.at('real', 'cargo.exe')).equals(original), why)
    assert.equal((await go('cargo', ['build', `mended-${i}`], more).ended).code, 0, why)
  }))
})
test('a line that never moves is no reason to stay in it, and without its folder cargo builds all the same', real, async () => {
  const stuck = go('cargo', ['build', '--ms=30000']); await until('it builds', () => events().some(e => e.args === 'build --ms=30000'))
  install('off'); isOff('stuck'); stuck.p.kill(); await stuck.ended
  install('on'); fs.rmSync(at('line'), { recursive: true, force: true, maxRetries: 9, retryDelay: 200 })
  const r = await go('cargo', ['build', 'no-line']).ended
  assert.equal(r.code, 0); assert.match(r.err, /builds without a turn/)
  install('off'); isOff('at the end')
})
