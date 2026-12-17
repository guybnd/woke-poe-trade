// One game cursor across the overlay (WOKEPOET-1039): the PostCSS step that turns
// `cursor: pointer` / `default` into the theme's game cursor, and a guard that no
// inline style (which PostCSS never sees) brings Windows' hand back.
import { describe, it, expect } from 'vitest'
import fs from 'fs'
import path from 'path'
import postcss from 'postcss'
// eslint-disable-next-line @typescript-eslint/no-require-imports
const plugin = require('../../scripts/postcss-game-cursor.cjs')

const run = async (css: string) => (await postcss([plugin()]).process(css, { from: undefined })).css

describe('postcss game cursor', () => {
  it('turns pointer and default into the game cursor, keeping the keyword as fallback', async () => {
    expect(await run('.a { cursor: pointer }')).toBe('.a { cursor: var(--w-cur-hand, pointer) }')
    expect(await run('.a { cursor: default }')).toBe('.a { cursor: var(--w-cur, default) }')
    expect(await run('.a { cursor: pointer !important }')).toBe('.a { cursor: var(--w-cur-hand, pointer) !important }')
  })

  it('gives resize cursors the game arrows', async () => {
    expect(await run('.a { cursor: ew-resize }')).toBe('.a { cursor: var(--w-cur-ew, ew-resize) }')
    expect(await run('.a { cursor: col-resize }')).toBe('.a { cursor: var(--w-cur-ew, col-resize) }')
    expect(await run('.a { cursor: ns-resize }')).toBe('.a { cursor: var(--w-cur-ns, ns-resize) }')
  })

  it('leaves the rest alone', async () => {
    for (const v of ['text', 'grab', 'help', 'none', 'move', 'url(x.svg) 2 2, pointer', 'var(--x)']) {
      expect(await run(`.a { cursor: ${v} }`)).toBe(`.a { cursor: ${v} }`)
    }
  })

  it('is in the renderer PostCSS chain, after Tailwind (so its preflight and cursor-pointer go through it)', () => {
    const pkg = JSON.parse(fs.readFileSync(path.join(__dirname, '../../package.json'), 'utf8'))
    const names = Object.keys(pkg.postcss.plugins)
    expect(names).toContain('./scripts/postcss-game-cursor.cjs')
    expect(names.indexOf('./scripts/postcss-game-cursor.cjs')).toBeGreaterThan(names.indexOf('tailwindcss'))
  })
})

describe('inline styles', () => {
  // PostCSS never sees a style="" or :style, so a plain pointer there is Windows' hand.
  it('use the game cursor variable, not a bare pointer', () => {
    const src = path.join(__dirname, '../../src')
    const bad: string[] = []
    const walk = (dir: string) => {
      for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
        const p = path.join(dir, e.name)
        if (e.isDirectory()) walk(p)
        else if (e.name.endsWith('.vue')) {
          fs.readFileSync(p, 'utf8').split('\n').forEach((line, i) => {
            if (/style="[^"]*cursor:\s*pointer/.test(line) || /:style="[^"]*'pointer'/.test(line)) bad.push(`${path.relative(src, p)}:${i + 1}`)
          })
        }
      }
    }
    walk(src)
    expect(bad).toEqual([])
  })
})

describe('theme cursors', () => {
  const css = fs.readFileSync(path.join(__dirname, '../../src/web/woke/ui/theme.css'), 'utf8')
  const pic = (name: string) => decodeURIComponent(new RegExp(`--${name}: url\\("data:image/svg\\+xml,([^"]+)"\\)`).exec(css)?.[1] ?? '')
  it('the clickable cursor is its own picture: a gold-filled arrow with a glow', () => {
    const plain = pic('w-cur')
    const hand = pic('w-cur-hand')
    expect(plain).toContain('<svg')
    expect(hand).toContain('<svg')
    expect(hand).not.toBe(plain)
    expect(hand).toContain('feGaussianBlur')
    expect(hand).toMatch(/stop-color='#(?:ffe9a8|d9a94a)'/)
  })
})
