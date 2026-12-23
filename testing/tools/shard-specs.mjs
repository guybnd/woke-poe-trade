// Splits the overlay specs into parts that take about as long as each other,
// for the fake-game e2e jobs. Playwright's own --shard counts tests, so one
// part could run half as long again as another.
//   node tools/shard-specs.mjs <part>/<parts> [e2e/a.spec.ts ...]
// prints that part's specs, space-separated (nothing listed: every spec).
// Every part works out the same split from the same files, and each spec lands
// in exactly one. Seconds per spec come from e2e/times.json; a spec that isn't
// there counts as a middling one, so the file never has to be up to date for
// a test to run. Refresh it now and then from a report's results.json:
//   node tools/shard-specs.mjs --times <results.json>
// How many parts are worth a machine each, at most <max>:
//   node tools/shard-specs.mjs --parts <max> e2e/a.spec.ts ...
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const E2E = fileURLToPath(new URL('../e2e', import.meta.url))
const TIMES = path.join(E2E, 'times.json')

// About 4 minutes of tests on GitHub's machines (all of them, 6155 s here,
// take four machines about 8): a second machine for less isn't worth its
// minute of setup and its place in the queue.
export const PART_SECONDS = 770

export function partsFor (specs, times, max) {
  const cost = costOf(times)
  const total = [...new Set(specs)].reduce((sum, s) => sum + cost(s), 0)
  return Math.min(max, Math.max(1, Math.ceil(total / PART_SECONDS)))
}

function costOf (times) {
  const known = Object.values(times).sort((a, b) => a - b)
  const middling = known[Math.floor(known.length / 2)] ?? 1
  return s => times[path.posix.basename(s)] ?? middling
}

export function shardSpecs (specs, times, parts) {
  const cost = costOf(times)
  // Longest first, each to the part with the least so far.
  const sorted = [...new Set(specs)].sort((a, b) => cost(b) - cost(a) || (a < b ? -1 : 1))
  const out = Array.from({ length: parts }, () => ({ total: 0, specs: [] }))
  for (const s of sorted) {
    const least = out.reduce((a, b) => b.total < a.total ? b : a)
    least.specs.push(s)
    least.total += cost(s)
  }
  return out.map(p => p.specs.sort())
}

// Seconds per spec file from Playwright's JSON report, first tries only.
export function specTimes (report) {
  const out = {}
  const walk = (suite, file) => {
    for (const s of suite.suites ?? []) walk(s, s.file ?? file)
    for (const s of suite.specs ?? []) {
      const name = path.posix.basename((s.file ?? file).replace(/\\/g, '/'))
      for (const t of s.tests) out[name] = (out[name] ?? 0) + (t.results[0]?.duration ?? 0) / 1000
    }
  }
  walk(report, '')
  return Object.fromEntries(Object.entries(out).sort(([a], [b]) => a < b ? -1 : 1).map(([k, v]) => [k, Math.round(v)]))
}

export const allSpecs = () => fs.readdirSync(E2E).filter(f => f.endsWith('.spec.ts')).map(f => `e2e/${f}`)

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [first, ...rest] = process.argv.slice(2)
  if (first === '--times') {
    const times = specTimes(JSON.parse(fs.readFileSync(rest[0], 'utf8')))
    fs.writeFileSync(TIMES, JSON.stringify(times, null, 1) + '\n')
    console.log(`${Object.keys(times).length} specs written to ${TIMES}`)
  } else if (first === '--parts') {
    const [max, ...specs] = rest
    if (!specs.length) throw new Error('No specs given')
    console.log(partsFor(specs, JSON.parse(fs.readFileSync(TIMES, 'utf8')), Number(max)))
  } else {
    const [part, parts] = first.split('/').map(Number)
    if (!(part >= 1 && part <= parts)) throw new Error(`Which part? Got "${first}", want e.g. 2/4`)
    const times = JSON.parse(fs.readFileSync(TIMES, 'utf8'))
    // A pull request that deletes or renames a spec still lists its old name.
    const there = rest.filter(s => fs.existsSync(path.join(E2E, '..', s)))
    const specs = shardSpecs(rest.length ? there : allSpecs(), times, parts)[part - 1]
    // Part 1 only comes up empty when something is wrong: never pass on nothing.
    if (part === 1 && !specs.length) throw new Error('No specs to run')
    console.log(specs.join(' '))
  }
}
