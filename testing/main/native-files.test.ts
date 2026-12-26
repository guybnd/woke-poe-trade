// main/native: the binaries and C source are the recorded ones, byte for byte
// (taken over, or built by us: see its README.md), and the installed app finds its addons where the build puts them.
import { describe, it, expect, vi } from 'vitest'
import { createHash } from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { addonFile, loadAddon } from '../../main/native/addon'
import { UiohookKey } from '../../main/native/uiohook/keys'
// @ts-expect-error plain .mjs build script
import { SOURCE_GROUPS } from '../../main/build/notices/sources.mjs'

// The real ones: see no-real-input.ts. Loading them starts nothing.
vi.unmock('../../main/native/addon')

const MAIN = path.join(__dirname, '../../main')
const NATIVE = path.join(MAIN, 'native')
const slashes = (p: string) => p.replace(/\\/g, '/')

const recorded = new Map(fs.readFileSync(path.join(NATIVE, 'SHA256SUMS'), 'utf8').trim().split(/\r?\n/)
  .map(line => line.split('  ').reverse() as [string, string]))

describe('the native addons we keep', () => {
  it('are exactly the recorded files', () => {
    const found = ['overlay-window', 'uiohook'].flatMap(addon => ['prebuilds', 'source'].flatMap(part =>
      fs.readdirSync(path.join(NATIVE, addon, part), { recursive: true, withFileTypes: true })
        .filter(f => f.isFile())
        .map(f => slashes(path.relative(NATIVE, path.join(f.parentPath, f.name))))))
    expect(found.sort()).toEqual([...recorded.keys()].sort())
    for (const [file, sha256] of recorded) {
      expect(createHash('sha256').update(fs.readFileSync(path.join(NATIVE, file))).digest('hex'), file).toBe(sha256)
    }
  })

  it('ship our own overlay window build, and the input hook the npm package did', () => {
    // Built by GitHub from source/ (README.md, "Our changes to the C source").
    expect(recorded.get('overlay-window/prebuilds/win32-x64/electron-overlay-window.node')).toBe('828c982d828c92c9fa9afac55d29a31f419ad3d7e1eed542c7f1cc294f9e5e74')
    // Without these, hiding falls back on Electron's focus answer.
    const built = fs.readFileSync(path.join(NATIVE, 'overlay-window/prebuilds/win32-x64/electron-overlay-window.node'))
    expect(built.includes('toOverlay')).toBe(true)
    expect(built.includes('overlayInFront')).toBe(true)
    expect(recorded.get('uiohook/prebuilds/win32-x64/uiohook-napi.node')).toBe('ee68f046628d2e4406d8aa85c6489ad06578b64a0e19ed64822bd22e7c473b85')
  })

  it('are packed as files of their own, where the LGPL notice says', () => {
    const builder = fs.readFileSync(path.join(MAIN, 'electron-builder.yml'), 'utf8').replace(/\r\n/g, '\n')
    expect(builder).toContain('- from: "native"\n    to: "native"\n    filter: ["*/prebuilds/win32-x64/*.node"]')
    expect(builder).toContain('asarUnpack:\n  - "native/**"')
    const notice = SOURCE_GROUPS.flatMap((g: { sources: Array<{ name: string, notice?: string }> }) => g.sources)
      .find((s: { name: string }) => s.name.startsWith('libuiohook')).notice
    const named = /resources\\app\.asar\.unpacked\\(\S+\.node)/.exec(notice)![1]
    expect(fs.existsSync(path.join(MAIN, slashes(named)))).toBe(true)
  })

  it('use only key codes libuiohook knows', () => {
    const header = fs.readFileSync(path.join(NATIVE, 'uiohook/source/libuiohook/include/uiohook.h'), 'utf8')
    const codes = new Map<string, number>()
    for (const [, name, value] of header.matchAll(/^#define (VC_\w+)\s+((?:0x[0-9A-F]+)(?: \| VC_\w+)?)/gm)) {
      codes.set(name, value.split(' | ').reduce((sum, part) => sum | (codes.get(part) ?? Number(part)), 0))
    }
    const known = new Set(codes.values())
    expect(Object.entries(UiohookKey).filter(([, code]) => !known.has(code))).toEqual([])
  })

  // Loading starts nothing. Linux needs X11 libraries the unit tests' runner
  // may not have: the real-Electron smoke test, run by hand, covers it there.
  it.runIf(process.platform === 'win32' && process.arch === 'x64')('load, with the functions we call', () => {
    expect(slashes(addonFile('uiohook'))).toContain('main/native/uiohook/prebuilds/win32-x64/')
    expect(Object.keys(loadAddon<object>('overlay-window')).sort()).toEqual(['activateOverlay', 'focusTarget', 'overlayInFront', 'screenshot', 'start'])
    expect(Object.keys(loadAddon<object>('uiohook')).sort()).toEqual(['keyTap', 'start', 'stop'])
  })
})
