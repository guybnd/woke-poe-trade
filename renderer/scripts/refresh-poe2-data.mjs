// Refreshes PoE 2's item and stat data (public/data/poe2/en) from Exiled
// Exchange 2 (https://github.com/Kvan7/Exiled-Exchange-2, MIT) in one go, so a
// game patch (like 1.0 on Dec 11, WOKEPOET-736) is just a rerun:
//
//   node scripts/refresh-poe2-data.mjs [--repo <EE2 clone>] [--ref <git ref>] [--no-fetch]
//
// 1. Fetches the EE2 clone (--repo, else $EE2_REPO, else E:/Git/woke/scratch/ee2/repo,
//    else a fresh clone in the temp folder) and reads its English data at --ref
//    (default origin/dev: EE2 lands data updates on dev weeks before master).
// 2. Re-saves items.ndjson and stats.ndjson as compact JSON lines.
// 3. Rebuilds client_strings.js (build-poe2-client-strings.mjs).
// 4. Writes the EE2 commit and date into public/data/poe2/README.md.
// 5. Prints what changed (items and stats added, dropped and changed) to review.
// 6. Runs scripts/poe2-trade-sync.mjs apply (when present; skip with
//    --no-trade-sync): the trade site's ids, stats and items EE2 lacks.
//
// Stat groups whose strategy our reader doesn't know stop the refresh; EE2's
// "filter" groups are split into plain stats (flattenStats).
//
// The .index.bin files rebuild on their own (vite plugin, test setup). Then run
// `npx vitest run test/woke/poe2-` and read every new copy in testing/fixtures/poe2.
// If EE2 lags a patch, poe2db.tw has the new bases and mods: add fixtures for them
// and wait for EE2, rather than hand-editing the data (the next rerun would undo it).
import fs from 'fs'
import os from 'os'
import path from 'path'
import { execFileSync } from 'child_process'
import { fileURLToPath } from 'url'
import { buildSheet } from './build-poe2-client-strings.mjs'

const DATA = path.join(path.dirname(fileURLToPath(import.meta.url)), '../public/data')
const OUT = path.join(DATA, 'poe2/en')
const EE2_URL = 'https://github.com/Kvan7/Exiled-Exchange-2.git'
const EE2_DATA = 'renderer/public/data/en'
const SOURCE_LINE = /\(https:\/\/github\.com\/Kvan7\/Exiled-Exchange-2, MIT, [^)]*\)/

/** Compact JSON lines, one object per line, LF, trailing newline. */
export function compactNdjson (text) {
  const lines = text.split(/\r?\n/).filter(l => l.trim() !== '')
  return lines.map((l, i) => {
    try {
      return JSON.stringify(JSON.parse(l))
    } catch (e) {
      throw new Error(`line ${i + 1} is not JSON: ${String(e)}`)
    }
  }).join('\n') + '\n'
}

// Stat group strategies our reader resolves (StatGroupResolver in
// src/assets/data/interfaces.ts, _resolveTranslation in parser/stat-translations.ts).
export const KNOWN_STRATS = ['select', 'trivial-merge', 'percent-merge', 'flag-merge']

/**
 * EE2's "filter" groups (Nov 2026: the keystones plus the jewel's random
 * keystone line) put stats in one group our reader can't resolve, so every
 * keystone line came out unread. Each of their stats reads fine on its own (it
 * was its own line before), so split them back out. Any other strategy we
 * don't know stops the refresh instead of shipping unread lines.
 */
export function flattenStats (ndjson) {
  const out = []
  for (let line of ndjson.split('\n')) {
    if (!line) continue
    // EE2 writes "ids": null for lines the trade site can't search (a
    // Logbook's faction, "Grants Skill: Parry"); every reader expects an object.
    line = line.replace(/"ids":null/g, '"ids":{}')
    const o = JSON.parse(line)
    if (!('stats' in o)) { out.push(line); continue }
    if (o.resolve.strat === 'filter') {
      for (const s of o.stats) out.push(JSON.stringify(s))
    } else if (KNOWN_STRATS.includes(o.resolve.strat)) {
      out.push(line)
    } else {
      throw new Error(`stat group "${o.stats[0]?.ref}" uses strategy "${o.resolve.strat}", which our reader doesn't know: add it to flattenStats or the reader`)
    }
  }
  return out.join('\n') + '\n'
}

const itemKey = (o) => `${o.namespace}:${o.name}`
const statKeys = (o) => ('stats' in o ? o.stats : [o]).map(s => s.ref)

/** What changed between two ndjson texts, by item name or stat ref. */
export function diffData (oldText, newText, keysOf) {
  const index = (text) => {
    const out = new Map()
    for (const line of text.split(/\r?\n/)) {
      if (!line.trim()) continue
      const o = JSON.parse(line)
      for (const k of keysOf(o)) out.set(k, (out.get(k) ?? '') + JSON.stringify(o))
    }
    return out
  }
  const a = index(oldText)
  const b = index(newText)
  return {
    added: [...b.keys()].filter(k => !a.has(k)),
    dropped: [...a.keys()].filter(k => !b.has(k)),
    changed: [...b.keys()].filter(k => a.has(k) && a.get(k) !== b.get(k))
  }
}

