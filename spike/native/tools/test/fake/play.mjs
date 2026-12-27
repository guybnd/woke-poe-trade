// The whole runner on a made-up PC. FAKE_PARTS: a file with areas to play in place of the real ones. FAKE_PC: { root, tasks, later: { from, tasks }, out }: `later` runs from that look on.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { AREAS, main } from '../run.mjs'
const { root, tasks = [{ name: 'explorer.exe' }], later, out = path.join(root, 'out'), list = path.join(root, 'none.json') } = JSON.parse(process.env.FAKE_PC)
const here = path.dirname(fileURLToPath(import.meta.url)), bin = path.join(root, 'bin')
let looks = 0
process.exitCode = await main(process.argv.slice(2), {
  bin, exe: '', out, list, wait: 9000, keys: path.join(here, 'keys.mjs'), files: { WOKE_NATIVE_DATA: bin }, tasks: () => (later && ++looks >= later.from ? later.tasks : tasks),
  folders: () => ({ "today's app's settings": path.join(root, 'real/roaming/woke-poe-trade'), "Path of Exile's documents": path.join(root, 'real/documents/Path of Exile') })
}, process.env.FAKE_PARTS ? [...AREAS.filter(a => a.first), ...(await import(pathToFileURL(process.env.FAKE_PARTS).href)).default] : AREAS.filter(a => process.env.FAKE_DRIVE || !a.page))
