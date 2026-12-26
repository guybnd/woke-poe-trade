// node --test tools/turn.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { isLong, line, ticket, take, leave, options, tree, worked } from './turn.mjs'

const folder = () => fs.mkdtempSync(path.join(os.tmpdir(), 'turn-'))
const all = () => true
const MINUTE = 60_000
const file = fileURLToPath(new URL('./turn.mjs', import.meta.url))
/** turn.mjs itself, in a line of its own and blind to what else runs on this PC. */
const start = (dir, args, env = {}) => {
  const p = spawn(process.execPath, [file, ...args], { env: { ...process.env, WOKE_BUILD_LINE: dir, WOKE_TURN_ALONE: '1', WOKE_TURN: '', ...env } })
  let text = ''
  p.stdout.on('data', d => { text += d }); p.stderr.on('data', d => { text += d })
  return { p, ended: new Promise(resolve => p.on('exit', code => resolve({ code, text, at: Date.now() }))) }
}
const js = code => [process.execPath, '-e', code]
const held = async dir => { while (!fs.existsSync(path.join(dir, 'turn'))) await new Promise(resolve => setTimeout(resolve, 50)) }

test('first come, first served, one at a time', () => {
  const d = folder(), a = ticket(d, 11, 1000), b = ticket(d, 12, 2000), c = ticket(d, 13, 3000)
  assert.equal(take(d, b, all), false)
  assert.equal(take(d, a, all), true)
  assert.equal(take(d, a, all), false)
  leave(d, a)
  assert.equal(take(d, c, all), false)
  assert.equal(take(d, b, all), true)
})
test('one that was killed holds nobody up', () => {
  const d = folder(), a = ticket(d, 11, 1000), b = ticket(d, 12, 2000), lives = p => p !== 11
  assert.equal(take(d, a, all), true)
  assert.equal(take(d, b, lives), false) // gives the turn back
  assert.equal(take(d, b, lives), true)
  assert.deepEqual(line(d, Date.now(), lives), [b])
})
test('a number that another program got counts as gone after ten minutes', () => {
  const d = folder(), a = ticket(d, 11, 1000), old = new Date(Date.now() - 11 * MINUTE)
  fs.utimesSync(path.join(d, a), old, old)
  assert.deepEqual(line(d, Date.now(), all), [])
})
test('leaving gives back only your own turn', () => {
  const d = folder(), a = ticket(d, 11, 1000), b = ticket(d, 12, 2000)
  assert.equal(take(d, a, all), true)
  leave(d, b)
  assert.equal(fs.readFileSync(path.join(d, 'turn'), 'utf8'), a)
})
test('a short one goes before a long one, but not one that came ten minutes later', () => {
  const d = folder(), long = ticket(d, 11, 0, 'long'), soon = ticket(d, 12, 9 * MINUTE), late = ticket(d, 13, 11 * MINUTE), next = ticket(d, 14, MINUTE, 'long')
  assert.deepEqual(line(d, Date.now(), all), [soon, long, next, late])
})
test('with a ticket of the first version in the line, the time alone counts, as it does there', () => {
  const d = folder(), long = ticket(d, 11, 0, 'long'), short = ticket(d, 12, MINUTE)
  assert.deepEqual(line(d, Date.now(), all), [short, long])
  const old = '000000000120000-13.ticket'
  fs.writeFileSync(path.join(d, old), '')
  assert.deepEqual(line(d, Date.now(), all), [long, short, old])
})
test('taken for gone while the PC slept: it stands in line again, in its old place', () => {
  const d = folder(), a = ticket(d, 11, 1000), b = ticket(d, 12, 2000)
  fs.rmSync(path.join(d, a))
  assert.equal(take(d, a, all), true)
  assert.deepEqual(line(d, Date.now(), all), [a, b])
})
test('other files in the folder are left alone', () => {
  const d = folder()
  fs.writeFileSync(path.join(d, 'note.ticket'), '')
  assert.deepEqual(line(d, Date.now(), all), [])
  assert.equal(fs.existsSync(path.join(d, 'note.ticket')), true)
})
test('long: a release, everything, or the tests of many modules', () => {
  const w = s => isLong(s.split(' '))
  assert.equal(w('cargo build --release -p woke-app'), true)
  assert.equal(w('node tools/affected.mjs --run'), true)
  assert.equal(w('cargo test -p a -p b -p c'), true)
  assert.equal(w('cargo test -p woke-panel one'), false)
  assert.equal(w('cargo build --profile fast -p woke-app --bin woke-app'), false)
})
test('options end where the command begins', () => {
  assert.deepEqual(options(['--minutes', '90', '--no-wait', 'cargo', 'test', '--release']), { wait: false, minutes: 90, kind: 'long', command: ['cargo', 'test', '--release'] })
  assert.deepEqual(options(['cargo', 'check']), { wait: true, minutes: 30, kind: 'short', command: ['cargo', 'check'] })
  assert.throws(() => options(['--minutes', 'cargo']))
  assert.throws(() => options(['--release', 'cargo']))
})
test('work is counted over all a command started', () => {
  const at = ms => tree([[1, 0, 9e9], [5, 1, 10], [6, 5, ms], [7, 6, 0], [8, 1, 9e9]], 5)
  assert.deepEqual([...at(20).keys()].sort(), [5, 6, 7])
  assert.equal(worked(at(20), at(500)), false)
  assert.equal(worked(at(20), at(5000)), true)
  assert.equal(worked(tree([[5, 1, 10]], 5), at(20)), true)
})

