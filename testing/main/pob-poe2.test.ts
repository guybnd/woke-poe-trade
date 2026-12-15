// PoE 2's Path of Building: its folders, links and root element
// (main/src/woke/pob-game.ts, pob-builds.ts, pob-launch.ts, pob-parse.ts).
import { describe, it, expect, afterEach } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { POE2_LINK_RULES, SOLVED_EXILE_CODE_HOW, SOLVED_EXILE_HOW, decodePobCode, importBuild } from '../../main/src/woke/pob-builds'
import { withBuildMode } from '../../main/src/woke/pob-launch'
import { parseBuild } from '../../main/src/woke/pob-parse'
import { pobFlavour, rootTagRe } from '../../main/src/woke/pob-game'
import { setActiveGame } from '../../main/src/woke/game'

const encode = (text: string) => zlib.deflateSync(Buffer.from(text)).toString('base64').replace(/\+/g, '-').replace(/\//g, '_')
const FIXTURES = path.join(__dirname, '../fixtures/pob-poe2')

afterEach(() => { setActiveGame('poe1') })

describe('PoE 2 PoB', () => {
  it("names PoE 2's PoB folders and files", () => {
    setActiveGame('poe2')
    expect(pobFlavour()).toMatchObject({ docsFolder: 'Path of Building (PoE2)', exe: 'Path of Building-PoE2.exe', protocol: 'pob2', root: 'PathOfBuilding2' })
    setActiveGame('poe1')
    expect(pobFlavour()).toMatchObject({ docsFolder: 'Path of Building', exe: 'Path of Building.exe', protocol: 'pob', root: 'PathOfBuilding' })
  })

  it('tells the root elements apart', () => {
    expect(rootTagRe(pobFlavour('poe2')).test('<PathOfBuilding2>')).toBe(true)
    expect(rootTagRe(pobFlavour('poe2')).test('<PathOfBuilding>')).toBe(false)
    expect(rootTagRe(pobFlavour('poe1')).test('<PathOfBuilding2>')).toBe(false)
    expect(rootTagRe(pobFlavour('poe1')).test('<PathOfBuilding>')).toBe(true)
  })

  it('takes only PoE 2 builds in PoE 2, and only PoE 1 builds in PoE 1', () => {
    const poe1 = encode('<PathOfBuilding><Build/></PathOfBuilding>')
    const poe2 = encode('<PathOfBuilding2><Build/></PathOfBuilding2>')
    expect(decodePobCode(poe2, 'poe2')).toContain('<PathOfBuilding2>')
    expect(() => decodePobCode(poe1, 'poe2')).toThrow('Path of Exile 1 build')
    expect(decodePobCode(poe1, 'poe1')).toContain('<PathOfBuilding>')
    expect(() => decodePobCode(poe2, 'poe1')).toThrow("That's a PoE 2 build")
  })

  it('PoE 1 turns down a real PoE 2 build (bug hunt POB-8)', () => {
    const xml = fs.readFileSync(path.join(FIXTURES, 'Flameblast Gemling.xml'), 'utf8')
    expect(() => decodePobCode(encode(xml), 'poe1')).toThrow("That's a PoE 2 build: switch to PoE 2")
    expect(decodePobCode(encode(xml), 'poe2')).toContain('<PathOfBuilding2>')
  })

  it('takes a Solved Exile build from its Share menu: code or file text, in its own game only', () => {
    // The real export of https://app.solvedexile.com/b/qnw24vx (Share › Copy build code).
    const xml = fs.readFileSync(path.join(FIXTURES, 'Forge Hammer Titan.xml'), 'utf8')
    expect(decodePobCode(encode(xml), 'poe2')).toBe(xml)
    // "Copy file contents" pastes the .xml itself.
    expect(decodePobCode('﻿' + xml + '\n', 'poe2')).toBe(xml.trim())
    expect(() => decodePobCode(xml, 'poe1')).toThrow("That's a PoE 2 build")
    expect(() => decodePobCode('<html><body>nope</body></html>', 'poe2')).toThrow('not a Path of Building build')
    // PoB's own Settings.xml isn't a build.
    expect(() => decodePobCode('<PathOfBuilding2><Mode mode="LIST"/></PathOfBuilding2>', 'poe2')).toThrow('not a Path of Building build')
    // A PoE 1 build's .xml goes into PoE 1.
    const poe1 = '<?xml version="1.0"?>\n<PathOfBuilding><Build level="90" className="Witch"/></PathOfBuilding>'
    expect(decodePobCode(poe1, 'poe1')).toBe(poe1)
    expect(() => decodePobCode(poe1, 'poe2')).toThrow('Path of Exile 1 build')
    const d = parseBuild(xml)
    expect(d.className).toBe('Warrior')
    expect(d.ascendClassName).toBe('Titan')
    expect(d.skills.some(s => s.gems.some(g => /Forge Hammer/.test(g.name)))).toBe(true)
  })

  it('explains Solved Exile links and SEB1 codes instead of failing on them', async () => {
    for (const game of ['poe1', 'poe2'] as const) {
      setActiveGame(game)
      for (const link of ['https://app.solvedexile.com/b/qnw24vx', 'solvedexile.com/b/qnw24vx', 'https://solvedexile.com']) {
        await expect(importBuild({ input: link })).rejects.toThrow(SOLVED_EXILE_HOW)
      }
      // Look-alike hosts aren't Solved Exile.
      await expect(importBuild({ input: 'https://solvedexile.com.evil.com/b/x' })).rejects.toThrow("isn't one PoB imports from")
      expect(() => decodePobCode('SEB1:U0VCMQECBQAAAAEA0D_FV1tsHNUZ', game)).toThrow(SOLVED_EXILE_CODE_HOW)
      expect(() => decodePobCode('U0VCMQECBQAAAAEA0D_FV1tsHNUZ', game)).toThrow(SOLVED_EXILE_CODE_HOW)
    }
  })

  it("points PoE 2's Settings.xml at a build, keeping its own root and the rest", () => {
    const settings = '<?xml version="1.0"?>\n<PathOfBuilding2>\n\t<Mode mode="LIST"/>\n\t<Misc buildPath=""/>\n</PathOfBuilding2>\n'
    const out = withBuildMode(settings, 'C:\\B\\a.xml', 'a', 'PathOfBuilding2')
    expect(out).toContain('<Arg string="C:/B/a.xml"/>')
    expect(out).toContain('<Misc buildPath=""/>')
    expect(out).not.toContain('mode="LIST"')
    // None yet: a new file with PoE 2's root, never PoE 1's.
    expect(withBuildMode(null, 'C:/a.xml', 'a', 'PathOfBuilding2')).toMatch(/<PathOfBuilding2>[\s\S]*<\/PathOfBuilding2>/)
    // PoE 1's is unchanged.
    expect(withBuildMode('<PathOfBuilding>\n</PathOfBuilding>', 'C:/a.xml', 'a', 'PathOfBuilding')).toContain('<PathOfBuilding>\n\t<Mode mode="BUILD">')
  })

  it("imports from PoE 2's sites", () => {
    const raw = (link: string) => {
      for (const r of POE2_LINK_RULES) {
        const m = r.re.exec(link)
        if (m) return r.raw(m[1])
      }
      return null
    }
    expect(raw('https://poe.ninja/poe2/pob/7f3a')).toBe('https://poe.ninja/poe2/pob/raw/7f3a')
    expect(raw('https://maxroll.gg/poe2/pob/abc12')).toBe('https://maxroll.gg/poe2/api/pob/abc12')
    expect(raw('https://poe2db.tw/pob/xyz')).toBe('https://poe2db.tw/pob/xyz/raw')
    expect(raw('https://pobb.in/abc')).toBe('https://pobb.in/pob/abc')
    // Added in PoB 2 0.25 (pob.codes) and kept from PoE 1's list (rentry).
    expect(raw('https://pob.codes/b/Ab_12-x')).toBe('https://api.pob.codes/Ab_12-x/raw')
    expect(raw('https://rentry.co/ab12')).toBe('https://rentry.co/paste/ab12/raw')
    expect(raw('https://maxroll.gg/poe/pob/abc12')).toBeNull()
  })

  it('reads a real PoE 2 build: skills, gear, tree, ascendancy and attribute picks', () => {
    const d = parseBuild(fs.readFileSync(path.join(FIXTURES, 'Hollow Form Monk.xml'), 'utf8'))
    expect(d.className).toBe('Monk')
    expect(d.ascendClassName).toBe('Martial Artist')
    expect(d.level).toBe(98)
    expect(d.skills.length).toBeGreaterThan(5)
    const tree = d.trees[0]
    expect(tree.nodes.length).toBe(132)
    expect(tree.ascendancy).toBe('Monk1')
    expect(Object.values(tree.attributes ?? {}).filter(a => a === 'str').length).toBe(19)
    expect(d.itemSets[0].slots.some(s => s.item.name === 'Mageblood')).toBe(true)
    expect(tree.treeVersion).toBe('0_5')
  })

  it("reads which passives are weapon set ones (1.0's PoB 2 <WeaponSetN>)", () => {
    const tree = parseBuild(fs.readFileSync(path.join(FIXTURES, 'Flameblast Gemling.xml'), 'utf8')).trees[0]
    const sets = Object.values(tree.weaponSets ?? {})
    expect(sets.filter(s => s === 1).length).toBeGreaterThan(0)
    expect(sets.filter(s => s === 2).length).toBeGreaterThan(0)
    // They are in the tree's nodes too, as PoB writes them.
    for (const id of Object.keys(tree.weaponSets ?? {}).map(Number)) expect(tree.nodes).toContain(id)
    // A third set (1.0) and a PoE 1 tree with none.
    const three = parseBuild('<PathOfBuilding2><Tree activeSpec="1"><Spec nodes="1,2,3" treeVersion="1_0"><WeaponSet3 nodes="3"/></Spec></Tree></PathOfBuilding2>').trees[0]
    expect(three.weaponSets).toEqual({ 3: 3 })
    expect(three.treeVersion).toBe('1_0')
    expect(parseBuild('<PathOfBuilding><Tree activeSpec="1"><Spec nodes="1,2,3"/></Tree></PathOfBuilding>').trees[0].weaponSets).toBeUndefined()
  })

  it('falls back to the 1.0 tree for a PoE 2 build with no PoB found', () => {
    expect(pobFlavour('poe2').fallbackTree).toBe('1_0')
    expect(pobFlavour('poe1').fallbackTree).toBe('3_29')
  })
})
