// What today's app answers for real builds, builds bent out of shape, and a
// run through every op that touches files. Read by crates/pob/tests.
import fs from 'fs'
import os from 'os'
import path from 'path'
import { brotliCompressSync, constants, deflateSync, gunzipSync } from 'zlib'
import { describe, expect, it, vi } from 'vitest'
import { parseBuild, summarize } from '../../../../main/src/woke/pob-parse'
import { parseItemText } from '../../../../ipc/pob-item'
import * as builds from '../../../../main/src/woke/pob-builds'
import { setActiveGame, type Game } from '../../../../main/src/woke/game'
import { shellCalls } from '../../../../testing/fake-host/stubs/electron'

const here = __dirname
const fixtures = path.resolve(here, '../../../../testing/fixtures')
// JSON.stringify escapes only half letters: a name cut in the middle of one.
const save = (name: string, v: unknown) => {
  fs.writeFileSync(path.join(here, name), brotliCompressSync(JSON.stringify(v).replace(/\\ud[89a-f][0-9a-f]{2}/g, '\\ufffd'), { params: { [constants.BROTLI_PARAM_LGWIN]: 24, [constants.BROTLI_PARAM_QUALITY]: 9 } }))
}
const FILES = ['pob/Loadouts.xml', 'pob/Showcase.xml', 'pob-poe2/Flameblast Gemling.xml', 'pob-poe2/Forge Hammer Titan.xml', 'pob-poe2/Gemling import.xml', 'pob-poe2/Hollow Form Monk.xml']

// Each is done the same way in Rust: every `from` becomes `to`, then the text
// is cut to its first `cut` UTF-16 units.
type Bend = { swap?: Array<[string, string]>, cut?: number }
const BENDS: Bend[] = [
  {},
  { swap: [['\r\n', '\n'], ['\n', '\r\n']] },
  { swap: [[' activeSkillSet="', ' x="'], [' activeSpec="', ' x="'], [' activeItemSet="', ' x="']] },
  { swap: [[' activeSkillSet="', ' activeSkillSet="9'], [' activeSpec="', ' activeSpec="9'], [' activeItemSet="', ' activeItemSet="9']] },
  { swap: [['<SkillSet ', '<Old '], ['</SkillSet>', '</Old>'], ['<ItemSet ', '<Old '], ['</ItemSet>', '</Old>']] },
  { swap: [['</Skill>', ''], ['</Item>', '']] },
  { swap: [['"/>', '" />'], ['mainSocketGroup="', 'mainSocketGroup="0x']] },
  { swap: [['value="', 'value=" '], ['level="', 'level="1e'], ['quality="', 'quality="-']] },
  { swap: [['name', 'näme'], ['e', 'e&amp;lt;&#65;&#x42;']] },
  { swap: [['{range:', '{range:.'], ['{variant:', '{variant:1,'], ['Implicits: ', 'Implicits:']] },
  { swap: [['Implicits: ', 'Implicits: 1']] },
  { swap: [['"', "'"]] },
  { swap: [['>', '/>']] },
  { swap: [['</', '<']] },
  ...[100, 1000, 5000, 20_000, 60_000].map(cut => ({ cut }))
]
const bend = (s: string, b: Bend) => {
  for (const [from, to] of b.swap ?? []) s = s.split(from).join(to)
  return b.cut ? s.slice(0, b.cut) : s
}

it('saves what today reads of builds and items', () => {
  const captured = gunzipSync(fs.readFileSync(path.join(here, 'captured.ndjson.gz'))).toString().trim().split('\n').map(l => JSON.parse(l))
  const read = captured.map(([kind, text, ranges]) => {
    if (kind === 'item') return { item: text, ranges, is: parseItemText(text, ranges ? new Map(ranges) : undefined) }
    const is = parseBuild(text)
    return { build: text, is, short: summarize(is) }
  })
  const files = FILES.flatMap(file => {
    const xml = fs.readFileSync(path.join(fixtures, file), 'utf8')
    return BENDS.map(b => { const is = parseBuild(bend(xml, b)); return { file, bend: b, is, short: summarize(is) } })
  })
  save('parse.json.br', { read, files })
  expect(files.length).toBeGreaterThan(100)
})

const encode = (s: string) => deflateSync(Buffer.from(s)).toString('base64')
const POE1 = '<?xml version="1.0"?>\n<PathOfBuilding>\n<Build level="90" className="Witch" ascendClassName="Necromancer" mainSocketGroup="1"/>\n<Skills><Skill enabled="true"><Gem nameSpec="Raise Zombie" level="20"/></Skill></Skills>\n</PathOfBuilding>'
const POE2 = POE1.replaceAll('PathOfBuilding', 'PathOfBuilding2').replace('Necromancer', 'Lich')