test('for real: in order, never two at once, with the exit code of the command', async () => {
  const d = folder(), log = path.join(d, 'log.txt')
  const one = (n, code) => js(`const fs=require('fs');fs.appendFileSync(${JSON.stringify(log)},'+${n}');setTimeout(()=>{fs.appendFileSync(${JSON.stringify(log)},'-${n}');process.exit(${code})},400)`)
  const a = start(d, one('a', 0)); await held(d)
  const b = start(d, ['--long', ...one('b', 7)]); await new Promise(resolve => setTimeout(resolve, 300))
  const c = start(d, one('c', 0))
  const codes = (await Promise.all([a.ended, b.ended, c.ended])).map(r => r.code)
  assert.equal(fs.readFileSync(log, 'utf8'), '+a-a+c-c+b-b')
  assert.deepEqual(codes, [0, 7, 0])
  assert.deepEqual(fs.readdirSync(d), ['log.txt'])
})
test('for real: a command that runs over its time is stopped, and the next one goes', async () => {
  const d = folder(), a = start(d, ['--minutes', '0.03', ...js('setInterval(()=>{},1000)')], { WOKE_TURN_LOOK: '500' }); await held(d)
  const b = start(d, js('0')), [x, y] = await Promise.all([a.ended, b.ended])
  assert.equal(x.code, 124, x.text); assert.match(x.text, /held up the line/)
  assert.equal(y.code, 0, y.text)
})
test('for real: a command that hangs is stopped, one that works is not', { skip: process.platform !== 'win32' && 'asks Windows' }, async () => {
  const env = { WOKE_TURN_LOOK: '1000' }
  // A child that hangs, as a test under cargo does.
  const a = start(folder(), js(`require('child_process').spawn(process.execPath,['-e','setInterval(()=>{},1e6)'],{stdio:'inherit'})`), env)
  const b = start(folder(), js('const t=Date.now();const f=()=>{const u=Date.now();while(Date.now()-u<1500);if(Date.now()-t<20000)setTimeout(f,5)};f()'), env)
  const [x, y] = await Promise.all([a.ended, b.ended])
  assert.equal(x.code, 124, x.text); assert.match(x.text, /hangs/)
  assert.equal(y.code, 0, y.text)
})
test('for real: one that is killed is passed over', async () => {
  const d = folder(), a = start(d, js('setTimeout(()=>{},15000)')); await held(d)
  const b = start(d, js('0')); a.p.kill('SIGKILL')
  assert.equal((await b.ended).code, 0)
})
test('for real: a command that asks for a turn while it has one goes on', async () => {
  const d = folder(), a = start(d, [process.execPath, file, ...js('process.exit(5)')])
  assert.equal((await a.ended).code, 5)
})
