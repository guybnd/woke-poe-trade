// scripts/game-data: our reader of the game's bundles and tables, on a bundle
// made here and on two real tables (testing/fixtures/game-data: PoE 1's
// HeistJobs from 3.30.0.9.2, PoE 2's Ascendancy from 1.0.0.5.3).
import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import * as bundle from '../../../scripts/game-data/bundle.mjs'
import * as dat from '../../../scripts/game-data/dat.mjs'
import * as layoutFiles from '../../../scripts/game-data/layouts.mjs'
import * as problems from '../../../scripts/game-data/problems.mjs'
import * as regrow from '../../../scripts/game-data/regrow.mjs'
import * as sanity from '../../../scripts/game-data/sanity.mjs'
import * as source from '../../../scripts/game-data/source.mjs'

// Plain JS build scripts: their inferred types are too narrow for these checks.
const { murmurPath, fnvPath, openFiles, readPaths, unpack, INDEX } = bundle as any
const { layoutOf, openTable, parseColumn, readValue, fits } = dat as any
const { proposeLayout } = regrow as any
const { suspectColumns } = sanity as any
const { tableProblem } = problems as any
const { layoutsHash } = layoutFiles as any
const { choosePatch, cdnUrl, parsePatchReply } = source as any

const ROOT = join(__dirname, '../../..')
const layouts = Object.fromEntries(['poe1', 'poe2'].map(g => [g, JSON.parse(readFileSync(join(ROOT, `scripts/game-data/layouts/${g}.json`), 'utf8'))]))
const real = {
  poe1: { name: 'HeistJobs', bytes: readFileSync(join(ROOT, 'testing/fixtures/game-data/poe1-HeistJobs.datc64')) },
  poe2: { name: 'Ascendancy', bytes: readFileSync(join(ROOT, 'testing/fixtures/game-data/poe2-Ascendancy.datc64')) }
}

// A packer that packs nothing: chunks are stored as they are.
const stored = (packed: Uint8Array) => packed
const CHUNK = 16
function pack (data: Buffer) {
  const count = Math.ceil(data.length / CHUNK)
  const head = Buffer.alloc(60 + 4 * count)
  head.writeUInt32LE(48 + 4 * count, 8)
  head.writeBigUInt64LE(BigInt(data.length), 20)
  head.writeUInt32LE(count, 36)
  head.writeUInt32LE(CHUNK, 40)
  for (let i = 0; i < count; i++) head.writeUInt32LE(Math.min(CHUNK, data.length - i * CHUNK), 60 + 4 * i)
  return Buffer.concat([head, data])
}
const u32 = (...n: number[]) => { const b = Buffer.alloc(4 * n.length); n.forEach((v, i) => b.writeUInt32LE(v, 4 * i)); return b }
const u64 = (n: bigint) => { const b = Buffer.alloc(8); b.writeBigUInt64LE(n); return b }
const word = (n: number, text: string) => Buffer.concat([u32(n), Buffer.from(text + '\0')])

function smallGame (hash: (p: string) => bigint = murmurPath) {
  const file = Buffer.from('The quick brown fox jumps over the lazy dog, twice.')
  const names = Buffer.concat([
    // The folder's own names: stems "data/" and "data/st", then the files.
    u32(0), word(1, 'data/'), word(1, 'st'), u32(0), word(2, 'ats.txt'), word(1, 'mods.txt')
  ])
  const index = Buffer.concat([
    u32(2), u32(5), Buffer.from('First'), u32(9), u32(6), Buffer.from('Second'), u32(file.length),
    u32(2),
    u64(hash('data/stats.txt')), u32(1, 4, 11),
    u64(hash('data/mods.txt')), u32(1, 14, 30),
    u32(2),
    u64(hash('')), u32(0, 0, names.length),
    u64(hash('data')), u32(0, names.length, names.length),
    pack(names)
  ])
  const bundles: Record<string, Buffer> = { [INDEX]: pack(index), 'Second.bundle.bin': pack(file) }
  return openFiles(async (name: string) => bundles[name], stored)
}

