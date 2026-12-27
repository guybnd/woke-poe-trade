// What calls cargo takes a turn.
import test, { after, before } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { plan } from './cargo.mjs'
import { alive, at, bin, cleanUp, dir, env, events, go, here, install, real, setUp, tickets, tools, until } from './testing.mjs'

before(setUp)
after(cleanUp)

test('cargo runs keep.mjs in the program\'s place, and all other words stay as they are', () => {
  const w = s => s.split(' ')
  assert.deepEqual(plan(w('test -p a run'), 'x'), w('test -p a run'))
  assert.deepEqual(plan(w('--color never build --bin run'), 'x'), w('--color never build --bin run'))
  const p = plan(w('+stable -q r -p a -- --release run'), 'C:\\to "it".json')
  assert.deepEqual([...p.slice(0, 4), ...p.slice(5)], w('+stable -q r --config -p a -- --release run'))
  assert.match(p[4], /^target\.'cfg\(all\(\)\)'\.runner=\[".*keep\.mjs","C:\\\\to \\"it\\"\.json"\]$/)
})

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
test('a program that `cargo run` starts is no cargo.exe and keeps nobody waiting: with the real cargo', real, async () => {
  const their = path.join(dir, 'their'), bin2 = path.join(their, 'bin'), crate = path.join(their, 'crate')
  fs.mkdirSync(bin2, { recursive: true }); fs.mkdirSync(path.join(crate, 'src', 'bin'), { recursive: true })
  fs.copyFileSync(path.join(tools, 'rust', 'cargo', 'bin', 'rustup.exe'), path.join(bin2, 'cargo.exe'))
  fs.writeFileSync(path.join(crate, 'Cargo.toml'), '[package]\nname = "tiny"\nversion = "0.1.0"\nedition = "2024"\n[workspace]\n')
  fs.writeFileSync(path.join(crate, 'src', 'main.rs'), `fn main() {
    let v = |n: &str| std::env::var(n).unwrap_or_default();
    println!("{:?} in {} of {} turn={} node={}", std::env::args().skip(1).collect::<Vec<_>>(), std::env::current_dir().unwrap().display(), v("CARGO_MANIFEST_DIR"), v("WOKE_TURN"), v("NODE_OPTIONS"));
    std::thread::sleep(std::time::Duration::from_millis(std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(0)));
    std::process::exit(7)
}`)
  const more = { WOKE_CARGO_BIN: bin2, WOKE_LINE: path.join(their, 'line'), CARGO_HOME: path.join(tools, 'rust', 'cargo'), RUSTUP_HOME: path.join(tools, 'rust', 'rustup'), PATH: `${bin2};${path.join(tools, 'llvm-mingw', 'bin')};${process.env.PATH}` }
  install('on', more)
  const cwd = path.join(crate, 'src')
  const app = go('cargo', ['run', '-q', '--', '12000', 'a "b" \\', '', '--help'], { ...more, NODE_OPTIONS: '--no-such-option' }, { cwd })
  let out = ''; app.p.stdout.on('data', d => { out += d }); await until('the program runs', () => out.includes('\n'))
  assert.equal(out.trim(), `["12000", "a \\"b\\" \\\\", "", "--help"] in ${cwd} of ${crate} turn= node=--no-such-option`)
  assert.deepEqual(fs.readdirSync(tickets), [], 'the turn is given back')
  const from = Date.now(), b = await go('cargo', ['build', 'meanwhile']).ended
  assert.equal(b.code, 0); assert.ok(Date.now() - from < 8000, b.err); assert.equal(app.p.exitCode, null, 'it still runs')
  assert.equal((await app.ended).code, 7)
  assert.match((await go('cargo', ['run', '--help'], more, { cwd }).ended).out, /cargo(\.exe)? run/)
  fs.writeFileSync(path.join(crate, 'src', 'bin', 'two.rs'), 'fn main() {}')
  const two = await go('cargo', ['run'], more, { cwd }).ended
  assert.equal(two.code, 101); assert.match(two.err, /could not determine which binary to run/)
  assert.equal((await go('cargo', ['run', '--bin', 'two'], more, { cwd }).ended).code, 0)
  assert.deepEqual(fs.readdirSync(os.tmpdir()).filter(f => /^woke-run-/.test(f)), [])
  install('off', more)
})
test('one whose turn or ticket got lost on the way doesn\'t wait for itself', real, async () => {
  const slash = f => at(f).replaceAll('\\', '/')
  fs.writeFileSync(at('lost.sh'), `#!/bin/bash\nrm "${slash('tickets')}/turn"\ncargo build no-turn || exit 1\nrm "${slash('tickets')}/$WOKE_TURN"\n(sleep 4; touch "${slash('tickets')}/$WOKE_TURN") &\ncargo build no-ticket\n`)
  // One more in the line, that never gets a turn: before it, the one without a ticket would wait.
  const r = await go(process.execPath, [path.join(here, '..', 'turn.mjs'), 'bash', slash('lost.sh')]).ended
  assert.equal(r.code, 0, r.err); assert.ok(events().some(e => e.what === 'end' && e.args === 'build no-ticket'))
})
test('below the first version: without ps on the PATH, and as cargo.exe', real, async () => {
  const bash = execFileSync('bash', ['-c', 'cygpath -w /usr/bin/bash.exe'], { encoding: 'utf8' }).trim(), slash = f => at(f).replaceAll('\\', '/')
  fs.writeFileSync(at('deep.sh'), `cargo build no-ps\n`); fs.writeFileSync(at('top.sh'), `"$BASH" "${slash('deep.sh')}"\ncargo.exe build old-exe\n`)
  fs.writeFileSync(at('first2.mjs'), fs.readFileSync(at('first.mjs'), 'utf8').replace(/spawnSync\('bash', \[.*?\]/, () => `spawnSync(${JSON.stringify(bash)}, [${JSON.stringify(slash('top.sh'))}]`))
  const r = await go(process.execPath, [at('first2.mjs')], { PATH: `${bin};${process.env.SystemRoot}\\System32` }).ended
  assert.equal(r.code, 0, r.err); for (const a of ['build no-ps', 'build old-exe']) assert.ok(events().some(e => e.what === 'end' && e.args === a), a)
})
test('when Windows doesn\'t say what runs, it builds all the same', real, async () => {
  fs.writeFileSync(at('broken.mjs'), 'process.exit(1)')
  assert.equal((await go('cargo', ['build', 'blind'], { WOKE_TURN_LIST: at('broken.mjs') }).ended).code, 0)
})
test('stopping the caller stops the build and gives the place back', real, async () => {
  const a = go('cargo', ['build', '--ms=60000']); await until('it builds', () => events().some(e => e.args === 'build --ms=60000'))
  const { pid } = events().find(e => e.args === 'build --ms=60000')
  a.p.kill(); await a.ended
  await until('the build ends too', () => !alive(pid))
  assert.equal((await go('cargo', ['build', 'next']).ended).code, 0)
})
test('the tests in cargo.rs', real, () => {
  const made = at('unit.exe'), env2 = { ...env, CARGO_HOME: path.join(tools, 'rust', 'cargo'), RUSTUP_HOME: path.join(tools, 'rust', 'rustup'), PATH: `${path.join(tools, 'llvm-mingw', 'bin')};${process.env.PATH}`, WOKE_LINE: dir, WOKE_NODE: '' }
  execFileSync(path.join(tools, 'rust', 'cargo', 'bin', 'rustc.exe'), ['--edition', '2024', '--test', '-A', 'dead_code', path.join(here, 'cargo.rs'), '-o', made], { env: env2 })
  assert.match(execFileSync(made, { env: env2, encoding: 'utf8' }), /1 passed; 0 failed/)
})
