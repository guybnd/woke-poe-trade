// The build keeps only the icons our source names (scripts/postcss-used-icons.cjs).
import fs from 'node:fs'
import { createRequire } from 'node:module'
import postcss from 'postcss'
import { describe, expect, it } from 'vitest'

const plugin = createRequire(import.meta.url)('../../scripts/postcss-used-icons.cjs')
const FA = fs.readFileSync('node_modules/@fortawesome/fontawesome-free/css/all.min.css', 'utf8')
const icons = (css: string) => new Set([...css.matchAll(/([^{}]+)\{--fa:/g)].flatMap(m => m[1].split(',').map(s => s.trim().slice('.fa-'.length))))
const trim = async (css: string, opts: object) => (await postcss([plugin(opts)]).process(css, { from: undefined })).css

describe('icons in the build', () => {
  it('every icon named in the source stays, and most others go', async () => {
    const all = icons(FA)
    const kept = icons(await trim(FA, { all: false }))
    const named = [...plugin.namesInSource() as Set<string>].filter(n => all.has(n))
    expect(named.length).toBeGreaterThan(250)
    expect(named.filter(n => !kept.has(n))).toEqual([])
    expect(all.size).toBeGreaterThan(2000)
    expect(kept.size).toBeLessThan(600)
  })

  it('reads class names and quoted names', () => {
    expect(plugin.namesIn('<i class="fas fa-cog" /> const ICONS = { gem: \'gem\', omen: "eye" }')).toEqual(['cog', 'gem', 'eye'])
  })

  it('leaves the rules that aren\'t an icon', async () => {
    const css = '.fa-spin{animation-name:fa-spin}.fa-2x{font-size:2em}.fa-cog,.fa-gear{--fa:"\\f013";--fa--fa:"\\f013\\f013"}.fa-ghost{--fa:"\\f6e2"}'
    expect(await trim(css, { all: false, names: new Set(['cog']) })).toBe('.fa-spin{animation-name:fa-spin}.fa-2x{font-size:2em}.fa-cog{--fa:"\\f013";--fa--fa:"\\f013\\f013"}')
    expect(await trim(css, { all: true })).toBe(css)
  })
})
