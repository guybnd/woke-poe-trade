// Looks at a finished folder of one.sh without starting anything in it:
//   node packaging/like.mjs <folder>            is it whole, all locked, and like the one in like.json?
//   node packaging/like.mjs <folder> --write    makes like.json from it
// Every file in every pack is unpacked in memory and checked against its list.
// 1: something is wrong, don't run it. What may differ from one PC to another is only told.
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { createHash } from 'node:crypto'
import { fileURLToPath } from 'node:url'

const MARK = 'Woke test build: made-up folders only, lock 3'
const ID = 'io.github.guybnd.woke-poe-trade.native-test'
const VERSIONS = { small: ['1.0.0', '1.0.1', '1.0.2', '1.0.3'], real: ['1.0.10', '1.0.11'], move: ['1.340.0', '1.341.0', '1.342.0'] }
const BEFORE = { '1.0.1': '1.0.0', '1.0.2': '1.0.1', '1.0.3': '1.0.2', '1.0.10': '1.0.9', '1.0.11': '1.0.10', '1.341.0': '1.340.0', '1.342.0': '1.341.0' }
/** Compiled or bundled on the PC that builds: the bytes may differ, the files are still counted. */
const BUILT = /^(woke-app\.exe|woke-start\.exe|THIRD_PARTY_NOTICES\.txt|page\/(THIRD_PARTY_NOTICES\.txt|index\.html|assets))$/

const [dir, write] = process.argv.slice(2)
if (!dir) { console.error('which folder?'); process.exit(2) }
const known = path.join(path.dirname(fileURLToPath(import.meta.url)), 'like.json')
const sha = (b) => createHash('sha256').update(b).digest('hex')
const wrong = []
const read = (f) => { try { return fs.readFileSync(path.join(dir, f)) } catch (e) { wrong.push(`${f}: ${e.code}`); return Buffer.alloc(0) } }

const seen = { files: fs.readdirSync(dir, { recursive: true }).map(f => f.replaceAll('\\', '/')).filter(f => !f.startsWith('out/') && fs.statSync(path.join(dir, f)).isFile()).sort(), versions: {} }

// The programs that lie there open.
for (const f of ['test-installer.exe', 'small/try-all.exe', 'move/fake-today.exe']) if (!read(f).includes(MARK)) wrong.push(`${f} isn't built for the locked test build`)
for (const f of ['test.json', 'small/test.json', 'move/move.json']) {
  let who = {}
  try { who = JSON.parse(read(f)) } catch { wrong.push(`${f} can't be read`) }
  if (who.id !== ID || who.data !== 'woke-native-test' || who.folder !== 'woke-native-test') wrong.push(`${f} is for another app than the test one`)
  if (who.over && (who.over.entry !== 'woke-native-test-today' || who.over.cache !== 'woke-native-test-updater')) wrong.push(`${f} takes the place of another app than the made-up one`)
  for (const u of [who.latest, who.releases, who.over?.feed, who.over?.releases].filter(u => u !== undefined)) if (!String(u).startsWith('http://127.0.0.1:8765/')) wrong.push(`${f} names another feed than this PC's: ${u}`)
}

for (const [set, versions] of Object.entries(VERSIONS)) {
  for (const v of versions) {
    const at = `${set}/${v}`
    let list = { files: [], pack: {} }
    try { list = JSON.parse(read(`${at}/native.json`)) } catch { wrong.push(`${at}/native.json can't be read`); continue }
    if (list.version !== v || (list.before ?? undefined) !== BEFORE[v]) wrong.push(`${at} says it is ${list.version}, after ${list.before}`)
    const pack = read(`${at}/${list.pack.name}`)
    const setup = read(set === 'move' ? `${at}/Woke-Native-Test-Setup-${v}.exe` : `${at}/Woke-Native-Test-${v}-setup.exe`)
    if (!pack.length || !setup.includes(pack)) wrong.push(`${at}: its setup carries another pack`)
    const parts = {}
    const programs = new Set()
    for (const f of list.files) {
      const raw = pack.subarray(f.at, f.at + f.packed)
      let bytes = raw
      if (sha(bytes) !== f.sha256) { try { bytes = zlib.inflateRawSync(raw) } catch { bytes = Buffer.alloc(0) } }
      if (bytes.length !== f.size || sha(bytes) !== f.sha256) { wrong.push(`${at}: ${f.path} isn't what its list says`); continue }
      if (/\.exe$/i.test(f.path)) {
        programs.add(f.path)
        if (!bytes.includes(MARK)) wrong.push(`${at}: ${f.path} ISN'T LOCKED`)
      }
      const p = f.path.split('/').slice(0, 2).join('/')
      ;(parts[p] ??= []).push(`${f.path} ${f.sha256}`)
    }
    for (const p of ['woke-app.exe', 'woke-start.exe']) if (!programs.has(p)) wrong.push(`${at}: there is no ${p} in it`)
    seen.versions[at] = { before: list.before ?? null, files: list.files.length, parts: Object.fromEntries(Object.entries(parts).sort(([a], [b]) => a < b ? -1 : 1).map(([p, all]) => [p, { files: all.length, sum: sha(all.sort().join('\n')).slice(0, 16) }])) }
  }
}

if (write === '--write' && !wrong.length) { fs.writeFileSync(known, JSON.stringify(seen, null, 1) + '\n'); console.info(`${known} written`) }

const like = JSON.parse(fs.readFileSync(known, 'utf8'))
for (const f of like.files) if (!seen.files.includes(f)) wrong.push(`${f} is missing`)
for (const f of seen.files) if (!like.files.includes(f)) wrong.push(`${f} is one too many`)
console.info(`${seen.files.length} files in the folder, ${like.files.length} expected`)
for (const [at, want] of Object.entries(like.versions)) {
  const has = seen.versions[at]
  if (!has) continue
  console.info(`${at}: ${has.files} files in the app, ${want.files} expected`)
  for (const p of new Set([...Object.keys(want.parts), ...Object.keys(has.parts)])) {
    const [a, b] = [has.parts[p], want.parts[p]]
    if (a?.files === b?.files && a?.sum === b?.sum) continue
    const words = `${at}: ${p}: ${a?.files ?? 0} files, ${b?.files ?? 0} expected${a?.files === b?.files ? ', other contents' : ''}`
    if (BUILT.test(p) && a?.files === b?.files) console.info(`  may differ: ${words}`)
    else wrong.push(words)
  }
}
for (const at of Object.keys(seen.versions)) if (!like.versions[at]) wrong.push(`${at} isn't in like.json`)
for (const w of wrong) console.info(`WRONG: ${w}`)
console.info(wrong.length ? 'NOT GOOD: don\'t start anything in it.' : `GOOD: whole, and every program in it is locked (${MARK}).`)
process.exit(wrong.length ? 1 : 0)
