import { promises as fs, constants as fsConstants } from 'fs'
import type { Dirent } from 'fs'
import path from 'path'
import zlib from 'zlib'
import { spawn } from 'child_process'
import { app, shell } from 'electron'
import { parseBuild, summarize } from './pob-parse'
import { findPobExe, pobSettingsPath, pointPobAtBuild } from './pob-launch'
import { activeGame } from './game'
import { pobFlavour, rootTagRe } from './pob-game'
import type { PobDetails, PobSummary } from './pob-parse'

const MAX_BUILDS = 1000
const MAX_DEPTH = 4

export interface PobBuildEntry extends PobSummary {
  // Path relative to the builds folder, with forward slashes.
  relPath: string
  name: string
  folder: string
  mtime: number
}

// PoB's own builds folder (readPobBuildsDir), read by the build ops.
let pobBuildsDir: string | null = null

export function defaultBuildsDir (): string {
  // Both PoB Community and the original PoB use this folder by default
  // (PoE 2's PoB: Documents\Path of Building (PoE2)\Builds).
  return pobBuildsDir ?? path.join(app.getPath('documents'), pobFlavour().docsFolder, 'Builds')
}

const XML_ENTITIES: Record<string, string> = { amp: '&', quot: '"', apos: "'", lt: '<', gt: '>' }

// The "Build save path" set in PoB's options: Settings.xml's <Misc buildPath>.
// PoB's Main.lua uses it in place of the default folder when it's set.
export function buildPathFromSettings (settingsXml: string | null): string | null {
  const misc = settingsXml ? /<Misc\b[^>]*>/.exec(settingsXml)?.[0] : undefined
  const m = misc ? /\sbuildPath="([^"]*)"/.exec(misc) : null
  const value = m?.[1].replace(/&(amp|quot|apos|lt|gt);/g, (_, e: string) => XML_ENTITIES[e]).trim()
  return value || null
}

// Where PoB keeps builds: its Build save path, else Builds in its user folder
// (Documents\Path of Building, or next to a portable copy's exe). null: PoB
// not found.
async function readPobBuildsDir (): Promise<string | null> {
  const exe = await findPobExe().catch(() => null)
  if (!exe) return null
  const settings = await pobSettingsPath(exe)
  let xml: string | null = null
  try { xml = await fs.readFile(settings, 'utf8') } catch {}
  const set = buildPathFromSettings(xml)
  // A relative path counts from PoB's own folder, not this app's.
  return set ? path.resolve(path.dirname(settings), set) : path.join(path.dirname(settings), 'Builds')
}

// PoB's folder is read again at most once a minute: finding PoB can ask the
// registry, too slow for every build op.
const POB_DIR_MS = 60_000
let pobDirReadAt = 0

async function resolveDir (dir: unknown): Promise<string> {
  if (typeof dir === 'string' && dir.trim()) return dir.trim()
  if (Date.now() - pobDirReadAt > POB_DIR_MS) {
    pobBuildsDir = await readPobBuildsDir().catch(() => null)
    pobDirReadAt = Date.now()
  }
  return defaultBuildsDir()
}

// Only files inside the builds folder with a .xml extension may be touched.
async function resolveBuild (dir: unknown, relPath: unknown): Promise<string> {
  if (typeof relPath !== 'string' || !relPath) throw new Error('Missing build path')
  const root = path.resolve(await resolveDir(dir))
  const full = path.resolve(root, relPath)
  if (!full.startsWith(root + path.sep) || path.extname(full).toLowerCase() !== '.xml') {
    throw new Error('Build path is outside the builds folder')
  }
  return full
}

// Parsed summaries by full path, reused while the file's mtime is unchanged,
// so a refresh only reads builds that changed.
const summaryCache = new Map<string, { mtime: number, summary: PobSummary }>()

