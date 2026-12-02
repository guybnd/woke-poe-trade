// Writes src/web/woke/lab-gems/gem-colors.ts: every transfigured gem by colour,
// for the Lab gems window's Divine Font maths. From RePoE's gems.json (the
// game files; repoe-fork, MIT): a transfigured gem is an active skill gem
// whose name isn't its base gem's name. The "of Trarthus" gems aren't offered
// by the Divine Font, so they're left out.
//
//   npm run gem-colors
import { writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const OUT = join(here, '../src/web/woke/lab-gems/gem-colors.ts')
const URL = 'https://repoe-fork.github.io/gems.min.json'

export function transfiguredByColor (gems) {
  const out = { r: [], g: [], b: [] }
  for (const g of Object.values(gems)) {
    if (g.is_support || !g.display_name || !g.base_item) continue
    if (g.base_item.release_state !== 'released') continue
    if (g.display_name === g.base_item.display_name) continue
    if (/ of Trarthus$/.test(g.display_name)) continue
    if (!out[g.color]) continue
    out[g.color].push(g.display_name)
  }
  for (const k of Object.keys(out)) out[k] = [...new Set(out[k])].sort((a, b) => a.localeCompare(b, 'en'))
  return out
}

export function render (byColor) {
  const list = (k) => byColor[k].map(n => `    ${JSON.stringify(n).replace(/^"|"$/g, "'").replace(/\\"/g, '"')}`).join(',\n')
  return `// Transfigured gems by colour, built from RePoE's gems.json (the game files)
// by scripts/build-gem-colors.mjs: don't edit by hand, run npm run gem-colors.
// The "of Trarthus" gems aren't offered by the Divine Font, so they're left out.

export const TRANSFIGURED_GEMS: Record<'r' | 'g' | 'b', string[]> = {
  r: [
${list('r')}
  ],
  g: [
${list('g')}
  ],
  b: [
${list('b')}
  ]
}
`
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const res = await fetch(URL, { signal: AbortSignal.timeout(120_000) })
  if (!res.ok) throw new Error(`${URL}: ${res.status}`)
  const byColor = transfiguredByColor(await res.json())
  const n = byColor.r.length + byColor.g.length + byColor.b.length
  if (n < 150) throw new Error(`only ${n} transfigured gems: RePoE changed shape?`)
  writeFileSync(OUT, render(byColor))
  console.log(`${byColor.r.length} red, ${byColor.g.length} green, ${byColor.b.length} blue -> ${OUT}`)
}
