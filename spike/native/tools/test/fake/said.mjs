// Makes said.txt: what the real marks say for each picture, for the made-up app here.
// node tools/test/fake/said.mjs, after a change to what they say (crates/over, `says`).
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { TOOLS } from '../../reads/scenes.mjs'

const here = path.dirname(fileURLToPath(import.meta.url))
const said = execFileSync('cargo', ['+stable', 'run', '-q', '-p', 'woke-over', '--example', 'said', '--', JSON.stringify(TOOLS)], { cwd: path.join(here, '../../..'), encoding: 'utf8', maxBuffer: 1 << 26, stdio: ['ignore', 'pipe', 'inherit'] })
fs.writeFileSync(path.join(here, 'said.txt'), said)