async function walk (root: string, rel: string, depth: number, out: PobBuildEntry[]): Promise<void> {
  if (depth > MAX_DEPTH || out.length >= MAX_BUILDS) return
  let entries: Dirent[]
  try {
    entries = await fs.readdir(path.join(root, rel), { withFileTypes: true })
  } catch (err) {
    // An unreadable subfolder shouldn't hide every other build.
    if (depth === 0) throw err
    return
  }
  for (const entry of entries) {
    if (out.length >= MAX_BUILDS) return
    const childRel = rel ? `${rel}/${entry.name}` : entry.name
    if (entry.isDirectory()) {
      await walk(root, childRel, depth + 1, out)
    } else if (entry.isFile() && entry.name.toLowerCase().endsWith('.xml')) {
      const full = path.join(root, childRel)
      try {
        const stat = await fs.stat(full)
        let cached = summaryCache.get(full)
        if (!cached || cached.mtime !== stat.mtimeMs) {
          cached = { mtime: stat.mtimeMs, summary: summarize(parseBuild(await fs.readFile(full, 'utf8'))) }
          summaryCache.set(full, cached)
        }
        out.push({
          relPath: childRel,
          name: entry.name.replace(/\.xml$/i, ''),
          folder: rel,
          mtime: stat.mtimeMs,
          ...cached.summary
        })
      } catch {}
    }
  }
}

export async function listBuilds (args: { dir?: string }): Promise<{ dir: string, builds: PobBuildEntry[] }> {
  // No folder picked: follow PoB's own setting, read again each list.
  pobDirReadAt = 0
  const dir = await resolveDir(args?.dir)
  // Once per folder after start: a folder move the app didn't finish.
  const root = path.resolve(dir)
  if (!recovered.has(root)) {
    recovered.add(root)
    await recoverFolderMoves(root).catch(() => {})
  }
  const builds: PobBuildEntry[] = []
  await walk(path.resolve(dir), '', 0, builds)
  return { dir, builds }
}

export async function readBuild (args: { dir?: string, relPath: string }): Promise<PobDetails> {
  const full = await resolveBuild(args?.dir, args?.relPath)
  return parseBuild(await fs.readFile(full, 'utf8'))
}

export async function showBuild (args: { dir?: string, relPath: string }): Promise<void> {
  shell.showItemInFolder(await resolveBuild(args?.dir, args?.relPath))
}

// Starts Path of Building on the build (see pob-launch.ts for how).
export async function openBuild (args: { dir?: string, relPath: string, pobExe?: string }): Promise<void> {
  const full = await resolveBuild(args?.dir, args?.relPath)
  // PoB would open on nothing: say so instead.
  await fs.access(full).catch(() => { throw new Error(`There's no ${args.relPath} in the builds folder yet.`) })
  // With --listen other machines can call this: never start a program they name.
  const isListening = process.argv.some(arg => arg.startsWith('--listen'))
  const configured = typeof args?.pobExe === 'string' && !isListening ? args.pobExe.trim() : ''
  const exe = await findPobExe(configured || undefined)
  if (!exe) {
    // Handing the .xml to Windows only brings up its "choose an app" picker.
    shell.showItemInFolder(full)
    throw new Error(configured
      ? `Path of Building isn't at ${configured}. Fix the path in this window's settings.`
      : 'Path of Building isn\'t installed, so the build file is shown in its folder. If PoB is somewhere unusual, set its path in this window\'s settings.')
  }
  await pointPobAtBuild(exe, full)
  const child = spawn(exe, [], { detached: true, stdio: 'ignore', cwd: path.dirname(exe) })
  child.on('error', () => {})
  child.unref()
}

