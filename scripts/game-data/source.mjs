// Where openGame reads the game's bundles from, and which patch they are.
//
// Two sources hold the same files: GGG's patch CDN and a local Steam install.
// Launch-day mode reads the install, so new-league data builds the moment
// Steam has the patch, before any third party publishes anything:
//
//   GAME_DATA_SOURCE=steam node renderer/scripts/build-mod-tiers.mjs ...
//   openGame('poe2', { steam: true })            // find the install
//   openGame('poe2', { steam: 'F:/.../Path of Exile 2' })
//
// The install's patch number comes from GGG's own patch server (the one the
// game client asks), so it is current the second a patch goes live. A Steam
// install is only labelled with that number when its _.index.bin is the
// CDN's for that patch; otherwise it is "steam-<hash>" and a warning says why.
//
// No packages here: renderer tests import this file.
import fs from 'node:fs/promises'
import net from 'node:net'
import path from 'node:path'
import { createHash } from 'node:crypto'
import { execFile } from 'node:child_process'

export const STEAM_APP = {
  poe1: { id: 238960, folder: 'Path of Exile' },
  poe2: { id: 2694490, folder: 'Path of Exile 2' }
}
// The client's patch servers: send [1, 6], get the CDN folder of the live patch.
const PATCH_SERVER = {
  poe1: { host: 'patch.pathofexile.com', port: 12995 },
  poe2: { host: 'patch.pathofexile2.com', port: 13060 }
}
// Per-game install override, for an install no Steam library lists.
const DIR_ENV = { poe1: 'POE1_STEAM_DIR', poe2: 'POE2_STEAM_DIR' }

const CDN = { poe1: 'https://patch.poecdn.com', poe2: 'https://patch-poe2.poecdn.com' }

/** A bundle's address on GGG's patch CDN. It holds the live patch only: older ones go within days. */
export function cdnUrl (version, name) {
  return `${CDN[versionGame(version)]}/${version}/Bundles2/${name}`
}

/** PoE 1 patches start with 3; anything else is PoE 2's. */
export function versionGame (version) {
  return version.startsWith('3.') ? 'poe1' : 'poe2'
}

/**
 * The patch number in a patch server reply: a header, then UTF-16 strings
 * (each after a length byte) such as "https://patch.poecdn.com/3.30.0.6/". A
 * hotfix has a fifth part (3.30.0.9.2).
 */