type Step = { write: string, text: string } | { remove: string } | { op: string, args: Record<string, unknown> }
function script (game: Game): { steps: Step[], web: Record<string, { status: number, text: string }> } {
  const own = game === 'poe2' ? POE2 : POE1
  const other = game === 'poe2' ? POE1 : POE2
  const g = game === 'poe2'
    ? { docs: 'Documents/Path of Building (PoE2)', app: 'appData/Path of Building Community (PoE2)', exe: 'Path of Building-PoE2.exe', root: 'PathOfBuilding2', maxroll: 'https://maxroll.gg/poe2/pob/abc-1', ninja: 'poe.ninja/poe2/pob/7f3a', db: 'https://poe2db.tw/pob/x_y' }
    : { docs: 'Documents/Path of Building', app: 'appData/Path of Building Community', exe: 'Path of Building.exe', root: 'PathOfBuilding', maxroll: 'https://maxroll.gg/poe/pob/abc-1', ninja: 'poe.ninja/poe1/pob/7f3a', db: 'https://poedb.tw/pob/x_y' }
  const web = Object.fromEntries([
    'https://pobb.in/pob/good', 'https://pastebin.com/raw/good', 'https://pastebinp.com/raw/good', 'https://api.pob.codes/k9-x/raw', 'https://rentry.co/paste/good/raw',
    'https://maxroll.gg/poe/api/pob/abc-1', 'https://maxroll.gg/poe2/api/pob/abc-1', 'https://poe.ninja/poe1/pob/raw/7f3a', 'https://poe.ninja/poe2/pob/raw/7f3a', 'https://poedb.tw/pob/x_y/raw', 'https://poe2db.tw/pob/x_y/raw'
  ].map(u => [u, { status: 200, text: `${encode(own)}\n` }]))
  web['https://pobb.in/pob/gone'] = { status: 404, text: 'no' }
  web['https://pobb.in/pob/page'] = { status: 200, text: '<html><body>nope</body></html>' }
  const B = `${g.docs}/Builds`
  const op = (name: string, args: Record<string, unknown> = {}): Step => ({ op: name, args })
  const settings = (inside: string) => `<?xml version="1.0"?>\n<${g.root}>\n${inside}</${g.root}>\n`
  const steps: Step[] = [
    op('pob-list'),
    { write: `${B}/One.xml`, text: own },
    { write: `${B}/two.XML`, text: own.replace('90', '12') },
    { write: `${B}/notes.txt`, text: 'x' },
    { write: `${B}/.xml`, text: own },
    { write: `${B}/A/B/C/D/deep.xml`, text: own },
    { write: `${B}/A/B/C/D/E/deeper.xml`, text: own },
    { write: `${B}/Mid.woke-move-1700000000000/m.xml`, text: own },
    { write: `${B}/A/Lev.woke-move-soon/n.xml`, text: own },
    op('pob-list'),
    { write: `${B}/Late.woke-move-1700000000000/m.xml`, text: own },
    { write: `${B}/One.xml`, text: own.replace('90', '91') },
    op('pob-list'),
    op('pob-list', { dir: '  <home>/nowhere  ' }),
    op('pob-list', { dir: `<home>/${B}/A` }),
    ...['One.xml', 'A/../One.xml', '../Builds/One.xml', '../x.xml', '..', '', '/etc/passwd', 'One.txt', 'Missing.xml', '.xml', '../Builds-2/One.xml'].map(relPath => op('pob-read', { relPath })),
    op('pob-read', {}),
    op('pob-show', { relPath: 'One.xml' }),
    ...['', '  ', 'One', 'one', 'Three.xml', 'a:b/c*?"<>|', 'CON', 'com1.x', 'com10', 'nul .x', 'dots. . .', 'x'.repeat(90), `${'x'.repeat(79)}🎲`, '..', 'tab\there'].flatMap(name => [{ write: `${B}/One.xml`, text: own }, op('pob-rename', { relPath: 'One.xml', name })]),
    { write: `${B}/One.xml`, text: own },
    op('pob-rename', { relPath: 'One.xml', name: 'two' }),
    op('pob-rename', { relPath: 'One.xml' }),
    { write: `${B}/One.xml`, text: own },
    op('pob-move', { relPath: 'One.xml', folder: 'A' }),
    { write: `${B}/One.xml`, text: own },
    op('pob-move', { relPath: 'One.xml', folder: '3.30\\Lev?eling//' }),
    op('pob-move', { relPath: '3.30/Lev eling/One.xml', folder: '' }),
    op('pob-move', { relPath: 'One.xml', folder: '' }),
    op('pob-move', { relPath: 'One.xml', folder: '../..' }),
    op('pob-move', { relPath: 'One.xml', folder: '1/2/3/4/5' }),
    op('pob-move', { relPath: 'One.xml', folder: 'A' }),
    op('pob-move', { relPath: 'A/One.xml' }),
    op('pob-move', { relPath: 'Missing.xml', folder: 'A' }),
    op('pob-duplicate', { relPath: 'One.xml' }),
    op('pob-duplicate', { relPath: 'One.xml' }),
    op('pob-duplicate', { relPath: 'Missing.xml' }),
    { write: `${B}/F/x.xml`, text: own },
    { write: `${B}/F/G/y.xml`, text: own },
    ...[['F', 'F'], ['F', 'F/In'], ['F', 'A'], ['F', 'X/Y/Z/F'], ['F', ''], ['', 'F'], ['Empty', 'Full'], ['F', 'Z/Act 1: Lev'], ['Z/Act 1 Lev', '../out'], ['out', 'outer'], ['outer', 'f']].map(([from, to]) => op('pob-move-folder', { from, to })),
    op('pob-delete', { relPath: 'One.xml' }),
    op('pob-delete', { relPath: 'One.xml' }),
    op('pob-restore', { relPath: 'One.xml', xml: own }),
    op('pob-restore', { relPath: 'One.xml', xml: own }),
    op('pob-restore', { relPath: 'New/Two.xml', xml: own }),
    op('pob-restore', { relPath: 'New/Three.xml', xml: '<x/>' }),
    ...['pobb.in/good', 'https://pobb.in/u/me/good/', 'https://www.pastebin.com/good?x=1', 'pastebin.com/raw/good', 'https://pastebinp.com/good#a', 'https://pob.codes/b/k9-x', 'rentry.co/good', g.maxroll, g.ninja, g.db,
      'https://poe2.ninja/pob/7f3a', 'https://poe.ninja/pob/7f3a', 'HTTPS://POBB.IN/good', 'https://pobb.in/gone', 'https://pobb.in/page', 'https://maxroll.gg/poe/pob/abc-1', 'https://maxroll.gg/poe2/pob/abc-1',
      'https://example.com/x', 'example.com/x', 'https://app.solvedexile.com/b/q', 'solvedexile.com', 'https://solvedexile.com.evil.com/b/x', 'SEB1:U0VC', 'U0VCMQEC', 'U0VCMgEC', 'hello', '', '  ', '<html/>', '<Build/>',
      `<${g.root}><Mode mode="LIST"/></${g.root}>`, own, `\ufeff${own}\n`, other, encode(own), encode(other), encode(own).replace(/\+/g, '-').replace(/\//g, '_'), encode(own).replace(/(.{20})/g, '$1\r\n '), encode(own).slice(0, 80), encode('<x/>'), `${encode(own)}!!`
    ].map(input => op('pob-import', { input })),
    op('pob-import', {}),
    op('pob-import', { input: own, name: 'My: build' }),
    op('pob-import', { input: own, name: 'CON' }),
    op('pob-import', { input: own, name: '...' }),
    op('pob-live-save', { name: 'Me & you', xml: own.replace('<Skills>', '<Tree activeSpec="1"><Spec treeVersion="latest"/></Tree><Notes>Woke PoE Trade writes this file again on each read</Notes><Skills>') }),
    op('pob-live-save', { name: 'Me & you', xml: `${own}Woke PoE Trade writes this file again on each read` }),
    op('pob-live-save', { name: 'Me & you', xml: own }),
    op('pob-live-save', { name: 'Me & you', xml: own }),
    op('pob-live-save', { name: '', xml: own }),
    op('pob-live-save', { name: 'x', xml: 'no' }),
    // No Path of Building on this PC, then an installed one, then a portable one.
    op('pob-open', { relPath: 'One.xml' }),
    op('pob-open', { relPath: 'One.xml', pobExe: '"<home>/none.exe"' }),
    op('pob-open', { relPath: 'Missing.xml' }),
    { write: `${g.app}/${g.exe}`, text: '#!/bin/sh\n' },
    { write: `${g.app}/installed.cfg`, text: '' },
    { write: `${g.app}/GameVersions.lua`, text: 'treeVersionList = { "3_10", "3_29", "3_30" }' },
    op('pob-open', { relPath: 'One.xml' }),
    { write: `${g.docs}/Settings.xml`, text: settings('\t<Mode mode="LIST"/>\n\t<Misc a="1"/>\n') },
    op('pob-open', { relPath: 'One.xml' }),
    { write: `${B}/Q & "A" $1.xml`, text: own },
    op('pob-open', { relPath: 'Q & "A" $1.xml' }),
    { write: `${g.docs}/Settings.xml`, text: settings('\t<Misc a="1"/>\n') },
    op('pob-open', { relPath: 'One.xml' }),
    { write: `${g.docs}/Settings.xml`, text: '<Else/>' },
    op('pob-open', { relPath: 'One.xml' }),
    { write: `${g.docs}/Settings.xml`, text: ' \n' },
    op('pob-open', { relPath: 'One.xml' }),
    op('pob-live-save', { name: 'tree', xml: `${own}<Spec treeVersion="latest"/>` }),
    { write: `${g.docs}/Settings.xml`, text: settings(`\t<Misc buildPath="../R&amp;D" x="1"/>\n`) },
    { write: 'Documents/R&D/set.xml', text: own },
    op('pob-list'),
    { write: 'port/pob.exe', text: '#!/bin/sh\n' },
    op('pob-open', { relPath: 'set.xml', pobExe: '"<home>/port/pob.exe"' }),
    { remove: `${g.app}/installed.cfg` },
    op('pob-list')
  ]
  return { steps, web }
}

describe('saves every op that touches files', () => {
  for (const game of ['poe1', 'poe2'] as const) {
    it(game, async () => {
      setActiveGame(game)
      const home = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-pob-golden-'))
      vi.stubEnv('WOKE_FAKE_USER_DATA', home)
      vi.stubEnv('APPDATA', path.join(home, 'appData'))
      vi.stubEnv('ProgramFiles', undefined)
      vi.stubEnv('ProgramFiles(x86)', undefined)
      const { steps, web } = script(game)
      vi.stubGlobal('fetch', async (url: string) => {
        const a = web[url]
        if (!a) throw new Error(`Asked for ${url}`)
        return new Response(a.text, { status: a.status })
      })
      // The registry isn't asked here; the ops are main's own.
      const ops: Record<string, (args: any) => Promise<unknown>> = {
        'pob-list': builds.listBuilds, 'pob-read': builds.readBuild, 'pob-open': builds.openBuild, 'pob-show': builds.showBuild, 'pob-import': builds.importBuild, 'pob-rename': builds.renameBuild,
        'pob-move': builds.moveBuild, 'pob-move-folder': builds.moveBuildFolder, 'pob-duplicate': builds.duplicateBuild, 'pob-delete': builds.deleteBuild, 'pob-restore': builds.restoreBuild, 'pob-live-save': builds.saveLiveBuild
      }
      const inHome = <T>(v: T): T => JSON.parse(JSON.stringify(v ?? null).replaceAll('<home>', home))
      const out = <T>(v: T): T => JSON.parse(JSON.stringify(v ?? null).replaceAll(home, '<home>'))
      const files = () => Object.fromEntries((fs.readdirSync(home, { recursive: true }) as string[]).filter(f => fs.statSync(path.join(home, f)).isFile()).sort().map(f => [f, fs.readFileSync(path.join(home, f), 'utf8').replaceAll(home, '<home>')]))
      const done: unknown[] = []
      let t = 1_700_000_000
      shellCalls.length = 0
      for (const s of steps) {
        if ('write' in s) {
          const file = path.join(home, s.write)
          fs.mkdirSync(path.dirname(file), { recursive: true })
          fs.writeFileSync(file, s.text, { mode: 0o755 })
          t += 10.25
          fs.utimesSync(file, t, t)
          done.push({ ...s, at: t })
        } else if ('remove' in s) {
          fs.rmSync(path.join(home, s.remove))
          done.push(s)
        } else {
          let is: unknown
          try { is = { ok: out(await ops[s.op](inHome(s.args))) } } catch (e) { is = { error: out((e as Error).message) } }
          done.push({ ...s, is, files: files(), shell: out(shellCalls.splice(0).map(c => [c.op, c.target])) })
        }
      }
      save(`ops-${game}.json.br`, { web, steps: done })
      fs.rmSync(home, { recursive: true })
      setActiveGame('poe1')
    })
  }
})
