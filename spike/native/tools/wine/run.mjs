// Plays the laptop's parts in Wine: see ../wine.md.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { spawnSync } from 'node:child_process'
import { main } from '../test/run.mjs'
import { Player } from '../test/player.mjs'
const HERE = path.dirname(fileURLToPath(import.meta.url)), REPO = path.resolve(HERE, '../../../..')
const no = process.env.W_NO ??= '1', dir = process.env.W_DIR, bin = process.env.W_BIN, assets = process.env.W_ASSETS
if (!dir || !bin || !assets) { console.error('W_DIR, W_BIN and W_ASSETS have to be set, all whole paths: see tools/wine.md'); process.exit(2) }
process.env.W_ROOTS ??= [REPO, dir, bin, assets].join(':')
// The app writes Windows paths into its files; the parts compare them with this side's.
const read = fs.readFileSync, turned = t => t.replace(/Z:(\\[^"\r\n]*)/g, (_, p) => p.replaceAll('\\\\', '\\').replaceAll('\\', '/'))
fs.readFileSync = (f, how) => { const t = read(f, how); return typeof t === 'string' && typeof f === 'string' && f.startsWith(dir) && f.includes('/data/') && f.endsWith('.json') ? turned(t) : t }
// Wine has no WebView2, so there's no page to ask.
Player.prototype.look = async () => {}
const out = `${dir}/out-${no}`; fs.mkdirSync(out, { recursive: true })
const user = process.env.USER || 'root'
const code = await main(process.argv.slice(2), {
  bin, exe: '.exe', out, wait: 30000, tasks: () => [],
  folders: () => ({ "Path of Exile's documents": `${dir}/prefix-${no}/drive_c/users/${user}/Documents/My Games/Path of Exile` }),
  files: { WOKE_NATIVE_DATA: `${REPO}/renderer/public`, WOKE_NATIVE_ASSETS: assets }
})
spawnSync(`${HERE}/wine.sh`, ['wineboot.exe', '-k'], { timeout: 20000, stdio: 'ignore' })
process.exit(code)
