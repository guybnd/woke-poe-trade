// Is this folder of make.sh a release that players may get? Opens every file in it, starts nothing:
//   node packaging/release/verify.mjs <folder> <version> [<the native version before it>]
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { createHash } from 'node:crypto'
import { fileURLToPath } from 'node:url'

const REAL = fileURLToPath(new URL('../real.json', import.meta.url))
/** Anything of a test build, or of the programs that only try things. "Native test build" stood in the note at every player's start. */
const NEVER = ['Woke test build', 'Native test build', 'Woke Wine build', 'woke-native-test-pc']
/** Without one of these the app opens with something missing. */
const NEEDS = ['woke-app.exe', 'woke-start.exe', 'THIRD_PARTY_NOTICES.txt', 'page/index.html', 'assets/', 'public/data/en/', 'public/data/poe2/en/', 'public/images/app-icons/', 'public/images/poe2-art/', 'public/images/poe2-tree/', 'public/spare-tree/assets/', 'public/spare-tree/data.json', 'public/sounds/game/', 'public/sounds/neversink/']
/** The loot filter's tables and both games' data, each by name: 2.0.0 went out without the first, and its loot filter didn't open. */
const RENDERER = fileURLToPath(new URL('../../../../renderer/', import.meta.url)), TABLES = 'src/web/woke/loot-filter'
const under = (dir, as) => fs.readdirSync(path.join(RENDERER, dir), { recursive: true }).map(f => f.replaceAll('\\', '/')).filter(f => /\.(nd)?json$/.test(f)).map(f => `${as}/${f}`)
// Only English is in the app: build.sh.
const tables = () => [...under(TABLES, TABLES), ...under('public/data', 'public/data').filter(f => !/\/(ru|ko|cmn-Hant)\//.test(f))]

/** `wine`: the description of a set of packaging/today.sh, which only the stand-in for GitHub takes. */
export function verify (dir, version, before, wine) {
  const who = wine ?? REAL
  const wrong = []
  const no = (w) => { wrong.push(w) }
  const has = (f) => { try { return fs.readFileSync(path.join(dir, f)) } catch { no(`${f} is missing`); return Buffer.alloc(0) } }
  const real = fs.readFileSync(who), over = JSON.parse(real).over
  const setupName = over.setup.replace('{version}', version), packName = `woke-${version}.pack`
  const want = [setupName, packName, 'native.json', 'latest.yml', ...(wine ? ['ONLY-IN-WINE.txt'] : ['SHA256SUMS.txt', 'commit.txt'])].sort()
  for (const f of fs.readdirSync(dir)) if (!want.includes(f)) no(`${f} doesn't belong in a release`)

  const setup = has(setupName), pack = has(packName), yml = has('latest.yml').toString()
  let list = { files: [], pack: {} }
  try { list = JSON.parse(has('native.json')) } catch { no("native.json can't be read") }
  if (list.version !== version || (list.before ?? undefined) !== (before || undefined)) no(`native.json is for ${list.version}, after ${list.before}`)
  if ('share' in list) no('native.json has a share: that belongs in the feed only')
  if (list.pack.name !== packName || list.pack.size !== pack.length) no('the pack is another one than native.json says')

  // What today's app reads.
  const sha512 = createHash('sha512').update(setup).digest('base64')
  const line = (k) => new RegExp(`^${k}: (.*)$`, 'm').exec(yml)?.[1]
  if (line('version') !== version || line('path') !== setupName || line('sha512') !== sha512 || !yml.includes(`size: ${setup.length}\n`)) no("latest.yml doesn't fit the setup")
  if (line('stagingPercentage') !== '0') no(`latest.yml gives it to ${line('stagingPercentage')} of 100: a new release starts at 0`)

  // What setup carries: this pack, and the real app's description with the real addresses.
  if (!pack.length || !setup.includes(pack)) no('the setup carries another pack')
  if (!setup.includes(real)) no("the setup hasn't the real app's description")
  if (!wine && /127\.0\.0\.1|native-test/.test(real.toString())) no('the description is of a test build')

  if (wine && !/"http:\/\/127\.0\.0\.1:/.test(real.toString())) no('the description is no set for Wine')

  // Every file, as an update would put it there.
  const names = [], never = NEVER.filter(n => !wine || !n.includes('Wine'))
  for (const f of list.files) {
    names.push(f.path)
    const raw = pack.subarray(f.at, f.at + f.packed)
    const sha = (b) => createHash('sha256').update(b).digest('hex')
    let bytes = raw
    if (sha(bytes) !== f.sha256) { try { bytes = zlib.inflateRawSync(raw) } catch { bytes = Buffer.alloc(0) } }
    if (bytes.length !== f.size || sha(bytes) !== f.sha256) { no(`${f.path} isn't what its list says`); continue }
    if (/\.(exe|dll)$/i.test(f.path)) {
      for (const n of never) if (bytes.includes(n)) no(`${f.path} has "${n}" in it: a test build`)
      if (bytes.subarray(0, 2).toString() !== 'MZ') no(`${f.path} isn't a Windows program`)
    }
    if (/\.exe$/i.test(f.path) && !['woke-app.exe', 'woke-start.exe'].includes(f.path)) no(`${f.path} doesn't belong in the app`)
    if (/\.(map|pdb)$/i.test(f.path)) no(`${f.path} is for making the app only`)
  }
  for (const n of never) if (setup.includes(n)) no(`the setup has "${n}" in it: a test build`)
  if (wine) return { wrong, files: names.length, setup: setup.length }
  for (const n of [...NEEDS, ...tables()]) if (!names.some(f => n.endsWith('/') ? f.startsWith(n) : f === n)) no(`the app has no ${n}`)

  const sums = has('SHA256SUMS.txt').toString().trim().split('\n').map(l => l.split(/\s+\*?/))
  for (const f of want.filter(f => !/SHA256SUMS|commit/.test(f))) if (sums.find(s => s[1] === f)?.[0] !== createHash('sha256').update(has(f)).digest('hex')) no(`SHA256SUMS.txt is wrong for ${f}`)
  if (!/^[0-9a-f]{40}$/.test(has('commit.txt').toString().trim())) no("commit.txt doesn't name a commit")
  return { wrong, files: names.length, setup: setup.length }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [dir, version, before] = process.argv.slice(2)
  if (!version) { console.error('verify.mjs <folder> <version> [<version before>]'); process.exit(2) }
  const { wrong, files, setup } = verify(dir, version, before)
  for (const w of wrong) console.info(`WRONG: ${w}`)
  console.info(wrong.length ? 'NOT GOOD: nobody may get this.' : `GOOD: ${version}, ${files} files in the app, a setup of ${(setup / 1e6).toFixed(1)} MB, no test build in it, given to 0 of 100.`)
  process.exit(wrong.length ? 1 : 0)
}
