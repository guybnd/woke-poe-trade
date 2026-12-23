// The spec files that take the website's pictures (docs/.vitepress/theme/
// landing/shots.json), split into parts for the Website shots workflow.
//   node tools/site-specs.mjs "<names, or empty>" <part> <parts> [/defaults]
// Names are spec files without ".spec.ts", separated by spaces. Left empty,
// every spec that shots.json takes a picture from; with /defaults, the ones it
// takes with the price check's default look (`from` starts with "defaults/").
import fs from 'fs'
import { shardSpecs } from './shard-specs.mjs'

const TIMES = new URL('../e2e/times.json', import.meta.url)
const SHOTS = new URL('../../docs/.vitepress/theme/landing/shots.json', import.meta.url)
const LANDING = ['landing-highlights', 'landing-shots']

const [names = '', part = '1', parts = '1', mode = ''] = process.argv.slice(2)
let specs = names.split(/\s+/).filter(Boolean)
if (!specs.length) {
  const froms = Object.values(JSON.parse(fs.readFileSync(SHOTS, 'utf8'))).map(s => s.from)
  const defaults = mode === '/defaults'
  specs = froms.filter(f => f.startsWith('defaults/') === defaults).map(f => f.replace('defaults/', '').split('--')[0])
}
specs = specs.flatMap(s => s === 'landing' ? LANDING : [s]).filter(s => s !== 'none')
const times = JSON.parse(fs.readFileSync(TIMES, 'utf8'))
console.log((shardSpecs([...new Set(specs)].map(s => `e2e/${s}.spec.ts`), times, Number(parts))[Number(part) - 1] ?? []).join(' '))
