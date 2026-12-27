// Plays the parts of parts/price-check.mjs on a PC without Windows, over the real price check in a
// window nobody sees (crates/panel/examples/stand_in.rs), not over a made-up app:
//   cargo build -p woke-panel --example stand_in
//   node tools/test/fake/stand-in.mjs [--game 2] [--only id,id]
// What only the app itself has (hotkeys, the window's edges, the tools' page, other windows) isn't played.
import fs from 'node:fs'
import path from 'node:path'
import os from 'node:os'
import { fileURLToPath } from 'node:url'
import areas from '../parts/price-check.mjs'
import { play } from '../runner.mjs'
import { Session, sleep } from '../session.mjs'
import { Player } from '../player.mjs'

const here = path.dirname(fileURLToPath(import.meta.url)), native = path.join(here, '../../..'), repo = path.join(native, '../..')
const flag = name => { const i = process.argv.indexOf(name); return i < 0 ? null : process.argv[i + 1] }
const only = flag('--only')?.split(','), game = flag('--game'), games = game ? [+game] : [1, 2]
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-stand-in-'))
const program = path.join(process.env.CARGO_TARGET_DIR ?? path.join(native, 'target'), 'debug/examples/stand_in')
let n = 0
const ctx = {
  repo, native, standIn: true, screen: { w: 3200, h: 1800, dpi: 192 }, tool: name => name,
  folder: name => { const d = path.join(dir, 'data', `${name}-${++n}`); fs.mkdirSync(d, { recursive: true }); return d },
  settings: (kept, no, change = () => {}) => {
    const c = JSON.parse(fs.readFileSync(path.join(native, `crates/settings/data/poe${no}.json`), 'utf8')).default
    c.woke = { ...c.woke, setupDone: true }
    change(c)
    fs.mkdirSync(path.join(kept, 'apt-data'), { recursive: true })
    fs.writeFileSync(path.join(kept, 'apt-data/config.json'), JSON.stringify(c))
  },
  logged: () => {},
  start: ({ kept, args, env }) => {
    const [title, , shots] = args([])
    // The app writes its own lines behind "app:".
    const line = `'${program}' poe${title.at(-1)} '${kept}/apt-data/config.json' '${kept}' '${shots}' | sed -uE 's/^(overlay where|asked:)/  app: &/'`
    return new Session('/bin/sh', '-c', [line], { ...process.env, WOKE_NATIVE_DATA: fs.realpathSync(path.join(repo, 'renderer/public')), WOKE_NATIVE_ASSETS: path.join(native, 'out/assets'), ...env }, repo)
  }
}
Session.prototype.picture = async function (file) {
  if (this.over) return false
  const taken = this.until(l => (l === null ? false : l.startsWith('did shot ') ? l.endsWith('0 0') : undefined))
  this.send(`shot ${file.slice(0, -4)}`)
  return Promise.race([taken, sleep(5000)])
}
// A key at a time, as press.rs does: a box shows one before the next comes.
const act = Player.prototype.act
Player.prototype.act = async function (line) {
  if (!/^type ..+/.test(line)) return act.call(this, line)
  for (const key of line.slice(5)) { await act.call(this, `type ${key}`); await sleep(40) }
}
const wanted = p => !p.app && (!only || only.includes(p.id))
const { fine } = await play({ areas, games, wanted, fresh: false, dir, ctx })
process.exit(fine ? 0 : 1)