// Import a shared build: a link from any site PoB itself imports from, or a
// raw PoB code. The code is base64url(zlib(xml)); it's decoded here and
// written into the builds folder so PoB sees it too. Sites and download
// addresses are PoB Community's (src/Modules/BuildSiteTools.lua).
export const LINK_RULES: Array<{ re: RegExp, raw: (id: string) => string }> = [
  { re: /^https?:\/\/(?:www\.)?pobb\.in\/(?:u\/[^/]+\/)?([\w-]+)\/?$/i, raw: id => `https://pobb.in/pob/${id}` },
  { re: /^https?:\/\/(?:www\.)?pastebin\.com\/(?:raw\/)?(\w+)\/?$/i, raw: id => `https://pastebin.com/raw/${id}` },
  { re: /^https?:\/\/(?:www\.)?pastebinp\.com\/(?:raw\/)?(\w+)\/?$/i, raw: id => `https://pastebinp.com/raw/${id}` },
  { re: /^https?:\/\/(?:www\.)?maxroll\.gg\/poe\/pob\/([\w-]+)\/?$/i, raw: id => `https://maxroll.gg/poe/api/pob/${id}` },
  { re: /^https?:\/\/(?:www\.)?pob\.codes\/b\/([\w-]+)\/?(?:\?.*)?$/i, raw: id => `https://api.pob.codes/${id}/raw` },
  { re: /^https?:\/\/(?:www\.)?poe\.ninja\/(?:poe1\/)?pob\/(\w+)\/?$/i, raw: id => `https://poe.ninja/poe1/pob/raw/${id}` },
  { re: /^https?:\/\/(?:www\.)?rentry\.co\/(\w+)\/?$/i, raw: id => `https://rentry.co/paste/${id}/raw` },
  { re: /^https?:\/\/(?:www\.)?poedb\.tw\/pob\/([\w-]+)\/?$/i, raw: id => `https://poedb.tw/pob/${id}/raw` }
]

// PoE 2's PoB imports from these (PoB PoE2's src/Modules/BuildSiteTools.lua).
export const POE2_LINK_RULES: Array<{ re: RegExp, raw: (id: string) => string }> = [
  { re: /^https?:\/\/(?:www\.)?pobb\.in\/(?:u\/[^/]+\/)?([\w-]+)\/?$/i, raw: id => `https://pobb.in/pob/${id}` },
  { re: /^https?:\/\/(?:www\.)?pastebin\.com\/(?:raw\/)?(\w+)\/?$/i, raw: id => `https://pastebin.com/raw/${id}` },
  { re: /^https?:\/\/(?:www\.)?pastebinp\.com\/(?:raw\/)?(\w+)\/?$/i, raw: id => `https://pastebinp.com/raw/${id}` },
  { re: /^https?:\/\/(?:www\.)?maxroll\.gg\/poe2\/pob\/([\w-]+)\/?$/i, raw: id => `https://maxroll.gg/poe2/api/pob/${id}` },
  { re: /^https?:\/\/(?:www\.)?poe2?\.ninja\/(?:poe2\/)?pob\/(\w+)\/?$/i, raw: id => `https://poe.ninja/poe2/pob/raw/${id}` },
  { re: /^https?:\/\/(?:www\.)?poe2db\.tw\/pob\/([\w-]+)\/?$/i, raw: id => `https://poe2db.tw/pob/${id}/raw` },
  { re: /^https?:\/\/(?:www\.)?pob\.codes\/b\/([\w-]+)\/?(?:\?.*)?$/i, raw: id => `https://api.pob.codes/${id}/raw` },
  { re: /^https?:\/\/(?:www\.)?rentry\.co\/(\w+)\/?$/i, raw: id => `https://rentry.co/paste/${id}/raw` }
]

const LINK_SITES = {
  poe1: 'pobb.in, poe.ninja, maxroll, pob.codes, pastebin, rentry, poedb',
  poe2: 'pobb.in, poe.ninja, maxroll, pob.codes, poe2db, pastebin, rentry'
}

