// The build line in cargo's place, tried with a made-up cargo in a folder of its own. Needs the laptop's toolchain.
import test, { after, before } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync, spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { plan } from './cargo.mjs'

test('only the build of `cargo run` takes a turn, not the program', () => {
  const w = s => s.split(' ')
  assert.deepEqual(plan(w('test -p a')), { turn: w('test -p a') })
  assert.deepEqual(plan(w('+stable run -q -p a --example b -- --release x')), { turn: w('+stable build -q -p a --example b'), after: w('+stable run -q -p a --example b -- --release x') })
  assert.deepEqual(plan(w('r --features a,b words for it')).turn, w('build --features a,b'))
  assert.deepEqual(plan(w('--color never run')).turn, w('--color never build'))
  assert.deepEqual(plan(w('build --bin run')), { turn: w('build --bin run') })
})

const here = path.dirname(fileURLToPath(import.meta.url)), tools = 'C:\\GitHub\\woke\\tools', dir = fs.mkdtempSync(path.join(os.tmpdir(), 'line-'))
const at = (...p) => path.join(dir, ...p), bin = at('bin'), tickets = at('tickets'), log = at('log')
const env = { ...process.env, WOKE_TOOLS: tools, WOKE_CARGO_BIN: bin, WOKE_LINE: at('line'), WOKE_BUILD_LINE: tickets, WOKE_TURN_ALONE: '1', WOKE_TURN: '', FAKE_LOG: log, PATH: `${bin};${process.env.PATH}` }
const skip = !fs.existsSync(path.join(tools, 'rust')) && 'needs the toolchain in ' + tools
const install = what => execFileSync(process.execPath, [path.join(here, 'install.mjs'), what], { env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] })
/** Says what it was asked, and when it began and ended. */
const FAKE = `use std::io::Write;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let say = |what: &str| {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
        let turn = std::env::var("WOKE_TURN").is_ok_and(|t| !t.is_empty());
        let mut f = std::fs::OpenOptions::new().append(true).create(true).open(std::env::var("FAKE_LOG").unwrap()).unwrap();
        f.write_all(format!("{ms} {what} {} {turn} {}\\n", std::process::id(), args.join(" ")).as_bytes()).unwrap();
    };
    say("begin");
    println!("made-up cargo {args:?}");
    let ms = args.iter().find_map(|a| a.strip_prefix("--ms=")).map_or(300, |m| m.parse().unwrap());
    std::thread::sleep(std::time::Duration::from_millis(ms));
    say("end");
    std::process::exit(args.iter().find_map(|a| a.strip_prefix("--code=")).map_or(0, |c| c.parse().unwrap()));
}`
const events = () => (fs.existsSync(log) ? fs.readFileSync(log, 'utf8') : '').split('\n').filter(Boolean).map(l => { const [ms, what, pid, turn, ...args] = l.split(' '); return { ms: +ms, what, pid: +pid, turn: turn === 'true', args: args.join(' ') } })
const go = (command, args, more = {}, options = {}) => {
  const p = spawn(command, args, { env: { ...env, ...more }, windowsHide: true, ...options })
  let out = '', err = ''
  p.stdout.on('data', d => { out += d }); p.stderr.on('data', d => { err += d })
  return { p, ended: new Promise((resolve, reject) => p.on('error', reject).on('close', code => resolve({ code, out, err }))) }
}
const until = async (what, ok) => { const end = Date.now() + 20_000; while (!ok()) { assert.ok(Date.now() < end, what); await new Promise(resolve => setTimeout(resolve, 50)) } }
const alive = pid => { try { process.kill(pid, 0); return true } catch { return false } }
let original
const real = { skip }

before(() => {
  if (skip) return
  fs.mkdirSync(bin); fs.writeFileSync(at('fake.rs'), FAKE)
  execFileSync(path.join(tools, 'rust', 'cargo', 'bin', 'rustc.exe'), ['--edition', '2024', '-C', 'target-feature=+crt-static', at('fake.rs'), '-o', path.join(bin, 'cargo.exe')], { env: { ...process.env, CARGO_HOME: path.join(tools, 'rust', 'cargo'), RUSTUP_HOME: path.join(tools, 'rust', 'rustup'), PATH: `${path.join(tools, 'llvm-mingw', 'bin')};${process.env.PATH}` } })
  original = fs.readFileSync(path.join(bin, 'cargo.exe'))
  install('on'); install('on')
  assert.ok(fs.readFileSync(at('line', 'cargo', 'cargo.exe')).equals(original), 'the real one is kept, also when it is put on twice')
  fs.rmSync(log, { force: true })
})
after(() => { try { fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }) } catch {} })

