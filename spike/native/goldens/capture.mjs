// Makes embedded-items.json, the item texts written inside the renderer's
// tests, from a recording of what those tests parse:
//   WOKE_CAPTURE=C:/tmp/capture.ndjson node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/parser.config.mts <test files>
//   node capture.mjs C:/tmp/capture.ndjson embedded-items.json
// Leaves out the thousands of one-line items two sweeping tests build from the
// data (WOKE_EXTRA, see README.md, compares those without committing them).
// Sorted and without repeats, so test order doesn't change it.
import fs from 'fs'

const [, , from, to] = process.argv
const SWEEPS = [/^Sweep Thing$/m, /^Item Class: [^\n]+\nRarity: [^\n]+\n[^\n]+\n(?:[^\n]+\n)?--------\nItem Level: 84\n--------\n$/]
const out = { poe1: new Set(), poe2: new Set() }
for (const line of fs.readFileSync(from, 'utf-8').split('\n')) {
  if (!line) continue
  const [game, text] = JSON.parse(line)
  if (SWEEPS.some(re => re.test(text))) continue
  out[game].add(text)
}
const sorted = Object.fromEntries(Object.entries(out).map(([g, texts]) => [g, [...texts].sort()]))
fs.writeFileSync(to, JSON.stringify(sorted, null, 0).replaceAll('","', '",\n"') + '\n')
console.log(Object.entries(sorted).map(([g, t]) => `${g}: ${t.length}`).join(', '))