describe('bundles', () => {
  it('hashes paths as the game does, whatever their case', () => {
    // Both root hashes stand first in the folder list of real indexes; the file's was found in PoE 1's.
    expect(murmurPath('')).toBe(0xf42a94e69cff42fen)
    expect(fnvPath('')).toBe(0x07e47507b4a92e53n)
    expect(murmurPath('Data/Stats.datc64')).toBe(0x50915701cc2396d8n)
    expect(murmurPath('data/stats.DATC64')).toBe(0x50915701cc2396d8n)
  })
  it('unpacks only the asked bytes, across chunks', () => {
    const data = Buffer.from(Array.from({ length: 50 }, (_, i) => i))
    const packed = pack(data)
    expect([...unpack(packed, stored)]).toEqual([...data])
    for (const [from, size] of [[0, 16], [15, 2], [3, 40], [48, 2], [20, 0]]) expect([...unpack(packed, stored, from, size)]).toEqual([...data.subarray(from, from + size)])
    expect(() => unpack(packed, stored, 40, 11)).toThrow(/asked for/)
  })
  it('refuses a cut or foreign file', () => {
    const packed = pack(Buffer.alloc(50))
    expect(() => unpack(packed.subarray(0, packed.length - 1), stored)).toThrow(/cut short/)
    expect(() => unpack(Buffer.from('<html>404</html>'.repeat(9)), stored)).toThrow(/not a bundle/)
  })
  it('finds and reads files through the index, with either path hash', async () => {
    for (const hash of [murmurPath, fnvPath]) {
      const files = await smallGame(hash)
      expect(Buffer.from(await files.read('Data/Stats.txt')).toString()).toBe('quick brown')
      expect(files.index.find('data/mods.txt')).toEqual({ bundle: 'Second.bundle.bin', offset: 14, size: 30 })
      expect(await files.tryRead('data/none.txt')).toBeNull()
      await expect(files.read('data/none.txt')).rejects.toMatchObject({ name: 'NoFileInfoError', path: 'data/none.txt' })
    }
  })
  it('lists a folder', async () => {
    const files = await smallGame()
    expect(files.index.list('data')).toEqual(['data/stats.txt', 'data/mods.txt'])
    expect(files.index.list('')).toEqual([])
    expect(files.index.list('', { deep: true })).toEqual(['data/stats.txt', 'data/mods.txt'])
    expect(files.index.list('nowhere')).toEqual([])
  })
  it('starts a fresh list of stems at each zero', () => {
    const data = Buffer.concat([u32(0), word(1, 'a/'), u32(0), word(1, 'x'), u32(0), word(1, 'b/'), u32(0), word(1, 'y'), word(9, 'alone')])
    expect(readPaths(data)).toEqual(['a/x', 'b/y', 'alone'])
  })
})

/** A table file from rows of ready bytes and a variable part (after its fence). */
function tableFile (rows: Buffer[], rest = Buffer.alloc(0)) {
  return Buffer.concat([u32(rows.length), ...rows, Buffer.alloc(8, 0xbb), rest])
}