// Each game takes only its own PoB's builds: PoE 2's PoB can't open a PoE 1
// build (<PathOfBuilding>), nor PoE 1's a PoE 2 one (<PathOfBuilding2>), whose
// tree and gem ids PoE 1's data doesn't know.
export function decodePobCode (code: string, game = activeGame()): string {
  const text = code.trim()
  const notABuild = 'That code is not a Path of Building build'
  if (SEB1_RE.test(text)) throw new Error(SOLVED_EXILE_CODE_HOW)
  let xml: string
  // A build file's own text (PoB's .xml, or a site's "Copy file contents"),
  // not another PoB file such as its Settings.xml.
  if (text.startsWith('<')) {
    if (!/<Build[\s>/]/.test(text)) throw new Error(notABuild)
    xml = text
  } else {
    const clean = text.replace(/\s+/g, '').replace(/-/g, '+').replace(/_/g, '/')
    // zlib's own message ("incorrect header check") means nothing to a player.
    try { xml = zlib.inflateSync(Buffer.from(clean, 'base64')).toString('utf8') } catch { throw new Error(notABuild) }
  }
  if (!/<PathOfBuilding/.test(xml)) throw new Error(notABuild)
  const isPoe2 = rootTagRe(pobFlavour('poe2')).test(xml)
  if (game === 'poe2' && !isPoe2) throw new Error("That's a Path of Exile 1 build: PoE 2's Path of Building can't open it")
  if (game !== 'poe2' && isPoe2) throw new Error("That's a PoE 2 build: switch to PoE 2 to import it, as PoE 1's Path of Building can't open it")
  return xml
}

