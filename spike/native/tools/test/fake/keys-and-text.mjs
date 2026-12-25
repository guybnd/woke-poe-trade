// The steps of parts/keys-and-text.mjs, tried on a PC without Windows over the real window of Settings, which nobody
// sees (crates/settings-window/examples/settings_window.rs):
//   cargo build -p woke-settings-window --example settings_window
//   node tools/test/fake/keys-and-text.mjs [--game 2] [--shots <folder>]
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { Session } from '../session.mjs'
import { Player } from '../player.mjs'
import { config } from '../parts/settings-page.mjs'
import { cutOff, menus, numbers, scrolls, typed, words } from '../parts/keys-and-text.mjs'

const native = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../..')
const flag = name => { const i = process.argv.indexOf(name); return i < 0 ? null : process.argv[i + 1] }
const program = path.join(process.env.CARGO_TARGET_DIR ?? path.join(native, 'target'), 'debug/examples/settings_window')

async function game (no) {
  const kept = path.join(flag('--shots') ?? fs.mkdtempSync(path.join(os.tmpdir(), 'woke-keys-')), `poe${no}`)
  fs.mkdirSync(kept, { recursive: true })
  const s = Object.assign(new Session(program, kept, [`poe${no}`, 'drive'], { VK_ICD_FILENAMES: '/usr/share/vulkan/icd.d/lvp_icd.json', ...process.env }, native), { kept })
  const p = new Player(s, 0, kept, { name: `keys-${no}`, screen: { w: 2560, h: 2000, dpi: 192 } })
  p.wait = async function (what, ms = 5000, each = 30) { const end = Date.now() + Math.max(ms, 1000) * 2; for (;;) { const v = await what(); if (v || Date.now() > end || s.over) return v; await new Promise(resolve => setTimeout(resolve, each)) } }
  if (await s.until(l => (l === null ? 'ended' : l === '  app: ready' ? 'up' : undefined)) === 'ended') throw new Error('it ended at the start')
  let bad = 0
  const t = {
    check: (what, ok, seen) => { if (!ok) bad++; console.log(`PoE ${no}  ${ok ? 'ok  ' : 'BAD '}  ${what}${ok ? '' : `: ${seen ?? ''}`}`); return ok },
    has: f => p.wait(() => { const c = config(s); return !!c && !!f(c) }, 3000),
    config: () => config(s),
    keep: name => p.act(`shot ${name}`)
  }
  for (const step of [numbers, menus, scrolls, words, typed, cutOff]) await step(p, t).catch(e => { bad++; console.log(`PoE ${no}  BAD   ${e.stack}`) })
  if (bad) { s.save(path.join(kept, 'log.txt')); console.log(`PoE ${no}: the log is ${path.join(kept, 'log.txt')}`) }
  await p.act('end').catch(() => {})
  await s.close()
  return bad
}
const both = await Promise.all((flag('--game') ? [+flag('--game')] : [1, 2]).map(game))
process.exit(both.some(Boolean) ? 1 : 0)
