// main/build/notices.mjs: THIRD_PARTY_NOTICES.txt carries the licence text of
// everything from outside that ships in the app.
import { describe, it, expect } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
// @ts-expect-error plain .mjs build script
import { walkDeps, unlicensed, sourceTexts, render } from '../../main/build/notices.mjs'

const ROOT = path.join(__dirname, '../..')
const deps = (dir: string) => Object.keys(JSON.parse(fs.readFileSync(path.join(ROOT, dir, 'package.json'), 'utf8')).dependencies ?? {})

describe('third-party notices', () => {
  it('finds a licence for every package the renderer and main ship', () => {
    const seen = walkDeps(path.join(ROOT, 'renderer'), deps('renderer'))
    walkDeps(path.join(ROOT, 'main'), deps('main'), seen)
    const pkgs = [...seen.values()]
    expect(pkgs.length).toBeGreaterThan(20)
    expect(unlicensed(pkgs).map((p: { name: string }) => p.name)).toEqual([])
  })

  it('has every hand-listed licence file', () => {
    const groups = sourceTexts()
    const all = groups.flatMap((g: { sources: unknown[] }) => g.sources) as Array<{ name: string, file?: string, text: string | null, notice?: string }>
    for (const s of all) expect(s.text ?? s.notice, s.name).toBeTruthy()
  })

  it('starts with our own licence and names the game and data sources', () => {
    const text: string = render([])
    expect(text).toContain('Copyright (c) 2020 Alexander Drozdov')
    for (const name of ['libuiohook', 'OpenCV', 'Exo 2', 'Fontin', 'Path of Exile Wiki', 'poedb', 'not affiliated with or endorsed by Grinding Gear Games']) {
      expect(text).toContain(name)
    }
    expect(text).toContain('GNU Lesser General Public License')
  })

  it('ships no paid fonts', () => {
    const fonts = fs.readdirSync(path.join(ROOT, 'renderer/src/assets/font'))
    expect(fonts.filter(f => /friz/i.test(f))).toEqual([])
  })
})
