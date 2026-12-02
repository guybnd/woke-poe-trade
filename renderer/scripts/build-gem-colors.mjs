// Writes src/web/woke/lab-gems/gem-colors.ts: every transfigured gem by colour,
// for the Lab gems window's Divine Font maths. From the game's own data files
// (scripts/game-data): each skill gem's colour (SkillGems.GemColour) and its
// variants (GemEffects); a variant named apart from its gem is transfigured.
// Left out: "[DNT]" placeholders the game hasn't released, and the "of
// Trarthus" gems the Divine Font doesn't offer.
//
//   npm run gem-colors
import { writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const OUT = join(here, '../src/web/woke/lab-gems/gem-colors.ts')

// SkillGems.GemColour: 1 red, 2 green, 3 blue (checked against the 202 gems
// the list had before, all three agree).
const COLOUR = { 1: 'r', 2: 'g', 3: 'b' }

/**
 * @param skillGems rows of SkillGems: BaseItemTypesKey, GemVariants, GemColour
 * @param gemEffects rows of GemEffects: Name
 * @param bases rows of BaseItemTypes: Name
 */
export function transfiguredByColor (skillGems, gemEffects, bases) {
  const out = { r: [], g: [], b: [] }
  for (const gem of skillGems) {
    const colour = COLOUR[gem.GemColour]
    if (!colour) continue
    const base = bases[gem.BaseItemTypesKey]?.Name
    for (const v of gem.GemVariants ?? []) {
      const name = gemEffects[v]?.Name
      if (!name || name === base || name.startsWith('[DNT]') || / of Trarthus$/.test(name)) continue
      out[colour].push(name)
    }
  }
  for (const k of Object.keys(out)) out[k] = [...new Set(out[k])].sort((a, b) => a.localeCompare(b, 'en'))
  return out
}

export function render (byColor) {
  const list = (k) => byColor[k].map(n => `    ${JSON.stringify(n).replace(/^"|"$/g, "'").replace(/\\"/g, '"')}`).join(',\n')
  return `// Transfigured gems by colour, built from the game's own data files by
// scripts/build-gem-colors.mjs: don't edit by hand, run npm run gem-colors.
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
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const game = await openGame('poe1')
  const [skillGems, gemEffects, bases] = await Promise.all([
    game.table('SkillGems', ['BaseItemTypesKey', 'GemVariants', 'GemColour']),
    game.table('GemEffects', ['Name']),
    game.table('BaseItemTypes', ['Name'])
  ])
  const byColor = transfiguredByColor(skillGems, gemEffects, bases)
  const n = byColor.r.length + byColor.g.length + byColor.b.length
  if (n < 150) throw new Error(`only ${n} transfigured gems: the game's tables changed?`)
  writeFileSync(OUT, render(byColor))
  console.log(`patch ${game.version}: ${byColor.r.length} red, ${byColor.g.length} green, ${byColor.b.length} blue -> ${OUT}`)
}
