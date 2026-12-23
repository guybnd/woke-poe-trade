// The editor page with the site's content as this checkout has it, ready to
// publish as the artifact:   node docs/scripts/editor/build.mjs <folder>
// Run it on the newest master after every website change, and publish again.
// The pictures go in one file for each game, small: hundreds of files are slow to publish.
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import sharp from 'sharp'
import { readSite, LANDING } from './files.mjs'
import { contentOf } from './model.js'

const out = path.resolve(process.argv[2] ?? 'site-editor')
const here = fileURLToPath(new URL('.', import.meta.url))
fs.rmSync(out, { recursive: true, force: true })
fs.mkdirSync(path.join(out, 'fonts'), { recursive: true })
for (const f of ['index.html', 'editor.css', 'editor.js', 'model.js']) fs.copyFileSync(path.join(here, f), path.join(out, f))
for (const f of ['barlow-400.woff2', 'barlow-600.woff2']) fs.copyFileSync(new URL(`fonts/${f}`, LANDING), path.join(out, 'fonts', f))
fs.copyFileSync(path.join(here, '../../../renderer/src/assets/font/Fontin-SmallCaps-Hinted.ttf'), path.join(out, 'fonts/fontin-smallcaps.ttf'))
const shots = path.join(here, '../../public/f')
for (const n of [1, 2]) {
  const files = fs.readdirSync(shots).filter(f => f.endsWith(`-${n}.webp`))
  const lines = await Promise.all(files.map(async f => {
    const small = await sharp(path.join(shots, f)).resize({ width: 800, withoutEnlargement: true }).webp({ quality: 76 }).toBuffer()
    return ` ${JSON.stringify(f.replace(/-\d\.webp$/, ''))}: "${small.toString('base64')}"`
  }))
  fs.writeFileSync(path.join(out, `pictures-poe${n}.json`), `{\n${lines.join(',\n')}\n}\n`)
}
const from = execFileSync('git', ['log', '-1', '--format=%h'], { cwd: here, encoding: 'utf8' }).trim()
fs.writeFileSync(path.join(out, 'content.json'), JSON.stringify({ from, ...contentOf(await readSite()) }))
console.log(`${out}: the site at ${from}`)
