#!/usr/bin/env node
// Stands in for guard.exe on the runner's side: it starts the real one in Wine and turns the paths around.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { spawn } from 'node:child_process'
import { createInterface } from 'node:readline'
const HERE = path.dirname(fileURLToPath(import.meta.url)), args = process.argv.slice(2)
// The folders whose paths are turned into Windows' and back.
const roots = process.env.W_ROOTS.split(':'), ours = v => roots.some(r => v.startsWith(r + '/')), some = roots.map(r => r.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|')
const w = p => 'Z:' + p.replaceAll('/', '\\'), win = t => t.replace(new RegExp(`(?:${some})/[^\\r\\n"|]*`, 'g'), w)
const back = l => l.replace(/Z:(\\[^"|<>*?\r\n]*)/g, (_, p) => p.replaceAll('\\\\', '\\').replaceAll('\\', '/'))
if (!args.length) { console.log('## screen 2560 1440 144'); process.exit() }
if (args[0] === 'lights') { console.log('## lights CapsLock=off NumLock=on ScrollLock=off'); process.exit() }
const env = { ...process.env, RUST_BACKTRACE: '1', WOKE_WINE: '1', GPUI_DISABLE_DIRECT_COMPOSITION: '1' }
for (const [k, v] of Object.entries(env)) if (/^(WOKE_|APPDATA|LOCALAPPDATA)/.test(k) && ours(v)) env[k] = w(v)
const kept = process.env.WOKE_NATIVE_KEPT, cfg = kept && path.join(kept, 'apt-data/config.json')
const turn = v => (typeof v === 'string' ? (ours(v) ? w(v) : v) : Array.isArray(v) ? v.map(turn) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, turn(x)])) : v)
if (cfg && fs.existsSync(cfg)) try { fs.writeFileSync(cfg, JSON.stringify(turn(JSON.parse(fs.readFileSync(cfg, 'utf8'))))) } catch {}
const c = spawn(path.join(HERE, 'wine.sh'), [path.join(path.dirname(process.argv[1]), 'guard-real.exe'), ...args.map(win)], { env, stdio: ['pipe', 'pipe', 'pipe'] })
c.stdin.on('error', () => {})
for (const [from, to] of [[c.stdout, process.stdout], [c.stderr, process.stderr]]) createInterface({ input: from }).on('line', l => to.write(back(l) + '\n'))
const r = createInterface({ input: process.stdin }); r.on('line', l => c.stdin.write(win(l) + '\n')); r.on('close', () => c.stdin.end())
c.on('close', code => { process.stdout.write('', () => process.exit(code ?? 1)) })