describe('tables', () => {
  it('reads every type of column', () => {
    const none = Buffer.alloc(16, 0xfe)
    const text = Buffer.concat([Buffer.from('Ünï', 'utf16le'), Buffer.alloc(4)])
    const rest = Buffer.concat([text, u32(7, 8, 9), u64(3n), u64(0n), none])
    const lists = 8 + text.length
    const i16 = Buffer.from([0xfe, 0xff, 0xfe, 0xff])
    const f32 = Buffer.alloc(4); f32.writeFloatLE(1.5)
    const row = (...parts: Buffer[]) => Buffer.concat(parts)
    const file = tableFile([
      row(Buffer.from([1]), i16, u32(0xffffffff, 0xffffffff), f32, u32(5), u64(8n), u64(1n), u64(2n), u64(0n), u64(3n), u64(BigInt(lists)), u64(2n), u64(BigInt(lists + 12)), u32(4, 6)),
      row(Buffer.from([0]), Buffer.alloc(4), u32(0, 1), Buffer.alloc(4), u32(1), u64(12n), none.subarray(0, 8), none, u64(0n), u64(8n), u64(0n), u64(8n), u32(0, 0))
    ], rest)
    const layout = layoutOf(['Flag:bool', ':i16', ':u16', 'Signed:i32', 'Plain:u32', 'Rate:f32', 'Kind:enum>Kinds', 'Text:string', 'Own:row', 'Other:key>Stats', 'Numbers:i32[]', 'Keys:key[]>Stats', 'Roll:i32..'])
    const table = openTable(file)
    expect(fits(table, layout)).toBe(true)
    const rows = [0, 1].map(r => Object.fromEntries(layout.columns.map((c: any) => [c.name, readValue(table, c, r)])))
    expect(rows).toEqual([
      { Flag: true, _1: -2, _2: 65534, Signed: -1, Plain: 4294967295, Rate: 1.5, Kind: 5, Text: 'Ünï', Own: 1, Other: 2, Numbers: [7, 8, 9], Keys: [3, null], Roll: [4, 6] },
      { Flag: false, _1: 0, _2: 0, Signed: 0, Plain: 1, Rate: 0, Kind: 1, Text: 'ï', Own: null, Other: null, Numbers: [], Keys: [], Roll: [0, 0] }
    ])
  })
  it('is not fooled by 0xBB bytes inside rows', () => {
    const table = openTable(tableFile([Buffer.alloc(9, 0xbb), Buffer.alloc(9, 1), Buffer.alloc(9, 2)]))
    expect(table).toMatchObject({ count: 3, width: 9 })
  })
  it('fits no layout to an empty table', () => {
    const table = openTable(tableFile([]))
    expect(table.count).toBe(0)
    expect(fits(table, layoutOf(['Id:string']))).toBe(false)
  })
  it('won\'t make up a list whose type nobody knows', () => {
    const table = openTable(tableFile([Buffer.concat([u64(2n), u64(8n)])], u32(1, 2)))
    expect(() => readValue(table, layoutOf([':any[]']).columns[0], 0)).toThrow(/unknown type/)
  })
  it('refuses a layout line it can\'t read', () => {
    for (const line of ['Id', 'Id:text', 'Id:string[', 'Id:any', 'A B:i32']) expect(() => parseColumn(line, 0)).toThrow(/can't read column/)
  })
  it('reads a real PoE 1 table', () => {
    const table = openTable(real.poe1.bytes)
    const layout = layoutOf(layouts.poe1.tables.HeistJobs)
    expect(fits(table, layout)).toBe(true)
    const name = layout.columns.find((c: any) => c.name === 'Name')
    expect(Array.from({ length: 9 }, (_, r) => readValue(table, name, r))).toEqual(['Lockpicking', 'Brute Force', 'Perception', 'Demolition', 'Counter-Thaumaturgy', 'Trap Disarmament', 'Agility', 'Deception', 'Engineering'])
  })
  it('reads a real PoE 2 table', () => {
    const table = openTable(real.poe2.bytes)
    const layout = layoutOf(layouts.poe2.tables.Ascendancy)
    expect(fits(table, layout)).toBe(true)
    const name = layout.columns.find((c: any) => c.name === 'Name')
    const names = Array.from({ length: table.count }, (_, r) => readValue(table, name, r))
    expect(names).toEqual(expect.arrayContaining(['Titan', 'Infernalist', 'Deadeye']))
  })
})

describe('layouts', () => {
  it('hold every table the build scripts name', () => {
    const missing: string[] = []
    for (const dir of ['renderer/scripts', 'scripts', 'scripts/game-data']) {
      for (const file of readdirSync(join(ROOT, dir)).filter(f => f.endsWith('.mjs'))) {
        const code = readFileSync(join(ROOT, dir, file), 'utf8')
        // A script that opens one game by name reads its tables there; else either game will do.
        const opened = [...code.matchAll(/openGame\(\s*'(poe[12])'/g)].map(m => m[1])
        const games = new Set(opened).size === 1 && !/openGame\(\s*[a-z]/i.test(code) ? [opened[0]] : ['poe1', 'poe2']
        for (const [, table] of code.matchAll(/\btable\(\s*'(\w+)'/g)) if (!games.some(g => layouts[g].tables[table])) missing.push(`${dir}/${file}: ${table} (${games.join(' or ')})`)
      }
    }
    expect(missing, 'add them: node scripts/game-data/check-layouts.mjs <game> --add <Table>').toEqual([])
  })
  it('are written in a way the reader takes, each name once', () => {
    for (const game of ['poe1', 'poe2']) {
      expect(source.versionGame(layouts[game].patch)).toBe(game)
      for (const [table, lines] of Object.entries<string[]>(layouts[game].tables)) {
        const names = layoutOf(lines).columns.filter((c: any) => c.named).map((c: any) => c.name)
        expect(new Set(names).size, `${game} ${table}`).toBe(names.length)
      }
    }
  })
})

// A real table with new bytes put in every row, as a patch does.
function widened (table: any, at: number, bytes: (row: number) => Buffer) {
  const rows = Array.from({ length: table.count }, (_, r) => {
    const row = table.rows.subarray(r * table.width, (r + 1) * table.width)
    return Buffer.concat([row.subarray(0, at), bytes(r), row.subarray(at)])
  })
  return { ...table, width: rows[0].length, rows: Buffer.concat(rows) }
}
const side = (name: string, table: any, lines: string[]) => ({
  table: (n: string) => n === name ? table : undefined,
  layout: (n: string) => n === name ? layoutOf(lines) : undefined,
  context: () => ({ count: table.count, enums: {}, rowsIn: () => undefined })
})

describe('a patch that changed a table', () => {
  for (const game of ['poe1', 'poe2'] as const) {
    const { name, bytes } = real[game]
    const lines: string[] = layouts[game].tables[name]
    const layout = layoutOf(lines)
    const old = openTable(bytes)
    const context = { count: old.count, enums: {}, rowsIn: () => undefined }

    it(`${game}: the real table looks right, a slipped layout doesn't`, () => {
      expect(suspectColumns(old, layout, context)).toEqual([])
      // Same width, but the first column moved to the end.
      expect(suspectColumns(old, layoutOf([...lines.slice(1), lines[0]]), context).length).toBeGreaterThan(2)
    })
    it(`${game}: a build stops at a table whose columns swapped places in rows as wide as before`, async () => {
      const read = async () => undefined
      const own = { ...layouts[game], enums: {} }
      expect(await tableProblem(read, own, old, layout)).toBe(undefined)
      expect(await tableProblem(read, own, old, layoutOf([...lines.slice(1), lines[0]]))).toContain("doesn't hold")
    })
    it(`${game}: finds a number added in the middle and one at the end`, () => {
      const after = layout.columns[3]
      const grown = widened(widened(old, layout.width, r => u32(1000 + r)), after.offset, r => u32(3 + r % 4))
      expect(fits(grown, layout)).toBe(false)
      const p = proposeLayout(name, lines, side(name, grown, lines), side(name, old, lines))
      const found = layoutOf(p.lines)
      expect(found.width).toBe(grown.width)
      for (const c of layout.columns.filter((c: any) => c.named)) {
        const now = found.columns.find((f: any) => f.name === c.name)
        expect([c.name, Array.from({ length: old.count }, (_, r) => readValue(grown, now, r))]).toEqual([c.name, Array.from({ length: old.count }, (_, r) => readValue(old, c, r))])
      }
      expect(p.gone).toEqual([])
      expect(p.doubt).toEqual([])
    })
    it(`${game}: finds a column taken out`, () => {
      const cut = layout.columns.find((c: any, i: number) => i > 1 && c.named && c.width > 4)
      const rows = Buffer.concat(Array.from({ length: old.count }, (_, r) => {
        const row = old.rows.subarray(r * old.width, (r + 1) * old.width)
        return Buffer.concat([row.subarray(0, cut.offset), row.subarray(cut.offset + cut.width)])
      }))
      const shrunk = { ...old, rows, width: old.width - cut.width }
      const p = proposeLayout(name, lines, side(name, shrunk, lines), side(name, old, lines))
      expect(p.gone).toEqual([cut.name])
      expect(p.lines).toEqual(lines.filter((_, i) => layout.columns[i] !== cut))
    })
  }
})

it('a noted verdict is asked again when a column or a fixed list changed', () => {
  const l = layouts.poe1
  expect(layoutsHash({ ...l, patch: 'other' })).toBe(layoutsHash(l))
  expect(layoutsHash({ ...l, enums: { ...l.enums, PassiveSkillSizes: [1, 6] } })).not.toBe(layoutsHash(l))
})

describe('which patch a build reads', () => {
  const ask = (o: object) => choosePatch({ live: async () => '3.30.0.10', lastGood: '3.30.0.9.2', readable: async () => [], have: async () => true, ...o })
  it('reads a five-part patch number', () => {
    const reply = Buffer.concat([Buffer.alloc(34), Buffer.from('https://patch.poecdn.com/3.30.0.9.2/', 'utf16le')])
    expect(parsePatchReply(reply)).toBe('3.30.0.9.2')
  })
  it('knows each game\'s CDN', () => {
    expect(cdnUrl('3.30.0.9.2', INDEX)).toBe('https://patch.poecdn.com/3.30.0.9.2/Bundles2/_.index.bin')
    expect(cdnUrl('1.0.0.5.3', INDEX)).toBe('https://patch-poe2.poecdn.com/1.0.0.5.3/Bundles2/_.index.bin')
  })
  it('the live one, without a check when it is the last good one', async () => {
    const never = async () => { throw new Error('asked') }
    expect(await ask({ live: async () => '3.30.0.9.2', readable: never, have: never })).toEqual({ version: '3.30.0.9.2', problems: [] })
  })
  it('a new one our layouts read', async () => {
    expect(await ask({})).toEqual({ version: '3.30.0.10', problems: [] })
  })
  it('the last good one when they don\'t and it can still be had', async () => {
    expect(await ask({ readable: async () => ['Mods: rows are 700 bytes, ours 690'] })).toMatchObject({ version: '3.30.0.9.2', note: expect.stringContaining('Mods') })
  })
  it('the live one with its problems when the old one is gone, or when told to stay', async () => {
    const readable = async () => ['Mods: gone from the game']
    expect(await ask({ readable, have: async () => false })).toMatchObject({ version: '3.30.0.10', problems: ['Mods: gone from the game'], note: expect.stringContaining('gone from the CDN') })
    expect(await ask({ readable, stayLive: true })).toEqual({ version: '3.30.0.10', problems: [] })
  })
  it('the last good one when the patch server is silent', async () => {
    expect(await ask({ live: async () => { throw new Error('no reply') } })).toMatchObject({ version: '3.30.0.9.2', note: expect.stringContaining('no reply') })
    await expect(ask({ live: async () => { throw new Error('no reply') }, stayLive: true })).rejects.toThrow('no reply')
  })
})