export function setSource (readme, commit, date) {
  if (!SOURCE_LINE.test(readme)) throw new Error('README has no Exiled Exchange 2 source line to update')
  return readme.replace(SOURCE_LINE, `(https://github.com/Kvan7/Exiled-Exchange-2, MIT, commit ${commit}, ${date})`)
}

function git (repo, ...args) {
  return execFileSync('git', ['-C', repo, ...args], { encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, timeout: 300_000 })
}

function findRepo (given) {
  if (given && !fs.existsSync(path.join(given, '.git'))) throw new Error(`--repo ${given} is not a git clone`)
  for (const dir of [given, process.env.EE2_REPO, 'E:/Git/woke/scratch/ee2/repo']) {
    if (dir && fs.existsSync(path.join(dir, '.git'))) return dir
  }
  const dir = path.join(os.tmpdir(), 'woke-ee2-repo')
  if (!fs.existsSync(path.join(dir, '.git'))) {
    console.log(`cloning Exiled Exchange 2 into ${dir}`)
    execFileSync('git', ['clone', '--filter=blob:none', '--no-checkout', EE2_URL, dir], { stdio: 'inherit', timeout: 600_000 })
  }
  return dir
}

function arg (name) {
  const i = process.argv.indexOf(name)
  return i === -1 ? undefined : process.argv[i + 1]
}

function list (label, keys) {
  if (!keys.length) return
  console.log(`  ${label} (${keys.length}): ${keys.slice(0, 25).join(' | ')}${keys.length > 25 ? ' | …' : ''}`)
}

function main () {
  const repo = findRepo(arg('--repo'))
  const ref = arg('--ref') ?? 'origin/dev'
  if (!process.argv.includes('--no-fetch')) {
    // One at a time: a branch EE2 removes (dev after 1.0, say) mustn't stop the other.
    for (const branch of ['master', 'dev']) {
      try {
        git(repo, 'fetch', '--quiet', 'origin', `+refs/heads/${branch}:refs/remotes/origin/${branch}`)
      } catch {
        console.warn(`could not fetch EE2's ${branch} branch`)
      }
    }
  }
  const commit = git(repo, 'rev-parse', '--short=7', `${ref}^{commit}`).trim()
  if (ref !== 'origin/master') {
    try {
      // By date, not ancestry: the clone may be shallow, and EE2 merges dev into master.
      const lastData = (r) => Number(git(repo, 'log', '-1', '--format=%ct', r, '--', EE2_DATA).trim() || 0)
      if (lastData('origin/master') > lastData(commit)) {
        console.warn(`WARNING: EE2 master changed its data after ${ref} last did; consider --ref origin/master`)
      }
    } catch {}
  }
  const date = git(repo, 'log', '-1', '--format=%cs', commit).trim()
  const show = (file) => git(repo, 'show', `${commit}:${EE2_DATA}/${file}`)
  console.log(`Exiled Exchange 2 ${ref} = ${commit} (${date}), from ${repo}`)

  // Build everything before writing anything, so a failure leaves the files as they were.
  const files = [
    ['items.ndjson', o => [itemKey(o)], compactNdjson(show('items.ndjson'))],
    ['stats.ndjson', statKeys, flattenStats(compactNdjson(show('stats.ndjson')))]
  ]
  const sheet = buildSheet(fs.readFileSync(path.join(DATA, 'en/client_strings.js'), 'utf8'), show('client_strings.js'))
  const readme = path.join(DATA, 'poe2/README.md')
  const readmeText = setSource(fs.readFileSync(readme, 'utf8'), commit, date)

  for (const [file, keysOf, after] of files) {
    const target = path.join(OUT, file)
    const before = fs.readFileSync(target, 'utf8')
    const d = diffData(before, after, keysOf)
    fs.writeFileSync(target, after)
    console.log(`${file}: ${after.split('\n').length - 1} lines`)
    list('added', d.added)
    list('dropped', d.dropped)
    list('changed', d.changed)
  }

  fs.writeFileSync(path.join(OUT, 'client_strings.js'), sheet)
  console.log('client_strings.js: rebuilt')

  fs.writeFileSync(readme, readmeText)
  console.log('README.md: source set')

  // Last: the trade site's ids, stats and items EE2 lacks (scripts/poe2-trade-sync.mjs).
  if (process.argv.includes('--no-trade-sync')) return
  const sync = path.join(DATA, '../../../scripts/poe2-trade-sync.mjs')
  if (!fs.existsSync(sync)) {
    console.log('trade sync: scripts/poe2-trade-sync.mjs not found, skipped')
    return
  }
  const run = (...args) => execFileSync(process.execPath, [sync, 'apply', ...args], { stdio: 'inherit', cwd: path.dirname(path.dirname(sync)), timeout: 300_000 })
  try {
    run()
  } catch {
    console.warn('trade sync: the live trade lists failed, using the saved ones (--offline)')
    run('--offline')
  }
}

if (fileURLToPath(import.meta.url) === path.resolve(process.argv[1] ?? '')) main()