// Solved Exile keeps builds in its own format ("SEB1:", inside the page), and
// only its in-browser PoB turns one into a PoB build, so there's no PoB code to
// download behind its links. Its Share menu copies a real one.
const SOLVED_EXILE_RE = /^(?:https?:\/\/)?(?:[\w-]+\.)*solvedexile\.com(?:[/?#]|$)/i
const SEB1_RE = /^(?:SEB1:|U0VCM[Q-Za-f])/
export const SOLVED_EXILE_HOW = "Solved Exile links don't carry a PoB code. On the build's page press Share, then Copy build code, and paste that here"
export const SOLVED_EXILE_CODE_HOW = "That's Solved Exile's own code, not a PoB code. On the build's page press Share, then Copy build code, and paste that here"

// A link as players paste it: often without https:// ("pobb.in/abc"), or with
// a ?query or #part on the end, which the sites' own links carry. A PoB code
// never has a dot, so it can't look like host.tld/path.
export function normalizeLink (input: string): string {
  let text = input.trim()
  if (/^(?:www\.)?[\w-]+(?:\.[\w-]+)*\.[a-z]{2,}\/\S*$/i.test(text)) text = `https://${text}`
  return /^https?:\/\//i.test(text) ? text.replace(/[?#].*$/, '') : text
}

// The address to download a pasted link's build from, or null when no rule takes it.
export function buildLinkRaw (input: string, game = activeGame()): string | null {
  const text = normalizeLink(input)
  for (const rule of game === 'poe2' ? POE2_LINK_RULES : LINK_RULES) {
    const m = rule.re.exec(text)
    if (m) return rule.raw(m[1])
  }
  return null
}

async function fetchCode (input: string): Promise<string> {
  const text = input.trim()
  if (SOLVED_EXILE_RE.test(text)) throw new Error(SOLVED_EXILE_HOW)
  const raw = buildLinkRaw(text)
  if (raw) {
    const res = await fetch(raw, { headers: { 'User-Agent': 'woke-poe-trade' } })
    if (!res.ok) throw new Error(`Couldn't download the build (${res.status})`)
    return await res.text()
  }
  if (/^https?:\/\//i.test(normalizeLink(text))) throw new Error(`That site isn't one PoB imports from (${LINK_SITES[activeGame()]}); paste the code instead`)
  return text
}

function safeFileName (name: string): string {
  return cleanName(name) || 'Imported build'
}

// What Windows takes as a file or folder name: no trailing dots or spaces
// (other programs can't open those) and none of its device names ("CON").
function cleanName (name: string): string {
  const s = name.replace(/[<>:"/\\|?*\x00-\x1f]/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 80).replace(/[. ]+$/, '')
  return /^(con|prn|aux|nul|com\d|lpt\d)(\..*)?$/i.test(s) ? `${s}_` : s
}

// Windows paths ignore case: "lev" and "Lev" are one folder.
function samePath (a: string, b: string): boolean {
  return process.platform === 'win32' ? a.toLowerCase() === b.toLowerCase() : a === b
}

export async function importBuild (args: { dir?: string, input: string, name?: string }): Promise<{ relPath: string }> {
  if (typeof args?.input !== 'string' || !args.input.trim()) throw new Error('Paste a build link (pobb.in, poe.ninja, maxroll…) or a PoB code')
  const xml = decodePobCode(await fetchCode(args.input))
  const root = path.resolve(await resolveDir(args?.dir))
  const sum = summarize(parseBuild(xml))
  const base = safeFileName(args.name || [sum.mainSkill, sum.ascendClassName || sum.className].filter(Boolean).join(' ') || 'Imported build')
  const folder = path.join(root, 'Imported')
  await fs.mkdir(folder, { recursive: true })
  let file = `${base}.xml`
  for (let i = 2; ; i++) {
    try { await fs.access(path.join(folder, file)) } catch { break }
    file = `${base} (${i}).xml`
  }
  await fs.writeFile(path.join(folder, file), xml, 'utf8')
  return { relPath: `Imported/${file}` }
}

// ---- managing build files from the list ----

function relOf (root: string, full: string): string {
  return path.relative(root, full).split(path.sep).join('/')
}

// A free name in `folder`: "Name.xml", else "Name (2).xml" and on.
async function freeName (folder: string, base: string): Promise<string> {
  let file = `${base}.xml`
  for (let i = 2; ; i++) {
    try { await fs.access(path.join(folder, file)) } catch { return file }
    file = `${base} (${i}).xml`
  }
}

// A folder under the builds folder, from what was typed ("3.30/Leveling").
function resolveFolder (root: string, folder: unknown): string {
  const parts = (typeof folder === 'string' ? folder : '').split(/[\\/]+/).map(cleanName).filter(Boolean)
  if (parts.some(p => p === '.' || p === '..')) throw new Error('Not a folder name')
  if (parts.length > MAX_DEPTH) throw new Error('That folder is too deep for the build list')
  const full = path.resolve(root, ...parts)
  if (full !== root && !full.startsWith(root + path.sep)) throw new Error('Folder is outside the builds folder')
  return full
}

export async function renameBuild (args: { dir?: string, relPath: string, name: string }): Promise<{ relPath: string }> {
  const from = await resolveBuild(args?.dir, args?.relPath)
  const root = path.resolve(await resolveDir(args?.dir))
  const base = typeof args?.name === 'string' ? cleanName(args.name.replace(/\.xml$/i, '')) : ''
  if (!base) throw new Error('Type a name')
  const folder = path.dirname(from)
  if (`${base}.xml` === path.basename(from)) return { relPath: relOf(root, from) }
  // Only a change of case: Windows sees the same file, so rename in place.
  const sameFile = `${base}.xml`.toLowerCase() === path.basename(from).toLowerCase()
  const to = path.join(folder, sameFile ? `${base}.xml` : await freeName(folder, base))
  await fs.rename(from, to)
  return { relPath: relOf(root, to) }
}

export async function moveBuild (args: { dir?: string, relPath: string, folder: string }): Promise<{ relPath: string }> {
  const from = await resolveBuild(args?.dir, args?.relPath)
  const root = path.resolve(await resolveDir(args?.dir))
  const folder = resolveFolder(root, args?.folder)
  if (samePath(folder, path.dirname(from))) return { relPath: relOf(root, from) }
  await fs.mkdir(folder, { recursive: true })
  const to = path.join(folder, await freeName(folder, path.basename(from, path.extname(from))))
  await fs.rename(from, to)
  return { relPath: relOf(root, to) }
}

// A whole folder of builds to another place under the builds folder (a rename
// or a move in the list). Never into itself, never over a folder that exists,
// never deeper than the list reads. Returns where it went, as the disk names it
// (a name is cleaned of characters a file name can't have). A folder that is
// only in the list (no file in it yet) has nothing to move.
export async function moveBuildFolder (args: { dir?: string, from: string, to: string }): Promise<{ to: string }> {
  const root = path.resolve(await resolveDir(args?.dir))
  const from = resolveFolder(root, args?.from)
  const to = resolveFolder(root, args?.to)
  if (from === root || to === root) throw new Error('Not a folder name')
  const done = { to: relOf(root, to) }
  if (from === to) return done
  const inside = path.relative(from, to)
  if (inside && !inside.startsWith('..') && !path.isAbsolute(inside)) throw new Error("A folder can't go inside itself")
  if (!await fs.stat(from).then(st => st.isDirectory(), () => false)) return done
  const depthOf = (full: string) => path.relative(root, full).split(path.sep).filter(Boolean).length
  if (depthOf(to) + await deepestUnder(from) > MAX_DEPTH) throw new Error('That folder would be too deep for the build list')
  if (samePath(from, to)) {
    // Only the letter case changes: through a free name, as the disk sees both as one.
    const step = `${from}${MOVE_STEP}${Date.now()}`
    await fs.rename(from, step)
    try {
      await fs.rename(step, to)
    } catch (err) {
      // Back to where it was, so nothing is left under the in-between name.
      await fs.rename(step, from).catch(() => {})
      throw err
    }
  } else {
    if (await fs.stat(to).then(() => true, () => false)) throw new Error(`There's already a folder "${path.basename(to)}" there`)
    await fs.mkdir(path.dirname(to), { recursive: true })
    await fs.rename(from, to)
  }
  summaryCache.clear()
  return done
}

// A case-only folder rename goes through "<folder>.woke-move-<time>". One the
// app stopped in the middle of goes back to its name, if that name is free;
// otherwise it stays, and the log says so. Returns the folders put back.
const MOVE_STEP = '.woke-move-'
const recovered = new Set<string>()
export async function recoverFolderMoves (root: string, depth = 0): Promise<string[]> {
  const back: string[] = []
  const entries = await fs.readdir(root, { withFileTypes: true }).catch(() => [] as Dirent[])
  for (const e of entries) {
    if (!e.isDirectory()) continue
    const full = path.join(root, e.name)
    const at = e.name.lastIndexOf(MOVE_STEP)
    if (at > 0 && /^\d+$/.test(e.name.slice(at + MOVE_STEP.length))) {
      const original = path.join(root, e.name.slice(0, at))
      if (await fs.stat(original).then(() => true, () => false)) {
        console.warn(`[pob-builds] left "${full}" as it is: "${original}" exists`)
      } else {
        await fs.rename(full, original)
        back.push(original)
      }
      continue
    }
    if (depth < MAX_DEPTH) back.push(...await recoverFolderMoves(full, depth + 1))
  }
  return back
}

// How many folder levels lie under a folder (0: none).
async function deepestUnder (dir: string): Promise<number> {
  let deepest = 0
  const entries = await fs.readdir(dir, { withFileTypes: true }).catch(() => [])
  for (const e of entries) {
    if (e.isDirectory()) deepest = Math.max(deepest, 1 + await deepestUnder(path.join(dir, e.name)))
  }
  return deepest
}

export async function duplicateBuild (args: { dir?: string, relPath: string }): Promise<{ relPath: string }> {
  const from = await resolveBuild(args?.dir, args?.relPath)
  const root = path.resolve(await resolveDir(args?.dir))
  const folder = path.dirname(from)
  const to = path.join(folder, await freeName(folder, `${path.basename(from, path.extname(from))} (copy)`))
  await fs.copyFile(from, to, fsConstants.COPYFILE_EXCL)
  return { relPath: relOf(root, to) }
}

// To the Recycle Bin. Returns the file's text so Undo can put it back.
export async function deleteBuild (args: { dir?: string, relPath: string }): Promise<{ xml: string }> {
  const full = await resolveBuild(args?.dir, args?.relPath)
  const xml = await fs.readFile(full, 'utf8')
  await shell.trashItem(full)
  summaryCache.delete(full)
  return { xml }
}

// Your character as a PoB build (the Character tab's live file): always in
// the builds folder's "Live" folder, the only place it writes over a file.
// treeVersion="latest" becomes the newest tree the installed PoB knows.
export const LIVE_FOLDER = 'Live'
export async function saveLiveBuild (args: { dir?: string, name: string, xml: string }): Promise<{ relPath: string }> {
  if (typeof args?.xml !== 'string' || !/<PathOfBuilding/.test(args.xml)) throw new Error('That is not a Path of Building build')
  const name = (typeof args?.name === 'string' ? args.name : '').replace(/[^\w -]/g, '_').trim().slice(0, 60) || 'character'
  const relPath = `${LIVE_FOLDER}/${name}.xml`
  const full = await resolveBuild(args.dir, relPath)
  // A file of yours by that name is left alone: only one this wrote is replaced.
  const was = await fs.readFile(full, 'utf8').catch(() => null)
  if (was != null && !was.includes(LIVE_MARK)) throw new Error(`${relPath} isn't a file this app wrote, so it was left as it is.`)
  const xml = args.xml.replace(/treeVersion="latest"/g, `treeVersion="${await latestTreeVersion()}"`)
  await fs.mkdir(path.dirname(full), { recursive: true })
  // Whole or not at all, for PoB reading it meanwhile.
  const tmp = `${full}.${process.pid}.tmp`
  await fs.writeFile(tmp, xml, 'utf8')
  await fs.rename(tmp, full).catch(async (e: Error) => { await fs.rm(tmp, { force: true }).catch(() => {}); throw e })
  summaryCache.delete(full)
  return { relPath }
}

// In the live file's notes (live-pob.ts), so it's known as this app's.
const LIVE_MARK = 'Woke PoE Trade writes this file again on each read'

// Read each time: PoB may have updated since (a new league's tree).
async function latestTreeVersion (): Promise<string> {
  const exe = await findPobExe().catch(() => null)
  const { appFolder, fallbackTree } = pobFlavour()
  const dirs = [exe ? path.dirname(exe) : null, process.env.APPDATA ? path.join(process.env.APPDATA, appFolder) : null].filter((d): d is string => !!d)
  for (const dir of dirs) {
    try {
      const lua = await fs.readFile(path.join(dir, 'GameVersions.lua'), 'utf8')
      const list = /treeVersionList\s*=\s*\{([^}]*)\}/.exec(lua)?.[1]
      const versions = list ? [...list.matchAll(/"(\d+_\d+)"/g)].map(m => m[1]) : []
      if (versions.length) return versions[versions.length - 1]
    } catch {}
  }
  return fallbackTree
}

// Undo of a delete: writes the build back, never over a file that's there.
export async function restoreBuild (args: { dir?: string, relPath: string, xml: string }): Promise<void> {
  const full = await resolveBuild(args?.dir, args?.relPath)
  if (typeof args?.xml !== 'string' || !/<PathOfBuilding/.test(args.xml)) throw new Error('That is not a Path of Building build')
  await fs.mkdir(path.dirname(full), { recursive: true })
  await fs.writeFile(full, args.xml, { encoding: 'utf8', flag: 'wx' })
}
