// A made-up cargo in a folder of its own, with the build line in its place. Needs the laptop's toolchain.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync, spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'

export const here = path.dirname(fileURLToPath(import.meta.url)), tools = 'C:\\GitHub\\woke\\tools', dir = fs.mkdtempSync(path.join(os.tmpdir(), 'line-'))
export const at = (...p) => path.join(dir, ...p), bin = at('bin'), tickets = at('tickets'), log = at('log')
export const env = { ...process.env, WOKE_TOOLS: tools, WOKE_CARGO_BIN: bin, WOKE_LINE: at('line'), WOKE_BUILD_LINE: tickets, WOKE_TURN_LIST: at('list.mjs'), WOKE_TURN: '', FAKE_LOG: log, PATH: `${bin};${process.env.PATH}` }
export const skip = !fs.existsSync(path.join(tools, 'rust')) && 'needs the toolchain in ' + tools
export const install = (what, more = {}) => execFileSync(process.execPath, [path.join(here, 'install.mjs'), what], { env: { ...env, ...more }, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] })
/** Says what it was asked, and when it began and ended. */
export const FAKE = `use std::io::Write;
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
export const events = () => (fs.existsSync(log) ? fs.readFileSync(log, 'utf8') : '').split('\n').filter(Boolean).map(l => { const [ms, what, pid, turn, ...args] = l.split(' '); return { ms: +ms, what, pid: +pid, turn: turn === 'true', args: args.join(' ') } })
export const go = (command, args, more = {}, options = {}) => {
  const p = spawn(command, args, { env: { ...env, ...more }, windowsHide: true, ...options })
  let out = '', err = ''
  p.stdout.on('data', d => { out += d }); p.stderr.on('data', d => { err += d })
  return { p, ended: new Promise((resolve, reject) => p.on('error', reject).on('close', code => resolve({ code, out, err }))) }
}
export const until = async (what, ok) => { const end = Date.now() + 20_000; while (!ok()) { assert.ok(Date.now() < end, what); await new Promise(resolve => setTimeout(resolve, 50)) } }
export const alive = pid => { try { process.kill(pid, 0); return true } catch { return false } }
export let original
export const real = { skip }

export function setUp () {
  if (skip) return
  fs.mkdirSync(bin); fs.writeFileSync(at('fake.rs'), FAKE)
  // What runs on this PC, as far as these tests go: only what is in their folder.
  fs.writeFileSync(at('list.mjs'), `import { execFileSync } from 'node:child_process'
console.log(execFileSync('powershell', ['-NoProfile', '-Command', "Get-CimInstance Win32_Process | ? { $_.ExecutablePath -like '${dir.replaceAll('\\', '\\\\')}*' } | % { '\\"' + $_.Name + '\\"' }"], { encoding: 'utf8' }))`)
  execFileSync(path.join(tools, 'rust', 'cargo', 'bin', 'rustc.exe'), ['--edition', '2024', '-C', 'target-feature=+crt-static', at('fake.rs'), '-o', path.join(bin, 'cargo.exe')], { env: { ...process.env, CARGO_HOME: path.join(tools, 'rust', 'cargo'), RUSTUP_HOME: path.join(tools, 'rust', 'rustup'), PATH: `${path.join(tools, 'llvm-mingw', 'bin')};${process.env.PATH}` } })
  original = fs.readFileSync(path.join(bin, 'cargo.exe')); fs.copyFileSync(path.join(bin, 'cargo.exe'), path.join(bin, 'rustup.exe'))
  install('on'); install('on')
  assert.ok(fs.readFileSync(at('real', 'cargo.exe')).equals(original), 'the real one is kept, also when it is put on twice')
  fs.rmSync(log, { force: true })
}
export const cleanUp = () => { try { fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }) } catch {} }