test('whoever calls cargo takes a turn: never two at once, with the words and the exit code as they were', real, async () => {
  const all = await Promise.all([
    go('cargo', ['build', 'from node', '--code=5']).ended, go('bash', ['-c', 'cargo build "from bash" --code=6']).ended,
    go('cmd', ['/c', 'cargo build from-cmd --code=7']).ended, go('powershell', ['-NoProfile', '-Command', 'cargo build from-powershell --code=8; exit $LASTEXITCODE']).ended
  ])
  assert.deepEqual(all.map(a => a.code), [5, 6, 7, 8], JSON.stringify(all))
  // Its own words go to the other channel: programs read this one.
  assert.equal(all[0].out.trim(), 'made-up cargo ["build", "from node", "--code=5"]')
  assert.equal(all[1].out.trim(), 'made-up cargo ["build", "from bash", "--code=6"]')
  const e = events().sort((a, b) => a.ms - b.ms)
  assert.deepEqual(e.map(x => x.what), Array(4).fill(['begin', 'end']).flat()); assert.ok(e.every(x => x.turn))
  assert.deepEqual(fs.readdirSync(tickets), [])
})
test('what compiles nothing waits for nobody; a waiting one is no cargo.exe; cargo.exe itself says what to call', real, async () => {
  const first = go('cargo', ['build', '--ms=6000']); await until('it builds', () => events().some(e => e.args === 'build --ms=6000'))
  const second = go('cargo', ['build', 'second']), third = go('bash', ['-c', 'cargo build third'])
  await until('both wait', () => fs.readdirSync(tickets).length === 4)
  const quick = await go('cargo', ['metadata']).ended
  assert.equal(quick.code, 0); assert.equal(events().find(e => e.args === 'metadata').turn, false)
  const by = await go(path.join(bin, 'cargo.exe'), ['build', 'by-exe']).ended
  assert.equal(by.code, 2); assert.match(by.err, /Call it as `cargo`/); assert.ok(!events().some(e => e.args === 'build by-exe'))
  const names = execFileSync('powershell', ['-NoProfile', '-Command', `Get-CimInstance Win32_Process | ? { $_.ExecutablePath -like '${dir}*' } | % { $_.Name }`], { encoding: 'utf8' }).trim().split(/\r?\n/).sort()
  assert.deepEqual(names, ['cargo', 'cargo.com', 'cargo.com', 'cargo.exe'], 'the only cargo.exe is the one that builds')
  await Promise.all([first.ended, second.ended, third.ended])
})
test('one that has the turn goes on, also below the first version of turn.mjs and through a script of a script', real, async () => {
  assert.equal((await go(process.execPath, [path.join(here, '..', 'turn.mjs'), 'bash', '-c', 'cargo build new-above && cargo.exe build new-exe']).ended).code, 0)
  const slash = f => at(f).replaceAll('\\', '/')
  fs.writeFileSync(at('inner.sh'), '#!/bin/bash\ncargo build old-above\n'); fs.writeFileSync(at('outer.sh'), `#!/bin/bash\ncd "${slash('')}"\n./inner.sh\necho after\n`)
  fs.writeFileSync(at('first.mjs'), `import fs from 'node:fs'; import { spawnSync } from 'node:child_process'
const t = String(Date.now()).padStart(15, '0') + '-' + process.pid + '.ticket', d = process.env.WOKE_BUILD_LINE + '/'
fs.writeFileSync(d + t, ''); fs.writeFileSync(d + 'turn', t)
const r = spawnSync('bash', [${JSON.stringify(slash('outer.sh'))}], { stdio: 'inherit' }); fs.rmSync(d + 'turn'); fs.rmSync(d + t); process.exit(r.status)`)
  const old = await go(process.execPath, [at('first.mjs')]).ended
  assert.equal(old.code, 0, old.err); assert.ok(events().some(e => e.what === 'end' && e.args === 'build old-above'))
})
test('a program that `cargo run` starts keeps nobody waiting', real, async () => {
  const app = go('cargo', ['run', '-p', 'app', '--', '--ms=9000']); await until('it runs', () => events().some(e => e.args === 'run -p app -- --ms=9000'))
  const e = events(); assert.equal(e.find(x => x.args === 'build -p app').turn, true); assert.equal(e.find(x => x.args.startsWith('run -p app')).turn, false)
  assert.equal((await go('cargo', ['build', 'meanwhile']).ended).code, 0)
  assert.equal(events().some(x => x.what === 'end' && x.args.startsWith('run -p app')), false, 'it still runs')
  await app.ended
})
test('stopping the caller stops the build and gives the place back', real, async () => {
  const a = go('cargo', ['build', '--ms=60000']); await until('it builds', () => events().some(e => e.args === 'build --ms=60000'))
  const { pid } = events().find(e => e.args === 'build --ms=60000')
  a.p.kill(); await a.ended
  await until('the build ends too', () => !alive(pid))
  assert.equal((await go('cargo', ['build', 'next']).ended).code, 0)
})
test('taken out again, cargo is as it was; not while somebody builds', real, async () => {
  const a = go('cargo', ['build', '--ms=2500']); await until('it builds', () => events().some(e => e.args === 'build --ms=2500'))
  assert.throws(() => install('off'), e => e.status === 3)
  // In the line it gets there, also with one behind it. That one finds the real cargo then.
  const off = go(process.execPath, [path.join(here, '..', 'turn.mjs'), process.execPath, path.join(here, 'install.mjs'), 'off'])
  await until('it waits', () => fs.readdirSync(tickets).length === 3)
  const behind = go(process.execPath, [path.join(here, '..', 'turn.mjs'), 'cargo', 'build', 'behind'])
  await a.ended; assert.equal((await off.ended).code, 0); assert.equal((await behind.ended).code, 0)
  assert.deepEqual(fs.readdirSync(bin), ['cargo.exe']); assert.ok(fs.readFileSync(path.join(bin, 'cargo.exe')).equals(original))
})
test('the tests in cargo.rs', real, () => {
  const made = at('unit.exe'), env2 = { ...env, CARGO_HOME: path.join(tools, 'rust', 'cargo'), RUSTUP_HOME: path.join(tools, 'rust', 'rustup'), PATH: `${path.join(tools, 'llvm-mingw', 'bin')};${process.env.PATH}`, WOKE_LINE: dir, WOKE_NODE: '' }
  execFileSync(path.join(tools, 'rust', 'cargo', 'bin', 'rustc.exe'), ['--edition', '2024', '--test', '-A', 'dead_code', path.join(here, 'cargo.rs'), '-o', made], { env: env2 })
  assert.match(execFileSync(made, { env: env2, encoding: 'utf8' }), /1 passed; 0 failed/)
})