export function parsePatchReply (buf) {
  const text = Buffer.from(buf).toString('latin1').replace(/\0/g, '')
  const m = text.match(/https?:\/\/[^/\s]+\/(\d+(?:\.\d+){3,}[a-z0-9]*)\//i)
  if (!m) throw new Error('patch server: no patch folder in its reply')
  return m[1]
}

/** The live patch number, from the server the game client asks. */
export function livePatch (game, { timeoutMs = 15_000 } = {}) {
  const { host, port } = PATCH_SERVER[game]
  return new Promise((resolve, reject) => {
    let buf = Buffer.alloc(0)
    const socket = net.connect({ host, port })
    const fail = (e) => { socket.destroy(); reject(e) }
    const done = (version) => {
      socket.destroy()
      if (versionGame(version) === game) resolve(version)
      else reject(new Error(`${game}: patch ${version} is the other game's`))
    }
    socket.setTimeout(timeoutMs, () => fail(new Error(`${host}:${port}: ${buf.length ? 'no patch number in its reply' : 'no reply'} after ${timeoutMs / 1000} s`)))
    socket.on('error', fail)
    socket.on('connect', () => socket.write(Buffer.from([1, 6])))
    socket.on('data', (d) => {
      buf = Buffer.concat([buf, d])
      try { done(parsePatchReply(buf)) } catch {}
    })
    socket.on('end', () => { try { done(parsePatchReply(buf)) } catch (e) { reject(e) } })
  })
}

/**
 * Which patch a CDN build reads. The live one, unless our layouts don't read it
 * and the last patch they read clean can still be had. `readable` and `have`
 * are asked only when the live patch isn't that last good one.
 * @param {{ live: () => Promise<string>, lastGood: string, readable: (version: string) => Promise<string[]>, have: (version: string) => Promise<boolean>, stayLive?: boolean }} o
 *   readable: what is wrong with a patch ([] when it reads clean)
 * @returns {Promise<{ version: string, problems: string[], note?: string }>}
 */
export async function choosePatch ({ live, lastGood, readable, have, stayLive = false }) {
  let version
  try { version = await live() } catch (e) {
    if (stayLive) throw e
    return { version: lastGood, problems: [], note: `can't learn the live patch (${e.message}); trying ${lastGood}, the last one that read clean` }
  }
  if (version === lastGood || stayLive) return { version, problems: [] }
  const problems = await readable(version)
  if (!problems.length) return { version, problems }
  const what = `patch ${version} changed tables our layouts don't read yet (${problems.join('; ')})`
  if (await have(lastGood)) return { version: lastGood, problems, note: `${what}; reading ${lastGood}, the last one that read clean` }
  return { version, problems, note: `${what}, and ${lastGood} is gone from the CDN. Builds that need those tables will stop` }
}

/** Library folders listed in Steam's libraryfolders.vdf. */
export function parseLibraryFolders (vdf) {
  return [...vdf.matchAll(/"path"\s+"([^"]+)"/g)].map(m => m[1].replace(/\\\\/g, '\\'))
}

/** An appmanifest .acf value, such as StateFlags ("4" = installed and up to date). */
export function acfValue (acf, key) {
  return acf.match(new RegExp(`"${key}"\\s+"([^"]*)"`, 'i'))?.[1]
}

function regSteamPath () {
  if (process.platform !== 'win32') return Promise.resolve(undefined)
  return new Promise(resolve => {
    execFile('reg', ['query', 'HKCU\\Software\\Valve\\Steam', '/v', 'SteamPath'], { timeout: 10_000 }, (err, out) => {
      resolve(err ? undefined : out.match(/SteamPath\s+REG_SZ\s+(.+)/)?.[1]?.trim())
    })
  })
}

async function exists (p) {
  try { await fs.access(p); return true } catch { return false }
}

/** Steam library folders on this machine, most likely first. */
async function steamLibraries () {
  const roots = [await regSteamPath(), 'C:/Program Files (x86)/Steam', path.join(process.env.HOME ?? '', '.local/share/Steam')].filter(Boolean)
  const libs = []
  for (const root of roots) {
    try { libs.push(...parseLibraryFolders(await fs.readFile(path.join(root, 'steamapps', 'libraryfolders.vdf'), 'utf8'))) } catch {}
  }
  libs.push('F:/SteamLibrary', 'C:/Program Files (x86)/Steam')
  return [...new Set(libs.map(l => path.resolve(l)))]
}

/** The game's install folder: a POE1_STEAM_DIR / POE2_STEAM_DIR override, else the Steam library that has it. */
export async function findSteamInstall (game) {
  const env = process.env[DIR_ENV[game]]
  const tried = env ? [env] : (await steamLibraries()).map(l => path.join(l, 'steamapps', 'common', STEAM_APP[game].folder))
  for (const dir of tried) if (await exists(path.join(dir, 'Bundles2', '_.index.bin'))) return dir
  throw new Error(`${game}: no Steam install with Bundles2/_.index.bin (looked in ${tried.join(', ')}). Set ${DIR_ENV[game]}.`)
}

/** Steam's own word on the install: an update half done leaves mixed files. */
async function steamState (game, dir) {
  const acf = path.join(dir, '..', '..', `appmanifest_${STEAM_APP[game].id}.acf`)
  try {
    const text = await fs.readFile(acf, 'utf8')
    return { flags: acfValue(text, 'StateFlags'), buildid: acfValue(text, 'buildid') }
  } catch { return {} }
}

/**
 * Whether a local _.index.bin is the CDN's for `version`: by hash when the CDN
 * copy is in the cache, else by size plus its first and last 64 KB.
 */
async function indexMatches (local, version, cachedIndex) {
  try {
    const cdn = await fs.readFile(cachedIndex)
    return { match: Buffer.compare(local, cdn) === 0, how: 'hash' }
  } catch {}
  const url = cdnUrl(version, '_.index.bin')
  const head = await fetch(url, { method: 'HEAD', signal: AbortSignal.timeout(30_000) })
  if (!head.ok) throw new Error(`${url}: HTTP ${head.status}`)
  if (Number(head.headers.get('content-length')) !== local.length) return { match: false, how: 'size' }
  const K = 65536
  if (local.length <= 2 * K) return { match: false, how: 'too small to sample' }
  for (const [from, to] of [[0, K - 1], [local.length - K, local.length - 1]]) {
    const res = await fetch(url, { headers: { Range: `bytes=${from}-${to}` }, signal: AbortSignal.timeout(60_000) })
    if (res.status !== 206) return { match: false, how: `range HTTP ${res.status}` }
    if (Buffer.compare(Buffer.from(await res.arrayBuffer()), local.subarray(from, to + 1)) !== 0) return { match: false, how: 'bytes' }
  }
  return { match: true, how: 'size + first/last 64 KB' }
}

/**
 * Opens a Steam install: its folder, its index bytes and the patch number it holds.
 * @param {'poe1'|'poe2'} game
 * @param {{ dir?: string, cacheDir: (version: string) => string, version?: string, lastGood?: string }} o
 *   lastGood: the patch to try the install against when the patch server doesn't answer
 */
export async function steamSource (game, { dir, cacheDir, version, lastGood }) {
  dir ??= await findSteamInstall(game)
  const index = await fs.readFile(path.join(dir, 'Bundles2', '_.index.bin'))
  const hash = createHash('sha1').update(index).digest('hex')
  const state = await steamState(game, dir)
  if (state.flags && state.flags !== '4') console.warn(`${game}: Steam says ${dir} isn't fully up to date (StateFlags ${state.flags}); finish the update first`)
  const fallback = `steam-${hash.slice(0, 8)}`
  if (version) return { dir, version, hash, state }
  let live
  try { live = await livePatch(game) } catch (e) {
    console.warn(`${game}: can't learn the live patch (${e.message})`)
    if (!lastGood) return { dir, version: fallback, hash, state }
    live = lastGood
  }
  let check
  try { check = await indexMatches(index, live, path.join(cacheDir(live), '_.index.bin')) } catch (e) {
    console.warn(`${game}: can't compare the install with patch ${live} (${e.message}); labelling it ${fallback}`)
    return { dir, version: fallback, hash, state }
  }
  if (!check.match) {
    console.warn(`${game}: ${dir} isn't patch ${live} (${check.how} differ): Steam hasn't updated yet, or the patch server is ahead. Labelling it ${fallback}`)
    return { dir, version: fallback, hash, state, live }
  }
  return { dir, version: live, hash, state, live, check: check.how }
}

/**
 * The source openGame should use: opts.steam (a folder, or true to find it),
 * else GAME_DATA_SOURCE=steam in the environment, else the CDN.
 */
export function wantsSteam (opts = {}, env = process.env) {
  if (opts.steam) return opts.steam === true ? { dir: undefined } : { dir: opts.steam }
  const src = (env.GAME_DATA_SOURCE ?? '').trim().toLowerCase()
  if (src === 'steam') return { dir: undefined }
  if (src && src !== 'cdn') throw new Error(`GAME_DATA_SOURCE=${env.GAME_DATA_SOURCE}: use steam or cdn`)
  return null
}
